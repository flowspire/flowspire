//! Named workspaces and their saved tab histories.

use std::{
    fs,
    path::PathBuf,
    time::{Duration, Instant},
};

use gpui::prelude::*;
use gpui::{div, px, rgb, rgba, svg, AnyElement, Context, Entity, IntoElement, Window};
use gpui_kit::base::StyledExt;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::scroll::ScrollableElement;
use serde::{Deserialize, Serialize};

use crate::design::{
    CHROME_CONTROL_SIZE, CHROME_CORNER_RADIUS, COLOR_BORDER, COLOR_HOVER, COLOR_TEXT,
    COLOR_TEXT_MUTED, WINDOW_FRAME_INSET, WORKSPACE_TITLEBAR_HEIGHT,
};
use crate::window::MainWindow;
use crate::workspace_bar::WorkspaceSnapshot;

#[derive(Clone, Serialize, Deserialize)]
struct Workspace {
    id: u64,
    name: String,
    #[serde(default)]
    icon: WorkspaceIcon,
    #[serde(default)]
    snapshot: WorkspaceSnapshot,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
enum WorkspaceIcon {
    #[default]
    Apps,
    Folder,
    Briefcase,
    Person,
    Home,
    Star,
}

impl WorkspaceIcon {
    const ALL: [Self; 6] = [
        Self::Apps,
        Self::Folder,
        Self::Briefcase,
        Self::Person,
        Self::Home,
        Self::Star,
    ];

    fn asset(self) -> &'static [u8] {
        match self {
            Self::Apps => include_bytes!("../../../assets/icons/workspace-apps.svg"),
            Self::Folder => include_bytes!("../../../assets/icons/workspace-folder.svg"),
            Self::Briefcase => include_bytes!("../../../assets/icons/workspace-briefcase.svg"),
            Self::Person => include_bytes!("../../../assets/icons/workspace-person.svg"),
            Self::Home => include_bytes!("../../../assets/icons/workspace-home.svg"),
            Self::Star => include_bytes!("../../../assets/icons/workspace-star.svg"),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Apps => "Apps",
            Self::Folder => "Folder",
            Self::Briefcase => "Briefcase",
            Self::Person => "Person",
            Self::Home => "Home",
            Self::Star => "Star",
        }
    }
}

#[derive(Serialize, Deserialize)]
struct WorkspaceStore {
    // Most recently used first, with the current workspace at the front.
    workspaces: Vec<Workspace>,
}

impl Default for WorkspaceStore {
    fn default() -> Self {
        Self {
            workspaces: vec![Workspace {
                id: 1,
                name: "Workspace".into(),
                icon: WorkspaceIcon::default(),
                snapshot: WorkspaceSnapshot::default(),
            }],
        }
    }
}

impl WorkspaceStore {
    fn path() -> PathBuf {
        crate::preferences::path().with_file_name("workspaces.json")
    }

