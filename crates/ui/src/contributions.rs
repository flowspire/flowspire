use flowspire_contributions::{Descriptor, Navigation, Registry, SettingControl};
use gpui::prelude::*;
use gpui::{div, px, rgb, AnyElement, Context, IntoElement, Styled};
use gpui_kit::base::StyledExt;
use gpui_kit::component::scroll::ScrollableElement;
use std::sync::Arc;

use crate::design::{COLOR_BORDER, COLOR_FRAME, COLOR_TEXT};
use crate::window::MainWindow;

pub(crate) struct ContributionState {
    registry: Option<Registry>,
    available: Vec<Descriptor>,
    navigation: Arc<Vec<(String, Navigation)>>,
    message: Option<String>,
    pub(crate) local_manager: bool,
    pub(crate) selected_settings: Option<(String, String)>,
}

impl ContributionState {
    pub(crate) fn open() -> Self {
        match Registry::open(flowspire_contributions::data_root()) {
            Ok(registry) => {
                let mut state = Self {
                    registry: Some(registry),
                    available: Vec::new(),
                    navigation: Arc::default(),
                    message: None,
                    local_manager: false,
                    selected_settings: None,
                };
                state.refresh();
                state
            }
            Err(error) => Self {
                registry: None,
                available: Vec::new(),
                navigation: Arc::default(),
                message: Some(format!("Could not open contribution registry: {error}")),
                local_manager: false,
                selected_settings: None,
            },
        }
    }

    fn refresh(&mut self) {
        let Some(registry) = &self.registry else {
            return;
        };
        self.navigation = Arc::new(registry.navigation());
        self.available.clear();
        self.message = None;
        match registry.discover() {
            Ok(entries) => {
                let mut errors = Vec::new();
                for (path, entry) in entries {
                    match entry {
                        Ok(descriptor) => self.available.push(descriptor),
                        Err(error) => errors.push(format!("{}: {error}", path.display())),
                    }
                }
                if !errors.is_empty() {
                    self.message = Some(errors.join("\n"));
                }
            }
            Err(error) => self.message = Some(format!("Could not discover contributions: {error}")),
        }
    }

    pub(crate) fn navigation(&self) -> Arc<Vec<(String, Navigation)>> {
        self.navigation.clone()
    }

    pub(crate) fn settings(&self) -> Vec<(String, flowspire_contributions::Settings)> {
        self.registry
            .as_ref()
            .map(Registry::settings)
            .unwrap_or_default()
    }
}

enum Action {
    Install(Descriptor),
    Enable(String, bool),
    Remove(String),
    Refresh,
}

impl MainWindow {
    fn contribution_action(&mut self, action: Action, cx: &mut Context<Self>) {
        let Some(registry) = &mut self.contributions.registry else {
            return;
        };
        let result = match action {
            Action::Install(descriptor) => registry.install(descriptor),
            Action::Enable(id, enabled) => registry.set_enabled(&id, enabled),
            Action::Remove(id) => registry.remove(&id),
            Action::Refresh => {
                self.contributions.refresh();
                cx.notify();
                return;
            }
        };
        self.contributions.message = result.err().map(|error| error.to_string());
        if self.contributions.message.is_none() {
            self.contributions.navigation = Arc::new(registry.navigation());
        }
        self.contributions.selected_settings = None;
        self.navigation.select_tab(0, cx);
        self.contributions.local_manager = true;
        cx.notify();
    }

