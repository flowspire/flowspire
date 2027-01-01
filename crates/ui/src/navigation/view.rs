use flowspire_contributions::Navigation as ContributionNavigation;
use gpui::prelude::*;
use gpui::{div, px, rgb, svg, Context, IntoElement, Styled, Window};
use gpui_kit::base::StyledExt;
use gpui_kit::base::{transition, Easing, Transition};
use std::time::Duration;

use crate::design::{
    COLOR_BORDER, COLOR_FRAME, COLOR_HOVER, COLOR_SELECTED, COLOR_SIDEBAR, COLOR_TEXT,
    COLOR_TEXT_MUTED, CONTROL_CORNER_RADIUS, NAVIGATION_ICON_CORNER_RADIUS,
    NAVIGATION_ROW_CORNER_RADIUS, RAIL_WIDTH, SIDEBAR_WIDTH,
};
use crate::extensions::ExtensionNavItem;
use crate::preferences::{DENSITY_ROWS, FONT_SIZES, LAYOUT_SCALES};
use crate::window::MainWindow;

const EXTENSIONS_INDEX: usize = 0;
const RAIL_BUTTON_SIZE: f32 = 34.0;
const RAIL_ICON_SIZE: f32 = 20.0;
const NAVIGATION_ITEMS: [(&str, &[u8]); 2] = [
    (
        "Extensions",
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/icons/extensions.svg"
        )),
    ),
    (
        "Settings",
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/icons/settings.svg"
        )),
    ),
];

pub struct Navigation {
    active: usize,
    secondary_active: usize,
    extensions_expanded: bool,
    pub(crate) context_panel_visible: bool,
}

impl Default for Navigation {
    fn default() -> Self {
        Self {
            active: 0,
            secondary_active: 0,
            extensions_expanded: true,
            context_panel_visible: true,
        }
    }
}

impl Navigation {
    pub(crate) fn select_tab(&mut self, index: usize, cx: &mut Context<MainWindow>) {
        if index == self.active {
            return;
        }
        self.active = index;
        self.secondary_active = 0;
        cx.notify();
    }

    pub(crate) fn active_index(&self) -> usize {
        self.active
    }

    pub(crate) fn location(&self) -> (usize, usize) {
        (self.active, self.secondary_active)
    }

    pub(crate) fn restore_location(&mut self, active: usize, secondary: usize) {
        self.active = active;
        self.secondary_active = secondary;
    }

