use gpui::prelude::FluentBuilder;
use gpui::Styled;
use gpui::{
    canvas, div, point, px, size, svg, App, AppContext, Context, InteractiveElement, IntoElement,
    ParentElement, PathBuilder, Render, StatefulInteractiveElement, Window, WindowBounds,
    WindowOptions,
};
use gpui_kit::base::{transition, Easing, Transition};
use gpui_kit::component::slider::SliderState;
use std::time::Duration;

use crate::contributions::ContributionState;
use crate::design::{
    COLOR_FRAME, COLOR_HOVER, COLOR_TEXT, COLOR_TEXT_MUTED, COLOR_WORKSPACE,
    COLOR_WORKSPACE_OUTLINE, CONTAINER_CORNER_RADIUS, CONTROL_CORNER_RADIUS,
    NAVIGATION_ROW_CORNER_RADIUS, RAIL_WIDTH, SIDEBAR_WIDTH, TITLEBAR_INSET_CORNER_RADIUS,
    WINDOW_CONTROL_GAP, WINDOW_CONTROL_HEIGHT, WINDOW_CONTROL_WIDTH, WINDOW_FRAME_INSET,
    WINDOW_NOTCH_WIDTH, WORKSPACE_TITLEBAR_HEIGHT,
};
use crate::extensions::ExtensionsPage;
use crate::navigation::Navigation;
use crate::onboarding_sound::{self, Sound};
use crate::preferences::Preferences;
use crate::welcome::OnboardingAtmosphere;

pub(crate) const ACCENTS: [u32; 5] = [
    crate::design::COLOR_VIOLET,
    0x3278df,
    0x249c88,
    0xd19235,
    0xd05c79,
];
pub(crate) const ACCENT_NAMES: [&str; 5] = ["Violet", "Blue", "Teal", "Amber", "Rose"];

pub struct ApplicationWindow;

impl ApplicationWindow {
    pub fn run() {
        gpui_platform::application()
            .with_http_client(crate::extensions::extension_http_client())
            .run(|cx: &mut App| {
                cx.set_reduce_motion(crate::motion::reduce_motion());
                gpui_kit::init(cx);
                gpui_kit::component::Theme::update(cx, |theme| {
                    theme.caret = gpui::hsla(0.66, 0.05, 0.91, 1.0);
                });
                let window_options = WindowOptions::default()
                    .window_bounds(WindowBounds::centered(size(px(1120.), px(720.)), cx))
                    .window_min_size(size(px(760.), px(500.)))
                    .titlebar(None)
                    .is_movable(true)
                    .is_resizable(true)
                    .is_minimizable(true);

                cx.open_window(window_options, |window, cx| {
                    window.set_window_title("Flowspire");
                    cx.new(|cx| MainWindow::new(window, cx))
                })
                .expect("failed to open Flowspire window");
                cx.activate(true);
            });
    }
}

pub(crate) struct MainWindow {
    pub(crate) navigation: Navigation,
    pub(crate) contributions: ContributionState,
    pub(crate) extensions_page: gpui::Entity<ExtensionsPage>,
    pub(crate) atmosphere: gpui::Entity<OnboardingAtmosphere>,
    pub(crate) preferences: Preferences,
    pub(crate) layout_sliders: [gpui::Entity<SliderState>; 3],
    pub(crate) layout_focus: [gpui::FocusHandle; 3],
    pub(crate) setup_error: Option<String>,
    pub(crate) welcome_leaving: bool,
    pub(crate) welcome_dismissed: bool,
    pub(crate) welcome_word_index: usize,
    pub(crate) welcome_word_flipped: bool,
    pub(crate) welcome_word_generation: u64,
    pub(crate) setup_direction: f32,
}

