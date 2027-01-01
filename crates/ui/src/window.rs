use gpui::prelude::FluentBuilder;
use gpui::Styled;
use gpui::{
    div, px, size, svg, App, AppContext, Context, InteractiveElement, IntoElement, ParentElement,
    Render, StatefulInteractiveElement, Window, WindowBounds, WindowOptions,
};
use gpui_kit::component::slider::SliderState;

use crate::contributions::ContributionState;
use crate::design::{
    CHROME_CORNER_RADIUS, COLOR_FRAME, COLOR_HOVER, COLOR_TEXT, COLOR_WORKSPACE,
    COLOR_WORKSPACE_OUTLINE, CONTAINER_CORNER_RADIUS, RAIL_WIDTH, SIDEBAR_WIDTH,
    WINDOW_CONTROL_GAP, WINDOW_CONTROL_HEIGHT, WINDOW_CONTROL_WIDTH, WINDOW_FRAME_INSET,
    WORKSPACE_TITLEBAR_HEIGHT,
};
use crate::extensions::ExtensionsPage;
use crate::navigation::Navigation;
use crate::onboarding_sound::{self, Sound};
use crate::preferences::Preferences;
use crate::welcome::OnboardingAtmosphere;
use crate::workspace_bar::WorkspaceBar;
use crate::workspaces::WorkspaceManager;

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
    pub(crate) workspace_bar: WorkspaceBar,
    pub(crate) workspaces: WorkspaceManager,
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
        let extensions_page = cx.new(|cx| ExtensionsPage::new(window, cx));
        cx.observe(&extensions_page, |_, _, cx| cx.notify())
            .detach();
        let workspace_bar = WorkspaceBar::new(window, cx);
        let workspaces = WorkspaceManager::new(window, cx);
        let mut this = Self {
            navigation,
            workspace_bar,
            workspaces,
            contributions: ContributionState::open(),
            extensions_page,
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
        };
        if this.preferences.complete {
            let snapshot = this.workspaces.initial_snapshot();
            let location = this.workspace_bar.restore(&snapshot);
            this.restore_workspace_location(location, cx);
        }
        this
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
        if !setup_active {
            let location = self.workspace_location(cx);
            if self.workspace_bar.visit(location) {
                self.save_current_workspace();
            }
        }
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
            crate::design::LIGHT_FRAME
        } else {
            COLOR_FRAME
        });
        let frame_background = gpui::rgb(if welcome_active {
            0x080511
        } else if light_theme {
            crate::design::LIGHT_WORKSPACE
        } else {
            COLOR_WORKSPACE
        });
        let outline = gpui::rgb(if light_theme {
            crate::design::LIGHT_OUTLINE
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
                        div()
                            .absolute()
                            .top(px(0.0))
                            .left(px(0.0))
                            .size_full()
                            .rounded(px(CONTAINER_CORNER_RADIUS))
                            .border_1()
                            .border_color(outline),
                    )
                    .when(setup_active, |this| {
                        this.child(self.window_chrome(window, cx, true))
                    }),
            );
        let mut body = div().flex().flex_1().min_h_0();

        body = body.child(navigation).child(workspace);

        div()
            .id("flowspire-root")
            .size_full()
            .font_family(crate::design::UI_FONT)
            .text_size(px(14.0))
            .relative()
            .p(px(WINDOW_FRAME_INSET))
            .flex()
            .flex_col()
            .bg(frame_background)
            .text_color(if light_theme {
                gpui::rgb(crate::design::LIGHT_TEXT)
            } else {
                gpui::rgb(COLOR_TEXT)
            })
            .when(!setup_active, |this| {
                this.child(self.workspace_bar_view(window, cx))
            })
            .child(body)
            .when(!setup_active, |this| {
                this.child(self.window_chrome(window, cx, false))
                    .when_some(self.workspace_search_menu(window, cx), |this, menu| {
                        this.child(menu)
                    })
                    .when_some(self.workspace_manager_view(cx), |this, menu| {
                        this.child(menu)
                    })
            })
    }
}

impl MainWindow {
    fn window_chrome(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
        setup_active: bool,
    ) -> impl IntoElement {
        let chrome_text = gpui::rgb(if self.preferences.light_theme() && !setup_active {
            crate::design::LIGHT_TEXT_MUTED
        } else {
            COLOR_TEXT
        });
        let chrome_hover = gpui::rgb(if self.preferences.light_theme() && !setup_active {
            crate::design::LIGHT_BORDER
        } else {
            COLOR_HOVER
        });
        div()
            .id("custom-window-chrome")
            .absolute()
            .top(px(if setup_active {
                0.0
            } else {
                WINDOW_FRAME_INSET
            }))
            .right(px(if setup_active {
                0.0
            } else {
                WINDOW_FRAME_INSET
            }))
            .when(setup_active, |this| this.left(px(0.0)))
            .when(!setup_active, |this| this.w(px(100.0)))
            .h(px(WORKSPACE_TITLEBAR_HEIGHT))
            .flex()
            .items_center()
            .gap(px(WINDOW_CONTROL_GAP))
            .when(
                setup_active && !self.navigation.context_panel_visible,
                |this| this.child(div().w(px(40.0)).h_full()),
            )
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
                    .rounded(px(CHROME_CORNER_RADIUS))
                    .text_color(chrome_text)
                    .hover(|style| style.bg(chrome_hover))
                    .cursor_pointer()
                    .aria_label("Minimize window")
                    .child(
                        svg()
                            .data(include_bytes!(concat!(
                                env!("CARGO_MANIFEST_DIR"),
                                "/../../assets/icons/minimize.svg"
                            )))
                            .size(px(crate::design::WINDOW_ICON_SIZE))
                            .text_color(chrome_text),
                    )
                    .on_click(cx.listener(|_, _, window, _| window.minimize_window())),
            )
            .child(
                div()
                    .id("window-maximize")
                    .w(px(WINDOW_CONTROL_WIDTH))
                    .h(px(WINDOW_CONTROL_HEIGHT))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(CHROME_CORNER_RADIUS))
                    .text_color(chrome_text)
                    .hover(|style| style.bg(chrome_hover))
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
                            .size(px(crate::design::WINDOW_ICON_SIZE))
                            .text_color(chrome_text)
                    } else {
                        svg()
                            .data(include_bytes!(concat!(
                                env!("CARGO_MANIFEST_DIR"),
                                "/../../assets/icons/maximize.svg"
                            )))
                            .size(px(crate::design::WINDOW_ICON_SIZE))
                            .text_color(chrome_text)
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
                    .rounded(px(CHROME_CORNER_RADIUS))
                    .text_color(chrome_text)
                    .hover(|style| style.bg(gpui::rgb(0xc42b1c)))
                    .cursor_pointer()
                    .aria_label("Close window")
                    .child(
                        svg()
                            .data(include_bytes!(concat!(
                                env!("CARGO_MANIFEST_DIR"),
                                "/../../assets/icons/close.svg"
                            )))
                            .size(px(crate::design::WINDOW_ICON_SIZE))
                            .text_color(chrome_text),
                    )
                    .on_click(cx.listener(|_, _, window, _| window.remove_window())),
            )
    }
}