    pub(crate) fn select_secondary(&mut self, index: usize) {
        self.secondary_active = index;
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn render(
        &mut self,
        extension_summaries: &[ExtensionNavItem],
        contributions: &[(String, ContributionNavigation)],
        local_manager: bool,
        accent: gpui::Rgba,
        light: bool,
        density: usize,
        font_size: usize,
        scale: usize,
        window: &mut Window,
        cx: &mut Context<MainWindow>,
    ) -> (impl IntoElement, impl IntoElement) {
        let foreground = rgb(if light {
            crate::design::LIGHT_TEXT
        } else {
            COLOR_TEXT
        });
        let secondary = rgb(if light {
            crate::design::LIGHT_TEXT_MUTED
        } else {
            COLOR_TEXT_MUTED
        });
        let icon_color = rgb(if light {
            crate::design::LIGHT_TEXT_MUTED
        } else {
            crate::design::COLOR_ICON
        });
        let border = rgb(if light {
            crate::design::LIGHT_BORDER
        } else {
            COLOR_BORDER
        });
        let rail_surface = rgb(if light {
            crate::design::LIGHT_FIELD
        } else {
            COLOR_SIDEBAR
        });
        let panel_surface = rgb(if light { 0xffffff } else { COLOR_FRAME });
        let selected_surface = rgb(if light {
            crate::design::LIGHT_SELECTED
        } else {
            COLOR_SELECTED
        });
        let hover_surface = rgb(if light {
            crate::design::LIGHT_SELECTED
        } else {
            COLOR_HOVER
        });
        let factor = LAYOUT_SCALES[scale.min(4)];
        let row_height = DENSITY_ROWS[density.min(4)] * factor;
        let navigation_text = FONT_SIZES[font_size.min(4)] * factor;
        let active = self.active;
        let panel_width = transition(
            "context-sidebar-width",
            if self.context_panel_visible {
                SIDEBAR_WIDTH * factor
            } else {
                0.0
            },
            Transition::new(Duration::from_millis(220)).easing(Easing::EaseInOut),
            window,
            cx,
        );
        let panel_padding = transition(
            "context-sidebar-padding",
            if self.context_panel_visible {
                14.0 * factor
            } else {
                0.0
            },
            Transition::new(Duration::from_millis(220)).easing(Easing::EaseInOut),
            window,
            cx,
        );
        let panel_opacity = transition(
            "context-sidebar-opacity",
            if self.context_panel_visible { 1.0 } else { 0.0 },
            Transition::new(Duration::from_millis(150)).easing(Easing::EaseInOut),
            window,
            cx,
        );

        let mut rail = div()
            .id("application-icon-rail")
            .w(px(RAIL_WIDTH * factor))
            .flex_shrink_0()
            .h_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(8.0))
            .pt(px(12.0))
            .pb(px(((RAIL_WIDTH * factor - RAIL_BUTTON_SIZE) / 2.0).max(0.0)))
            .bg(rail_surface);

        for (index, (_, item)) in contributions.iter().enumerate() {
            rail = rail.child(rail_item(
                index + 2,
                &item.label,
                NAVIGATION_ITEMS[0].1,
                active == index + 2,
                icon_color,
                accent,
                selected_surface,
                hover_surface,
                cx,
            ));
        }

        rail = rail
            .child(div().id("application-rail-spacer").flex_1())
            .child(rail_item(
                EXTENSIONS_INDEX,
                NAVIGATION_ITEMS[EXTENSIONS_INDEX].0,
                NAVIGATION_ITEMS[EXTENSIONS_INDEX].1,
                active == EXTENSIONS_INDEX,
                icon_color,
                accent,
                selected_surface,
                hover_surface,
                cx,
            ))
            .child(rail_item(
                1,
                NAVIGATION_ITEMS[1].0,
                NAVIGATION_ITEMS[1].1,
                active == 1,
                icon_color,
                accent,
                selected_surface,
                hover_surface,
                cx,
            ));

        let title = NAVIGATION_ITEMS
            .get(active)
            .map(|item| item.0)
            .or_else(|| {
                contributions
                    .get(active.saturating_sub(2))
                    .map(|(_, item)| item.label.as_str())
            })
            .unwrap_or("Workspace")
            .to_owned();
        let mut panel = div()
            .id("context-navigation-panel")
            .w(px(panel_width))
            .flex_shrink_0()
            .h_full()
            .flex()
            .flex_col()
            .opacity(panel_opacity)
            .overflow_hidden()
            .px(px(panel_padding))
            .pt(px(12.0))
            .pb(px(10.0))
            .bg(panel_surface)
            .when(self.context_panel_visible, |style| style.border_r_1())
            .border_color(border)
            .child(
                div().w_full().h(px(28.0)).flex().items_center().child(
                    div()
                        .text_size(px(13.0))
                        .font_semibold()
                        .text_color(foreground)
                        .child(title),
                ),
            );

        panel = panel.child(div().h(px(20.0)));

        if active == EXTENSIONS_INDEX {
            let marketplace_selected = self.secondary_active == 0 && !local_manager;
            panel = panel.child(
                div()
                    .id("extensions-marketplace-nav")
                    .w_full()
                    .h(px(row_height + 5.0))
                    .px(px(9.0))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .rounded(px(NAVIGATION_ROW_CORNER_RADIUS))
                    .border_1()
                    .border_color(gpui::rgba(0x00000000))
                    .bg(if marketplace_selected {
                        selected_surface
                    } else {
                        panel_surface
                    })
                    .hover(|style| style.bg(hover_surface).border_color(border))
                    .cursor_pointer()
                    .text_size(px(navigation_text))
                    .text_color(if marketplace_selected {
                        foreground
                    } else {
                        secondary
                    })
                    .child(
                        svg()
                            .data(NAVIGATION_ITEMS[EXTENSIONS_INDEX].1)
                            .size(px(15.0))
                            .text_color(if marketplace_selected {
                                foreground
                            } else {
                                secondary
                            }),
                    )
                    .child("Marketplace")
                    .on_click(cx.listener(|this, _, _, cx| this.show_extension_marketplace(cx))),
            );

            panel = panel.child(
                div()
                    .id("local-contributions-nav")
                    .w_full()
                    .h(px(row_height + 5.0))
                    .px(px(9.0))
                    .flex()
                    .items_center()
                    .rounded(px(NAVIGATION_ROW_CORNER_RADIUS))
                    .bg(if local_manager {
                        selected_surface
                    } else {
                        panel_surface
                    })
                    .hover(|style| style.bg(hover_surface))
                    .cursor_pointer()
                    .text_size(px(navigation_text))
                    .text_color(foreground)
                    .child("Local contributions")
                    .on_click(cx.listener(|this, _, _, cx| this.show_local_contributions(cx))),
            );

            let expanded_height = if self.extensions_expanded {
                extension_summaries.len() as f32 * 55.0
            } else {
                0.0
            };
            let installed_list_height = transition(
                "extensions-installed-list-height",
                expanded_height,
                Transition::new(Duration::from_millis(220)).easing(Easing::EaseInOut),
                window,
                cx,
            );
            let installed_list_opacity = transition(
                "extensions-installed-list-opacity",
                if self.extensions_expanded { 1.0 } else { 0.0 },
                Transition::new(Duration::from_millis(150)).easing(Easing::EaseInOut),
                window,
                cx,
            );
            let arrow_rotation = transition(
                "extensions-installed-arrow-rotation",
                if self.extensions_expanded {
                    0.0
                } else {
                    -std::f32::consts::FRAC_PI_2
                },
                Transition::new(Duration::from_millis(220)).easing(Easing::EaseInOut),
                window,
                cx,
            );
            panel = panel.child(
                div()
                    .id("extensions-installed-heading")
                    .w_full()
                    .h(px(32.0))
                    .mt(px(12.0))
                    .px(px(8.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .rounded(px(NAVIGATION_ROW_CORNER_RADIUS))
                    .cursor_pointer()
                    .text_size(px(11.0))
                    .font_semibold()
                    .text_color(secondary)
                    .hover(|style| style.text_color(foreground))
                    .child(format!("Installed ({})", extension_summaries.len()))
                    .child(
                        svg()
                            .data(include_bytes!(concat!(
                                env!("CARGO_MANIFEST_DIR"),
                                "/../../assets/icons/chevron-down.svg"
                            )))
                            .size(px(14.0))
                            .with_transformation(gpui::Transformation::rotate(gpui::radians(
                                arrow_rotation,
                            )))
                            .text_color(secondary),
                    )
                    .aria_label(if self.extensions_expanded {
                        "Collapse installed extensions"
                    } else {
                        "Expand installed extensions"
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.navigation.extensions_expanded = !this.navigation.extensions_expanded;
                        cx.notify();
                    })),
            );

            let mut installed_list = div()
                .id("extensions-installed-list")
                .w(px(panel_width))
                .ml(px(-panel_padding))
                .h(px(installed_list_height))
                .opacity(installed_list_opacity)
                .overflow_hidden()
                .flex()
                .flex_col()
                .gap(px(5.0));
            for (index, extension) in extension_summaries.iter().enumerate() {
                let selected = self.secondary_active == index + 1;
                let extension_id = extension.id.clone();
                let logo = if let Some(logo_url) = &extension.logo_url {
                    gpui::img(logo_url.clone())
                        .size(px(25.0))
                        .rounded(px(7.0))
                        .object_fit(gpui::ObjectFit::Cover)
                        .into_any_element()
                } else {
                    svg()
                        .data(NAVIGATION_ITEMS[EXTENSIONS_INDEX].1)
                        .size(px(18.0))
                        .text_color(secondary)
                        .into_any_element()
                };
                installed_list = installed_list.child(
                    div()
                        .id(format!("context-extension-{}", extension.id))
                        .w(px((panel_width - 6.0).max(0.0)))
                        .h(px(50.0))
                        .ml(px(3.0))
                        .px(px(7.0))
                        .flex()
                        .items_center()
                        .gap(px(7.0))
                        .rounded(px(NAVIGATION_ROW_CORNER_RADIUS))
                        .bg(if selected {
                            selected_surface
                        } else {
                            gpui::rgba(0x00000000)
                        })
                        .hover(|style| style.bg(hover_surface))
                        .cursor_pointer()
                        .child(logo)
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .w_full()
                                        .whitespace_nowrap()
                                        .text_ellipsis()
                                        .text_size(px(11.0))
                                        .text_color(foreground)
                                        .child(extension.name.clone()),
                                )
                                .child(
                                    div()
                                        .w_full()
                                        .whitespace_nowrap()
                                        .text_ellipsis()
                                        .text_size(px(9.0))
                                        .text_color(secondary)
                                        .child(extension.description.clone()),
                                ),
                        )
                        .child(
                            div()
                                .id(format!("context-extension-settings-{}", extension.id))
                                .w(px(22.0))
                                .h(px(22.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(CONTROL_CORNER_RADIUS))
                                .border_1()
                                .border_color(border)
                                .bg(panel_surface)
                                .hover(|style| style.bg(hover_surface))
                                .cursor_pointer()
                                .aria_label(format!("Settings for {}", extension.name))
                                .child(
                                    svg()
                                        .data(include_bytes!(concat!(
                                            env!("CARGO_MANIFEST_DIR"),
                                            "/../../assets/icons/settings.svg"
                                        )))
                                        .size(px(14.0))
                                        .text_color(secondary),
                                ),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.contributions.local_manager = false;
                            this.navigation.secondary_active = index + 1;
                            this.open_extension(extension_id.clone(), cx);
                        })),
                );
            }
            panel = panel.child(installed_list);
        }

        panel = panel.child(div().flex_1());

        (rail, panel)
    }
}

