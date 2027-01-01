use gpui::prelude::*;
use gpui::{
    canvas, div, point, px, rgb, spring, svg, Animation, AnimationExt, Context, IntoElement,
    PathBuilder, SpringAnimation, Styled,
};
use gpui_kit::base::{SliderIndicator, SliderThumb, SliderTrack, StyledExt};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::slider::SliderState;

use crate::design::{
    COLOR_ACCENT_SELECTED, COLOR_ACCENT_TEXT, COLOR_BORDER, COLOR_FIELD, COLOR_FRAME, COLOR_HOVER,
    COLOR_SELECTED, COLOR_SETUP_ACTIVE, COLOR_SETUP_HOVER, COLOR_SETUP_OUTLINE,
    COLOR_SETUP_PRIMARY, COLOR_SETUP_PRIMARY_TEXT, COLOR_SETUP_SELECTED, COLOR_TEXT,
    COLOR_TEXT_MUTED, COLOR_WORKSPACE, CONTAINER_CORNER_RADIUS,
};
use crate::preferences::{
    DENSITY_LABELS, FONT_LABELS, LAYOUT_DEFAULT, LAYOUT_SCALES, SCALE_LABELS,
};
use crate::window::{MainWindow, ACCENTS, ACCENT_NAMES};

const SETUP_FRAME_RADIUS: f32 = crate::design::CONTAINER_CORNER_RADIUS;
const SETUP_CARD_RADIUS: f32 = 14.0;
const SETUP_CONTROL_RADIUS: f32 = crate::design::CONTROL_CORNER_RADIUS;
pub(crate) const SETUP_SIDEBAR_WIDTH: f32 = 230.0;