    fn load() -> (Self, Option<String>) {
        let text = match fs::read_to_string(Self::path()) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return (Self::default(), None)
            }
            Err(error) => {
                return (
                    Self::default(),
                    Some(format!("Could not read workspaces: {error}")),
                )
            }
        };
        match serde_json::from_str::<Self>(&text) {
            Ok(store) if !store.workspaces.is_empty() => (store, None),
            _ => (
                Self::default(),
                Some("Could not read saved workspaces.".into()),
            ),
        }
    }

    fn save(&self) -> anyhow::Result<()> {
        let path = Self::path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, serde_json::to_string_pretty(self)?)?;
        Ok(())
    }

    fn validate_name(&self, name: &str, editing: Option<u64>) -> Result<(), String> {
        if name.is_empty() || name.chars().count() > 40 {
            return Err("Enter a name between 1 and 40 characters.".into());
        }
        if self
            .workspaces
            .iter()
            .any(|w| Some(w.id) != editing && w.name.eq_ignore_ascii_case(name))
        {
            return Err("A workspace with that name already exists.".into());
        }
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Panel {
    Closed,
    Switcher,
    All,
    Edit(Option<u64>),
    Delete(u64),
}

#[derive(Clone, Copy, Debug)]
enum Action {
    Toggle,
    Select(u64),
    All,
    Edit(Option<u64>),
    DeletePrompt(u64),
    Delete(u64),
    Save,
    Close,
    Icon(WorkspaceIcon),
}

pub(crate) struct WorkspaceManager {
    store: WorkspaceStore,
    panel: Panel,
    name_input: Entity<InputState>,
    error: Option<String>,
    load_error: Option<String>,
    selected_icon: WorkspaceIcon,
    caret_progress: f32,
    caret_generation: u64,
    close_after_animation: bool,
}

impl WorkspaceManager {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<MainWindow>) -> Self {
        let (store, error) = WorkspaceStore::load();
        Self {
            store,
            load_error: error.clone(),
            error,
            panel: Panel::Closed,
            selected_icon: WorkspaceIcon::default(),
            caret_progress: 0.0,
            caret_generation: 0,
            close_after_animation: false,
            name_input: cx.new(|cx| InputState::new(window, cx).placeholder("Workspace name")),
        }
    }

    pub(crate) fn initial_snapshot(&self) -> WorkspaceSnapshot {
        self.store.workspaces[0].snapshot.clone()
    }

    fn persist(&mut self) {
        if self.load_error.is_some() {
            self.error = self.load_error.clone();
            return;
        }
        self.error = self
            .store
            .save()
            .err()
            .map(|error| format!("Could not save workspaces: {error}"));
    }
}

impl MainWindow {
    fn workspace_action(&mut self, action: Action, window: &mut Window, cx: &mut Context<Self>) {
        match action {
            Action::Toggle => {
                if self.workspaces.panel == Panel::Switcher {
                    self.workspaces.close_after_animation = true;
                } else {
                    self.workspaces.close_after_animation = false;
                    self.workspaces.panel = Panel::Switcher;
                }
            }
            Action::Select(id) => self.select_workspace(id, cx),
            Action::All => self.workspaces.panel = Panel::All,
            Action::Edit(id) => self.edit_workspace(id, window, cx),
            Action::DeletePrompt(id) => {
                self.workspaces.panel = Panel::Delete(id);
                self.workspaces.error = None;
            }
            Action::Delete(id) => self.delete_workspace(id, cx),
            Action::Save => self.save_workspace_name(cx),
            Action::Close => {
                self.workspaces.close_after_animation = false;
                self.workspaces.panel = Panel::Closed;
            }
            Action::Icon(icon) => self.workspaces.selected_icon = icon,
        }
        self.animate_workspace_caret(cx);
        cx.notify();
    }

