//! Workspace tabs, destination history, and search.

use gpui::prelude::*;
use gpui::{div, px, rgb, svg, Animation, AnimationExt, Context, Entity, IntoElement, Window};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use serde::{Deserialize, Serialize};
use std::{rc::Rc, time::Duration};

use crate::design::{
    CHROME_CONTROL_SIZE, CHROME_CORNER_RADIUS, CHROME_ICON_SIZE, COLOR_BORDER, COLOR_HOVER,
    COLOR_SELECTED, COLOR_TEXT, COLOR_TEXT_MUTED, WORKSPACE_TITLEBAR_HEIGHT,
};
use crate::window::MainWindow;

const TAB_ROW: f32 = 32.0;
pub(crate) const BAR_HEIGHT: f32 = WORKSPACE_TITLEBAR_HEIGHT + TAB_ROW;
const TOOL_ROW: f32 = WORKSPACE_TITLEBAR_HEIGHT;
const TAB_WIDTH: f32 = 120.0;
const TAB_SPACING: f32 = 4.0;
const TAB_TRANSITION_DURATION: Duration = Duration::from_millis(150);

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Location {
    pub(crate) primary: usize,
    pub(crate) secondary: usize,
    pub(crate) local_manager: bool,
    pub(crate) extension: Option<String>,
    pub(crate) settings: Option<(String, String)>,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct TabSnapshot {
    history: Vec<Location>,
    position: usize,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub(crate) struct WorkspaceSnapshot {
    tabs: Vec<TabSnapshot>,
    active: usize,
}

struct Tab {
    history: Vec<Location>,
    position: usize,
    identity: Rc<()>,
    opening: bool,
}

struct SearchResult {
    label: String,
    category: &'static str,
    keywords: String,
    location: Location,
}

impl Tab {
    fn new(location: Location) -> Self {
        Self {
            history: vec![location],
            position: 0,
            identity: Rc::new(()),
            opening: false,
        }
    }

    fn current(&self) -> &Location {
        &self.history[self.position]
    }

    fn visit(&mut self, location: Location) {
        if self.current() != &location {
            self.history.truncate(self.position + 1);
            self.history.push(location);
            self.position += 1;
        }
    }
}

pub(crate) struct WorkspaceBar {
    tabs: Vec<Tab>,
    active: usize,
    closing: Option<usize>,
    input: Entity<InputState>,
    query: String,
    search_open: bool,
    selected_result: usize,
    _subscription: gpui::Subscription,
}

impl WorkspaceBar {
    pub(crate) fn snapshot(&self) -> WorkspaceSnapshot {
        WorkspaceSnapshot {
            tabs: self
                .tabs
                .iter()
                .map(|tab| TabSnapshot {
                    history: tab.history.clone(),
                    position: tab.position,
                })
                .collect(),
            active: self.active,
        }
    }

    pub(crate) fn restore(&mut self, snapshot: &WorkspaceSnapshot) -> Location {
        self.tabs = snapshot
            .tabs
            .iter()
            .filter(|tab| !tab.history.is_empty())
            .map(|tab| {
                let mut restored = Tab::new(tab.history[0].clone());
                restored.history = tab.history.clone();
                restored.position = tab.position.min(restored.history.len() - 1);
                restored
            })
            .collect();
        if self.tabs.is_empty() {
            self.tabs.push(Tab::new(Location::default()));
        }
        self.active = snapshot.active.min(self.tabs.len() - 1);
        self.closing = None;
        self.tabs[self.active].current().clone()
    }

    pub(crate) fn new(window: &mut Window, cx: &mut Context<MainWindow>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Global search"));
        let subscription = cx.subscribe(
            &input,
            |this: &mut MainWindow, input, event: &InputEvent, cx| match event {
                InputEvent::Change => {
                    this.workspace_bar.query = input.read(cx).value().to_string();
                    this.workspace_bar.search_open = true;
                    this.workspace_bar.selected_result = 0;
                    cx.notify();
                }
                InputEvent::Focus => {
                    this.workspace_bar.search_open = !this.workspace_bar.query.trim().is_empty();
                    cx.notify();
                }
                InputEvent::PressEnter { .. } => this.submit_workspace_search(cx),
                _ => {}
            },
        );
        Self {
            tabs: vec![Tab::new(Location::default())],
            active: 0,
            closing: None,
            input,
            query: String::new(),
            search_open: false,
            selected_result: 0,
            _subscription: subscription,
        }
    }

    pub(crate) fn visit(&mut self, location: Location) -> bool {
        let changed = self.tabs[self.active].current() != &location;
        self.tabs[self.active].visit(location);
        changed
    }
}

impl MainWindow {
    pub(crate) fn workspace_location(&self, cx: &Context<Self>) -> Location {
        let (primary, secondary) = self.navigation.location();
        let local_manager = primary == 0 && self.contributions.local_manager;
        Location {
            primary,
            secondary,
            local_manager,
            extension: if primary == 0 && !local_manager {
                self.extensions_page
                    .read(cx)
                    .selected_extension_id()
                    .map(str::to_owned)
            } else {
                None
            },
            settings: if primary == 1 {
                self.contributions.selected_settings.clone()
            } else {
                None
            },
        }
    }

    pub(crate) fn restore_workspace_location(
        &mut self,
        location: Location,
        cx: &mut Context<Self>,
    ) {
        let count = self.contributions.navigation().len() + 2;
        let location = if location.primary < count {
            location
        } else {
            Location::default()
        };
        self.navigation
            .restore_location(location.primary, location.secondary);
        self.contributions.local_manager = location.local_manager;
        self.contributions.selected_settings = location.settings;
        self.extensions_page.update(cx, |page, cx| {
            if let Some(id) = location.extension {
                page.select_extension(id, cx);
            } else {
                page.show_marketplace(cx);
            }
        });
        self.workspace_bar.search_open = false;
        cx.notify();
    }

    fn move_workspace_history(&mut self, forward: bool, cx: &mut Context<Self>) {
        let tab = &mut self.workspace_bar.tabs[self.workspace_bar.active];
        if forward && tab.position + 1 < tab.history.len() {
            tab.position += 1;
        } else if !forward && tab.position > 0 {
            tab.position -= 1;
        } else {
            return;
        }
        let location = tab.current().clone();
        self.restore_workspace_location(location, cx);
        self.save_current_workspace();
    }

    fn switch_workspace_tab(&mut self, index: usize, cx: &mut Context<Self>) {
        if index >= self.workspace_bar.tabs.len() {
            return;
        }
        self.workspace_bar.active = index;
        let location = self.workspace_bar.tabs[index].current().clone();
        self.restore_workspace_location(location, cx);
        self.save_current_workspace();
    }

    fn close_workspace_tab(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.workspace_bar.closing.is_some()
            || self.workspace_bar.tabs.len() == 1
            || index >= self.workspace_bar.tabs.len()
        {
            return;
        }
        if cx.reduce_motion() {
            self.finish_close_workspace_tab(index, cx);
            return;
        }
        self.workspace_bar.closing = Some(index);
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(TAB_TRANSITION_DURATION)
                .await;
            let _ = this.update(cx, |this, cx| this.finish_close_workspace_tab(index, cx));
        })
        .detach();
    }

    fn new_workspace_tab(&mut self, cx: &mut Context<Self>) {
        let mut tab = Tab::new(Location::default());
        tab.opening = !cx.reduce_motion();
        let identity = tab.identity.clone();
        let animate = tab.opening;
        self.workspace_bar.tabs.push(tab);
        let index = self.workspace_bar.tabs.len() - 1;
        self.switch_workspace_tab(index, cx);
        if animate {
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(TAB_TRANSITION_DURATION)
                    .await;
                let _ = this.update(cx, |this, cx| {
                    if let Some(tab) = this
                        .workspace_bar
                        .tabs
                        .iter_mut()
                        .find(|tab| Rc::ptr_eq(&tab.identity, &identity))
                    {
                        tab.opening = false;
                        cx.notify();
                    }
                });
            })
            .detach();
        }
    }

    fn finish_close_workspace_tab(&mut self, index: usize, cx: &mut Context<Self>) {
        self.workspace_bar.closing = None;
        self.workspace_bar.tabs.remove(index);
        let active = self.workspace_bar.active;
        let next = if index < active {
            active - 1
        } else {
            active.min(self.workspace_bar.tabs.len() - 1)
        };
        self.switch_workspace_tab(next, cx);
    }

    fn global_search_entries(&self, cx: &Context<Self>) -> Vec<SearchResult> {
        let mut items = vec![
            SearchResult {
                label: "Marketplace".into(),
                category: "Page",
                keywords: "extensions".into(),
                location: Location::default(),
            },
            SearchResult {
                label: "Local contributions".into(),
                category: "Page",
                keywords: "extensions".into(),
                location: Location {
                    local_manager: true,
                    ..Location::default()
                },
            },
            SearchResult {
                label: "Settings".into(),
                category: "Page",
                keywords: "preferences".into(),
                location: Location {
                    primary: 1,
                    ..Location::default()
                },
            },
        ];
        let extensions = self.extensions_page.read(cx);
        let installed = extensions.installed_summaries();
        for (id, name, description) in extensions.search_catalog() {
            items.push(SearchResult {
                label: name.into(),
                category: "Extension",
                keywords: description.into(),
                location: Location {
                    secondary: installed
                        .iter()
                        .position(|item| item.id == id)
                        .map_or(0, |i| i + 1),
                    extension: Some(id.into()),
                    ..Location::default()
                },
            });
        }
        for (index, (_, item)) in self.contributions.navigation().iter().enumerate() {
            items.push(SearchResult {
                label: item.label.clone(),
                category: "Page",
                keywords: String::new(),
                location: Location {
                    primary: index + 2,
                    ..Location::default()
                },
            });
        }
        for (owner, settings) in self.contributions.settings() {
            items.push(SearchResult {
                label: settings.title,
                category: "Setting",
                keywords: owner.clone(),
                location: Location {
                    primary: 1,
                    settings: Some((owner, settings.page)),
                    ..Location::default()
                },
            });
        }
        items
    }

    fn workspace_label(&self, location: &Location, cx: &Context<Self>) -> String {
        if let Some(id) = &location.extension {
            if let Some((_, name, _)) = self
                .extensions_page
                .read(cx)
                .search_catalog()
                .find(|(key, _, _)| *key == id)
            {
                return name.into();
            }
            return id.clone();
        }
        if location.primary == 0 {
            return if location.local_manager {
                "Local contributions"
            } else {
                "Marketplace"
            }
            .into();
        }
        if location.primary == 1 {
            return "Settings".into();
        }
        self.contributions
            .navigation()
            .get(location.primary - 2)
            .map(|(_, item)| item.label.clone())
            .unwrap_or_else(|| "Workspace".into())
    }

    fn search_results(&self, cx: &Context<Self>) -> Vec<SearchResult> {
        let query = self.workspace_bar.query.trim().to_lowercase();
        if query.is_empty() {
            return Vec::new();
        }
        let mut results: Vec<_> = self
            .global_search_entries(cx)
            .into_iter()
            .filter(|item| {
                let haystack =
                    format!("{} {} {}", item.label, item.category, item.keywords).to_lowercase();
                query.split_whitespace().all(|word| haystack.contains(word))
            })
            .collect();
        results.sort_by_key(|item| !item.label.to_lowercase().starts_with(&query));
        results.truncate(8);
        results
    }

    fn visit_search_result(&mut self, location: Location, cx: &mut Context<Self>) {
        self.workspace_bar.visit(location.clone());
        self.restore_workspace_location(location, cx);
        self.save_current_workspace();
    }

    fn submit_workspace_search(&mut self, cx: &mut Context<Self>) {
        if !self.workspace_bar.search_open {
            return;
        }
        if let Some(result) = self
            .search_results(cx)
            .into_iter()
            .nth(self.workspace_bar.selected_result)
        {
            self.visit_search_result(result.location, cx);
        }
    }

    fn move_search_selection(&mut self, direction: i32, cx: &mut Context<Self>) {
        let count = self.search_results(cx).len();
        if count > 0 {
            self.workspace_bar.search_open = true;
            self.workspace_bar.selected_result = (self.workspace_bar.selected_result as i32
                + direction)
                .rem_euclid(count as i32) as usize;
            cx.notify();
        }
    }

    pub(crate) fn workspace_bar_view(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let light = self.preferences.light_theme();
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
        let surface = rgb(if light {
            crate::design::LIGHT_WORKSPACE
        } else {
            crate::design::COLOR_WORKSPACE
        });
        let selected = rgb(if light { 0xffffff } else { COLOR_SELECTED });
        let hover = rgb(if light {
            crate::design::LIGHT_BORDER
        } else {
            COLOR_HOVER
        });
        let can_back = self.workspace_bar.tabs[self.workspace_bar.active].position > 0;
        let tab = &self.workspace_bar.tabs[self.workspace_bar.active];
        let can_forward = tab.position + 1 < tab.history.len();
        let mut tabs = div()
            .id("workspace-tab-strip")
            .flex()
            .items_center()
            .min_w_0()
            .flex_1()
            .overflow_x_scroll();
        for (index, tab) in self.workspace_bar.tabs.iter().enumerate() {
            let active = index == self.workspace_bar.active;
            let show_close = active && self.workspace_bar.tabs.len() > 1;
            let label = self.workspace_label(tab.current(), cx);
            let tab_element = div()
                .id(("workspace-tab", index))
                .h(px(CHROME_CONTROL_SIZE))
                .w(px(TAB_WIDTH))
                .flex_shrink_0()
                .min_w_0()
                .relative()
                .flex()
                .items_center()
                .gap(px(4.0))
                .pl(px(8.0))
                .pr(px(8.0))
                .rounded(px(CHROME_CORNER_RADIUS))
                .bg(if active { selected } else { surface })
                .hover(|style| style.bg(hover))
                .cursor_pointer()
                .text_size(px(12.0))
                .text_color(if active { text } else { muted })
                .on_click(cx.listener(move |this, _, _, cx| this.switch_workspace_tab(index, cx)))
                .child(
                    svg()
                        .data(workspace_tab_icon(tab.current()))
                        .size(px(CHROME_ICON_SIZE))
                        .flex_shrink_0()
                        .text_color(if active { text } else { muted }),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .pr(px(if show_close { 14.0 } else { 0.0 }))
                        .child(
                            div()
                                .w_full()
                                .min_w_0()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .overflow_fade(gpui::Edges {
                                    right: px(if show_close { 18.0 } else { 8.0 }).into(),
                                    ..Default::default()
                                })
                                .child(label),
                        ),
                )
                .when(show_close, |row| {
                    row.child(
                        div()
                            .id(("close-workspace-tab", index))
                            .absolute()
                            .right(px(4.0))
                            .top_0()
                            .h_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(20.0))
                            .cursor_pointer()
                            .aria_label("Close tab")
                            .child(
                                svg()
                                    .data(include_bytes!("../../../assets/icons/close.svg"))
                                    .size(px(14.0))
                                    .text_color(text),
                            )
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.close_workspace_tab(index, cx)
                            })),
                    )
                });
            let tab_slot = if self.workspace_bar.closing == Some(index) {
                let width = TAB_WIDTH + TAB_SPACING;
                div()
                    .id(("closing-tab-slot", index))
                    .relative()
                    .h(px(CHROME_CONTROL_SIZE))
                    .overflow_hidden()
                    .flex_shrink_0()
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .right_0()
                            .w(px(TAB_WIDTH))
                            .child(tab_element),
                    )
                    .with_animation(
                        ("close-tab-animation", index),
                        Animation::new(TAB_TRANSITION_DURATION),
                        move |slot, progress| {
                            let eased = 1.0 - (1.0 - progress).powi(3);
                            slot.w(px(width * (1.0 - eased)))
                        },
                    )
                    .into_any_element()
            } else if tab.opening {
                div()
                    .id(("opening-tab-slot", index))
                    .relative()
                    .h(px(CHROME_CONTROL_SIZE))
                    .overflow_hidden()
                    .flex_shrink_0()
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .right_0()
                            .w(px(TAB_WIDTH + TAB_SPACING))
                            .flex()
                            .justify_end()
                            .pr(px(TAB_SPACING))
                            .child(tab_element),
                    )
                    .with_animation(
                        ("open-tab-animation", index),
                        Animation::new(TAB_TRANSITION_DURATION),
                        move |slot, progress| {
                            let eased = 1.0 - (1.0 - progress).powi(3);
                            slot.w(px((TAB_WIDTH + TAB_SPACING) * eased))
                        },
                    )
                    .into_any_element()
            } else {
                div()
                    .id(("tab-slot", index))
                    .relative()
                    .flex()
                    .flex_shrink_0()
                    .pr(px(TAB_SPACING))
                    .child(tab_element)
                    .into_any_element()
            };
            tabs = tabs.child(tab_slot);
        }
        div()
            .id("workspace-browser-bar")
            .h(px(BAR_HEIGHT))
            .flex_shrink_0()
            .flex()
            .flex_col()
            .bg(surface)
            .child({
                let (search_left, search_width) = search_bounds(window);
                let drag_left = crate::design::RAIL_WIDTH
                    * crate::preferences::LAYOUT_SCALES[self.preferences.scale.min(4)]
                    + CHROME_CONTROL_SIZE * 2.0
                    + 24.0;
                div()
                    .relative()
                    .h(px(TOOL_ROW))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .absolute()
                            .left(px(drag_left))
                            .w(px((search_left - drag_left).max(0.0)))
                            .h_full()
                            .on_mouse_down(
                                gpui::MouseButton::Left,
                                cx.listener(|_, _, window, _| window.start_window_move()),
                            ),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(px(search_left + search_width + CHROME_CONTROL_SIZE + 12.0))
                            .right(px(252.0))
                            .h_full()
                            .on_mouse_down(
                                gpui::MouseButton::Left,
                                cx.listener(|_, _, window, _| window.start_window_move()),
                            ),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(px((crate::design::RAIL_WIDTH
                                * crate::preferences::LAYOUT_SCALES
                                    [self.preferences.scale.min(4)]
                                - CHROME_CONTROL_SIZE)
                                / 2.0))
                            .flex()
                            .items_center()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .id("application-brand")
                                    .size(px(CHROME_CONTROL_SIZE))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .aria_label("Flowspire")
                                    .child(
                                        svg()
                                            .data(include_bytes!(
                                                "../../../assets/flowspire-mark.svg"
                                            ))
                                            .size(px(CHROME_ICON_SIZE))
                                            .text_color(muted),
                                    ),
                            )
                            .child(
                                div()
                                    .id("workspace-sidebar-toggle")
                                    .size(px(CHROME_CONTROL_SIZE))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(px(CHROME_CORNER_RADIUS))
                                    .hover(|style| style.bg(hover))
                                    .cursor_pointer()
                                    .aria_label(if self.navigation.context_panel_visible {
                                        "Hide context sidebar"
                                    } else {
                                        "Show context sidebar"
                                    })
                                    .child(
                                        svg()
                                            .data(include_bytes!(
                                                "../../../assets/icons/panel-left.svg"
                                            ))
                                            .size(px(CHROME_ICON_SIZE))
                                            .text_color(muted),
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.navigation.context_panel_visible =
                                            !this.navigation.context_panel_visible;
                                        cx.notify();
                                    })),
                            )
                            .child(history_button(
                                "back",
                                include_bytes!("../../../assets/icons/arrow-left.svg"),
                                can_back,
                                muted,
                                hover,
                                cx,
                            ))
                            .child(history_button(
                                "forward",
                                include_bytes!("../../../assets/icons/arrow-right.svg"),
                                can_forward,
                                muted,
                                hover,
                                cx,
                            )),
                    )
                    .child(
                        div()
                            .id("global-search-field")
                            .absolute()
                            .left(px(search_left))
                            .top(px((TOOL_ROW - CHROME_CONTROL_SIZE) / 2.0))
                            .w(px(search_width))
                            .h(px(CHROME_CONTROL_SIZE))
                            .px(px(8.0))
                            .flex()
                            .items_center()
                            .gap(px(4.0))
                            .rounded(px(CHROME_CORNER_RADIUS))
                            .overflow_hidden()
                            .bg(if light {
                                rgb(crate::design::LIGHT_SELECTED)
                            } else {
                                rgb(crate::design::COLOR_HOVER)
                            })
                            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, _, cx| {
                                match event.keystroke.key.to_lowercase().as_str() {
                                    "down" => this.move_search_selection(1, cx),
                                    "up" => this.move_search_selection(-1, cx),
                                    "escape" if this.workspace_bar.search_open => {
                                        this.workspace_bar.search_open = false;
                                        cx.notify();
                                    }
                                    _ => return,
                                }
                                cx.stop_propagation();
                            }))
                            .child(
                                svg()
                                    .data(include_bytes!("../../../assets/icons/search.svg"))
                                    .size(px(CHROME_ICON_SIZE))
                                    .flex_shrink_0()
                                    .text_color(muted),
                            )
                            .child(
                                Input::new(&self.workspace_bar.input)
                                    .appearance(false)
                                    .bordered(false)
                                    .px_0()
                                    .py_0()
                                    .flex_1()
                                    .min_w_0()
                                    .text_size(px(12.0))
                                    .text_color(text)
                                    .aria_label("Global search"),
                            ),
                    )
                    .child(
                        div()
                            .id("new-workspace-tab")
                            .absolute()
                            .left(px(search_left + search_width + 4.0))
                            .top(px((TOOL_ROW - CHROME_CONTROL_SIZE) / 2.0))
                            .size(px(CHROME_CONTROL_SIZE))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(CHROME_CORNER_RADIUS))
                            .hover(|style| style.bg(hover))
                            .cursor_pointer()
                            .aria_label("New tab")
                            .child(
                                svg()
                                    .data(include_bytes!("../../../assets/icons/add.svg"))
                                    .size(px(CHROME_ICON_SIZE))
                                    .text_color(muted),
                            )
                            .on_click(cx.listener(|this, _, _, cx| this.new_workspace_tab(cx))),
                    )
                    .child(self.workspace_switcher_button(cx))
            })
            .child(
                div()
                    .h(px(TAB_ROW))
                    .px(px(10.0))
                    .relative()
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .child(div().absolute().size_full().on_mouse_down(
                        gpui::MouseButton::Left,
                        cx.listener(|_, _, window, _| window.start_window_move()),
                    ))
                    .child(tabs),
            )
    }

    pub(crate) fn workspace_search_menu(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement> {
        if !self.workspace_bar.search_open || self.workspace_bar.query.trim().is_empty() {
            return None;
        }
        let results = self.search_results(cx);
        let light = self.preferences.light_theme();
        let (search_left, search_width) = search_bounds(window);
        let mut menu = div()
            .id("workspace-search-results")
            .absolute()
            .top(px(crate::design::WINDOW_FRAME_INSET + TOOL_ROW - 1.0))
            .left(px(crate::design::WINDOW_FRAME_INSET + search_left))
            .w(px(search_width))
            .p(px(6.0))
            .flex()
            .flex_col()
            .gap(px(3.0))
            .rounded(px(9.0))
            .border_1()
            .border_color(rgb(COLOR_BORDER))
            .bg(rgb(if light {
                0xffffff
            } else {
                crate::design::COLOR_CARD
            }))
            .text_color(rgb(if light {
                crate::design::LIGHT_TEXT
            } else {
                COLOR_TEXT
            }))
            .occlude();
        menu = menu.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .px(px(8.0))
                        .text_size(px(11.0))
                        .text_color(rgb(if light {
                            crate::design::LIGHT_TEXT_MUTED
                        } else {
                            COLOR_TEXT_MUTED
                        }))
                        .child("Global search"),
                )
                .child(
                    div()
                        .id("dismiss-workspace-search")
                        .px(px(8.0))
                        .py(px(3.0))
                        .cursor_pointer()
                        .aria_label("Dismiss search results")
                        .child("×")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.workspace_bar.search_open = false;
                            cx.notify();
                        })),
                ),
        );
        if results.is_empty() {
            menu = menu.child(div().p(px(8.0)).child("No results found"));
        }
        for (index, result) in results.into_iter().enumerate() {
            let selected = index == self.workspace_bar.selected_result;
            let location = result.location;
            menu = menu.child(
                div()
                    .id(("workspace-result", index))
                    .px(px(10.0))
                    .py(px(7.0))
                    .rounded(px(6.0))
                    .when(selected, |row| {
                        row.bg(rgb(if light {
                            crate::design::LIGHT_WORKSPACE
                        } else {
                            COLOR_HOVER
                        }))
                    })
                    .hover(|style| {
                        style.bg(rgb(if light {
                            crate::design::LIGHT_WORKSPACE
                        } else {
                            COLOR_HOVER
                        }))
                    })
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_size(px(13.0))
                    .child(result.label)
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(if light {
                                crate::design::LIGHT_TEXT_MUTED
                            } else {
                                COLOR_TEXT_MUTED
                            }))
                            .child(result.category),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.visit_search_result(location.clone(), cx)
                    })),
            );
        }
        Some(menu)
    }
}