impl MainWindow {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let preferences = Preferences::load();
        let mut navigation = Navigation::default();
        if preferences.complete {
            navigation.context_panel_visible = !preferences.minimal;
        }
        let values = [
            preferences.density,
            preferences.scale,
            preferences.font_size,
        ];
        let layout_sliders = values.map(|value| {
            cx.new(|_| {
                SliderState::new()
                    .max(4.0)
                    .step(1.0)
                    .default_value(value as f32)
            })
        });
        let layout_focus = [0, 1, 2].map(|index| cx.focus_handle().tab_stop(true).tab_index(index));
        for (index, slider) in layout_sliders.iter().enumerate() {
            cx.observe(slider, move |this, slider, cx| {
                let value = slider.read(cx).value().end().round().clamp(0.0, 4.0) as usize;
                let target = match index {
                    0 => &mut this.preferences.density,
                    1 => &mut this.preferences.scale,
                    _ => &mut this.preferences.font_size,
                };
                if *target != value {
                    *target = value;
                    this.save_preferences(cx);
                }
            })
            .detach();
        }
        if !preferences.complete && !cx.reduce_motion() {
            Self::schedule_welcome_words(cx, 0);
        }
        Self {
            navigation,
            contributions: ContributionState::open(),
            extensions_page: cx.new(|cx| ExtensionsPage::new(window, cx)),
            atmosphere: cx.new(|_| OnboardingAtmosphere),
            preferences,
            layout_sliders,
            layout_focus,
            setup_error: None,
            welcome_leaving: false,
            welcome_dismissed: false,
            welcome_word_index: 0,
            welcome_word_flipped: false,
            welcome_word_generation: 0,
            setup_direction: 0.0,
        }
    }

    pub(crate) fn save_preferences(&mut self, cx: &mut Context<Self>) {
        self.save_preferences_silent(cx);
        if !self.preferences.complete && self.setup_error.is_none() {
            self.play_onboarding_sound(Sound::Select);
        }
    }

    pub(crate) fn play_onboarding_sound(&self, sound: Sound) {
        if self.preferences.onboarding_sounds {
            onboarding_sound::play(sound);
        }
    }

    pub(crate) fn save_preferences_silent(&mut self, cx: &mut Context<Self>) {
        self.setup_error = self
            .preferences
            .save()
            .err()
            .map(|error| format!("Could not save preferences: {error}"));
        cx.notify();
    }

    pub(crate) fn advance_setup(&mut self, cx: &mut Context<Self>) {
        if self.preferences.step < 3 {
            self.setup_direction = 1.0;
            self.preferences.step += 1;
            self.save_preferences_silent(cx);
            if self.setup_error.is_none() {
                self.play_onboarding_sound(Sound::Next);
            }
        } else {
            self.preferences.complete = true;
            self.save_preferences_silent(cx);
            if self.setup_error.is_some() {
                self.preferences.complete = false;
                cx.notify();
                return;
            }
            self.play_onboarding_sound(Sound::Complete);
            self.navigation.select_tab(0, cx);
            self.navigation.context_panel_visible = !self.preferences.minimal;
            cx.notify();
        }
    }

    pub(crate) fn show_extension_marketplace(&mut self, cx: &mut Context<Self>) {
        self.contributions.local_manager = false;
        self.navigation.select_secondary(0);
        self.extensions_page
            .update(cx, |page, cx| page.show_marketplace(cx));
    }

    pub(crate) fn open_extension(&mut self, id: String, cx: &mut Context<Self>) {
        self.extensions_page
            .update(cx, |page, cx| page.select_extension(id, cx));
    }
}
impl Render for MainWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let setup_active = !self.preferences.complete;
        let welcome_active = setup_active && !self.welcome_dismissed;
        let layout_scale = crate::preferences::LAYOUT_SCALES[self.preferences.scale.min(4)];
        let navigation_width = RAIL_WIDTH * layout_scale
            + if self.navigation.context_panel_visible {
                SIDEBAR_WIDTH * layout_scale
            } else {
                0.0
            };
        let workspace_width = window.viewport_size().width.as_f32()
            - 2.0 * WINDOW_FRAME_INSET
            - if setup_active {
                crate::onboarding::SETUP_SIDEBAR_WIDTH + 52.0
            } else {
                navigation_width + 40.0
            };
        let width = workspace_width.max(220.0);
        let light = self.preferences.light_theme();
        let needs_catalog = !setup_active || (self.welcome_dismissed && self.preferences.step == 1);
        let page = self.extensions_page.read(cx);
        if page.needs_layout(width, setup_active, light)
            || (needs_catalog && !page.catalog_requested())
        {
            self.extensions_page.update(cx, |page, cx| {
                page.set_workspace_width(width, setup_active, light, cx);
                if needs_catalog {
                    page.ensure_catalog(cx);
                }
            });
        }
        let extension_summaries = self.extensions_page.read(cx).installed_summaries();
        let contributions_nav = self.contributions.navigation();
        let (navigation, context_panel) = if setup_active {
            (
                div().w(px(0.0)).h_full().into_any_element(),
                div().w(px(0.0)).into_any_element(),
            )
        } else {
            let (rail, panel) = self.navigation.render(
                &extension_summaries,
                &contributions_nav,
                self.contributions.local_manager,
                gpui::rgb(ACCENTS[self.preferences.accent]),
                self.preferences.light_theme(),
                self.preferences.density,
                self.preferences.font_size,
                self.preferences.scale,
                window,
                cx,
            );
            (rail.into_any_element(), panel.into_any_element())
        };
        // Pages stay transparent so the rounded workspace owns its surface and corners.
        let page = if welcome_active {
            self.welcome_page(cx.reduce_motion()).into_any_element()
        } else if setup_active {
            div().into_any_element()
        } else if self.navigation.active_index() == 0 && !self.contributions.local_manager {
            div()
                .size_full()
                .pt(px(12.0))
                .px(px(20.0))
                .pb(px(16.0))
                .child(self.extensions_page.clone())
                .into_any_element()
        } else {
            self.contribution_page(&contributions_nav, cx)
                .into_any_element()
        };
        let page = if setup_active {
            page
        } else {
            div()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .flex()
                .child(context_panel)
                .child(div().flex_1().min_w_0().h_full().child(page))
                .into_any_element()
        };
        let light_theme = self.preferences.light_theme();
        let content_background = gpui::rgb(if welcome_active {
            0x080511
        } else if light_theme {
            0xf7f7f9
        } else {
            COLOR_FRAME
        });
        let frame_background = gpui::rgb(if welcome_active {
            0x080511
        } else if light_theme {
            0xe9e9ee
        } else {
            COLOR_WORKSPACE
        });
        let outline = gpui::rgb(if light_theme {
            0xcacacf
        } else {
            COLOR_WORKSPACE_OUTLINE
        });
        let workspace = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .rounded(px(CONTAINER_CORNER_RADIUS))
            .overflow_hidden()
            .bg(frame_background)
            .child(
                div()
                    .w_full()
                    .h_full()
                    .rounded(px(CONTAINER_CORNER_RADIUS))
                    .overflow_hidden()
                    .bg(content_background)
                    .relative()
                    .when(!setup_active, |this| this.flex().flex_col())
                    .when(!setup_active, |this| {
                        this.child(
                            div()
                                .id("workspace-titlebar")
                                .relative()
                                .w_full()
                                .h(px(WORKSPACE_TITLEBAR_HEIGHT))
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .px(px(14.0))
                                .bg(content_background)
                                .child(
                                    div()
                                        .absolute()
                                        .bottom(px(0.0))
                                        .left(px(0.0))
                                        .right(px(
                                            WINDOW_NOTCH_WIDTH - 2.0 * TITLEBAR_INSET_CORNER_RADIUS
                                        ))
                                        .h(px(1.0))
                                        .bg(outline),
                                ),
                        )
                    })
                    .when(welcome_active, |this| {
                        this.child(
                            div()
                                .id("welcome-atmosphere-transition")
                                .absolute()
                                .top(px(0.0))
                                .left(px(0.0))
                                .size_full()
                                .opacity(if self.welcome_leaving { 0.0 } else { 1.0 })
                                .transitions(|transition| {
                                    transition.opacity(crate::welcome::EXIT_DURATION)
                                })
                                .child(self.atmosphere.clone()),
                        )
                    })
                    // Keep the same setup scene mounted after the welcome fades out.
                    // Replacing it here would restart its entrance animation.
                    .when(
                        setup_active && (self.welcome_leaving || self.welcome_dismissed),
                        |this| this.child(self.setup_enter(cx)),
                    )
                    .child(page)
                    .when(setup_active, |this| {
                        this.child(self.setup_brand()).child(self.setup_button(cx))
                    })
                    .child(
                        canvas(
                            move |_bounds, _window, _cx| {},
                            move |bounds, _, window, _cx| {
                                let left = bounds.origin.x;
                                let top = bounds.origin.y;
                                let right = left + bounds.size.width;
                                let bottom = top + bounds.size.height;
                                let radius = px(CONTAINER_CORNER_RADIUS);
                                let notch_corner_radius = px(TITLEBAR_INSET_CORNER_RADIUS);
                                let notch_corner_diameter = px(TITLEBAR_INSET_CORNER_RADIUS * 2.0);
                                let notch_top = top + px(29.5);
                                let notch_bottom = top + px(45.5);
                                let notch_right_top = notch_bottom - notch_corner_radius;
                                let notch_width = px(WINDOW_NOTCH_WIDTH);
                                let border_color = outline;
                                let chrome_background = frame_background;

                                if !setup_active {
                                    // Paint the frame outside the outline using the same
                                    // curves as the stroke. Rectangular child surfaces can
                                    // otherwise show through the rounded corners.
                                    let mut corners = PathBuilder::fill();
                                    corners.move_to(point(left, top));
                                    corners.line_to(point(left + radius + px(0.5), top));
                                    corners.line_to(point(left + radius + px(0.5), top + px(0.5)));
                                    corners.curve_to(
                                        point(left + px(0.5), top + radius + px(0.5)),
                                        point(left + px(0.5), top + px(0.5)),
                                    );
                                    corners.line_to(point(left, top + radius + px(0.5)));
                                    corners.line_to(point(left, top));
                                    corners.move_to(point(left, bottom));
                                    corners.line_to(point(left, bottom - radius - px(0.5)));
                                    corners
                                        .line_to(point(left + px(0.5), bottom - radius - px(0.5)));
                                    corners.curve_to(
                                        point(left + radius + px(0.5), bottom - px(0.5)),
                                        point(left + px(0.5), bottom - px(0.5)),
                                    );
                                    corners.line_to(point(left + radius + px(0.5), bottom));
                                    corners.line_to(point(left, bottom));
                                    corners.move_to(point(right, bottom));
                                    corners.line_to(point(right - radius - px(0.5), bottom));
                                    corners
                                        .line_to(point(right - radius - px(0.5), bottom - px(0.5)));
                                    corners.curve_to(
                                        point(right - px(0.5), bottom - radius - px(0.5)),
                                        point(right - px(0.5), bottom - px(0.5)),
                                    );
                                    corners.line_to(point(right, bottom - radius - px(0.5)));
                                    corners.line_to(point(right, bottom));
                                    corners.move_to(point(right, top));
                                    corners.line_to(point(right, top + radius + px(0.5)));
                                    corners.line_to(point(right - px(0.5), top + radius + px(0.5)));
                                    corners.curve_to(
                                        point(right - radius - px(0.5), top + px(0.5)),
                                        point(right - px(0.5), top + px(0.5)),
                                    );
                                    corners.line_to(point(right - radius - px(0.5), top));
                                    corners.line_to(point(right, top));
                                    if let Ok(path) = corners.build() {
                                        window.paint_path(path, chrome_background);
                                    }
                                }

                                // Fill the area outside the workspace outline behind the
                                // three window controls with the same color as the app frame.
                                let mut chrome_fill = PathBuilder::fill();
                                chrome_fill.move_to(point(right - notch_width, top));
                                chrome_fill.line_to(point(right, top));
                                chrome_fill.line_to(point(right, notch_bottom));
                                chrome_fill.line_to(point(right, notch_right_top));
                                chrome_fill.curve_to(
                                    point(right - notch_corner_radius, notch_top),
                                    point(right - px(0.5), notch_top),
                                );
                                chrome_fill.line_to(point(
                                    right - notch_width + notch_corner_diameter,
                                    notch_top,
                                ));
                                chrome_fill.curve_to(
                                    point(
                                        right - notch_width + notch_corner_radius,
                                        notch_top - notch_corner_radius,
                                    ),
                                    point(right - notch_width + notch_corner_radius, notch_top),
                                );
                                chrome_fill.line_to(point(
                                    right - notch_width + notch_corner_radius,
                                    top + notch_corner_radius,
                                ));
                                chrome_fill.curve_to(
                                    point(right - notch_width, top),
                                    point(right - notch_width + notch_corner_radius, top + px(0.5)),
                                );
                                if let Ok(path) = chrome_fill.build() {
                                    window.paint_path(path, chrome_background);
                                }

                                let mut path = PathBuilder::stroke(px(1.));
                                let outline_start = if setup_active && !welcome_active {
                                    left + px(crate::onboarding::SETUP_SIDEBAR_WIDTH) + radius
                                } else {
                                    left + radius + px(0.5)
                                };
                                path.move_to(point(outline_start, top + px(0.5)));
                                path.line_to(point(right - notch_width + px(0.5), top + px(0.5)));
                                path.curve_to(
                                    point(
                                        right - notch_width + notch_corner_radius,
                                        top + notch_corner_radius,
                                    ),
                                    point(right - notch_width + notch_corner_radius, top + px(0.5)),
                                );
                                path.line_to(point(
                                    right - notch_width + notch_corner_radius,
                                    notch_top - notch_corner_radius,
                                ));
                                path.curve_to(
                                    point(right - notch_width + notch_corner_diameter, notch_top),
                                    point(right - notch_width + notch_corner_radius, notch_top),
                                );
                                path.line_to(point(right - notch_corner_radius, notch_top));
                                path.curve_to(
                                    point(right - px(0.5), notch_right_top),
                                    point(right - px(0.5), notch_top),
                                );
                                path.line_to(point(right - px(0.5), notch_bottom));
                                path.line_to(point(right - px(0.5), bottom - radius - px(0.5)));
                                path.curve_to(
                                    point(right - radius - px(0.5), bottom - px(0.5)),
                                    point(right - px(0.5), bottom - px(0.5)),
                                );
                                path.line_to(point(outline_start, bottom - px(0.5)));
                                if welcome_active || !setup_active {
                                    path.curve_to(
                                        point(left + px(0.5), bottom - radius - px(0.5)),
                                        point(left + px(0.5), bottom - px(0.5)),
                                    );
                                    path.line_to(point(left + px(0.5), top + radius + px(0.5)));
                                    path.curve_to(
                                        point(left + radius + px(0.5), top + px(0.5)),
                                        point(left + px(0.5), top + px(0.5)),
                                    );
                                }

                                if let Ok(path) = path.build() {
                                    window.paint_path(path, border_color);
                                }
                            },
                        )
                        .absolute()
                        .top(px(0.))
                        .left(px(0.))
                        .size_full(),
                    )
                    .child(
                        div()
                            .id("custom-window-chrome")
                            .absolute()
                            .top(px(0.))
                            .left(px(0.0))
                            .right(px(0.))
                            .h(px(WORKSPACE_TITLEBAR_HEIGHT))
                            .flex()
                            .items_start()
                            .gap(px(WINDOW_CONTROL_GAP))
                            .when(!self.navigation.context_panel_visible, |this| {
                                this.child(div().w(px(40.0)).h_full())
                            })
                            .child(
                                div()
                                    .id("window-drag-region")
                                    .flex_1()
                                    .h_full()
                                    .on_mouse_down(
                                        gpui::MouseButton::Left,
                                        cx.listener(|_, _, window, _| {
                                            window.start_window_move();
                                        }),
                                    ),
                            )
                            .child(
                                div()
                                    .id("window-minimize")
                                    .w(px(WINDOW_CONTROL_WIDTH))
                                    .h(px(WINDOW_CONTROL_HEIGHT))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(px(CONTROL_CORNER_RADIUS))
                                    .text_color(gpui::rgb(COLOR_TEXT))
                                    .hover(|style| style.bg(gpui::rgb(COLOR_HOVER)))
                                    .cursor_pointer()
                                    .aria_label("Minimize window")
                                    .child(
                                        svg()
                                            .data(include_bytes!(concat!(
                                                env!("CARGO_MANIFEST_DIR"),
                                                "/../../assets/icons/minimize.svg"
                                            )))
                                            .size(px(14.))
                                            .text_color(gpui::rgb(COLOR_TEXT)),
                                    )
                                    .on_click(
                                        cx.listener(|_, _, window, _| window.minimize_window()),
                                    ),
                            )
                            .child(
                                div()
                                    .id("window-maximize")
                                    .w(px(WINDOW_CONTROL_WIDTH))
                                    .h(px(WINDOW_CONTROL_HEIGHT))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(px(CONTROL_CORNER_RADIUS))
                                    .text_color(gpui::rgb(COLOR_TEXT))
                                    .hover(|style| style.bg(gpui::rgb(COLOR_HOVER)))
                                    .cursor_pointer()
                                    .aria_label(if window.is_maximized() {
                                        "Restore window"
                                    } else {
                                        "Maximize window"
                                    })
                                    .child(if window.is_maximized() {
                                        svg()
                                            .data(include_bytes!(concat!(
                                                env!("CARGO_MANIFEST_DIR"),
                                                "/../../assets/icons/restore.svg"
                                            )))
                                            .size(px(14.))
                                            .text_color(gpui::rgb(COLOR_TEXT))
                                    } else {
                                        svg()
                                            .data(include_bytes!(concat!(
                                                env!("CARGO_MANIFEST_DIR"),
                                                "/../../assets/icons/maximize.svg"
                                            )))
                                            .size(px(14.))
                                            .text_color(gpui::rgb(COLOR_TEXT))
                                    })
                                    .on_click(cx.listener(|_, _, window, _| window.zoom_window())),
                            )
                            .child(
                                div()
                                    .id("window-close")
                                    .w(px(WINDOW_CONTROL_WIDTH))
                                    .h(px(WINDOW_CONTROL_HEIGHT))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(px(CONTROL_CORNER_RADIUS))
                                    .text_color(gpui::rgb(COLOR_TEXT))
                                    .hover(|style| style.bg(gpui::rgb(0xc42b1c)))
                                    .cursor_pointer()
                                    .aria_label("Close window")
                                    .child(
                                        svg()
                                            .data(include_bytes!(concat!(
                                                env!("CARGO_MANIFEST_DIR"),
                                                "/../../assets/icons/close.svg"
                                            )))
                                            .size(px(14.))
                                            .text_color(gpui::rgb(COLOR_TEXT)),
                                    )
                                    .on_click(
                                        cx.listener(|_, _, window, _| window.remove_window()),
                                    ),
                            ),
                    ),
            );
        let mut body = div().flex().flex_1().min_h_0();

        body = body.child(navigation).child(workspace);

        let root = div()
            .id("flowspire-root")
            .size_full()
            .relative()
            .p(px(WINDOW_FRAME_INSET))
            .flex()
            .flex_col()
            .bg(frame_background)
            .text_color(if light_theme {
                gpui::rgb(0x242428)
            } else {
                gpui::rgb(COLOR_TEXT)
            })
            .child(body);
        let root = if setup_active {
            root
        } else {
            root.child({
                let collapsed = !self.navigation.context_panel_visible;
                // Keep one toggle at the sidebar header height. Its horizontal
                // position follows the animated panel width, so it travels with
                // the sidebar instead of fading or moving independently.
                let toggle_left = transition(
                    "context-sidebar-toggle-position",
                    if collapsed {
                        69.0
                    } else {
                        WINDOW_FRAME_INSET + (RAIL_WIDTH + SIDEBAR_WIDTH) * layout_scale
                            - 14.0 * layout_scale
                            - 28.0
                    },
                    Transition::new(Duration::from_millis(220)).easing(Easing::EaseInOut),
                    window,
                    cx,
                );

                div()
                    .id("context-sidebar-toggle")
                    .absolute()
                    .top(px(15.0 + WORKSPACE_TITLEBAR_HEIGHT))
                    .left(px(toggle_left))
                    .w(px(28.0))
                    .h(px(28.0))
                    .rounded(px(NAVIGATION_ROW_CORNER_RADIUS))
                    .flex()
                    .items_center()
                    .justify_center()
                    .hover(|style| style.bg(gpui::rgb(COLOR_HOVER)))
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.navigation.context_panel_visible =
                            !this.navigation.context_panel_visible;
                        cx.notify();
                    }))
                    .aria_label(if collapsed {
                        "Show context sidebar"
                    } else {
                        "Hide context sidebar"
                    })
                    .child(
                        svg()
                            .data(include_bytes!(concat!(
                                env!("CARGO_MANIFEST_DIR"),
                                "/../../assets/icons/panel-left.svg"
                            )))
                            .size(px(16.0))
                            .text_color(gpui::rgb(COLOR_TEXT_MUTED)),
                    )
            })
        };

        root
    }
}