    fn animate_workspace_caret(&mut self, cx: &mut Context<Self>) {
        let target =
            if self.workspaces.panel == Panel::Switcher && !self.workspaces.close_after_animation {
                1.0
            } else {
                0.0
            };
        let start = self.workspaces.caret_progress;
        self.workspaces.caret_generation += 1;
        let generation = self.workspaces.caret_generation;
        if cx.reduce_motion() || (target - start).abs() < 0.001 {
            self.workspaces.caret_progress = target;
            if target == 0.0 && self.workspaces.close_after_animation {
                self.workspaces.panel = Panel::Closed;
                self.workspaces.close_after_animation = false;
            }
            return;
        }
        cx.spawn(async move |this, cx| {
            let started = Instant::now();
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(12))
                    .await;
                let progress = (started.elapsed().as_secs_f32() / 0.14).min(1.0);
                let eased = progress * progress * (3.0 - 2.0 * progress);
                let done = this
                    .update(cx, |this, cx| {
                        if this.workspaces.caret_generation != generation {
                            return true;
                        }
                        this.workspaces.caret_progress = start + (target - start) * eased;
                        if progress >= 1.0 && target == 0.0 && this.workspaces.close_after_animation
                        {
                            this.workspaces.panel = Panel::Closed;
                            this.workspaces.close_after_animation = false;
                        }
                        cx.notify();
                        progress >= 1.0
                    })
                    .unwrap_or(true);
                if done {
                    break;
                }
            }
        })
        .detach();
    }

    pub(crate) fn save_current_workspace(&mut self) {
        self.workspaces.store.workspaces[0].snapshot = self.workspace_bar.snapshot();
        self.workspaces.persist();
    }

    fn select_workspace(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(index) = self
            .workspaces
            .store
            .workspaces
            .iter()
            .position(|w| w.id == id)
        else {
            return;
        };
        self.save_current_workspace();
        let workspace = self.workspaces.store.workspaces.remove(index);
        let snapshot = workspace.snapshot.clone();
        self.workspaces.store.workspaces.insert(0, workspace);
        self.workspaces.panel = Panel::Closed;
        let location = self.workspace_bar.restore(&snapshot);
        self.restore_workspace_location(location, cx);
        self.save_current_workspace();
    }

    fn edit_workspace(&mut self, id: Option<u64>, window: &mut Window, cx: &mut Context<Self>) {
        let name = id
            .and_then(|id| self.workspaces.store.workspaces.iter().find(|w| w.id == id))
            .map_or_else(String::new, |w| w.name.clone());
        self.workspaces.panel = Panel::Edit(id);
        self.workspaces.selected_icon = id
            .and_then(|id| self.workspaces.store.workspaces.iter().find(|w| w.id == id))
            .map_or_else(WorkspaceIcon::default, |w| w.icon);
        self.workspaces.error = None;
        self.workspaces.name_input.update(cx, |input, cx| {
            input.set_value(name, window, cx);
            input.focus(window, cx);
        });
        cx.notify();
    }

    fn save_workspace_name(&mut self, cx: &mut Context<Self>) {
        let Panel::Edit(id) = self.workspaces.panel else {
            return;
        };
        let name = self
            .workspaces
            .name_input
            .read(cx)
            .value()
            .trim()
            .to_owned();
        if let Err(error) = self.workspaces.store.validate_name(&name, id) {
            self.workspaces.error = Some(error);
            cx.notify();
            return;
        }
        if let Some(id) = id {
            if let Some(workspace) = self
                .workspaces
                .store
                .workspaces
                .iter_mut()
                .find(|w| w.id == id)
            {
                workspace.name = name;
                workspace.icon = self.workspaces.selected_icon;
            }
            self.workspaces.panel = Panel::All;
            self.save_current_workspace();
        } else {
            let id = self
                .workspaces
                .store
                .workspaces
                .iter()
                .map(|w| w.id)
                .max()
                .unwrap_or(0)
                + 1;
            self.workspaces.store.workspaces.push(Workspace {
                id,
                name,
                icon: self.workspaces.selected_icon,
                snapshot: WorkspaceSnapshot::default(),
            });
            self.select_workspace(id, cx);
        }
        cx.notify();
    }

    fn delete_workspace(&mut self, id: u64, cx: &mut Context<Self>) {
        if self.workspaces.store.workspaces.len() <= 1 {
            return;
        }
        let Some(index) = self
            .workspaces
            .store
            .workspaces
            .iter()
            .position(|w| w.id == id)
        else {
            return;
        };
        self.workspaces.store.workspaces.remove(index);
        self.workspaces.panel = Panel::All;
        if index == 0 {
            let snapshot = self.workspaces.initial_snapshot();
            let location = self.workspace_bar.restore(&snapshot);
            self.restore_workspace_location(location, cx);
        }
        self.save_current_workspace();
        cx.notify();
    }

    pub(crate) fn workspace_switcher_button(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let light = self.preferences.light_theme();
        let muted = rgb(if light {
            crate::design::LIGHT_TEXT_MUTED
        } else {
            COLOR_TEXT_MUTED
        });
        let open = self.workspaces.panel == Panel::Switcher;
        div()
            .id("workspace-switcher")
            .absolute()
            .right(px(104.0))
            .top(px((WORKSPACE_TITLEBAR_HEIGHT - CHROME_CONTROL_SIZE) / 2.0))
            .h(px(CHROME_CONTROL_SIZE))
            .w(px(128.0))
            .flex()
            .items_center()
            .gap(px(4.0))
            .px(px(8.0))
            .rounded(px(CHROME_CORNER_RADIUS))
            .text_size(px(12.0))
            .text_color(muted)
            .when(open, |button| {
                button.bg(rgb(if light {
                    crate::design::LIGHT_BORDER
                } else {
                    COLOR_HOVER
                }))
            })
            .hover(|style| {
                style.bg(rgb(if light {
                    crate::design::LIGHT_BORDER
                } else {
                    COLOR_HOVER
                }))
            })
            .cursor_pointer()
            .child(
                svg()
                    .data(self.workspaces.store.workspaces[0].icon.asset())
                    .size(px(16.0))
                    .flex_shrink_0()
                    .text_color(muted),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_ellipsis()
                    .child(self.workspaces.store.workspaces[0].name.clone()),
            )
            .child(
                svg()
                    .data(include_bytes!(
                        "../../../assets/icons/caret-down-filled.svg"
                    ))
                    .size(px(10.0))
                    .flex_shrink_0()
                    .text_color(muted)
                    .with_transformation(gpui::Transformation::rotate(gpui::radians(
                        std::f32::consts::PI * self.workspaces.caret_progress,
                    ))),
            )
            .on_click(
                cx.listener(|this, _, window, cx| {
                    this.workspace_action(Action::Toggle, window, cx)
                }),
            )
    }

    pub(crate) fn workspace_manager_view(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let panel = self.workspaces.panel;
        if panel == Panel::Closed {
            return None;
        }
        let light = self.preferences.light_theme();
        let foreground = rgb(if light {
            crate::design::LIGHT_TEXT
        } else {
            COLOR_TEXT
        });
        let muted = rgb(if light {
            crate::design::LIGHT_TEXT_MUTED
        } else {
            COLOR_TEXT_MUTED
        });
        let background = rgb(if light { 0xffffff } else { 0x29292c });
        let hover = rgb(if light {
            crate::design::LIGHT_WORKSPACE
        } else {
            COLOR_HOVER
        });
        let border = rgb(if light {
            crate::design::LIGHT_OUTLINE
        } else {
            COLOR_BORDER
        });
        let action = |label: String, action: Action, selected: bool| {
            let icon = match action {
                Action::Select(id) => self
                    .workspaces
                    .store
                    .workspaces
                    .iter()
                    .find(|workspace| workspace.id == id)
                    .map_or(WorkspaceIcon::Apps, |workspace| workspace.icon)
                    .asset(),
                Action::All => {
                    include_bytes!("../../../assets/icons/workspace-list.svg").as_slice()
                }
                Action::Edit(Some(_)) => {
                    include_bytes!("../../../assets/icons/workspace-edit.svg").as_slice()
                }
                Action::Edit(None) => include_bytes!("../../../assets/icons/add.svg").as_slice(),
                Action::DeletePrompt(_) | Action::Delete(_) => {
                    include_bytes!("../../../assets/icons/workspace-delete.svg").as_slice()
                }
                Action::Save => include_bytes!("../../../assets/icons/checkmark.svg").as_slice(),
                Action::Close => include_bytes!("../../../assets/icons/close.svg").as_slice(),
                _ => WorkspaceIcon::Apps.asset(),
            };
            let danger = matches!(action, Action::DeletePrompt(_) | Action::Delete(_));
            div()
                .id(format!("workspace-action-{action:?}"))
                .w_full()
                .h(px(30.0))
                .px(px(10.0))
                .flex()
                .items_center()
                .gap(px(8.0))
                .rounded(px(6.0))
                .text_size(px(13.0))
                .text_color(foreground)
                .when(selected, |row| row.bg(hover))
                .hover(|row| {
                    if danger {
                        row.bg(rgb(0xc42b1c)).text_color(rgb(0xffffff))
                    } else {
                        row.bg(hover)
                    }
                })
                .cursor_pointer()
                .child(
                    svg()
                        .data(icon)
                        .size(px(16.0))
                        .flex_shrink_0()
                        .text_color(muted),
                )
                .child(div().text_size(px(13.0)).child(label))
                .on_click(
                    cx.listener(move |this, _, window, cx| {
                        this.workspace_action(action, window, cx)
                    }),
                )
        };
        let divider = || div().w_full().h(px(1.0)).my(px(5.0)).bg(border);
        let card = || {
            div()
                .p(px(8.0))
                .flex()
                .flex_col()
                .gap(px(2.0))
                .rounded(px(10.0))
                .border_1()
                .border_color(border)
                .bg(background)
                .shadow_md()
        };
        let dismiss = div()
            .id("dismiss-workspace-panel")
            .absolute()
            .top(px(WINDOW_FRAME_INSET + WORKSPACE_TITLEBAR_HEIGHT))
            .left_0()
            .right_0()
            .bottom_0()
            .on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(|_, _, window, _| {
                    window.start_window_move();
                }),
            )
            .on_click(
                cx.listener(|this, _, window, cx| this.workspace_action(Action::Close, window, cx)),
            );
        if panel == Panel::Switcher {
            let progress = self.workspaces.caret_progress;
            let mut menu = card()
                .id("workspace-switcher-menu")
                .absolute()
                .top(px(
                    WINDOW_FRAME_INSET + WORKSPACE_TITLEBAR_HEIGHT - 8.0 * (1.0 - progress)
                ))
                .right(px(WINDOW_FRAME_INSET + 60.0))
                .w(px(216.0))
                .opacity(progress)
                .occlude();
            for (index, workspace) in self.workspaces.store.workspaces.iter().take(3).enumerate() {
                menu = menu.child(action(
                    workspace.name.clone(),
                    Action::Select(workspace.id),
                    index == 0,
                ));
            }
            menu =
                menu.child(divider())
                    .child(action("Manage Workspaces".into(), Action::All, false));
            if let Some(error) = &self.workspaces.error {
                menu = menu.child(div().px(px(10.0)).text_size(px(12.0)).child(error.clone()));
            }
            return Some(
                div()
                    .absolute()
                    .size_full()
                    .child(dismiss)
                    .child(menu)
                    .into_any_element(),
            );
        }
        let mut content = card()
            .id("workspace-manager-dialog")
            .w(px(820.0))
            .h(px(520.0))
            .occlude()
            .shadow_lg()
            .p(px(24.0))
            .gap(px(12.0))
            .justify_between()
            .text_color(foreground);
        let dialog_button =
            |label: &'static str, action: Action, primary: bool| {
                let danger = matches!(action, Action::Delete(_));
                div()
                    .id(format!("workspace-dialog-{action:?}"))
                    .h(px(34.0))
                    .px(px(14.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(border)
                    .text_size(px(13.0))
                    .text_color(foreground)
                    .when(primary, |button| {
                        button.bg(if light {
                            rgb(crate::design::LIGHT_WORKSPACE)
                        } else {
                            rgb(0x35363d)
                        })
                    })
                    .hover(|button| {
                        if danger {
                            button.bg(rgb(0xc42b1c)).text_color(rgb(0xffffff))
                        } else {
                            button.bg(hover)
                        }
                    })
                    .cursor_pointer()
                    .child(label)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.workspace_action(action, window, cx)
                    }))
            };
        let avatar = |icon: WorkspaceIcon, size: f32, icon_size: f32| {
            div()
                .size(px(size))
                .rounded(px(size / 2.0))
                .bg(if light {
                    rgb(crate::design::LIGHT_WORKSPACE)
                } else {
                    rgb(0x35363d)
                })
                .flex()
                .items_center()
                .justify_center()
                .child(
                    svg()
                        .data(icon.asset())
                        .size(px(icon_size))
                        .text_color(muted),
                )
        };
        let card_control = |id: u64, action: Action, icon: &'static [u8], label: &'static str| {
            div()
                .id(format!("workspace-card-{id}-{label}"))
                .size(px(26.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(6.0))
                .bg(if light {
                    rgb(crate::design::LIGHT_BORDER)
                } else {
                    rgb(crate::design::LIGHT_TEXT)
                })
                .cursor_pointer()
                .aria_label(label)
                .hover(|button| {
                    if matches!(action, Action::DeletePrompt(_)) {
                        button.bg(rgb(0xc42b1c))
                    } else {
                        button.bg(hover)
                    }
                })
                .child(svg().data(icon).size(px(14.0)).text_color(muted))
                .on_click(cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    this.workspace_action(action, window, cx);
                }))
        };
        match panel {
            Panel::All => {
                content = content.child(
                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            svg()
                                .data(include_bytes!("../../../assets/flowspire-mark.svg"))
                                .size(px(32.0))
                                .text_color(muted),
                        )
                        .child(
                            div()
                                .text_size(px(24.0))
                                .font_semibold()
                                .child("Workspaces"),
                        )
                        .child(
                            div()
                                .text_size(px(13.0))
                                .text_color(muted)
                                .text_center()
                                .child("Choose a workspace to open its saved tabs."),
                        ),
                );
                let mut cards = div()
                    .w_full()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scrollbar()
                    .flex()
                    .flex_wrap()
                    .justify_center()
                    .gap(px(12.0))
                    .pt(px(12.0));
                for workspace in &self.workspaces.store.workspaces {
                    let id = workspace.id;
                    cards = cards.child(
                        div()
                            .id(("workspace-card", id))
                            .relative()
                            .group("workspace-card")
                            .w(px(156.0))
                            .h(px(156.0))
                            .rounded(px(10.0))
                            .border_1()
                            .border_color(border)
                            .bg(hover)
                            .hover(|card| {
                                card.bg(if light {
                                    rgb(crate::design::LIGHT_BORDER)
                                } else {
                                    rgb(0x35363d)
                                })
                            })
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap(px(6.0))
                            .cursor_pointer()
                            .child(
                                div()
                                    .w_full()
                                    .px(px(8.0))
                                    .text_center()
                                    .text_ellipsis()
                                    .text_size(px(13.0))
                                    .child(workspace.name.clone()),
                            )
                            .child(avatar(workspace.icon, 56.0, 26.0))
                            .child(
                                div()
                                    .absolute()
                                    .top(px(6.0))
                                    .right(px(6.0))
                                    .flex()
                                    .items_center()
                                    .gap(px(4.0))
                                    .invisible()
                                    .group_hover("workspace-card", |style| style.visible())
                                    .child(card_control(
                                        id,
                                        Action::Edit(Some(id)),
                                        include_bytes!("../../../assets/icons/workspace-edit.svg"),
                                        "Edit",
                                    ))
                                    .child(card_control(
                                        id,
                                        Action::DeletePrompt(id),
                                        include_bytes!(
                                            "../../../assets/icons/workspace-delete.svg"
                                        ),
                                        "Delete",
                                    )),
                            )
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.workspace_action(Action::Select(id), window, cx)
                            })),
                    );
                }
                cards = cards.child(
                    div()
                        .id("add-workspace-card")
                        .w(px(156.0))
                        .h(px(156.0))
                        .rounded(px(10.0))
                        .border_1()
                        .border_color(border)
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(px(12.0))
                        .hover(|card| card.bg(hover))
                        .cursor_pointer()
                        .child(div().text_size(px(13.0)).child("Add workspace"))
                        .child(
                            div()
                                .size(px(56.0))
                                .rounded(px(28.0))
                                .bg(hover)
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    svg()
                                        .data(include_bytes!("../../../assets/icons/add.svg"))
                                        .size(px(24.0))
                                        .text_color(muted),
                                ),
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.workspace_action(Action::Edit(None), window, cx)
                        })),
                );
                content = content.child(cards).child(
                    div().w_full().flex().justify_end().child(dialog_button(
                        "Close",
                        Action::Close,
                        false,
                    )),
                );
            }
            Panel::Edit(id) => {
                let mut icons = div().flex().items_center().gap(px(8.0));
                for icon in WorkspaceIcon::ALL {
                    icons = icons.child(
                        div()
                            .id(format!("workspace-icon-{}", icon.label()))
                            .size(px(42.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(8.0))
                            .when(icon == self.workspaces.selected_icon, |button| {
                                button.bg(hover)
                            })
                            .hover(|button| button.bg(hover))
                            .cursor_pointer()
                            .aria_label(icon.label())
                            .child(
                                svg()
                                    .data(icon.asset())
                                    .size(px(22.0))
                                    .text_color(foreground),
                            )
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.workspace_action(Action::Icon(icon), window, cx)
                            })),
                    );
                }
                content = content
                    .child(
                        div()
                            .w_full()
                            .pt(px(18.0))
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(10.0))
                            .child(avatar(self.workspaces.selected_icon, 72.0, 32.0))
                            .child(div().text_size(px(24.0)).font_semibold().child(
                                if id.is_some() {
                                    "Edit workspace"
                                } else {
                                    "New workspace"
                                },
                            )),
                    )
                    .child(
                        div().w_full().flex().flex_col().items_center().child(
                            div()
                                .w(px(440.0))
                                .flex()
                                .flex_col()
                                .gap(px(8.0))
                                .child(div().text_size(px(13.0)).child("Workspace name"))
                                .child(
                                    div()
                                        .h(px(38.0))
                                        .px(px(12.0))
                                        .flex()
                                        .items_center()
                                        .rounded(px(8.0))
                                        .border_1()
                                        .border_color(border)
                                        .bg(if light {
                                            rgb(crate::design::LIGHT_WORKSPACE)
                                        } else {
                                            rgb(0x35363d)
                                        })
                                        .child(
                                            Input::new(&self.workspaces.name_input)
                                                .appearance(false)
                                                .bordered(false)
                                                .px_0()
                                                .py_0()
                                                .w_full()
                                                .text_color(foreground)
                                                .aria_label("Workspace name"),
                                        ),
                                )
                                .child(
                                    div()
                                        .pt(px(8.0))
                                        .text_size(px(12.0))
                                        .text_color(muted)
                                        .child("Workspace icon"),
                                )
                                .child(icons),
                        ),
                    )
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap(px(8.0))
                            .child(dialog_button("Cancel", Action::All, false))
                            .child(dialog_button("Save", Action::Save, true)),
                    );
            }
            Panel::Delete(id) => {
                let icon = self
                    .workspaces
                    .store
                    .workspaces
                    .iter()
                    .find(|w| w.id == id)
                    .map_or(WorkspaceIcon::default(), |w| w.icon);
                let name = self
                    .workspaces
                    .store
                    .workspaces
                    .iter()
                    .find(|w| w.id == id)
                    .map_or("Workspace", |w| w.name.as_str());
                content = content
                    .child(
                        div()
                            .w_full()
                            .pt(px(18.0))
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(10.0))
                            .child(avatar(icon, 72.0, 32.0))
                            .child(
                                div()
                                    .text_size(px(24.0))
                                    .font_semibold()
                                    .child("Delete workspace"),
                            )
                            .child(
                                div()
                                    .text_size(px(16.0))
                                    .text_color(foreground)
                                    .child(name.to_string()),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .justify_center()
                            .text_size(px(14.0))
                            .text_color(muted)
                            .child("Delete this workspace and its saved tabs?"),
                    );
                let mut buttons = div().w_full().flex().justify_end().gap(px(8.0));
                if self.workspaces.store.workspaces.len() > 1 {
                    buttons = buttons.child(dialog_button("Delete", Action::Delete(id), false));
                } else {
                    buttons = buttons.child(
                        div()
                            .mr_auto()
                            .flex_1()
                            .text_size(px(12.0))
                            .text_color(muted)
                            .child("Keep at least one workspace."),
                    );
                }
                content = content.child(buttons.child(dialog_button("Cancel", Action::All, false)));
            }
            _ => {}
        }
        if let Some(error) = &self.workspaces.error {
            content = content.child(div().text_size(px(12.0)).child(error.clone()));
        }
        Some(
            div()
                .absolute()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .bg(rgba(0x00000066))
                .child(dismiss)
                .child(content)
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workspace_names_are_validated_without_rejecting_renames() {
        let store = WorkspaceStore::default();
        assert!(store.validate_name("", None).is_err());
        assert!(store.validate_name("workspace", None).is_err());
        assert!(store.validate_name("Workspace", Some(1)).is_ok());
        assert!(store.validate_name("Personal", None).is_ok());
    }

    #[test]
    fn workspace_store_round_trips() {
        let mut store = WorkspaceStore::default();
        store.workspaces.push(Workspace {
            id: 2,
            name: "Personal".into(),
            icon: WorkspaceIcon::Star,
            snapshot: WorkspaceSnapshot::default(),
        });
        let json = serde_json::to_string(&store).unwrap();
        let restored: WorkspaceStore = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.workspaces[0].name, "Workspace");
        assert_eq!(restored.workspaces[1].name, "Personal");
        assert!(restored.workspaces[1].icon == WorkspaceIcon::Star);
    }
}
