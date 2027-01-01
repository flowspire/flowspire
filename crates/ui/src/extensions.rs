//! Remote catalog browsing and package-download bookkeeping.
//! Downloaded `.package` files are not validated, loaded, or executed here.

use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use gpui::prelude::*;
use gpui::{
    canvas, div, img, point, px, rgb, rgba, svg, Animation, AnimationExt, Context, Entity,
    InteractiveElement, IntoElement, ParentElement, PathBuilder, Render,
    StatefulInteractiveElement, Styled, StyledImage, Window,
};
use gpui_kit::base::StyledExt;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::scroll::ScrollableElement;

use crate::design::{
    COLOR_BORDER, COLOR_CARD, COLOR_FIELD, COLOR_SELECTED, COLOR_SUCCESS, COLOR_SUCCESS_BORDER,
    COLOR_SUCCESS_SURFACE, COLOR_TEXT, COLOR_TEXT_MUTED, CONTAINER_CORNER_RADIUS,
    CONTROL_CORNER_RADIUS, NAVIGATION_ICON_CORNER_RADIUS, NAVIGATION_ROW_CORNER_RADIUS,
};

const CATALOG_URL: &str =
    "https://raw.githubusercontent.com/flowspire/flowspire-extensions/main/catalog.json";

#[derive(Clone)]
struct ExtensionInfo {
    id: String,
    name: String,
    version: String,
    kind: String,
    description: String,
    author: String,
    source_url: String,
    download_url: Option<String>,
    logo_url: Option<String>,
    background_url: Option<String>,
    socials: Vec<(String, String)>,
    search_text: [String; 4],
}

pub(crate) struct ExtensionNavItem {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) description: String,
    pub(crate) logo_url: Option<String>,
}

pub(crate) struct ExtensionsPage {
    selected_extension: Option<String>,
    query: String,
    search_edited: bool,
    onboarding: bool,
    light: bool,
    selected_category: Option<String>,
    downloading: HashSet<String>,
    catalog: Vec<ExtensionInfo>,
    visible_indices: Vec<usize>,
    categories: Vec<String>,
    installed_summaries: Arc<Vec<ExtensionNavItem>>,
    installed: HashSet<String>,
    workspace_width: f32,
    search_input: Entity<InputState>,
    message: Option<String>,
    loading: bool,
    catalog_requested: bool,
    reduce_motion: bool,
    _search_subscription: gpui::Subscription,
}

impl ExtensionsPage {
    pub(crate) fn selected_extension_id(&self) -> Option<&str> {
        self.selected_extension.as_deref()
    }

    pub(crate) fn installed_summaries(&self) -> Arc<Vec<ExtensionNavItem>> {
        self.installed_summaries.clone()
    }

    pub(crate) fn search_catalog(&self) -> impl Iterator<Item = (&str, &str, &str)> {
        self.catalog.iter().map(|item| {
            (
                item.id.as_str(),
                item.name.as_str(),
                item.description.as_str(),
            )
        })
    }