    pub(crate) fn contribution_page(
        &self,
        navigation: &[(String, Navigation)],
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let active = self.navigation.active_index();
        if active == 0 {
            return self.local_contributions_page(cx);
        }
        if active >= 2 {
            return match navigation.get(active - 2) {
                Some((owner, item)) => self.render_contribution_content(owner, &item.page, cx),
                None => div().child("Contribution unavailable").into_any_element(),
            };
        }

        let Some(registry) = &self.contributions.registry else {
            return div()
                .p(px(20.0))
                .child(
                    self.contributions
                        .message
                        .clone()
                        .unwrap_or_else(|| "Registry unavailable".into()),
                )
                .into_any_element();
        };
        if let Some((owner, page)) = &self.contributions.selected_settings {
            return div()
                .size_full()
                .flex()
                .flex_col()
                .child(button(
                    self.preferences.light_theme(),
                    "Back to Settings",
                    cx,
                    |this, cx| {
                        this.contributions.selected_settings = None;
                        cx.notify();
                    },
                ))
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .child(self.render_contribution_content(owner, page, cx)),
                )
                .into_any_element();
        }
        let mut content = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .p(px(20.0))
            .child(div().text_size(px(24.0)).font_semibold().child("Settings"))
            .child(div().text_size(px(16.0)).child("Extension settings"));
        let settings = registry.settings();
        if settings.is_empty() {
            content = content.child(
                div()
                    .text_size(px(12.0))
                    .child("No enabled contributions have registered settings."),
            );
        }
        for (owner, settings) in settings {
            let page = settings.page;
            content = content.child(button(
                self.preferences.light_theme(),
                &settings.title,
                cx,
                move |this, cx| {
                    this.contributions.selected_settings = Some((owner.clone(), page.clone()));
                    cx.notify();
                },
            ));
        }