fn workspace_tab_icon(location: &Location) -> &'static [u8] {
    if location.primary == 1 {
        include_bytes!("../../../assets/icons/settings.svg")
    } else {
        include_bytes!("../../../assets/icons/extensions.svg")
    }
}

fn history_button(
    direction: &'static str,
    icon: &'static [u8],
    enabled: bool,
    color: gpui::Rgba,
    hover: gpui::Rgba,
    cx: &mut Context<MainWindow>,
) -> impl IntoElement {
    div()
        .id(format!("workspace-history-{direction}"))
        .size(px(CHROME_CONTROL_SIZE))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(CHROME_CORNER_RADIUS))
        .text_color(color)
        .opacity(if enabled { 1.0 } else { 0.4 })
        .when(enabled, |style| {
            style
                .cursor_pointer()
                .hover(|style| style.bg(hover))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.move_workspace_history(direction == "forward", cx)
                }))
        })
        .aria_label(if direction == "forward" {
            "Forward"
        } else {
            "Back"
        })
        .child(
            svg()
                .data(icon)
                .size(px(CHROME_ICON_SIZE))
                .text_color(color),
        )
}

fn search_bounds(window: &Window) -> (f32, f32) {
    let width =
        (window.viewport_size().width.as_f32() - 2.0 * crate::design::WINDOW_FRAME_INSET).max(0.0);
    // Keep the field centered while leaving room for the controls on both sides.
    let search_width = (width - 568.0).clamp(120.0, 488.0);
    let left = (width - search_width) / 2.0;
    (left, search_width)
}
