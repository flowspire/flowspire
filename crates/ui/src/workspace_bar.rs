//! Workspace tabs, destination history, and search.

use gpui::prelude::*;
use gpui::{div, px, rgb, svg, Animation, AnimationExt, Context, Entity, IntoElement, Window};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use std::{cell::Cell, rc::Rc, time::Duration};

use crate::design::{COLOR_BORDER, COLOR_HOVER, COLOR_SELECTED, COLOR_TEXT, COLOR_TEXT_MUTED};
use crate::window::MainWindow;

pub(crate) const BAR_HEIGHT: f32 = 70.0;
const TOOL_ROW: f32 = 38.0;
const TAB_TRANSITION_DURATION: Duration = Duration::from_millis(150);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Location {
    pub(crate) primary: usize,
    pub(crate) secondary: usize,
    pub(crate) local_manager: bool,
    pub(crate) extension: Option<String>,
    pub(crate) settings: Option<(String, String)>,
}

struct Tab {
    history: Vec<Location>,
    position: usize,
    width: Rc<Cell<f32>>,
    opening: bool,
}

impl Tab {
    fn new(location: Location) -> Self {
        Self {
            history: vec![location],
            position: 0,
            width: Rc::new(Cell::new(0.0)),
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
    _subscription: gpui::Subscription,
}

impl WorkspaceBar {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<MainWindow>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Search workspace"));
        let subscription = cx.subscribe(
            &input,
            |this: &mut MainWindow, input, event: &InputEvent, cx| match event {
                InputEvent::Change => {
                    this.workspace_bar.query = input.read(cx).value().to_string();
                    this.workspace_bar.search_open = true;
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
            _subscription: subscription,
        }
    }

    pub(crate) fn visit(&mut self, location: Location) {
        self.tabs[self.active].visit(location);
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

    fn restore_workspace_location(&mut self, location: Location, cx: &mut Context<Self>) {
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
    }

    fn switch_workspace_tab(&mut self, index: usize, cx: &mut Context<Self>) {
        if index >= self.workspace_bar.tabs.len() {
            return;
        }
        self.workspace_bar.active = index;
        let location = self.workspace_bar.tabs[index].current().clone();
        self.restore_workspace_location(location, cx);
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
        // The first visible frame uses a fallback until the tab is laid out.
        tab.width.set(120.0);
        let width = tab.width.clone();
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
                        .find(|tab| Rc::ptr_eq(&tab.width, &width))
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

    fn workspace_destinations(&self, cx: &Context<Self>) -> Vec<(String, Location)> {
        let mut items = vec![
            ("Marketplace".into(), Location::default()),
            (
                "Local contributions".into(),
                Location {
                    local_manager: true,
                    ..Location::default()
                },
            ),
            (
                "Settings".into(),
                Location {
                    primary: 1,
                    ..Location::default()
                },
            ),
        ];
        for (index, item) in self
            .extensions_page
            .read(cx)
            .installed_summaries()
            .iter()
            .enumerate()
        {
            items.push((
                item.name.clone(),
                Location {
                    secondary: index + 1,
                    extension: Some(item.id.clone()),
                    ..Location::default()
                },
            ));
        }
        for (index, (_, item)) in self.contributions.navigation().iter().enumerate() {
            items.push((
                item.label.clone(),
                Location {
                    primary: index + 2,
                    ..Location::default()
                },
            ));
        }
        items
    }

    fn workspace_label(&self, location: &Location, cx: &Context<Self>) -> String {
        if let Some(id) = &location.extension {
            if let Some(item) = self
                .extensions_page
                .read(cx)
                .installed_summaries()
                .iter()
                .find(|item| &item.id == id)
            {
                return item.name.clone();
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

    fn search_results(&self, cx: &Context<Self>) -> Vec<(String, Location)> {
        let query = self.workspace_bar.query.trim().to_lowercase();
        if query.is_empty() {
            return Vec::new();
        }
        self.workspace_destinations(cx)
            .into_iter()
            .filter(|(label, _)| label.to_lowercase().contains(&query))
            .take(8)
            .collect()
    }

    fn visit_search_result(&mut self, location: Location, cx: &mut Context<Self>) {
        self.workspace_bar.visit(location.clone());
        self.restore_workspace_location(location, cx);
    }

    fn submit_workspace_search(&mut self, cx: &mut Context<Self>) {
        if let Some((_, location)) = self.search_results(cx).into_iter().next() {
            self.visit_search_result(location, cx);
        }
    }

    pub(crate) fn workspace_bar_view(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let light = self.preferences.light_theme();
        let text = rgb(if light { 0x242428 } else { COLOR_TEXT });
        let muted = rgb(if light { 0x68686e } else { COLOR_TEXT_MUTED });
        let surface = rgb(if light { 0xe9e9ee } else { 0x171719 });
        let selected = rgb(if light { 0xffffff } else { COLOR_SELECTED });
        let hover = rgb(if light { 0xdcdce2 } else { COLOR_HOVER });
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
            let fade_title = show_close && label.chars().count() > 16;
            let measured_width = tab.width.clone();
            let tab_element = div()
                .id(("workspace-tab", index))
                .on_prepaint(move |layout, _, _| {
                    measured_width.set(f32::from(layout.bounds.size.width) + 4.0)
                })
                .h(px(24.0))
                .flex_shrink_0()
                .min_w_0()
                .max_w(px(180.0))
                .when(self.workspace_bar.closing == Some(index), |tab| {
                    tab.w_full()
                })
                .relative()
                .flex()
                .items_center()
                .gap(px(5.0))
                .pl(px(6.0))
                .pr(px(8.0))
                .rounded(px(7.0))
                .bg(if active { selected } else { surface })
                .hover(|style| style.bg(hover))
                .cursor_pointer()
                .text_size(px(12.0))
                .text_color(if active { text } else { muted })
                .on_click(cx.listener(move |this, _, _, cx| this.switch_workspace_tab(index, cx)))
                .child(
                    svg()
                        .data(workspace_tab_icon(tab.current()))
                        .size(px(14.0))
                        .flex_shrink_0()
                        .text_color(if active { text } else { muted }),
                )
                .child(
                    div().min_w_0().pr(px(14.0)).child(
                        div()
                            .min_w_0()
                            .whitespace_nowrap()
                            .when(fade_title, |title| {
                                title.overflow_hidden().overflow_fade(gpui::Edges {
                                    right: px(18.0).into(),
                                    ..Default::default()
                                })
                            })
                            .when(!fade_title, |title| title.text_ellipsis())
                            .child(label),
                    ),
                )
                .when(show_close, |row| {
                    row.child(
                        div()
                            .id(("close-workspace-tab", index))
                            .absolute()
                            .right(px(6.0))
                            .top_0()
                            .h_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(14.0))
                            .cursor_pointer()
                            .aria_label("Close tab")
                            .child("×")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.close_workspace_tab(index, cx)
                            })),
                    )
                });
            let tab_slot = if self.workspace_bar.closing == Some(index) {
                let width = tab.width.get().max(4.0);
                div()
                    .id(("closing-tab-slot", index))
                    .relative()
                    .h(px(24.0))
                    .overflow_hidden()
                    .flex_shrink_0()
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .right_0()
                            .w(px((width - 4.0).max(0.0)))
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
                let width = tab.width.clone();
                div()
                    .id(("opening-tab-slot", index))
                    .relative()
                    .h(px(24.0))
                    .overflow_hidden()
                    .flex_shrink_0()
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .right_0()
                            .w(px(184.0))
                            .flex()
                            .justify_end()
                            .pr(px(4.0))
                            .child(tab_element),
                    )
                    .with_animation(
                        ("open-tab-animation", index),
                        Animation::new(TAB_TRANSITION_DURATION),
                        move |slot, progress| {
                            let eased = 1.0 - (1.0 - progress).powi(3);
                            slot.w(px(width.get() * eased))
                        },
                    )
                    .into_any_element()
            } else {
                div()
                    .id(("tab-slot", index))
                    .relative()
                    .flex()
                    .flex_shrink_0()
                    .pr(px(4.0))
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
                div()
                    .relative()
                    .h(px(TOOL_ROW))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .absolute()
                            .left(px(search_left + search_width + 8.0))
                            .right(px(112.0))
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
                                - 28.0)
                                / 2.0))
                            .flex()
                            .items_center()
                            .gap(px(5.0))
                            .child(
                                div()
                                    .id("application-brand")
                                    .size(px(28.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .aria_label("Flowspire")
                                    .child(
                                        svg()
                                            .data(include_bytes!(
                                                "../../../assets/flowspire-mark.svg"
                                            ))
                                            .size(px(16.0))
                                            .text_color(muted),
                                    ),
                            )
                            .child(
                                div()
                                    .id("workspace-sidebar-toggle")
                                    .size(px(28.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(px(7.0))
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
                                            .size(px(16.0))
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
                            .w(px(search_width))
                            .h(px(28.0))
                            .px(px(9.0))
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .rounded(px(8.0))
                            .bg(if light { rgb(0xffffff) } else { rgb(0x303136) })
                            .child(
                                svg()
                                    .data(include_bytes!("../../../assets/icons/search.svg"))
                                    .size(px(15.0))
                                    .text_color(muted),
                            )
                            .child(
                                Input::new(&self.workspace_bar.input)
                                    .bordered(false)
                                    .bg(if light { rgb(0xffffff) } else { rgb(0x303136) })
                                    .flex_1()
                                    .min_w_0()
                                    .text_size(px(12.0))
                                    .text_color(text)
                                    .aria_label("Search workspace"),
                            ),
                    )
            })
            .child(
                div()
                    .h(px(32.0))
                    .px(px(10.0))
                    .flex()
                    .items_center()
                    .gap(px(5.0))
                    .child(tabs)
                    .child(
                        div()
                            .id("new-workspace-tab")
                            .w(px(28.0))
                            .h(px(28.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(7.0))
                            .text_color(muted)
                            .hover(|style| style.bg(hover))
                            .cursor_pointer()
                            .aria_label("New tab")
                            .child("+")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.new_workspace_tab(cx);
                            })),
                    ),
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
            .w(px(search_width.min(380.0)))
            .p(px(6.0))
            .flex()
            .flex_col()
            .gap(px(3.0))
            .rounded(px(9.0))
            .border_1()
            .border_color(rgb(COLOR_BORDER))
            .bg(rgb(if light { 0xffffff } else { 0x29292c }))
            .text_color(rgb(if light { 0x242428 } else { COLOR_TEXT }))
            .occlude();
        menu = menu.child(
            div().flex().justify_end().child(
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
            menu = menu.child(div().p(px(8.0)).child("No matching destinations"));
        }
        for (index, (label, location)) in results.into_iter().enumerate() {
            menu = menu.child(
                div()
                    .id(("workspace-result", index))
                    .px(px(10.0))
                    .py(px(7.0))
                    .rounded(px(6.0))
                    .hover(|style| style.bg(rgb(if light { 0xe9e9ee } else { COLOR_HOVER })))
                    .cursor_pointer()
                    .text_size(px(13.0))
                    .child(label)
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
        .size(px(28.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(7.0))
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
        .child(svg().data(icon).size(px(17.0)).text_color(color))
}

fn search_bounds(window: &Window) -> (f32, f32) {
    let width =
        (window.viewport_size().width.as_f32() - 2.0 * crate::design::WINDOW_FRAME_INSET).max(0.0);
    let search_width = (width - 340.0).clamp(120.0, 520.0);
    ((width - search_width) / 2.0, search_width)
}