        div()
            .id("contribution-settings-scroll")
            .size_full()
            .overflow_y_scrollbar()
            .child(content)
            .into_any_element()
    }

    fn set_contribution_setting(
        &mut self,
        owner: &str,
        group: &str,
        id: &str,
        value: serde_json::Value,
        cx: &mut Context<Self>,
    ) {
        let Some(registry) = &mut self.contributions.registry else {
            return;
        };
        self.contributions.message = registry
            .set_setting(owner, group, id, value)
            .err()
            .map(|e| e.to_string());
        cx.notify();
    }

    fn render_contribution_content(
        &self,
        owner: &str,
        page_id: &str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(registry) = &self.contributions.registry else {
            return div().child("Contribution unavailable").into_any_element();
        };
        let Some(record) = registry
            .installed()
            .find(|r| r.enabled && r.descriptor.id == owner)
        else {
            return div().child("Contribution unavailable").into_any_element();
        };
        let Some(page) = record
            .descriptor
            .contributes
            .pages
            .iter()
            .find(|p| p.id == page_id)
        else {
            return div().child("Page unavailable").into_any_element();
        };
        let mut content = div()
            .w_full()
            .p(px(20.0))
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
                    .text_size(px(24.0))
                    .font_semibold()
                    .child(page.title.clone()),
            );
        for paragraph in &page.body {
            content = content.child(div().text_size(px(14.0)).child(paragraph.clone()));
        }
        for group in record
            .descriptor
            .contributes
            .settings
            .iter()
            .filter(|g| g.page == page_id)
        {
            content = content.child(div().text_size(px(16.0)).child(group.title.clone()));
            for control in &group.controls {
                let id = control.id().to_owned();
                let value = registry
                    .setting_value(owner, &group.id, &id)
                    .unwrap_or_default();
                let mut row = div()
                    .id(format!("setting-{}-{}-{}", owner, group.id, id))
                    .flex()
                    .flex_col()
                    .gap(px(6.0));
                match control {
                    SettingControl::Toggle { label, .. } => {
                        let current = value.as_bool().unwrap_or(false);
                        row = row.child(div().child(label.clone())).child(button(
                            self.preferences.light_theme(),
                            if current { "On" } else { "Off" },
                            cx,
                            {
                                let owner = owner.to_owned();
                                let group = group.id.clone();
                                let id = id.clone();
                                move |this, cx| {
                                    this.set_contribution_setting(
                                        &owner,
                                        &group,
                                        &id,
                                        (!current).into(),
                                        cx,
                                    )
                                }
                            },
                        ));
                    }
                    SettingControl::Choice { label, options, .. } => {
                        row = row.child(div().child(label.clone()));
                        let mut choices = div().flex().flex_wrap().gap(px(6.0));
                        for option in options {
                            let selected = value.as_str() == Some(option.as_str());
                            let owner = owner.to_owned();
                            let group = group.id.clone();
                            let id = id.clone();
                            let selected_option = option.clone();
                            let label = if selected {
                                format!("✓ {option}")
                            } else {
                                option.clone()
                            };
                            choices = choices.child(button(
                                self.preferences.light_theme(),
                                &label,
                                cx,
                                move |this, cx| {
                                    this.set_contribution_setting(
                                        &owner,
                                        &group,
                                        &id,
                                        selected_option.clone().into(),
                                        cx,
                                    );
                                },
                            ));
                        }
                        row = row.child(choices);
                    }
                }
                content = content.child(row);
            }
        }
        if let Some(message) = &self.contributions.message {
            content = content.child(div().text_size(px(12.0)).child(message.clone()));
        }
        div()
            .id("contribution-page-scroll")
            .size_full()
            .overflow_y_scrollbar()
            .child(content)
            .into_any_element()
    }

    fn local_contributions_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(registry) = &self.contributions.registry else {
            return div()
                .p(px(20.0))
                .child(
                    self.contributions
                        .message
                        .clone()
                        .unwrap_or_else(|| "Registry unavailable".into()),
                )
                .into_any_element();
        };
        let mut content = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .p(px(20.0))
            .child(
                div()
                    .text_size(px(24.0))
                    .font_semibold()
                    .child("Local contributions"),
            );
        content = content
            .child(div().text_size(px(12.0)).child(
                "Place declarative JSON descriptors in the extensions/available folder, then refresh. Guest execution is not available."
            ))
            .child(button(self.preferences.light_theme(), "Refresh discovery", cx, |this, cx| this.contribution_action(Action::Refresh, cx)));
        if let Some(message) = &self.contributions.message {
            content = content.child(div().text_size(px(12.0)).child(message.clone()));
        }
        for record in registry.installed() {
            let id = record.descriptor.id.clone();
            let remove_id = id.clone();
            let enabled = record.enabled;
            content = content.child(
                div()
                    .id(format!("installed-contribution-{}", record.descriptor.id))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(div().flex_1().child(format!(
                        "{} · {}",
                        record.descriptor.name,
                        if enabled { "Enabled" } else { "Disabled" }
                    )))
                    .child(button(
                        self.preferences.light_theme(),
                        if enabled { "Disable" } else { "Enable" },
                        cx,
                        move |this, cx| {
                            this.contribution_action(Action::Enable(id.clone(), !enabled), cx);
                        },
                    ))
                    .child(button(
                        self.preferences.light_theme(),
                        "Remove",
                        cx,
                        move |this, cx| {
                            this.contribution_action(Action::Remove(remove_id.clone()), cx);
                        },
                    )),
            );
        }
        for descriptor in &self.contributions.available {
            if registry.contains(&descriptor.id) {
                continue;
            }
            let descriptor = descriptor.clone();
            content = content.child(
                div()
                    .id(format!("available-contribution-{}", descriptor.id))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex_1()
                            .child(format!("{} {}", descriptor.name, descriptor.version)),
                    )
                    .child(button(
                        self.preferences.light_theme(),
                        "Install",
                        cx,
                        move |this, cx| {
                            this.contribution_action(Action::Install(descriptor.clone()), cx);
                        },
                    )),
            );
        }
        div()
            .id("local-contributions-scroll")
            .size_full()
            .overflow_y_scrollbar()
            .child(content)
            .into_any_element()
    }

    pub(crate) fn show_local_contributions(&mut self, cx: &mut Context<Self>) {
        self.contributions.local_manager = true;
        self.navigation.select_secondary(0);
        cx.notify();
    }
}

fn button(
    light: bool,
    label: &str,
    cx: &mut Context<MainWindow>,
    action: impl Fn(&mut MainWindow, &mut Context<MainWindow>) + 'static,
) -> impl IntoElement {
    div()
        .id(format!("contribution-action-{label}"))
        .px(px(14.0))
        .py(px(8.0))
        .rounded(px(crate::design::CONTROL_CORNER_RADIUS))
        .border_1()
        .border_color(rgb(if light {
            crate::design::LIGHT_BORDER
        } else {
            COLOR_BORDER
        }))
        .bg(rgb(if light {
            crate::design::LIGHT_FRAME
        } else {
            COLOR_FRAME
        }))
        .text_color(rgb(if light {
            crate::design::LIGHT_TEXT
        } else {
            COLOR_TEXT
        }))
        .text_size(px(14.0))
        .hover(move |style| {
            style.bg(rgb(if light {
                crate::design::LIGHT_HOVER
            } else {
                crate::design::COLOR_HOVER
            }))
        })
        .cursor_pointer()
        .child(label.to_owned())
        .on_click(cx.listener(move |this, _, _, cx| action(this, cx)))
}