    fn refresh_summaries(&mut self) {
        self.installed_summaries = Arc::new(
            self.catalog
                .iter()
                .filter(|extension| self.installed.contains(&extension.id))
                .map(|extension| ExtensionNavItem {
                    id: extension.id.clone(),
                    name: extension.name.clone(),
                    description: extension.description.clone(),
                    logo_url: extension.logo_url.clone(),
                })
                .collect(),
        );
    }

    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Search extensions..."));
        let search_subscription =
            cx.subscribe(&search_input, |this, input, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.query = input.read(cx).value().to_string();
                    this.search_edited = true;
                    this.refresh_visible();
                    cx.notify();
                }
            });

        Self {
            selected_extension: None,
            query: String::new(),
            search_edited: false,
            onboarding: false,
            light: false,
            selected_category: None,
            downloading: HashSet::new(),
            catalog: Vec::new(),
            visible_indices: Vec::new(),
            categories: Vec::new(),
            installed_summaries: Arc::default(),
            installed: load_installed(),
            workspace_width: 0.0,
            search_input,
            message: None,
            loading: false,
            catalog_requested: false,
            reduce_motion: cx.reduce_motion(),
            _search_subscription: search_subscription,
        }
    }

    pub(crate) fn catalog_requested(&self) -> bool {
        self.catalog_requested
    }

    pub(crate) fn ensure_catalog(&mut self, cx: &mut Context<Self>) {
        if !self.catalog_requested {
            self.catalog_requested = true;
            self.fetch_catalog(cx);
            cx.notify();
        }
    }

    pub(crate) fn needs_layout(&self, width: f32, onboarding: bool, light: bool) -> bool {
        (self.workspace_width - width).abs() > 1.0
            || self.onboarding != onboarding
            || self.light != light
    }

    pub(crate) fn show_marketplace(&mut self, cx: &mut Context<Self>) {
        self.selected_extension = None;
        self.message = None;
        cx.notify();
    }

    pub(crate) fn set_workspace_width(
        &mut self,
        width: f32,
        onboarding: bool,
        light: bool,
        cx: &mut Context<Self>,
    ) {
        if self.needs_layout(width, onboarding, light) {
            let leaving_onboarding = self.onboarding && !onboarding;
            self.workspace_width = width;
            self.onboarding = onboarding;
            self.light = light;
            if leaving_onboarding {
                self.selected_category = None;
                self.refresh_visible();
            }
            cx.notify();
        }
    }

    pub(crate) fn select_extension(&mut self, id: String, cx: &mut Context<Self>) {
        self.selected_extension = Some(id);
        self.message = None;
        cx.notify();
    }

    fn fetch_catalog(&mut self, cx: &mut Context<Self>) {
        let client = cx.http_client();
        self.loading = true;
        cx.spawn(async move |this, cx| {
            let result = async {
                let response = client.get(CATALOG_URL, true).await?;
                if !response.status.is_success() {
                    anyhow::bail!("Catalog request returned {}", response.status);
                }
                parse_catalog(&response.body)
            }
            .await;
            let _ = this.update(cx, |this, cx| {
                this.loading = false;
                match result {
                    Ok(catalog) => {
                        let mut categories: Vec<_> = catalog
                            .iter()
                            .map(|item| item.kind.clone())
                            .collect::<HashSet<_>>()
                            .into_iter()
                            .collect();
                        categories.sort_by_cached_key(|category| category.to_lowercase());
                        this.categories = categories;
                        this.catalog = catalog;
                        this.refresh_visible();
                        this.refresh_summaries();
                        this.message = None;
                    }
                    Err(error) => {
                        this.message = Some(format!("Could not load extension catalog: {error}"));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn set_installed(&mut self, extension_id: String, installed: bool, cx: &mut Context<Self>) {
        if installed {
            self.installed.insert(extension_id);
        } else {
            self.installed.remove(&extension_id);
        }
        self.refresh_summaries();

        self.message = match save_installed(&self.installed) {
            Ok(()) => None,
            Err(error) => Some(format!("Could not save extension changes: {error}")),
        };
        cx.notify();
    }

    fn download_extension(&mut self, id: String, cx: &mut Context<Self>) {
        if self.downloading.contains(&id) || self.installed.contains(&id) {
            return;
        }
        let Some(url) = self
            .catalog
            .iter()
            .find(|extension| extension.id == id)
            .and_then(|extension| extension.download_url.clone())
        else {
            self.message = Some("This extension does not provide a download yet.".into());
            cx.notify();
            return;
        };
        if !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            self.message = Some("This extension cannot be saved with its current name.".into());
            cx.notify();
            return;
        }
        self.downloading.insert(id.clone());
        self.message = None;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = async {
                let response = extension_http_client().get(&url, true).await?;
                if !response.status.is_success() {
                    anyhow::bail!("Download returned {}", response.status);
                }
                let directory = extension_directory();
                let path = directory.join(format!("{id}.package"));
                // This records a completed download only; it is not an install or trust check.
                cx.background_executor()
                    .spawn(async move {
                        fs::create_dir_all(directory)?;
                        fs::write(path, response.body)?;
                        Ok::<_, anyhow::Error>(())
                    })
                    .await
            }
            .await;
            let _ = this.update(cx, |this, cx| {
                this.downloading.remove(&id);
                match result {
                    Ok(()) => this.set_installed(id, true, cx),
                    Err(error) => {
                        this.message = Some(format!("Could not download extension: {error}"));
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }

    fn refresh_visible(&mut self) {
        let query = self.query.trim().to_lowercase();
        self.visible_indices = self
            .catalog
            .iter()
            .enumerate()
            .filter(|(_, extension)| {
                self.selected_category
                    .as_ref()
                    .is_none_or(|category| extension.kind.eq_ignore_ascii_case(category))
                    && (query.is_empty()
                        || extension
                            .search_text
                            .iter()
                            .any(|text| text.contains(&query)))
            })
            .map(|(index, _)| index)
            .collect();
    }

    fn visible_extensions(&self) -> impl ExactSizeIterator<Item = &ExtensionInfo> {
        self.visible_indices
            .iter()
            .map(|&index| &self.catalog[index])
    }
}

impl Render for ExtensionsPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let foreground = rgb(if self.light {
            crate::design::LIGHT_TEXT
        } else {
            COLOR_TEXT
        });
        let secondary = rgb(if self.light {
            0x65656d
        } else {
            COLOR_TEXT_MUTED
        });
        let border = rgb(if self.light {
            crate::design::LIGHT_BORDER
        } else {
            COLOR_BORDER
        });
        let surface = rgb(if self.light {
            crate::design::LIGHT_CARD
        } else {
            COLOR_CARD
        });
        let input_surface = rgb(if self.light {
            crate::design::LIGHT_FIELD
        } else {
            COLOR_FIELD
        });
        let selected_surface = rgb(if self.light {
            crate::design::LIGHT_SELECTED
        } else {
            COLOR_SELECTED
        });

        let content = if let Some(extension) = self
            .selected_extension
            .as_ref()
            .and_then(|id| self.catalog.iter().find(|extension| &extension.id == id))
        {
            self.detail_page(
                extension,
                foreground,
                secondary,
                border,
                surface,
                selected_surface,
                cx,
            )
            .into_any_element()
        } else {
            self.marketplace_page(
                foreground,
                secondary,
                border,
                surface,
                input_surface,
                selected_surface,
                cx,
            )
            .into_any_element()
        };

        div()
            .id("extensions-page")
            .size_full()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .child(content)
            .when_some(self.message.clone(), |this, message| {
                this.child(
                    div()
                        .mt(px(10.0))
                        .text_size(px(12.0))
                        .text_color(secondary)
                        .child(message),
                )
            })
    }
}

impl ExtensionsPage {
    #[allow(clippy::too_many_arguments)]
    fn marketplace_page(
        &self,
        foreground: gpui::Rgba,
        secondary: gpui::Rgba,
        border: gpui::Rgba,
        surface: gpui::Rgba,
        input_surface: gpui::Rgba,
        selected_surface: gpui::Rgba,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let extensions = self.visible_extensions();
        let categories = &self.categories;
        let count = extensions.len();
        let available_width = self.workspace_width.max(220.0);
        let columns_for_target = ((available_width + 16.0) / 470.0).round().max(1.0) as usize;
        let max_columns = ((available_width + 16.0) / 310.0).floor().max(1.0) as usize;
        let columns = count
            .max(1)
            .min(columns_for_target.max(1))
            .min(max_columns.max(1)) as u16;
        let card_width = (available_width - 16.0 * (columns as f32 - 1.0)) / columns as f32;
        let mut cards = div().w_full().flex().flex_wrap().gap(px(16.0));
        if self.loading && count == 0 {
            cards = cards.child(
                div()
                    .w_full()
                    .p(px(28.0))
                    .text_size(px(12.0))
                    .text_color(secondary)
                    .child("Loading extension catalog…"),
            );
        } else if count == 0 {
            let (title, detail) = if self.query.trim().is_empty() {
                (
                    "No extensions found",
                    "The marketplace does not have any extensions available yet.",
                )
            } else {
                ("No matching extensions", "Try a different search.")
            };
            cards = cards.child(
                div()
                    .w_full()
                    .p(px(28.0))
                    .rounded(px(CONTAINER_CORNER_RADIUS))
                    .border_1()
                    .border_color(border)
                    .bg(surface)
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_size(px(15.0))
                            .text_color(foreground)
                            .child(title),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(secondary)
                            .child(detail),
                    ),
            );
        } else {
            for (index, extension) in extensions.enumerate() {
                let installed = self.installed.contains(&extension.id);
                let delay = index.min(6) as f32 * 0.035;
                let duration = std::time::Duration::from_secs_f32(0.22 + delay);
                let delay_fraction = delay / (0.22 + delay);
                let card = div()
                    .id(format!("extension-card-reveal-{}", extension.id))
                    .w(px(card_width))
                    .min_w(px(card_width))
                    .flex_shrink_0()
                    .child(
                        self.extension_card(extension, installed, surface, border, card_width, cx),
                    );
                cards = cards.child(if self.search_edited || self.reduce_motion || index >= 6 {
                    card.into_any_element()
                } else {
                    card.with_animation(
                        format!("extension-card-enter-{}", extension.id),
                        Animation::new(duration).with_max_fps(60.0),
                        move |layer, progress| {
                            let t = ((progress - delay_fraction) / (1.0 - delay_fraction))
                                .clamp(0.0, 1.0);
                            let eased = t * t * (3.0 - 2.0 * t);
                            layer
                                .relative()
                                .top(px(10.0 * (1.0 - eased)))
                                .opacity(eased)
                        },
                    )
                    .into_any_element()
                });
            }
        }

        div()
            .w_full()
            .h_full()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .when(!self.onboarding, |page| {
                page.child(
                    div()
                        .w_full()
                        .h(px(48.0))
                        .mb(px(16.0))
                        .flex()
                        .items_center()
                        .justify_between()
                        .border_b_1()
                        .border_color(border)
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .text_size(px(24.0))
                                        .font_semibold()
                                        .text_color(foreground)
                                        .child("Extensions"),
                                )
                                .child(
                                    div()
                                        .text_size(px(14.0))
                                        .text_color(secondary)
                                        .child("/ Marketplace"),
                                ),
                        )
                        .child(
                            div()
                                .px(px(10.0))
                                .py(px(6.0))
                                .rounded(px(7.0))
                                .border_1()
                                .border_color(border)
                                .text_size(px(11.0))
                                .text_color(secondary)
                                .child(format!("{} available", count)),
                        ),
                )
                .child({
                    let mut tabs = div()
                        .w_full()
                        .mb(px(12.0))
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(5.0))
                        .child(self.category_filter(
                            None,
                            "All extensions",
                            foreground,
                            secondary,
                            selected_surface,
                            cx,
                        ));
                    for category in categories {
                        let mut chars = category.chars();
                        let label = match chars.next() {
                            Some(first) => {
                                first.to_uppercase().collect::<String>() + chars.as_str()
                            }
                            None => String::new(),
                        };
                        tabs = tabs.child(self.category_filter(
                            Some(category.clone()),
                            &label,
                            foreground,
                            secondary,
                            selected_surface,
                            cx,
                        ));
                    }
                    tabs
                })
            })
            .child(
                div()
                    .w_full()
                    .h(px(42.0))
                    .mb(px(16.0))
                    .px(px(12.0))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(border)
                    .bg(input_surface)
                    .child(
                        svg()
                            .data(include_bytes!(concat!(
                                env!("CARGO_MANIFEST_DIR"),
                                "/../../assets/icons/search.svg"
                            )))
                            .size(px(18.0))
                            .text_color(secondary),
                    )
                    .child(
                        Input::new(&self.search_input)
                            .bordered(false)
                            .text_size(px(14.0))
                            .text_color(foreground)
                            .bg(input_surface)
                            .flex_1()
                            .min_w_0()
                            .aria_label("Search extensions"),
                    )
                    .when(!self.query.is_empty(), |this| {
                        this.child(
                            div()
                                .id("clear-extension-search")
                                .size(px(24.0))
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(6.0))
                                .hover(|style| style.bg(selected_surface))
                                .cursor_pointer()
                                .role(gpui::Role::Button)
                                .aria_label("Clear search")
                                .child(
                                    svg()
                                        .data(include_bytes!(concat!(
                                            env!("CARGO_MANIFEST_DIR"),
                                            "/../../assets/icons/close.svg"
                                        )))
                                        .size(px(14.0))
                                        .text_color(secondary),
                                )
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.query.clear();
                                    this.search_input
                                        .update(cx, |input, cx| input.set_value("", window, cx));
                                    cx.notify();
                                })),
                        )
                    }),
            )
            .when(self.onboarding && !categories.is_empty(), |page| {
                let mut filters = div()
                    .w_full()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(6.0))
                    .mb(px(14.0))
                    .child(self.category_filter(
                        None,
                        "All",
                        foreground,
                        secondary,
                        selected_surface,
                        cx,
                    ));
                for category in categories {
                    let mut chars = category.chars();
                    let label = match chars.next() {
                        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                        None => String::new(),
                    };
                    filters = filters.child(self.category_filter(
                        Some(category.clone()),
                        &label,
                        foreground,
                        secondary,
                        selected_surface,
                        cx,
                    ));
                }
                page.child(filters)
            })
            .child(div().flex_1().min_h_0().overflow_y_scrollbar().child(cards))
    }

    fn category_filter(
        &self,
        category: Option<String>,
        label: &str,
        foreground: gpui::Rgba,
        secondary: gpui::Rgba,
        selected_surface: gpui::Rgba,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selected = self.selected_category == category;
        div()
            .id(format!("extension-filter-{label}"))
            .role(gpui::Role::Button)
            .tab_index(0)
            .h(px(if self.onboarding { 30.0 } else { 34.0 }))
            .px(px(11.0))
            .flex()
            .items_center()
            .when(self.onboarding, |style| style.rounded(px(7.0)))
            .border_1()
            .border_color(if selected && self.onboarding {
                selected_surface
            } else {
                rgba(0x00000000)
            })
            .when(!self.onboarding, |style| style.border_b_1())
            .relative()
            .bg(if selected && self.onboarding {
                selected_surface
            } else {
                rgba(0x00000000)
            })
            .hover(|style| style.bg(selected_surface))
            .focus_visible(|style| style.border_color(foreground))
            .text_size(px(12.0))
            .text_color(if selected { foreground } else { secondary })
            .cursor_pointer()
            .child(label.to_owned())
            .when(!self.onboarding && selected, |style| {
                style.child(
                    div()
                        .absolute()
                        .bottom(px(0.0))
                        .left(px(8.0))
                        .right(px(8.0))
                        .h(px(2.0))
                        .bg(foreground),
                )
            })
            .on_click(cx.listener(move |this, _, _, cx| {
                this.selected_category = category.clone();
                this.search_edited = true;
                this.refresh_visible();
                cx.notify();
            }))
    }

    #[allow(clippy::too_many_arguments)]
    fn detail_page(
        &self,
        extension: &ExtensionInfo,
        foreground: gpui::Rgba,
        secondary: gpui::Rgba,
        border: gpui::Rgba,
        surface: gpui::Rgba,
        selected_surface: gpui::Rgba,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let is_installed = self.installed.contains(&extension.id);
        let id = extension.id.clone();
        let mut banner = div()
            .w_full()
            .h(px(132.0))
            .rounded(px(CONTAINER_CORNER_RADIUS))
            .bg(selected_surface)
            .overflow_hidden();
        if let Some(background_url) = &extension.background_url {
            banner = banner.child(
                img(background_url.clone())
                    .size_full()
                    .rounded(px(CONTAINER_CORNER_RADIUS))
                    .object_fit(gpui::ObjectFit::Cover),
            );
        }

        let mut links = div().flex().flex_wrap().items_center().gap(px(8.0));
        links = links.child(self.detail_link(
            format!("extension-detail-source-{}", extension.id),
            "View source",
            extension.source_url.clone(),
            secondary,
            border,
            selected_surface,
            cx,
        ));
        for (index, (label, url)) in extension.socials.iter().enumerate() {
            links = links.child(self.detail_link(
                format!("extension-detail-social-{}-{index}", extension.id),
                label,
                url.clone(),
                secondary,
                border,
                selected_surface,
                cx,
            ));
        }

        let logo = if let Some(logo_url) = &extension.logo_url {
            img(logo_url.clone())
                .size(px(52.0))
                .rounded(px(NAVIGATION_ICON_CORNER_RADIUS))
                .object_fit(gpui::ObjectFit::Cover)
                .into_any_element()
        } else {
            div()
                .size(px(52.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(NAVIGATION_ICON_CORNER_RADIUS))
                .bg(selected_surface)
                .child(
                    svg()
                        .data(include_bytes!(concat!(
                            env!("CARGO_MANIFEST_DIR"),
                            "/../../assets/icons/extensions.svg"
                        )))
                        .size(px(26.0))
                        .text_color(secondary),
                )
                .into_any_element()
        };

        let install_button = div()
            .id(format!("extension-detail-toggle-{id}"))
            .h(px(36.0))
            .px(px(14.0))
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .rounded(px(CONTROL_CORNER_RADIUS))
            .border_1()
            .border_color(if is_installed {
                rgb(COLOR_SUCCESS_BORDER)
            } else {
                border
            })
            .bg(if is_installed {
                rgb(COLOR_SUCCESS_SURFACE)
            } else {
                selected_surface
            })
            .text_size(px(12.0))
            .text_color(if is_installed {
                rgb(if self.light {
                    crate::design::LIGHT_SUCCESS
                } else {
                    COLOR_SUCCESS
                })
            } else {
                foreground
            })
            .cursor_pointer()
            .child(if is_installed { "Uninstall" } else { "Install" })
            .on_click(cx.listener(move |this, _, _, cx| {
                this.set_installed(id.clone(), !is_installed, cx);
            }));

        let detail_columns = if self.workspace_width >= 720.0 { 2 } else { 1 };
        div()
            .w_full()
            .h_full()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .pt(px(16.0))
            .overflow_y_scrollbar()
            .child(banner)
            .child(
                div()
                    .w_full()
                    .p(px(16.0))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(14.0))
                    .rounded(px(CONTAINER_CORNER_RADIUS))
                    .border_1()
                    .border_color(border)
                    .bg(surface)
                    .child(logo)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(5.0))
                            .child(
                                div()
                                    .text_size(px(21.0))
                                    .font_semibold()
                                    .text_color(foreground)
                                    .child(extension.name.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(secondary)
                                    .child(format!(
                                        "{}  ·  {}  ·  v{}",
                                        extension.author, extension.kind, extension.version
                                    )),
                            ),
                    )
                    .child(install_button),
            )
            .child(
                div()
                    .w_full()
                    .grid()
                    .grid_cols(detail_columns)
                    .gap(px(12.0))
                    .child(
                        div()
                            .w_full()
                            .min_w_0()
                            .p(px(18.0))
                            .flex()
                            .flex_col()
                            .gap(px(14.0))
                            .rounded(px(CONTAINER_CORNER_RADIUS))
                            .border_1()
                            .border_color(border)
                            .bg(surface)
                            .child(
                                div()
                                    .text_size(px(14.0))
                                    .font_semibold()
                                    .text_color(foreground)
                                    .child("About this extension"),
                            )
                            .child(
                                div()
                                    .text_size(px(13.0))
                                    .text_color(secondary)
                                    .child(extension.description.clone()),
                            )
                            .child(links),
                    )
                    .child(
                        div()
                            .w_full()
                            .min_w_0()
                            .p(px(18.0))
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .rounded(px(CONTAINER_CORNER_RADIUS))
                            .border_1()
                            .border_color(border)
                            .bg(surface)
                            .child(
                                div()
                                    .text_size(px(14.0))
                                    .font_semibold()
                                    .text_color(foreground)
                                    .child("Extension details"),
                            )
                            .child(detail_row(
                                "Publisher",
                                &extension.author,
                                secondary,
                                foreground,
                            ))
                            .child(detail_row(
                                "Category",
                                &extension.kind,
                                secondary,
                                foreground,
                            ))
                            .child(detail_row(
                                "Version",
                                &extension.version,
                                secondary,
                                foreground,
                            )),
                    ),
            )
    }
}