impl MainWindow {
    pub(crate) fn onboarding_page(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let step = self.preferences.step.min(3);
        let direction = self.setup_direction;
        let content = match step {
            0 => self.appearance_step(cx).into_any_element(),
            1 => self.extensions_step().into_any_element(),
            2 => self.preferences_step(cx).into_any_element(),
            _ => self.summary_step(cx).into_any_element(),
        };
        let step_names = ["Appearance", "Extensions", "Preferences", "Finish"];
        let step_icons: [&[u8]; 4] = [
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../assets/icons/settings.svg"
            )),
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../assets/icons/extensions.svg"
            )),
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../assets/icons/settings.svg"
            )),
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../assets/icons/checkmark.svg"
            )),
        ];
        let step_titles = [
            "Personalize your workspace",
            "Browse extensions",
            "Choose core preferences",
            "You're all set!",
        ];
        let light = self.preferences.light_theme();
        let outer = rgb(if light {
            crate::design::LIGHT_FRAME
        } else {
            COLOR_WORKSPACE
        });
        let surface = rgb(if light { 0xffffff } else { COLOR_FRAME });
        let text = rgb(if light {
            crate::design::LIGHT_TEXT
        } else {
            COLOR_TEXT
        });
        let muted = rgb(if light {
            crate::design::LIGHT_TEXT_MUTED
        } else {
            COLOR_TEXT_MUTED
        });
        let border = rgb(if light {
            crate::design::LIGHT_BORDER
        } else {
            COLOR_BORDER
        });

        let step_content = div()
            .id(format!("setup-step-content-{step}"))
            .w_full()
            .when(step == 1, |this| this.h_full())
            .child(content);
        let step_content = if direction == 0.0 || cx.reduce_motion() {
            step_content.into_any_element()
        } else {
            step_content
                .with_animation(
                    ("setup-step-reveal", step),
                    Animation::new(std::time::Duration::from_millis(220)).with_max_fps(60.0),
                    move |layer, progress| {
                        let t = progress * progress * (3.0 - 2.0 * progress);
                        layer
                            .relative()
                            .top(px(direction * 6.0 * (1.0 - t)))
                            .opacity(t)
                    },
                )
                .into_any_element()
        };
        let mut stepper = div().w_full().flex().flex_col();
        for (index, label) in step_names.iter().enumerate() {
            let current = index == step;
            let complete = index < step;
            let connector = rgb(if light {
                crate::design::LIGHT_BORDER
            } else {
                COLOR_BORDER
            });
            let completed_color = rgb(if light {
                COLOR_ACCENT_SELECTED
            } else {
                COLOR_ACCENT_TEXT
            });
            let completed_line = rgb(if light {
                crate::design::LIGHT_OUTLINE
            } else {
                COLOR_ACCENT_SELECTED
            });
            stepper = stepper.child(
                div()
                    .w_full()
                    .h(px(56.0))
                    .relative()
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .when(index > 0, |row| {
                        row.child(
                            div()
                                .absolute()
                                .left(px(11.0))
                                .top(px(0.0))
                                .h(px(28.0))
                                .w(px(2.0))
                                .bg(if complete || current {
                                    completed_line
                                } else {
                                    connector
                                }),
                        )
                    })
                    .when(index + 1 < step_names.len(), |row| {
                        row.child(
                            div()
                                .absolute()
                                .left(px(11.0))
                                .top(px(28.0))
                                .h(px(28.0))
                                .w(px(2.0))
                                .bg(if complete { completed_line } else { connector }),
                        )
                    })
                    .child(
                        div()
                            .size(px(24.0))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(12.0))
                            .bg(rgb(if complete {
                                COLOR_ACCENT_SELECTED
                            } else if current {
                                if light {
                                    0xe3e3e9
                                } else {
                                    COLOR_SETUP_SELECTED
                                }
                            } else {
                                if light {
                                    0xededf1
                                } else {
                                    COLOR_FRAME
                                }
                            }))
                            .child(
                                svg()
                                    .data(if complete {
                                        include_bytes!(concat!(
                                            env!("CARGO_MANIFEST_DIR"),
                                            "/../../assets/icons/checkmark.svg"
                                        )) as &[u8]
                                    } else {
                                        step_icons[index]
                                    })
                                    .size(px(16.0))
                                    .text_color(if complete {
                                        rgb(0xffffff)
                                    } else if current {
                                        text
                                    } else {
                                        muted
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(14.0))
                            .when(current, |label| label.font_semibold())
                            .text_color(if current {
                                text
                            } else if complete {
                                completed_color
                            } else {
                                muted
                            })
                            .child(*label),
                    ),
            );
        }

        div()
            .id("flowspire-onboarding")
            .size_full()
            .min_w_0()
            .min_h_0()
            .flex()
            .bg(surface)
            .rounded(px(CONTAINER_CORNER_RADIUS))
            .overflow_hidden()
            .child(
                div()
                    .h_full()
                    .w(px(SETUP_SIDEBAR_WIDTH))
                    .min_h_0()
                    .flex_shrink_0()
                    .flex_col()
                    .p(px(20.0))
                    .gap(px(0.0))
                    .bg(outer)
                    .relative()
                    .child(
                        div()
                            .absolute()
                            .top(px(0.0))
                            .bottom(px(0.0))
                            .left(px(0.0))
                            .right(px(0.0))
                            .px(px(20.0))
                            .flex()
                            .flex_col()
                            .justify_center()
                            .child(stepper),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .w(px(0.0))
                    .min_h_0()
                    .relative()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .w_full()
                            .px(px(28.0))
                            .pt(px(26.0))
                            .pb(px(4.0))
                            .flex()
                            .child(
                                div()
                                    .text_size(px(30.0))
                                    .font_semibold()
                                    .text_color(text)
                                    .child(step_titles[step]),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .flex_1()
                            .min_h_0()
                            .p(px(26.0))
                            .when(step == 1, |this| this.p(px(12.0)))
                            .pb(px(70.0))
                            .overflow_y_scrollbar()
                            .child(step_content),
                    )
                    .when_some(self.setup_error.clone(), |this, error| {
                        this.child(
                            div()
                                .px(px(22.0))
                                .pb(px(8.0))
                                .text_size(px(13.0))
                                .text_color(rgb(0xd96666))
                                .child(error),
                        )
                    })
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, _, window, _| {
                                let x = bounds.origin.x;
                                let top = bounds.origin.y;
                                let bottom = top + bounds.size.height;
                                let radius = px(CONTAINER_CORNER_RADIUS);
                                let half = px(0.5);
                                let mut corners = PathBuilder::fill();
                                corners.move_to(point(x, top));
                                corners.line_to(point(x + radius, top));
                                corners
                                    .curve_to(point(x, top + radius), point(x + half, top + half));
                                corners.line_to(point(x, top));
                                corners.move_to(point(x, bottom));
                                corners.line_to(point(x, bottom - radius));
                                corners.curve_to(
                                    point(x + radius, bottom),
                                    point(x + half, bottom - half),
                                );
                                corners.line_to(point(x, bottom));
                                if let Ok(path) = corners.build() {
                                    window.paint_path(path, outer);
                                }
                                let mut edge = PathBuilder::stroke(px(1.0));
                                edge.move_to(point(x + radius, top + half));
                                edge.curve_to(
                                    point(x + half, top + radius),
                                    point(x + half, top + half),
                                );
                                edge.line_to(point(x + half, bottom - radius));
                                edge.curve_to(
                                    point(x + radius, bottom - half),
                                    point(x + half, bottom - half),
                                );
                                if let Ok(path) = edge.build() {
                                    window.paint_path(path, border);
                                }
                            },
                        )
                        .absolute()
                        .top(px(0.0))
                        .left(px(0.0))
                        .size_full(),
                    ),
            )
    }

    fn appearance_step(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let accent = rgb(ACCENTS[self.preferences.accent]);
        let light = self.preferences.light_theme();
        let text = rgb(if light {
            crate::design::LIGHT_TEXT
        } else {
            COLOR_TEXT
        });
        let field = rgb(if light {
            crate::design::LIGHT_FIELD
        } else {
            COLOR_FIELD
        });
        let mut themes = div().flex().flex_wrap().gap(px(8.0));
        for (i, label) in ["System", "Dark", "Light"].iter().enumerate() {
            themes = themes.child(choice(
                label,
                self.preferences.theme == i,
                self.preferences.light_theme(),
                move |this, cx| {
                    this.preferences.theme = i;
                    this.save_preferences(cx);
                },
                cx,
            ));
        }
        let mut accents = div().flex().flex_wrap().gap(px(8.0));
        for (i, label) in ACCENT_NAMES.iter().enumerate() {
            let selected = self.preferences.accent == i;
            accents = accents.child(
                div()
                    .id(format!("setup-accent-{i}"))
                    .h(px(34.0))
                    .px(px(10.0))
                    .flex()
                    .items_center()
                    .gap(px(7.0))
                    .rounded(px(SETUP_CONTROL_RADIUS))
                    .border_1()
                    .border_color(if self.preferences.accent == i {
                        rgb(COLOR_SETUP_OUTLINE)
                    } else {
                        control_outline(light)
                    })
                    .bg(if self.preferences.accent == i {
                        rgb(COLOR_SETUP_SELECTED)
                    } else {
                        field
                    })
                    .hover(move |style| style.bg(control_hover(selected, light)))
                    .transitions(|transition| transition.bg(std::time::Duration::from_millis(140)))
                    .cursor_pointer()
                    .child(div().size(px(13.0)).rounded(px(7.0)).bg(rgb(ACCENTS[i])))
                    .child(
                        div()
                            .text_size(px(13.0))
                            .text_color(if self.preferences.accent == i {
                                rgb(0xffffff)
                            } else {
                                text
                            })
                            .child(*label),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.preferences.accent = i;
                        this.save_preferences(cx);
                    })),
            );
        }
        let preview_surface = rgb(if light { 0xffffff } else { COLOR_FRAME });
        let preview_bg = rgb(if light {
            crate::design::LIGHT_FIELD
        } else {
            COLOR_WORKSPACE
        });
        let appearance_options = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(label("Theme", light))
            .child(themes)
            .child(label("Accent color", light))
            .child(accents);
        let layout_options = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(layout_slider(
                &self.layout_sliders[0],
                "Interface density",
                DENSITY_LABELS,
                self.preferences.density,
                &self.layout_focus[0],
                light,
                cx,
            ))
            .child(layout_slider(
                &self.layout_sliders[1],
                "Interface scale",
                SCALE_LABELS,
                self.preferences.scale,
                &self.layout_focus[1],
                light,
                cx,
            ))
            .child(layout_slider(
                &self.layout_sliders[2],
                "Navigation text size",
                FONT_LABELS,
                self.preferences.font_size,
                &self.layout_focus[2],
                light,
                cx,
            ));
        let settings = div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(settings_group("Appearance", appearance_options, light))
            .child(settings_group("Layout", layout_options, light));
        div()
            .w_full()
            .min_w_0()
            .flex()
            .items_start()
            .flex_wrap()
            .gap(px(14.0))
            .child(div().flex_1().min_w(px(240.0)).child(settings))
            .child(appearance_preview(
                preview_surface,
                preview_bg,
                accent,
                self.preferences.scale,
                self.preferences.density,
                self.preferences.font_size,
                light,
            ))
    }

    fn extensions_step(&self) -> impl IntoElement {
        self.extensions_page.clone()
    }

    fn preferences_step(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let light = self.preferences.light_theme();
        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(label("Workspace preferences", light))
            .child(preference_switch(
                "Minimal interface",
                "Keep the workspace focused on essential controls.",
                self.preferences.minimal,
                light,
                |this, cx| {
                    this.preferences.minimal = !this.preferences.minimal;
                    this.save_preferences(cx);
                },
                cx,
            ))
            .child(preference_switch(
                "Onboarding sounds",
                "Play soft sounds while choosing options and moving between steps.",
                self.preferences.onboarding_sounds,
                light,
                |this, cx| {
                    this.preferences.onboarding_sounds = !this.preferences.onboarding_sounds;
                    this.save_preferences(cx);
                },
                cx,
            ))
    }

    fn summary_step(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let light = self.preferences.light_theme();
        let theme = ["System", "Dark", "Light"][self.preferences.theme];
        let installed = self.extensions_page.read(cx).installed_summaries().len();
        div()
            .w_full()
            .max_w(px(760.0))
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(
                div()
                    .w_full()
                    .p(px(16.0))
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .rounded(px(SETUP_CARD_RADIUS))
                    .bg(rgb(if light {
                        crate::design::LIGHT_FIELD
                    } else {
                        COLOR_FRAME
                    }))
                    .child(
                        div()
                            .size(px(34.0))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(17.0))
                            .bg(rgb(if light {
                                crate::design::LIGHT_SELECTED
                            } else {
                                COLOR_ACCENT_SELECTED
                            }))
                            .child(
                                svg()
                                    .data(include_bytes!(concat!(
                                        env!("CARGO_MANIFEST_DIR"),
                                        "/../../assets/icons/checkmark.svg"
                                    )))
                                    .size(px(18.0))
                                    .text_color(rgb(if light {
                                        crate::design::LIGHT_SUCCESS
                                    } else {
                                        crate::design::COLOR_SUCCESS
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(3.0))
                            .child(
                                div()
                                    .text_size(px(14.0))
                                    .font_semibold()
                                    .text_color(rgb(if light {
                                        crate::design::LIGHT_TEXT
                                    } else {
                                        COLOR_TEXT
                                    }))
                                    .child("Your workspace is ready"),
                            )
                            .child(
                                div()
                                    .text_size(px(14.0))
                                    .text_color(rgb(if light {
                                        crate::design::LIGHT_TEXT_MUTED
                                    } else {
                                        COLOR_ACCENT_TEXT
                                    }))
                                    .child("Review your choices before entering Flowspire."),
                            ),
                    ),
            )
            .child(summary_group(
                "Appearance",
                &[
                    ("Theme", theme.to_string()),
                    ("Accent", ACCENT_NAMES[self.preferences.accent].to_string()),
                    (
                        "Interface density",
                        DENSITY_LABELS[self.preferences.density].to_string(),
                    ),
                    (
                        "Scale and text",
                        format!(
                            "{} · {}",
                            SCALE_LABELS[self.preferences.scale],
                            FONT_LABELS[self.preferences.font_size]
                        ),
                    ),
                ],
                light,
            ))
            .child(summary_group(
                "Extensions",
                &[("Installed extensions", installed.to_string())],
                light,
            ))
    }
}

fn preference_switch(
    title: &'static str,
    description: &'static str,
    enabled: bool,
    light: bool,
    action: impl Fn(&mut MainWindow, &mut Context<MainWindow>) + 'static,
    cx: &mut Context<MainWindow>,
) -> impl IntoElement {
    div()
        .id(format!("setup-switch-{title}"))
        .role(gpui::Role::Button)
        .tab_index(0)
        .w_full()
        .min_h(px(52.0))
        .px(px(12.0))
        .flex()
        .items_center()
        .gap(px(12.0))
        .rounded(px(SETUP_CONTROL_RADIUS))
        .border_1()
        .border_color(rgb(if light {
            crate::design::LIGHT_BORDER
        } else {
            COLOR_BORDER
        }))
        .bg(rgb(if light { 0xffffff } else { COLOR_FRAME }))
        .hover(move |style| {
            style.bg(rgb(if light {
                crate::design::LIGHT_FIELD
            } else {
                COLOR_HOVER
            }))
        })
        .cursor_pointer()
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(3.0))
                .child(
                    div()
                        .text_size(px(14.0))
                        .font_semibold()
                        .text_color(rgb(if light {
                            crate::design::LIGHT_TEXT
                        } else {
                            COLOR_TEXT
                        }))
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(13.0))
                        .text_color(rgb(if light {
                            crate::design::LIGHT_TEXT_MUTED
                        } else {
                            COLOR_TEXT_MUTED
                        }))
                        .child(description),
                ),
        )
        .child(
            div()
                .w(px(34.0))
                .h(px(20.0))
                .p(px(3.0))
                .flex()
                .items_center()
                .justify_between()
                .rounded(px(10.0))
                .border_1()
                .border_color(if enabled {
                    rgb(COLOR_SETUP_OUTLINE)
                } else {
                    control_outline(light)
                })
                .bg(rgb(if enabled {
                    COLOR_SETUP_SELECTED
                } else if light {
                    0xc6c6ce
                } else {
                    COLOR_SELECTED
                }))
                .child(
                    div()
                        .size(px(14.0))
                        .rounded(px(7.0))
                        .bg(rgb(0xffffff))
                        .when(enabled, |this| this.ml(px(14.0))),
                ),
        )
        .on_click(cx.listener(move |this, _, _, cx| action(this, cx)))
}

