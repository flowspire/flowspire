use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

/// Declarative contribution metadata. This does not load or execute guest code.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Descriptor {
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub contributes: Contributions,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Contributions {
    #[serde(default)]
    pub pages: Vec<Page>,
    #[serde(default)]
    pub navigation: Vec<Navigation>,
    #[serde(default)]
    pub settings: Vec<Settings>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Page {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub body: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Navigation {
    pub id: String,
    pub label: String,
    pub placement: String,
    pub page: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    pub id: String,
    pub title: String,
    pub page: String,
    #[serde(default)]
    pub controls: Vec<SettingControl>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SettingControl {
    Toggle {
        id: String,
        label: String,
        default: bool,
    },
    Choice {
        id: String,
        label: String,
        options: Vec<String>,
        default: String,
    },
}

impl SettingControl {
    pub fn id(&self) -> &str {
        match self {
            Self::Toggle { id, .. } | Self::Choice { id, .. } => id,
        }
    }

    pub fn default_value(&self) -> serde_json::Value {
        match self {
            Self::Toggle { default, .. } => (*default).into(),
            Self::Choice { default, .. } => default.clone().into(),
        }
    }

    fn accepts(&self, value: &serde_json::Value) -> bool {
        match self {
            Self::Toggle { .. } => value.is_boolean(),
            Self::Choice { options, .. } => value
                .as_str()
                .is_some_and(|s| options.iter().any(|o| o == s)),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Installed {
    pub descriptor: Descriptor,
    pub enabled: bool,
    #[serde(default)]
    values: BTreeMap<String, BTreeMap<String, serde_json::Value>>,
}

#[derive(Default, Serialize, Deserialize)]
struct Records {
    installed: BTreeMap<String, Installed>,
}

pub struct Registry {
    root: PathBuf,
    records: Records,
}

impl Descriptor {
    pub fn parse(text: &str) -> Result<Self> {
        let descriptor: Self = serde_json::from_str(text)?;
        if descriptor.id.trim().is_empty()
            || descriptor.name.trim().is_empty()
            || descriptor.version.trim().is_empty()
        {
            bail!("Contribution identity, name and version are required");
        }
        let mut pages = std::collections::HashSet::new();
        for page in &descriptor.contributes.pages {
            if page.id.is_empty() || !pages.insert(page.id.as_str()) {
                bail!("Page IDs must be nonempty and unique");
            }
        }
        let mut navigation = std::collections::HashSet::new();
        for item in &descriptor.contributes.navigation {
            if item.id.is_empty()
                || !navigation.insert(item.id.as_str())
                || !pages.contains(item.page.as_str())
            {
                bail!("Navigation must have a unique ID and reference a page");
            }
            if item.placement != "primary" {
                bail!("Only primary navigation is currently supported");
            }
        }
        let mut settings = std::collections::HashSet::new();
        for item in &descriptor.contributes.settings {
            if item.id.is_empty()
                || !settings.insert(item.id.as_str())
                || !pages.contains(item.page.as_str())
            {
                bail!("Settings must have a unique ID and reference a page");
            }
        }
        for group in &descriptor.contributes.settings {
            let mut ids = std::collections::HashSet::new();
            for control in &group.controls {
                if control.id().is_empty()
                    || !ids.insert(control.id())
                    || !control.accepts(&control.default_value())
                {
                    bail!("Settings controls need unique IDs and valid defaults");
                }
            }
        }
        Ok(descriptor)
    }
}

impl Registry {
    pub fn open(root: impl Into<PathBuf>) -> Result<Self> {
        let root = root.into();
        let path = root.join("contributions.json");
        let records = match fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str(&text).context("Reading contribution registry")?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Records::default(),
            Err(error) => return Err(error.into()),
        };
        Ok(Self { root, records })
    }

    /// Discover locally supplied declarative descriptors. Invalid files are reported individually.
    pub fn discover(&self) -> Result<Vec<(PathBuf, Result<Descriptor>)>> {
        let directory = self.root.join("available");
        let entries = match fs::read_dir(directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error.into()),
        };
        let mut found = Vec::new();
        for entry in entries {
            let path = entry?.path();
            if path.extension().and_then(|s| s.to_str()) != Some("json") || !path.is_file() {
                continue;
            }
            let descriptor = fs::read_to_string(&path)
                .map_err(Into::into)
                .and_then(|text| Descriptor::parse(&text));
            found.push((path, descriptor));
        }
        found.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(found)
    }

    pub fn installed(&self) -> impl Iterator<Item = &Installed> {
        self.records.installed.values()
    }

    pub fn contains(&self, id: &str) -> bool {
        self.records.installed.contains_key(id)
    }

    pub fn install(&mut self, descriptor: Descriptor) -> Result<()> {
        // Parse the serialized form so callers cannot bypass descriptor checks.
        let descriptor = Descriptor::parse(&serde_json::to_string(&descriptor)?)?;
        if self.contains(&descriptor.id) {
            bail!("Contribution is already installed");
        }
        let id = descriptor.id.clone();
        self.records.installed.insert(
            id.clone(),
            Installed {
                descriptor,
                enabled: false,
                values: BTreeMap::new(),
            },
        );
        if let Err(error) = self.save() {
            self.records.installed.remove(&id);
            return Err(error);
        }
        Ok(())
    }

    pub fn set_enabled(&mut self, id: &str, enabled: bool) -> Result<()> {
        let record = self
            .records
            .installed
            .get_mut(id)
            .context("Contribution is not installed")?;
        let previous = record.enabled;
        record.enabled = enabled;
        if let Err(error) = self.save() {
            self.records.installed.get_mut(id).unwrap().enabled = previous;
            return Err(error);
        }
        Ok(())
    }

    pub fn remove(&mut self, id: &str) -> Result<()> {
        let record = self
            .records
            .installed
            .remove(id)
            .context("Contribution is not installed")?;
        if let Err(error) = self.save() {
            self.records.installed.insert(id.to_owned(), record);
            return Err(error);
        }
        Ok(())
    }

    pub fn setting_value(&self, owner: &str, group: &str, id: &str) -> Option<serde_json::Value> {
        let record = self.records.installed.get(owner)?;
        let control = record
            .descriptor
            .contributes
            .settings
            .iter()
            .find(|g| g.id == group)?
            .controls
            .iter()
            .find(|c| c.id() == id)?;
        Some(
            record
                .values
                .get(group)
                .and_then(|v| v.get(id))
                .filter(|v| control.accepts(v))
                .cloned()
                .unwrap_or_else(|| control.default_value()),
        )
    }

    pub fn set_setting(
        &mut self,
        owner: &str,
        group: &str,
        id: &str,
        value: serde_json::Value,
    ) -> Result<()> {
        let record = self
            .records
            .installed
            .get_mut(owner)
            .context("Contribution is not installed")?;
        let control = record
            .descriptor
            .contributes
            .settings
            .iter()
            .find(|g| g.id == group)
            .and_then(|g| g.controls.iter().find(|c| c.id() == id))
            .context("Setting not found")?;
        if !control.accepts(&value) {
            bail!("Invalid setting value");
        }
        let previous = record.values.clone();
        record
            .values
            .entry(group.to_owned())
            .or_default()
            .insert(id.to_owned(), value);
        if let Err(error) = self.save() {
            self.records.installed.get_mut(owner).unwrap().values = previous;
            return Err(error);
        }
        Ok(())
    }

    pub fn navigation(&self) -> Vec<(String, Navigation)> {
        self.installed()
            .filter(|r| r.enabled)
            .flat_map(|r| {
                r.descriptor
                    .contributes
                    .navigation
                    .iter()
                    .cloned()
                    .map(|n| (r.descriptor.id.clone(), n))
            })
            .collect()
    }

    pub fn settings(&self) -> Vec<(String, Settings)> {
        self.installed()
            .filter(|r| r.enabled)
            .flat_map(|r| {
                r.descriptor
                    .contributes
                    .settings
                    .iter()
                    .cloned()
                    .map(|s| (r.descriptor.id.clone(), s))
            })
            .collect()
    }

    fn save(&self) -> Result<()> {
        fs::create_dir_all(&self.root)?;
        let text = serde_json::to_string_pretty(&self.records)?;
        fs::write(self.root.join("contributions.json"), text)?;
        Ok(())
    }
}

pub fn data_root() -> PathBuf {
    std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("XDG_DATA_HOME"))
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".local/share")))
        .unwrap_or_else(std::env::temp_dir)
        .join("Flowspire")
        .join("extensions")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn root() -> PathBuf {
        std::env::temp_dir().join(format!(
            "flowspire-contributions-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ))
    }

    fn descriptor() -> Descriptor {
        Descriptor::parse(r#"{"id":"org.example","name":"Example","version":"1.0.0","contributes":{"pages":[{"id":"home","title":"Home"}],"navigation":[{"id":"home","label":"Example","placement":"primary","page":"home"}],"settings":[{"id":"general","title":"General","page":"home"}]}}"#).unwrap()
    }

    #[test]
    fn lifecycle_persists_and_withdraws_contributions() {
        let path = root();
        let mut registry = Registry::open(&path).unwrap();
        registry.install(descriptor()).unwrap();
        assert!(registry.navigation().is_empty());
        registry.set_enabled("org.example", true).unwrap();
        assert_eq!(registry.navigation().len(), 1);
        assert_eq!(registry.settings().len(), 1);
        let mut restored = Registry::open(&path).unwrap();
        assert_eq!(restored.navigation().len(), 1);
        restored.set_enabled("org.example", false).unwrap();
        assert!(restored.settings().is_empty());
        restored.remove("org.example").unwrap();
        assert!(!Registry::open(&path).unwrap().contains("org.example"));
        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn settings_validate_and_persist() {
        let path = root();
        let mut descriptor = descriptor();
        descriptor.contributes.settings[0].controls = vec![
            SettingControl::Toggle {
                id: "enabled".into(),
                label: "Enabled".into(),
                default: false,
            },
            SettingControl::Choice {
                id: "theme".into(),
                label: "Theme".into(),
                options: vec!["Light".into(), "Dark".into()],
                default: "Light".into(),
            },
        ];
        let mut registry = Registry::open(&path).unwrap();
        registry.install(descriptor).unwrap();
        assert_eq!(
            registry.setting_value("org.example", "general", "enabled"),
            Some(false.into())
        );
        assert!(registry
            .set_setting("org.example", "general", "theme", "Other".into())
            .is_err());
        assert!(registry
            .set_setting("org.example", "general", "enabled", "true".into())
            .is_err());
        registry
            .set_setting("org.example", "general", "enabled", true.into())
            .unwrap();
        registry
            .set_setting("org.example", "general", "theme", "Dark".into())
            .unwrap();
        let restored = Registry::open(&path).unwrap();
        assert_eq!(
            restored.setting_value("org.example", "general", "enabled"),
            Some(true.into())
        );
        assert_eq!(
            restored.setting_value("org.example", "general", "theme"),
            Some("Dark".into())
        );
        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn rejects_invalid_control_defaults() {
        let mut descriptor = descriptor();
        descriptor.contributes.settings[0]
            .controls
            .push(SettingControl::Choice {
                id: "choice".into(),
                label: "Choice".into(),
                options: vec!["A".into()],
                default: "B".into(),
            });
        assert!(Descriptor::parse(&serde_json::to_string(&descriptor).unwrap()).is_err());
    }

    #[test]
    fn discovery_reports_invalid_descriptors() {
        let path = root();
        fs::create_dir_all(path.join("available")).unwrap();
        fs::write(path.join("available/bad.json"), "{}").unwrap();
        let registry = Registry::open(&path).unwrap();
        let found = registry.discover().unwrap();
        assert_eq!(found.len(), 1);
        assert!(found[0].1.is_err());
        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn rejects_missing_page_references() {
        let mut descriptor = descriptor();
        descriptor.contributes.navigation[0].page = "missing".into();
        assert!(Descriptor::parse(&serde_json::to_string(&descriptor).unwrap()).is_err());
    }
}
