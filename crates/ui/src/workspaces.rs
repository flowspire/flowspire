//! Named workspaces and their saved tab histories.

use std::{fs, path::PathBuf};

use gpui::prelude::*;
use gpui::{div, px, rgb, rgba, svg, AnyElement, Context, Entity, IntoElement, Window};
use gpui_kit::component::input::{Input, InputState};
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
    snapshot: WorkspaceSnapshot,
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
            snapshot: WorkspaceSnapshot::default(),
        });
        let json = serde_json::to_string(&store).unwrap();
        let restored: WorkspaceStore = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.workspaces[0].name, "Workspace");
        assert_eq!(restored.workspaces[1].name, "Personal");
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
    Select(u64),
    All,
    Edit(Option<u64>),
    DeletePrompt(u64),
    Delete(u64),
    Save,
    Close,
}

pub(crate) struct WorkspaceManager {
    store: WorkspaceStore,
    panel: Panel,
    name_input: Entity<InputState>,
    error: Option<String>,
    load_error: Option<String>,
}

impl WorkspaceManager {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<MainWindow>) -> Self {
        let (store, error) = WorkspaceStore::load();
        Self {
            store,
            load_error: error.clone(),
            error,
            panel: Panel::Closed,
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
            Action::Select(id) => self.select_workspace(id, cx),
            Action::All => self.workspaces.panel = Panel::All,
            Action::Edit(id) => self.edit_workspace(id, window, cx),
            Action::DeletePrompt(id) => {
                self.workspaces.panel = Panel::Delete(id);
                self.workspaces.error = None;
            }
            Action::Delete(id) => self.delete_workspace(id, cx),
            Action::Save => self.save_workspace_name(cx),
            Action::Close => self.workspaces.panel = Panel::Closed,
        }
        cx.notify();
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
        let muted = rgb(if light { 0x68686e } else { COLOR_TEXT_MUTED });
        let open = self.workspaces.panel == Panel::Switcher;
        div()
            .id("workspace-switcher")
            .absolute()
            .right(px(104.0))
            .top(px((WORKSPACE_TITLEBAR_HEIGHT - CHROME_CONTROL_SIZE) / 2.0))
            .h(px(CHROME_CONTROL_SIZE))
            .max_w(px(144.0))
            .flex()
            .items_center()
            .gap(px(4.0))
            .px(px(8.0))
            .rounded(px(CHROME_CORNER_RADIUS))
            .text_size(px(12.0))
            .text_color(muted)
            .when(open, |button| {
                button.bg(rgb(if light { 0xdcdce2 } else { COLOR_HOVER }))
            })
            .hover(|style| style.bg(rgb(if light { 0xdcdce2 } else { COLOR_HOVER })))
            .cursor_pointer()
            .child(
                div()
                    .min_w_0()
                    .text_ellipsis()
                    .child(self.workspaces.store.workspaces[0].name.clone()),
            )
            .child(
                svg()
                    .data(include_bytes!("../../../assets/icons/caret-down.svg"))
                    .size(px(16.0))
                    .flex_shrink_0()
                    .text_color(muted)
                    .with_transformation(gpui::Transformation::rotate(gpui::radians(if open {
                        std::f32::consts::PI
                    } else {
                        0.0
                    }))),
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.workspaces.panel = if this.workspaces.panel == Panel::Switcher {
                    Panel::Closed
                } else {
                    Panel::Switcher
                };
                cx.notify();
            }))
    }

    pub(crate) fn workspace_manager_view(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let panel = self.workspaces.panel;
        if panel == Panel::Closed {
            return None;
        }
        let light = self.preferences.light_theme();
        let foreground = rgb(if light { 0x242428 } else { COLOR_TEXT });
        let muted = rgb(if light { 0x68686e } else { COLOR_TEXT_MUTED });
        let background = rgb(if light { 0xffffff } else { 0x29292c });
        let hover = rgb(if light { 0xe9e9ee } else { COLOR_HOVER });
        let border = rgb(if light { 0xcacacf } else { COLOR_BORDER });
        let action =
            |label: String, action: Action, selected: bool| {
                div()
                    .id(format!("workspace-action-{action:?}"))
                    .w_full()
                    .h(px(30.0))
                    .px(px(10.0))
                    .flex()
                    .items_center()
                    .rounded(px(6.0))
                    .text_size(px(13.0))
                    .text_color(foreground)
                    .when(selected, |row| row.bg(hover))
                    .hover(|row| row.bg(hover))
                    .cursor_pointer()
                    .child(label)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.workspace_action(action, window, cx)
                    }))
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
        };
        let dismiss = div()
            .id("dismiss-workspace-panel")
            .absolute()
            .size_full()
            .on_click(
                cx.listener(|this, _, window, cx| this.workspace_action(Action::Close, window, cx)),
            );
        if panel == Panel::Switcher {
            let current = &self.workspaces.store.workspaces[0];
            let mut menu = card()
                .id("workspace-switcher-menu")
                .absolute()
                .top(px(WINDOW_FRAME_INSET + WORKSPACE_TITLEBAR_HEIGHT))
                .right(px(WINDOW_FRAME_INSET + 104.0))
                .w(px(224.0))
                .occlude()
                .child(
                    div()
                        .px(px(10.0))
                        .py(px(4.0))
                        .text_size(px(11.0))
                        .text_color(muted)
                        .child("Workspaces"),
                );
            for (index, workspace) in self.workspaces.store.workspaces.iter().take(3).enumerate() {
                menu = menu.child(action(
                    workspace.name.clone(),
                    Action::Select(workspace.id),
                    index == 0,
                ));
            }
            menu = menu
                .child(action("View all".into(), Action::All, false))
                .child(divider())
                .child(action(
                    "Edit workspace".into(),
                    Action::Edit(Some(current.id)),
                    false,
                ))
                .child(action(
                    "Delete workspace".into(),
                    Action::DeletePrompt(current.id),
                    false,
                ));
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
            .w(px(360.0))
            .occlude()
            .p(px(16.0))
            .gap(px(8.0))
            .text_color(foreground);
        match panel {
            Panel::All => {
                content = content.child(div().text_size(px(18.0)).child("Workspaces"));
                for workspace in &self.workspaces.store.workspaces {
                    content = content.child(action(
                        workspace.name.clone(),
                        Action::Select(workspace.id),
                        workspace.id == self.workspaces.store.workspaces[0].id,
                    ));
                }
                content = content
                    .child(divider())
                    .child(action("New workspace".into(), Action::Edit(None), false))
                    .child(action("Close".into(), Action::Close, false));
            }
            Panel::Edit(id) => {
                content = content
                    .child(div().text_size(px(18.0)).child(if id.is_some() {
                        "Edit workspace"
                    } else {
                        "New workspace"
                    }))
                    .child(Input::new(&self.workspaces.name_input).aria_label("Workspace name"))
                    .child(action("Save".into(), Action::Save, false))
                    .child(action("Cancel".into(), Action::All, false));
            }
            Panel::Delete(id) => {
                let name = self
                    .workspaces
                    .store
                    .workspaces
                    .iter()
                    .find(|w| w.id == id)
                    .map_or("Workspace", |w| w.name.as_str());
                content = content
                    .child(div().text_size(px(18.0)).child("Delete workspace"))
                    .child(
                        div()
                            .text_size(px(13.0))
                            .child(format!("Delete \"{name}\" and its saved tabs?")),
                    );
                if self.workspaces.store.workspaces.len() > 1 {
                    content = content.child(action("Delete".into(), Action::Delete(id), false));
                } else {
                    content = content.child(
                        div()
                            .text_size(px(12.0))
                            .text_color(muted)
                            .child("Keep at least one workspace."),
                    );
                }
                content = content.child(action("Cancel".into(), Action::Close, false));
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