impl ExtensionsPage {
    #[allow(clippy::too_many_arguments)]
    fn detail_link(
        &self,
        id: String,
        label: &str,
        url: String,
        secondary: gpui::Rgba,
        border: gpui::Rgba,
        selected_surface: gpui::Rgba,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .id(id)
            .h(px(30.0))
            .px(px(10.0))
            .flex()
            .items_center()
            .rounded(px(NAVIGATION_ROW_CORNER_RADIUS))
            .border_1()
            .border_color(border)
            .hover(|style| style.bg(selected_surface))
            .cursor_pointer()
            .text_size(px(12.0))
            .text_color(secondary)
            .child(label.to_owned())
            .on_click(cx.listener(move |_, _, _, cx| cx.open_url(&url)))
    }

    fn extension_card(
        &self,
        extension: &ExtensionInfo,
        is_installed: bool,
        surface: gpui::Rgba,
        border: gpui::Rgba,
        card_width: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let id = extension.id.clone();
        let downloading = self.downloading.contains(&id);
        let text = if self.light && extension.background_url.is_none() {
            crate::design::LIGHT_TEXT
        } else {
            COLOR_TEXT
        };
        let muted = if self.light && extension.background_url.is_none() {
            crate::design::LIGHT_TEXT_MUTED
        } else {
            COLOR_TEXT_MUTED
        };
        let logo = if let Some(logo_url) = &extension.logo_url {
            img(logo_url.clone())
                .size(px(36.0))
                .rounded(px(8.0))
                .object_fit(gpui::ObjectFit::Cover)
                .into_any_element()
        } else {
            div()
                .size(px(36.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(8.0))
                .bg(rgb(COLOR_SELECTED))
                .child(
                    svg()
                        .data(include_bytes!(concat!(
                            env!("CARGO_MANIFEST_DIR"),
                            "/../../assets/icons/extensions.svg"
                        )))
                        .size(px(23.0))
                        .text_color(rgb(COLOR_TEXT)),
                )
                .into_any_element()
        };
        let mut card = div()
            .id(format!("marketplace-extension-{id}"))
            .w(px(card_width))
            .min_w_0()
            .relative()
            .overflow_hidden()
            .rounded(px(CONTAINER_CORNER_RADIUS))
            .border_1()
            .border_color(border)
            .bg(surface);
        if let Some(background_url) = &extension.background_url {
            card = card.child(
                div()
                    .absolute()
                    .top(px(0.0))
                    .left(px(0.0))
                    .size_full()
                    .rounded(px(CONTAINER_CORNER_RADIUS))
                    .overflow_hidden()
                    .child(
                        img(background_url.clone())
                            .size_full()
                            .rounded(px(CONTAINER_CORNER_RADIUS))
                            .object_fit(gpui::ObjectFit::Cover),
                    )
                    .child(
                        div()
                            .absolute()
                            .top(px(0.0))
                            .left(px(0.0))
                            .size_full()
                            .rounded(px(CONTAINER_CORNER_RADIUS))
                            .bg(rgba(0x131418f2)),
                    ),
            );
        }
        let action_label = if is_installed {
            format!("{} is installed", extension.name)
        } else if downloading {
            format!("Downloading {}", extension.name)
        } else {
            format!("Download {}", extension.name)
        };
        let download_button = div()
            .id(format!("extension-download-{id}"))
            .role(gpui::Role::Button)
            .aria_label(action_label)
            .tab_index(0)
            .size(px(30.0))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(CONTROL_CORNER_RADIUS))
            .bg(rgb(if self.light && extension.background_url.is_none() {
                crate::design::LIGHT_FIELD
            } else {
                COLOR_FIELD
            }))
            .when(!is_installed && !downloading, |button| {
                button.cursor_pointer()
            })
            .child(
                svg()
                    .data(if is_installed {
                        include_bytes!(concat!(
                            env!("CARGO_MANIFEST_DIR"),
                            "/../../assets/icons/checkmark.svg"
                        )) as &[u8]
                    } else {
                        include_bytes!(concat!(
                            env!("CARGO_MANIFEST_DIR"),
                            "/../../assets/icons/download.svg"
                        )) as &[u8]
                    })
                    .size(px(17.0))
                    .text_color(rgb(if downloading {
                        if self.light && extension.background_url.is_none() {
                            crate::design::LIGHT_PROGRESS
                        } else {
                            crate::design::COLOR_PROGRESS
                        }
                    } else if is_installed {
                        if self.light && extension.background_url.is_none() {
                            crate::design::LIGHT_SUCCESS
                        } else {
                            COLOR_SUCCESS
                        }
                    } else {
                        text
                    })),
            )
            .when(!is_installed && !downloading, |button| {
                button.on_click(
                    cx.listener(move |this, _, _, cx| this.download_extension(id.clone(), cx)),
                )
            });
        let content_width = (card_width - 42.0).max(120.0);
        card.child(
            div()
                .relative()
                .w(px(card_width))
                .min_w(px(card_width))
                .min_h(px(184.0))
                .p(px(20.0))
                .flex()
                .flex_col()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .w(px(content_width))
                        .min_w(px(content_width))
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(logo)
                        .child(download_button),
                )
                .child(
                    div()
                        .w(px(content_width))
                        .min_w(px(content_width))
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .child(
                            div()
                                .w(px(content_width))
                                .min_w(px(content_width))
                                .text_size(px(17.0))
                                .line_height(px(23.0))
                                .font_semibold()
                                .text_color(rgb(text))
                                .child(extension.name.clone()),
                        )
                        .child(
                            div()
                                .w(px(content_width))
                                .min_w(px(content_width))
                                .text_size(px(14.0))
                                .line_height(px(21.0))
                                .text_color(rgb(muted))
                                .child(extension.description.clone()),
                        ),
                )
                .child(
                    div()
                        .w(px(content_width))
                        .min_w(px(content_width))
                        .text_size(px(12.0))
                        .text_color(rgb(muted))
                        .child(format!("{} · v{}", extension.author, extension.version)),
                ),
        )
        .child(card_corner_mask(surface))
    }
}