#[allow(clippy::too_many_arguments)]
fn rail_item(
    index: usize,
    label: &str,
    icon_data: &'static [u8],
    selected: bool,
    secondary: gpui::Rgba,
    accent: gpui::Rgba,
    selected_surface: gpui::Rgba,
    hover_surface: gpui::Rgba,
    cx: &mut Context<MainWindow>,
) -> impl IntoElement {
    div()
        .id(format!("primary-navigation-{index}"))
        .size(px(RAIL_BUTTON_SIZE))
        .flex_shrink_0()
        .p(px((RAIL_BUTTON_SIZE - RAIL_ICON_SIZE) / 2.0))
        .rounded(px(NAVIGATION_ICON_CORNER_RADIUS))
        .flex()
        .items_center()
        .justify_center()
        .bg(if selected {
            selected_surface
        } else {
            gpui::rgba(0x00000000)
        })
        .hover(|style| {
            style.bg(if selected {
                selected_surface
            } else {
                hover_surface
            })
        })
        .cursor_pointer()
        .aria_label(label.to_owned())
        .child(
            svg()
                .data(icon_data)
                .size(px(RAIL_ICON_SIZE))
                .flex_shrink_0()
                .text_color(if selected { accent } else { secondary }),
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.navigation.select_tab(index, cx);
            if index == EXTENSIONS_INDEX {
                this.show_extension_marketplace(cx);
            }
            if index == 1 {
                this.contributions.selected_settings = None;
            }
            cx.notify();
        }))
}