fn appearance_preview(
    surface: gpui::Rgba,
    background: gpui::Rgba,
    accent: gpui::Rgba,
    scale: usize,
    density: usize,
    font: usize,
    light: bool,
) -> impl IntoElement {
    let text = rgb(if light {
        crate::design::LIGHT_TEXT
    } else {
        COLOR_TEXT
    });
    let muted = rgb(if light {
        crate::design::LIGHT_TEXT_MUTED
    } else {
        COLOR_TEXT_MUTED
    });
    let border = rgb(if light {
        crate::design::LIGHT_BORDER
    } else {
        COLOR_BORDER
    });
    let selected = rgb(if light {
        crate::design::LIGHT_SELECTED
    } else {
        COLOR_SELECTED
    });
    let field = rgb(if light {
        crate::design::LIGHT_FIELD
    } else {
        COLOR_FRAME
    });
    let row_height = [18.0, 20.0, 22.0, 24.0, 26.0][density.min(4)];
    let text_size = [8.0, 8.5, 9.0, 9.5, 10.0][font.min(4)];
    let preview_scale = LAYOUT_SCALES[scale.min(4)];
    div()
        .w(px(220.0))
        .h(px(300.0))
        .flex_shrink_0()
        .p(px(12.0))
        .flex()
        .flex_col()
        .gap(px(10.0))
        .rounded(px(SETUP_FRAME_RADIUS))
        .border_1()
        .border_color(border)
        .bg(surface)
        .child(
            div()
                .text_size(px(13.0))
                .font_semibold()
                .text_color(text)
                .child("Live preview"),
        )
        .child(
            div()
                .w_full()
                .flex_1()
                .min_h(px(210.0))
                .p(px(8.0))
                .flex()
                .gap(px(6.0))
                .rounded(px(SETUP_CARD_RADIUS))
                .bg(background)
                .child(
                    div()
                        .w(px(46.0 * preview_scale))
                        .p(px(5.0))
                        .flex()
                        .flex_col()
                        .gap(px(5.0))
                        .rounded(px(SETUP_CONTROL_RADIUS))
                        .bg(surface)
                        .child(
                            div()
                                .h(px(15.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(SETUP_CONTROL_RADIUS))
                                .bg(accent)
                                .text_size(px(text_size))
                                .text_color(rgb(0xffffff))
                                .child("F"),
                        )
                        .child(
                            div()
                                .h(px(row_height))
                                .rounded(px(SETUP_CONTROL_RADIUS))
                                .bg(selected),
                        )
                        .child(
                            div()
                                .h(px(row_height))
                                .rounded(px(SETUP_CONTROL_RADIUS))
                                .bg(field),
                        )
                        .child(
                            div()
                                .h(px(row_height))
                                .rounded(px(SETUP_CONTROL_RADIUS))
                                .bg(field),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .p(px(7.0))
                        .flex()
                        .flex_col()
                        .gap(px(7.0))
                        .rounded(px(SETUP_CONTROL_RADIUS))
                        .bg(surface)
                        .child(
                            div()
                                .w(px(50.0 * preview_scale))
                                .h(px(6.0))
                                .rounded(px(3.0))
                                .bg(muted),
                        )
                        .child(div().w_full().h(px(6.0)).rounded(px(3.0)).bg(border))
                        .child(
                            div()
                                .w(px(75.0 * preview_scale))
                                .h(px(6.0))
                                .rounded(px(3.0))
                                .bg(border),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_h(px(40.0))
                                .rounded(px(SETUP_CONTROL_RADIUS))
                                .border_1()
                                .border_color(border)
                                .bg(background),
                        )
                        .child(
                            div()
                                .w(px(52.0 * preview_scale))
                                .h(px(18.0))
                                .rounded(px(SETUP_CONTROL_RADIUS))
                                .bg(accent),
                        ),
                ),
        )
        .child(
            div()
                .text_size(px(10.0))
                .text_color(muted)
                .child("Updates as you choose"),
        )
}

fn label(text: &'static str, light: bool) -> impl IntoElement {
    div()
        .text_size(px(13.0))
        .font_semibold()
        .text_color(rgb(if light {
            crate::design::LIGHT_TEXT
        } else {
            COLOR_TEXT
        }))
        .child(text)
}
fn settings_group(title: &'static str, content: impl IntoElement, light: bool) -> impl IntoElement {
    let text = rgb(if light {
        crate::design::LIGHT_TEXT
    } else {
        COLOR_TEXT
    });
    let border = rgb(if light {
        crate::design::LIGHT_BORDER
    } else {
        COLOR_BORDER
    });
    let background = rgb(if light { 0xffffff } else { COLOR_WORKSPACE });
    div()
        .w_full()
        .p(px(16.0))
        .flex()
        .flex_col()
        .gap(px(12.0))
        .rounded(px(SETUP_CARD_RADIUS))
        .border_1()
        .border_color(border)
        .bg(background)
        .child(
            div()
                .text_size(px(14.0))
                .font_semibold()
                .text_color(text)
                .child(title),
        )
        .child(content)
}
fn summary_group(title: &'static str, rows: &[(&str, String)], light: bool) -> impl IntoElement {
    let text = rgb(if light {
        crate::design::LIGHT_TEXT
    } else {
        COLOR_TEXT
    });
    let muted = rgb(if light {
        crate::design::LIGHT_TEXT_MUTED
    } else {
        COLOR_TEXT_MUTED
    });
    let border = rgb(if light {
        crate::design::LIGHT_BORDER
    } else {
        COLOR_BORDER
    });
    let mut group = div()
        .w_full()
        .p(px(16.0))
        .flex()
        .flex_col()
        .gap(px(8.0))
        .rounded(px(SETUP_CARD_RADIUS))
        .border_1()
        .border_color(border)
        .bg(rgb(if light { 0xffffff } else { COLOR_WORKSPACE }))
        .child(
            div()
                .text_size(px(14.0))
                .font_semibold()
                .text_color(text)
                .child(title),
        );
    for (label, value) in rows {
        group = group.child(
            div()
                .w_full()
                .min_h(px(24.0))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .child(
                    div()
                        .text_size(px(14.0))
                        .text_color(muted)
                        .child(label.to_string()),
                )
                .child(
                    div()
                        .text_size(px(14.0))
                        .text_color(text)
                        .child(value.clone()),
                ),
        );
    }
    group
}
fn control_outline(light: bool) -> gpui::Rgba {
    rgb(if light { 0xcacbd3 } else { 0x38383d })
}

fn control_hover(selected: bool, light: bool) -> gpui::Rgba {
    rgb(if selected {
        COLOR_SETUP_HOVER
    } else if light {
        0xe8e8ed
    } else {
        COLOR_HOVER
    })
}

fn choice(
    label: &'static str,
    selected: bool,
    light: bool,
    action: impl Fn(&mut MainWindow, &mut Context<MainWindow>) + 'static,
    cx: &mut Context<MainWindow>,
) -> impl IntoElement {
    let background = rgb(if selected {
        COLOR_SETUP_SELECTED
    } else if light {
        crate::design::LIGHT_FIELD
    } else {
        COLOR_FIELD
    });
    let hover = control_hover(selected, light);
    let text = rgb(if selected {
        0xffffff
    } else if light {
        crate::design::LIGHT_TEXT
    } else {
        COLOR_TEXT
    });
    div()
        .id(format!("onboarding-choice-{label}"))
        .h(px(34.0))
        .px(px(10.0))
        .flex()
        .items_center()
        .rounded(px(SETUP_CONTROL_RADIUS))
        .border_1()
        .border_color(if selected {
            rgb(COLOR_SETUP_OUTLINE)
        } else {
            control_outline(light)
        })
        .bg(background)
        .hover(move |s| s.bg(hover))
        .transitions(|transition| transition.bg(std::time::Duration::from_millis(140)))
        .text_size(px(13.0))
        .text_color(text)
        .cursor_pointer()
        .child(label)
        .on_click(cx.listener(move |this, _, _, cx| action(this, cx)))
}
fn layout_slider(
    state: &gpui::Entity<SliderState>,
    title: &'static str,
    labels: [&'static str; 5],
    selected: usize,
    focus: &gpui::FocusHandle,
    light: bool,
    cx: &mut Context<MainWindow>,
) -> impl IntoElement {
    let position = selected.min(4) as f32 / 4.0;
    let indicator_state = state.clone();
    let moving_indicator = div().relative().w_full().h(px(6.0)).with_spring(
        ("layout-slider-motion", state.entity_id()),
        SpringAnimation::new(spring(650.0, 48.0, 1.0)).to(position),
        move |layer, position| {
            layer.child(slider_indicator(
                &indicator_state,
                position.clamp(0.0, 1.0),
                selected,
                light,
            ))
        },
    );
    let focus_on_click = focus.clone();
    let keyboard_state = state.clone();
    let increment_state = state.clone();
    let decrement_state = state.clone();
    let slider = div()
        .id(format!("layout-slider-{title}"))
        .track_focus(focus)
        .role(gpui::Role::Slider)
        .aria_label(title)
        .aria_numeric_value(selected as f64)
        .aria_value(labels[selected.min(4)])
        .aria_min_numeric_value(0.0)
        .aria_max_numeric_value(4.0)
        .aria_numeric_value_step(1.0)
        .w_full()
        .px(px(9.0))
        .rounded(px(5.0))
        .border_1()
        .border_color(gpui::rgba(0x00000000))
        .focus_visible(move |style| {
            style.border_color(rgb(if light {
                COLOR_SETUP_SELECTED
            } else {
                COLOR_SETUP_ACTIVE
            }))
        })
        .on_a11y_action(gpui::AccessibleAction::Increment, move |_, window, cx| {
            increment_state.update(cx, |state, cx| {
                let value = (state.value().end() + 1.0).min(4.0);
                state.set_value(value, window, cx);
            });
        })
        .on_a11y_action(gpui::AccessibleAction::Decrement, move |_, window, cx| {
            decrement_state.update(cx, |state, cx| {
                let value = (state.value().end() - 1.0).max(0.0);
                state.set_value(value, window, cx);
            });
        })
        .capture_any_mouse_down(move |_, window, cx| window.focus(&focus_on_click, cx))
        .on_key_down(
            cx.listener(move |_, event: &gpui::KeyDownEvent, window, cx| {
                let direction = match event.keystroke.key.to_lowercase().as_str() {
                    "right" | "up" => 1,
                    "left" | "down" => -1,
                    _ => return,
                };
                keyboard_state.update(cx, |state, cx| {
                    let value = (state.value().end().round() as i32 + direction).clamp(0, 4);
                    state.set_value(value as f32, window, cx);
                });
                cx.stop_propagation();
            }),
        )
        .child(
            SliderTrack::new(state)
                .w_full()
                .h(px(26.0))
                .flex()
                .items_center()
                .cursor_pointer()
                .child(moving_indicator),
        );
    let mut row = div().w_full().flex().justify_between();
    for i in [0, 2, 4] {
        row = row.child(
            div()
                .text_size(px(10.0))
                .text_color(if selected == i {
                    rgb(if light {
                        COLOR_SETUP_SELECTED
                    } else {
                        COLOR_SETUP_ACTIVE
                    })
                } else {
                    rgb(if light {
                        crate::design::LIGHT_TEXT_MUTED
                    } else {
                        COLOR_TEXT_MUTED
                    })
                })
                .child(labels[i]),
        );
    }
    let reset_state = state.clone();
    let reset_group = format!("reset-icon-{title}");
    let reset = div()
        .id(format!("reset-layout-{title}"))
        .role(gpui::Role::Button)
        .aria_label(format!("Reset {title}"))
        .size(px(26.0))
        .flex()
        .items_center()
        .justify_center()
        .group(reset_group.clone())
        .when(selected != LAYOUT_DEFAULT, |button| {
            button
                .tab_index(0)
                .cursor_pointer()
                .on_click(cx.listener(move |_, _, window, cx| {
                    reset_state.update(cx, |state, cx| {
                        state.set_value(LAYOUT_DEFAULT as f32, window, cx)
                    });
                }))
        })
        .when(selected == LAYOUT_DEFAULT, |button| button.opacity(0.45))
        .child(
            svg()
                .data(include_bytes!(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/../../assets/icons/arrow-counterclockwise.svg"
                )))
                .size(px(16.0))
                .text_color(rgb(if light {
                    crate::design::LIGHT_TEXT_MUTED
                } else {
                    COLOR_TEXT_MUTED
                }))
                .when(selected != LAYOUT_DEFAULT, |icon| {
                    icon.group_hover(reset_group, move |style| {
                        style.text_color(rgb(if light {
                            crate::design::LIGHT_TEXT
                        } else {
                            0xf5f0ff
                        }))
                    })
                }),
        );
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(label(title, light))
                .child(
                    div()
                        .text_size(px(10.0))
                        .text_color(rgb(if light {
                            crate::design::LIGHT_TEXT_MUTED
                        } else {
                            COLOR_SETUP_ACTIVE
                        }))
                        .child(labels[selected.min(4)]),
                ),
        )
        .child(
            div()
                .w_full()
                .flex()
                .items_start()
                .gap(px(8.0))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(slider)
                        .child(row),
                )
                .child(reset),
        )
}