fn card_corner_mask(background: gpui::Rgba) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let left = bounds.origin.x.as_f32();
            let top = bounds.origin.y.as_f32();
            let right = left + bounds.size.width.as_f32();
            let bottom = top + bounds.size.height.as_f32();
            let radius = CONTAINER_CORNER_RADIUS;
            let mut corners = PathBuilder::fill();
            for (x, y, dx, dy) in [
                (left, top, 1.0, 1.0),
                (right, top, -1.0, 1.0),
                (left, bottom, 1.0, -1.0),
                (right, bottom, -1.0, -1.0),
            ] {
                let corner = point(px(x), px(y));
                corners.move_to(corner);
                corners.line_to(point(px(x + dx * radius), px(y)));
                corners.curve_to(point(px(x), px(y + dy * radius)), corner);
                corners.line_to(corner);
            }
            if let Ok(path) = corners.build() {
                window.paint_path(path, background);
            }
        },
    )
    .absolute()
    .top(px(0.0))
    .left(px(0.0))
    .size_full()
}

fn detail_row(
    label: &str,
    value: &str,
    secondary: gpui::Rgba,
    foreground: gpui::Rgba,
) -> impl IntoElement {
    div()
        .w_full()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .child(
            div()
                .text_size(px(12.0))
                .text_color(secondary)
                .child(label.to_owned()),
        )
        .child(
            div()
                .text_size(px(12.0))
                .text_color(foreground)
                .child(value.to_owned()),
        )
}

