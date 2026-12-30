use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;

pub(crate) const LAYOUT_DEFAULT: usize = 2;
pub(crate) const DENSITY_LABELS: [&str; 5] =
    ["Compact", "Cozy", "Comfortable", "Relaxed", "Spacious"];
pub(crate) const SCALE_LABELS: [&str; 5] = ["90%", "95%", "100%", "110%", "115%"];
pub(crate) const FONT_LABELS: [&str; 5] = ["Small", "Smaller", "Default", "Larger", "Large"];
pub(crate) const LAYOUT_SCALES: [f32; 5] = [0.9, 0.95, 1.0, 1.1, 1.15];
pub(crate) const DENSITY_ROWS: [f32; 5] = [27.0, 28.0, 29.0, 32.0, 34.0];
pub(crate) const FONT_SIZES: [f32; 5] = [11.0, 11.5, 12.0, 12.5, 13.0];

#[derive(Clone)]
pub(crate) struct Preferences {
    pub(crate) complete: bool,
    pub(crate) step: usize,
    pub(crate) theme: usize,
    pub(crate) accent: usize,
    pub(crate) density: usize,
    pub(crate) font_size: usize,
    pub(crate) scale: usize,
    pub(crate) minimal: bool,
    pub(crate) onboarding_sounds: bool,
    extra: BTreeMap<String, String>,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            complete: false,
            step: 0,
            theme: 0,
            accent: 0,
            density: LAYOUT_DEFAULT,
            font_size: LAYOUT_DEFAULT,
            scale: LAYOUT_DEFAULT,
            minimal: false,
            onboarding_sounds: true,
            extra: BTreeMap::new(),
        }
    }
}

impl Preferences {
    pub(crate) fn light_theme(&self) -> bool {
        match self.theme {
            1 => false,
            2 => true,
            _ => system_light_theme(),
        }
    }
    pub(crate) fn load() -> Self {
        let Ok(text) = fs::read_to_string(path()) else {
            return Self::default();
        };
        Self::from_text(&text)
    }

    fn from_text(text: &str) -> Self {
        let mut p = Self::default();
        // Legacy layouts had three stops; map them to matching even positions
        // in the five-stop UI.
        let layout_v2 = text.lines().any(|line| line == "layout_version=2");
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let number = || value.parse::<usize>().unwrap_or(0);
            match key {
                "complete" => p.complete = value == "true",
                "step" => p.step = number().min(2),
                "theme" => p.theme = number().min(2),
                "accent" => p.accent = number().min(4),
                "density" => {
                    p.density = if layout_v2 {
                        number().min(4)
                    } else {
                        number().min(2) * 2
                    }
                }
                "font_size" => {
                    p.font_size = if layout_v2 {
                        number().min(4)
                    } else {
                        number().min(2) * 2
                    }
                }
                "scale" => {
                    p.scale = if layout_v2 {
                        number().min(4)
                    } else {
                        number().min(2) * 2
                    }
                }
                "minimal" => p.minimal = value == "true",
                "onboarding_sounds" => p.onboarding_sounds = value == "true",
                "layout_version" => {}
                _ => {
                    p.extra.insert(key.to_owned(), value.to_owned());
                }
            }
        }
        if !p.complete {
            p.step = 0;
        }
        p
    }

    pub(crate) fn save(&self) -> std::io::Result<()> {
        let folder = path();
        fs::create_dir_all(folder.parent().unwrap())?;
        fs::write(folder, self.to_text())
    }

    fn to_text(&self) -> String {
        let mut text = format!(
            "layout_version=2\ncomplete={}\nstep={}\ntheme={}\naccent={}\ndensity={}\nfont_size={}\nscale={}\nminimal={}\nonboarding_sounds={}\n",
            self.complete, self.step, self.theme, self.accent, self.density,
            self.font_size, self.scale, self.minimal, self.onboarding_sounds
        );
        // Keep unknown keys round-trippable so the shell does not discard
        // values owned by older or future features.
        for (key, value) in &self.extra {
            text.push_str(key);
            text.push('=');
            text.push_str(value);
            text.push('\n');
        }
        text
    }
}

fn system_light_theme() -> bool {
    static LIGHT: OnceLock<bool> = OnceLock::new();
    *LIGHT.get_or_init(|| {
        #[cfg(target_os = "windows")]
        {
            return Command::new("reg")
                .args([
                    "query",
                    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                    "/v",
                    "AppsUseLightTheme",
                ])
                .output()
                .ok()
                .and_then(|o| String::from_utf8(o.stdout).ok())
                .is_some_and(|s| s.to_lowercase().contains("0x1"));
        }
        #[cfg(target_os = "macos")]
        {
            return Command::new("defaults")
                .args(["read", "-g", "AppleInterfaceStyle"])
                .output()
                .ok()
                .and_then(|o| String::from_utf8(o.stdout).ok())
                .is_none_or(|s| !s.trim().eq_ignore_ascii_case("dark"));
        }
        #[cfg(target_os = "linux")]
        {
            return Command::new("gsettings")
                .args(["get", "org.gnome.desktop.interface", "color-scheme"])
                .output()
                .ok()
                .and_then(|o| String::from_utf8(o.stdout).ok())
                .is_some_and(|s| s.to_lowercase().contains("prefer-light"));
        }
        #[allow(unreachable_code)]
        false
    })
}

pub(crate) fn path() -> PathBuf {
    std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME"))
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_else(std::env::temp_dir)
        .join("Flowspire")
        .join("preferences.ini")
}

#[cfg(test)]
mod tests {
    use super::Preferences;

    #[test]
    fn saving_preserves_unrecognized_preferences() {
        let preferences = Preferences::from_text(
            "complete=true\nmodules=1,0,1,1\nworkflow=2\ncustom=value=more\n",
        );
        let restored = Preferences::from_text(&preferences.to_text());
        assert_eq!(
            restored.extra.get("modules").map(String::as_str),
            Some("1,0,1,1")
        );
        assert_eq!(
            restored.extra.get("workflow").map(String::as_str),
            Some("2")
        );
        assert_eq!(
            restored.extra.get("custom").map(String::as_str),
            Some("value=more")
        );
        assert!(restored.complete);
    }

    #[test]
    fn legacy_layout_choices_keep_their_positions() {
        let preferences = Preferences::from_text("density=0\nscale=1\nfont_size=2\n");
        assert_eq!(
            (
                preferences.density,
                preferences.scale,
                preferences.font_size
            ),
            (0, 2, 4)
        );
    }

    #[test]
    fn five_stop_layout_choices_are_preserved() {
        let preferences =
            Preferences::from_text("layout_version=2\ndensity=1\nscale=3\nfont_size=4\n");
        assert_eq!(
            (
                preferences.density,
                preferences.scale,
                preferences.font_size
            ),
            (1, 3, 4)
        );
    }

    #[test]
    fn new_install_starts_with_welcome() {
        let preferences = Preferences::default();
        assert!(!preferences.complete);
    }

    #[test]
    fn unfinished_setup_restarts_at_first_step_and_keeps_choices() {
        let preferences =
            Preferences::from_text("welcome_completed=true\ncomplete=false\nstep=2\ntheme=2\n");
        assert!(!preferences.complete);
        assert_eq!(preferences.step, 0);
        assert_eq!(preferences.theme, 2);
    }

    #[test]
    fn only_finished_setup_skips_the_welcome() {
        assert!(Preferences::from_text("complete=true\nstep=4\n").complete);
        assert!(!Preferences::from_text("welcome_completed=true\ncomplete=false\n").complete);
    }
}