fn slider_indicator(
    state: &gpui::Entity<SliderState>,
    position: f32,
    selected: usize,
    light: bool,
) -> impl IntoElement {
    let track = rgb(if light {
        crate::design::LIGHT_BORDER
    } else {
        0x353538
    });
    let mut indicator = SliderIndicator::new(state)
        .relative()
        .w_full()
        .h(px(6.0))
        .rounded(px(3.0))
        .bg(track)
        .child(
            div()
                .absolute()
                .left(px(0.0))
                .h_full()
                .w(gpui::relative(position))
                .rounded(px(3.0))
                .bg(rgb(if light {
                    COLOR_SETUP_SELECTED
                } else {
                    COLOR_SETUP_ACTIVE
                })),
        );
    for stop in 0..=4 {
        indicator = indicator.child(
            div()
                .absolute()
                .left(gpui::relative(stop as f32 / 4.0))
                .top(px(-4.0))
                .ml(px(-1.0))
                .w(px(2.0))
                .h(px(14.0))
                .rounded(px(1.0))
                .bg(if stop <= selected {
                    rgb(if light {
                        COLOR_SETUP_SELECTED
                    } else {
                        COLOR_SETUP_ACTIVE
                    })
                } else {
                    rgb(if light { 0x96969c } else { 0x65656b })
                }),
        );
    }
    indicator.child(
        SliderThumb::new(state)
            .absolute()
            .left(gpui::relative(position))
            .top(px(-5.0))
            .ml(px(-8.0))
            .size(px(16.0))
            .rounded(px(8.0))
            .border_1()
            .border_color(rgb(if light {
                COLOR_SETUP_OUTLINE
            } else {
                COLOR_SETUP_PRIMARY
            }))
            .bg(rgb(if light {
                COLOR_SETUP_SELECTED
            } else {
                COLOR_SETUP_PRIMARY
            }))
            .cursor_pointer(),
    )
}
pub(crate) fn action(
    label: &'static str,
    primary: bool,
    light: bool,
    action: impl Fn(&mut MainWindow, &mut Context<MainWindow>) + 'static,
    cx: &mut Context<MainWindow>,
) -> impl IntoElement {
    let border = rgb(if light {
        crate::design::LIGHT_BORDER
    } else {
        COLOR_BORDER
    });
    let background = rgb(if primary {
        COLOR_SETUP_PRIMARY
    } else if light {
        0xffffff
    } else {
        COLOR_FRAME
    });
    let hover = rgb(if primary {
        0xffffff
    } else if light {
        0xe8e8ed
    } else {
        COLOR_HOVER
    });
    let text = rgb(if light {
        crate::design::LIGHT_TEXT
    } else {
        COLOR_TEXT
    });
    div()
        .id(format!("onboarding-action-{label}"))
        .role(gpui::Role::Button)
        .tab_index(0)
        .h(px(36.0))
        .px(px(if primary { 15.0 } else { 13.0 }))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(7.0))
        .rounded(px(SETUP_CONTROL_RADIUS))
        .border_1()
        .border_color(if primary {
            rgb(COLOR_SETUP_PRIMARY)
        } else {
            border
        })
        .bg(background)
        .hover(move |s| s.bg(hover))
        .active(move |s| s.bg(if primary { rgb(0xd0d0d4) } else { hover }))
        .focus_visible(move |s| s.border_color(rgb(COLOR_SETUP_ACTIVE)))
        .transitions(|transition| transition.bg(std::time::Duration::from_millis(140)))
        .text_size(px(if primary { 14.0 } else { 12.0 }))
        .when(primary, |style| style.font_semibold())
        .text_color(if primary {
            rgb(COLOR_SETUP_PRIMARY_TEXT)
        } else {
            text
        })
        .cursor_pointer()
        .child(label)
        .when(primary, |button| {
            button.child(
                svg()
                    .data(include_bytes!(concat!(
                        env!("CARGO_MANIFEST_DIR"),
                        "/../../assets/icons/arrow-right.svg"
                    )))
                    .size(px(15.0))
                    .text_color(rgb(COLOR_SETUP_PRIMARY_TEXT)),
            )
        })
        .on_click(cx.listener(move |this, _, _, cx| action(this, cx)))
}