fn extension_directory() -> PathBuf {
    let data_root = if let Some(path) = std::env::var_os("APPDATA") {
        PathBuf::from(path)
    } else if let Some(path) = std::env::var_os("XDG_DATA_HOME") {
        PathBuf::from(path)
    } else if let Some(path) = std::env::var_os("HOME") {
        PathBuf::from(path).join(".local").join("share")
    } else {
        std::env::temp_dir()
    };
    data_root.join("Flowspire").join("extensions")
}

fn installed_state_path() -> PathBuf {
    extension_directory().join("installed.txt")
}

fn load_installed() -> HashSet<String> {
    fs::read_to_string(installed_state_path())
        .unwrap_or_default()
        .lines()
        .map(str::to_string)
        .collect()
}

fn parse_catalog(body: &[u8]) -> anyhow::Result<Vec<ExtensionInfo>> {
    let document: serde_json::Value = serde_json::from_slice(body)?;
    let entries = document
        .get("extensions")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| anyhow::anyhow!("catalog has no extensions array"))?;
    let mut ids = HashSet::new();
    let mut catalog = Vec::new();
    for entry in entries {
        let Some(id) = entry.get("id").and_then(serde_json::Value::as_str) else {
            continue;
        };
        if id.is_empty() || !ids.insert(id.to_owned()) {
            continue;
        }
        let Some(name) = entry.get("name").and_then(serde_json::Value::as_str) else {
            continue;
        };
        let Some(version) = entry.get("version").and_then(serde_json::Value::as_str) else {
            continue;
        };
        let Some(kind) = entry.get("kind").and_then(serde_json::Value::as_str) else {
            continue;
        };
        let Some(description) = entry.get("description").and_then(serde_json::Value::as_str) else {
            continue;
        };
        let Some(author) = entry.get("author").and_then(serde_json::Value::as_str) else {
            continue;
        };
        let Some(source_url) = entry.get("source_url").and_then(serde_json::Value::as_str) else {
            continue;
        };
        let logo_url = entry
            .get("logo_url")
            .and_then(serde_json::Value::as_str)
            .filter(|url| url.starts_with("https://"))
            .map(str::to_owned);
        let background_url = entry
            .get("background_url")
            .and_then(serde_json::Value::as_str)
            .filter(|url| url.starts_with("https://"))
            .map(str::to_owned);
        let download_url = entry
            .get("download_url")
            .and_then(serde_json::Value::as_str)
            .filter(|url| url.starts_with("https://"))
            .map(str::to_owned);
        let socials = entry
            .get("socials")
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|social| {
                let label = social.get("label")?.as_str()?;
                let url = social.get("url")?.as_str()?;
                url.starts_with("https://")
                    .then(|| (label.to_owned(), url.to_owned()))
            })
            .collect();
        catalog.push(ExtensionInfo {
            search_text: [name, description, kind, author].map(str::to_lowercase),
            id: id.to_owned(),
            name: name.to_owned(),
            version: version.to_owned(),
            kind: kind.to_owned(),
            description: description.to_owned(),
            author: author.to_owned(),
            source_url: source_url.to_owned(),
            download_url,
            logo_url,
            background_url,
            socials,
        });
    }
    Ok(catalog)
}

pub(crate) fn extension_http_client() -> std::sync::Arc<dyn gpui::http_client::HttpClient> {
    std::sync::Arc::new(ExtensionHttpClient)
}

struct ExtensionHttpClient;

impl gpui::http_client::HttpClient for ExtensionHttpClient {
    fn get(
        &self,
        url: &str,
        follow_redirects: bool,
    ) -> futures::future::BoxFuture<'static, anyhow::Result<gpui::http_client::HttpResponse>> {
        let url = url.to_owned();
        let (sender, receiver) = futures::channel::oneshot::channel();
        let spawn_result = std::thread::Builder::new()
            .name("flowspire-extension-catalog".to_owned())
            .spawn(move || {
                let result = reqwest::blocking::Client::builder()
                    .timeout(std::time::Duration::from_secs(15))
                    .redirect(if follow_redirects {
                        reqwest::redirect::Policy::limited(5)
                    } else {
                        reqwest::redirect::Policy::none()
                    })
                    .build()
                    .map_err(anyhow::Error::from)
                    .and_then(|client| client.get(url).send().map_err(anyhow::Error::from))
                    .and_then(|response| {
                        let status = response.status();
                        let body = response.bytes().map_err(anyhow::Error::from)?.to_vec();
                        Ok(gpui::http_client::HttpResponse { status, body })
                    });
                let _ = sender.send(result);
            });
        Box::pin(async move {
            if let Err(error) = spawn_result {
                return Err(anyhow::Error::from(error));
            }
            receiver
                .await
                .map_err(|_| anyhow::anyhow!("catalog request thread stopped"))?
        })
    }
}

fn save_installed(installed: &HashSet<String>) -> std::io::Result<()> {
    let directory = extension_directory();
    fs::create_dir_all(&directory)?;
    let mut ids = installed.iter().collect::<Vec<_>>();
    ids.sort();
    fs::write(
        installed_state_path(),
        ids.into_iter()
            .map(|id| format!("{id}\n"))
            .collect::<String>(),
    )
}
