//! User-editable configuration, loaded from `~/.config/pwm/config.toml`.
//!
//! This file is read once at startup (see [`load`]); there is no hot
//! reload yet, so changes only take effect after logging out and back in.
//! Anything missing, malformed, or simply absent falls back to sane
//! built-in defaults rather than failing to start the window manager.
use crate::keyboard::{Keyboard, RawKeyboard};
use serde::Deserialize;
use std::{collections::HashMap, env, fs, path::PathBuf};
use tracing::warn;

/// A resolved color + font theme, ready to hand to the bar and to
/// `PwmConfig`. Colors are `0xRRGGBBAA` values, matching the format
/// `penrose::Color` expects (the alpha byte is accepted for consistency
/// with the rest of the codebase, but is ignored by the actual X11/Xft
/// drawing paths).
#[derive(Debug, Clone)]
pub struct Theme {
    pub name: String,
    pub black: u32,
    pub white: u32,
    pub grey: u32,
    pub accent: u32,
    pub font: String,
}

const DEFAULT_FONT: &str = "JetBrainsMono Nerd Font";
const DEFAULT_THEME_NAME: &str = "d77";

/// Resolved application settings: which programs the "spawn a terminal" /
/// "spawn a launcher" / "lock the screen" keybindings run, and where the
/// startup script lives.
#[derive(Debug, Clone)]
pub struct Apps {
    pub terminal: String,
    pub launcher: String,
    pub locker: String,
    pub startup_script: String,
}

impl Default for Apps {
    fn default() -> Self {
        Self {
            terminal: "st".to_string(),
            launcher: "dmenu_run".to_string(),
            locker: "slock".to_string(),
            startup_script: "/etc/xdg/pwm/startup.sh".to_string(),
        }
    }
}

/// `[scratchpad]`: the terminal to run, and the class its window has - how
/// pwm tells it apart from every other terminal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scratchpad {
    pub command: String,
    pub class: String,
}

impl Default for Scratchpad {
    fn default() -> Self {
        Self {
            command: "st -c StScratchpad".to_string(),
            class: "StScratchpad".to_string(),
        }
    }
}

/// A single "windows of this class open on this tag" rule.
#[derive(Debug, Clone)]
pub struct WindowRule {
    pub class: String,
    pub workspace: String,
}

/// The rules pwm ships with, applied when `config.toml` has no
/// `[[window_rule]]` entries of its own.
fn default_window_rules() -> Vec<WindowRule> {
    [
        ("gimp", "3"),
        ("deadbeef", "5"),
        ("mpv", "5"),
        ("ncspot", "5"),
        ("spotify", "5"),
        ("thunderbird", "9"),
        ("chromium", "9"),
        ("firefox", "9"),
        ("qutebrowser", "9"),
    ]
    .into_iter()
    .map(|(class, workspace)| WindowRule {
        class: class.to_string(),
        workspace: workspace.to_string(),
    })
    .collect()
}

/// The bar widgets pwm ships with, in order, applied when `config.toml`
/// doesn't set `[bar] widgets`.
fn default_bar_widgets() -> Vec<String> {
    [
        "workspaces",
        "layout",
        "window_name",
        "cpu",
        "ram",
        "volume",
        "wifi",
        "battery",
        "clock",
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}

/// A single "windows of this class float, centered, instead of tiling"
/// rule. Unlike [`WindowRule`], there's no built-in list of these - a
/// window only floats if `config.toml` adds a rule for its class.
#[derive(Debug, Clone)]
pub struct FloatRule {
    pub class: String,
    pub width_ratio: f64,
    pub height_ratio: f64,
}

const DEFAULT_FLOAT_RATIO: f64 = 0.6;

/// A single keybinding: `key` is the same string format
/// `parse_keybindings_with_xmodmap` already accepts (e.g. `"M-j"`), `action`
/// names one of keybindings.rs's built-in actions, and `arg` carries that
/// action's parameter when it takes one (e.g. `spawn`'s command, or
/// `inc_main`'s amount).
#[derive(Debug, Clone)]
pub struct BindSpec {
    pub key: String,
    pub action: String,
    pub arg: Option<String>,
}

/// Everything resolved from `config.toml`, ready for `main` to hand out.
#[derive(Debug, Clone)]
pub struct UserConfig {
    pub theme: Theme,
    pub apps: Apps,
    pub scratchpad: Scratchpad,
    pub window_rules: Vec<WindowRule>,
    pub float_rules: Vec<FloatRule>,
    pub bar_widgets: Vec<String>,
    /// `None` means `config.toml` had no `[[bind]]` entries at all, so
    /// keybindings.rs should use its own hardcoded defaults unchanged.
    /// `Some(specs)` is overlaid onto them key by key - see
    /// [`crate::keybindings::raw_key_bindings`].
    pub binds: Option<Vec<BindSpec>>,
    /// `[keyboard]`: XKB layout and key repeat, see [`crate::keyboard`].
    pub keyboard: Keyboard,
}

/// The themes pwm ships with. `d77` is the original hand-picked palette
/// (Gruvbox Dark + a custom lavender accent); the others are sourced from
/// each project's own published palette.
fn builtin_themes() -> HashMap<String, Theme> {
    HashMap::from([
        (
            DEFAULT_THEME_NAME.to_string(),
            Theme {
                name: DEFAULT_THEME_NAME.to_string(),
                black: 0x282828ff,
                white: 0xebdbb2ff,
                grey: 0x3c3836ff,
                accent: 0xaa96daff,
                font: DEFAULT_FONT.to_string(),
            },
        ),
        (
            "gruvbox_dark".to_string(),
            Theme {
                name: "gruvbox_dark".to_string(),
                black: 0x282828ff,
                white: 0xebdbb2ff,
                grey: 0x3c3836ff,
                accent: 0xfe8019ff, // canonical Gruvbox bright orange
                font: DEFAULT_FONT.to_string(),
            },
        ),
        (
            "arc_dark".to_string(),
            Theme {
                name: "arc_dark".to_string(),
                black: 0x2f343fff,
                white: 0xd3dae3ff,
                grey: 0x353945ff,
                accent: 0x5294e2ff,
                font: DEFAULT_FONT.to_string(),
            },
        ),
        (
            "dracula".to_string(),
            Theme {
                name: "dracula".to_string(),
                black: 0x282a36ff,
                white: 0xf8f8f2ff,
                grey: 0x44475aff,
                accent: 0xbd93f9ff,
                font: DEFAULT_FONT.to_string(),
            },
        ),
        (
            "tokyo_night".to_string(),
            Theme {
                name: "tokyo_night".to_string(),
                black: 0x1a1b26ff,
                white: 0xc0caf5ff,
                grey: 0x414868ff,
                accent: 0xbb9af7ff,
                font: DEFAULT_FONT.to_string(),
            },
        ),
    ])
}

#[derive(Debug, Default, Deserialize)]
struct RawConfig {
    #[serde(default)]
    theme: RawThemeSection,
    #[serde(default)]
    apps: RawApps,
    #[serde(default)]
    scratchpad: RawScratchpad,
    #[serde(default, rename = "window_rule")]
    window_rules: Vec<RawWindowRule>,
    #[serde(default, rename = "float_rule")]
    float_rules: Vec<RawFloatRule>,
    #[serde(default)]
    bar: RawBar,
    #[serde(default, rename = "bind")]
    binds: Vec<RawBind>,
    #[serde(default)]
    keyboard: RawKeyboard,
}

#[derive(Debug, Deserialize)]
struct RawBind {
    key: String,
    action: String,
    arg: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawWindowRule {
    class: String,
    workspace: String,
}

#[derive(Debug, Deserialize)]
struct RawFloatRule {
    class: String,
    width_ratio: Option<f64>,
    height_ratio: Option<f64>,
}

#[derive(Debug, Default, Deserialize)]
struct RawBar {
    widgets: Option<Vec<String>>,
}

#[derive(Debug, Default, Deserialize)]
struct RawApps {
    terminal: Option<String>,
    launcher: Option<String>,
    locker: Option<String>,
    startup_script: Option<String>,
}

impl RawApps {
    /// Overlays whichever fields were set in `config.toml` on top of the
    /// built-in defaults.
    fn resolve(self) -> Apps {
        let default = Apps::default();
        Apps {
            terminal: self.terminal.unwrap_or(default.terminal),
            launcher: self.launcher.unwrap_or(default.launcher),
            locker: self.locker.unwrap_or(default.locker),
            startup_script: self.startup_script.unwrap_or(default.startup_script),
        }
    }
}

#[derive(Debug, Default, Deserialize)]
struct RawScratchpad {
    command: Option<String>,
    class: Option<String>,
}

impl RawScratchpad {
    /// Without a command, the scratchpad is the `[apps]` terminal.
    fn resolve(self, terminal: &str) -> Scratchpad {
        let set = |value: Option<String>| value.filter(|v| !v.trim().is_empty());
        let class = set(self.class).unwrap_or_else(|| Scratchpad::default().class);
        let command = set(self.command)
            .or_else(|| with_class(terminal, &class))
            .unwrap_or_else(|| {
                warn!(
                    terminal,
                    "don't know how to name this terminal's window, using st for the scratchpad; \
                     set [scratchpad] command to change it"
                );
                format!("st -c {class}")
            });
        Scratchpad { command, class }
    }
}

/// The command for a terminal whose window has `class` in its WM_CLASS, or
/// `None` for a terminal pwm doesn't know. Its own arguments are kept.
fn with_class(terminal: &str, class: &str) -> Option<String> {
    let mut words = terminal.split_whitespace();
    let program = words.next()?;
    let flag = match program.rsplit('/').next()? {
        "st" => "-c",
        "xterm" | "uxterm" | "urxvt" => "-name",
        "alacritty" | "kitty" => "--class",
        _ => return None,
    };
    let command = [program, flag, class].into_iter().chain(words);
    Some(command.collect::<Vec<_>>().join(" "))
}

#[derive(Debug, Default, Deserialize)]
struct RawThemeSection {
    active: Option<String>,
    // Any table under [theme.*] other than the `active` key above is
    // captured here as a user-defined (or overridden) palette.
    #[serde(flatten)]
    palettes: HashMap<String, RawTheme>,
}

#[derive(Debug, Deserialize)]
struct RawTheme {
    black: String,
    white: String,
    grey: String,
    accent: String,
    #[serde(default = "default_font")]
    font: String,
}

fn default_font() -> String {
    DEFAULT_FONT.to_string()
}

/// Parses a color string in `0xRRGGBB[AA]` or `#RRGGBB[AA]` form (the `0x`/`#`
/// prefix is optional) into the `0xRRGGBBAA` form `penrose::Color` expects.
fn parse_hex_color(raw: &str) -> Option<u32> {
    let cleaned = raw.trim().trim_start_matches("0x").trim_start_matches('#');

    match cleaned.len() {
        6 => u32::from_str_radix(cleaned, 16)
            .ok()
            .map(|rgb| (rgb << 8) | 0xff),
        8 => u32::from_str_radix(cleaned, 16).ok(),
        _ => None,
    }
}

impl RawTheme {
    /// Converts to a resolved [`Theme`], falling back to `fallback`'s fields
    /// one at a time for anything that fails to parse, so a single typo
    /// doesn't take out the whole palette.
    fn resolve(&self, name: &str, fallback: &Theme) -> Theme {
        let field = |raw: &str, field_name: &str, default: u32| match parse_hex_color(raw) {
            Some(v) => v,
            None => {
                warn!(
                    theme = name,
                    field = field_name,
                    value = raw,
                    "invalid color, using fallback"
                );
                default
            }
        };

        Theme {
            name: name.to_string(),
            black: field(&self.black, "black", fallback.black),
            white: field(&self.white, "white", fallback.white),
            grey: field(&self.grey, "grey", fallback.grey),
            accent: field(&self.accent, "accent", fallback.accent),
            font: self.font.clone(),
        }
    }
}

/// Resolves the `~/.config/pwm/config.toml` path, honoring `$XDG_CONFIG_HOME`.
fn config_path() -> Option<PathBuf> {
    let base = match env::var_os("XDG_CONFIG_HOME") {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => PathBuf::from(env::var_os("HOME")?).join(".config"),
    };

    Some(base.join("pwm").join("config.toml"))
}

fn read_raw_config() -> RawConfig {
    let Some(path) = config_path() else {
        return RawConfig::default();
    };

    let Ok(contents) = fs::read_to_string(&path) else {
        // Not finding a config file is the common case (nobody has written
        // one yet) - nothing to warn about.
        return RawConfig::default();
    };

    match toml::from_str(&contents) {
        Ok(cfg) => cfg,
        Err(e) => {
            warn!(path = %path.display(), error = %e, "failed to parse config.toml, using defaults");
            RawConfig::default()
        }
    }
}

/// Resolves the active theme: built-in themes, overlaid with any palettes
/// defined in `config.toml`, selecting whichever one `[theme].active` names
/// (defaulting to `"d77"`, and falling back to it if the requested name
/// doesn't exist).
fn resolve_theme(raw: RawThemeSection) -> Theme {
    let mut themes = builtin_themes();
    let default_theme = themes[DEFAULT_THEME_NAME].clone();

    for (name, raw_theme) in &raw.palettes {
        let fallback = themes.get(name).unwrap_or(&default_theme).clone();
        themes.insert(name.clone(), raw_theme.resolve(name, &fallback));
    }

    let active = raw.active.as_deref().unwrap_or(DEFAULT_THEME_NAME);

    match themes.get(active) {
        Some(theme) => theme.clone(),
        None => {
            warn!(
                active,
                "unknown theme, falling back to '{DEFAULT_THEME_NAME}'"
            );
            default_theme
        }
    }
}

/// Resolves window rules: `config.toml`'s `[[window_rule]]` entries are
/// overlaid onto the built-in defaults by `class` - a rule for a class the
/// defaults already cover replaces just its `workspace`, a new class is
/// added, and any class not mentioned keeps its default rule untouched.
fn resolve_window_rules(raw: Vec<RawWindowRule>) -> Vec<WindowRule> {
    let mut rules = default_window_rules();

    for r in raw {
        match rules.iter_mut().find(|existing| existing.class == r.class) {
            Some(existing) => existing.workspace = r.workspace,
            None => rules.push(WindowRule {
                class: r.class,
                workspace: r.workspace,
            }),
        }
    }

    rules
}

/// Resolves float rules from `config.toml`'s `[[float_rule]]` entries.
/// There's no built-in list to overlay onto (unlike [`resolve_window_rules`]):
/// a class only shows up here if the user asked for it, and a rule missing
/// `width_ratio`/`height_ratio` falls back to [`DEFAULT_FLOAT_RATIO`] for
/// whichever one it left out. Values outside `0.0..=1.0` are clamped, since
/// `FloatingCentered::new` panics on them and a mistyped ratio shouldn't be
/// able to crash pwm on startup.
fn resolve_float_rules(raw: Vec<RawFloatRule>) -> Vec<FloatRule> {
    raw.into_iter()
        .map(|r| {
            let clamp = |ratio: Option<f64>| ratio.unwrap_or(DEFAULT_FLOAT_RATIO).clamp(0.0, 1.0);
            FloatRule {
                class: r.class,
                width_ratio: clamp(r.width_ratio),
                height_ratio: clamp(r.height_ratio),
            }
        })
        .collect()
}

/// `None` if `config.toml` has no `[[bind]]` entries (use the built-in
/// keymap unchanged); `Some` with a fully-replacing list otherwise.
fn resolve_binds(raw: Vec<RawBind>) -> Option<Vec<BindSpec>> {
    if raw.is_empty() {
        return None;
    }

    Some(
        raw.into_iter()
            .map(|b| BindSpec {
                key: b.key,
                action: b.action,
                arg: b.arg,
            })
            .collect(),
    )
}

/// Reads `config.toml` once (see [`read_raw_config`]) and resolves every
/// section it can be missing or invalid in from it.
pub fn load() -> UserConfig {
    let raw = read_raw_config();
    let apps = raw.apps.resolve();

    UserConfig {
        theme: resolve_theme(raw.theme),
        scratchpad: raw.scratchpad.resolve(&apps.terminal),
        apps,
        window_rules: resolve_window_rules(raw.window_rules),
        float_rules: resolve_float_rules(raw.float_rules),
        bar_widgets: raw.bar.widgets.unwrap_or_else(default_bar_widgets),
        binds: resolve_binds(raw.binds),
        keyboard: raw.keyboard.resolve(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratchpad(toml: &str) -> Scratchpad {
        let raw: RawConfig = toml::from_str(toml).expect("valid toml");
        raw.scratchpad.resolve(&raw.apps.resolve().terminal)
    }

    #[test]
    fn scratchpad_is_st_by_default() {
        assert_eq!(scratchpad(""), Scratchpad::default());
        let example = include_str!("../usr/share/pwm/config.toml.example");
        assert_eq!(scratchpad(example), Scratchpad::default());
    }

    #[test]
    fn scratchpad_follows_the_terminal() {
        let command = |toml: &str| scratchpad(toml).command;
        assert_eq!(
            command("[apps]\nterminal = \"xterm\"\n"),
            "xterm -name StScratchpad"
        );
        assert_eq!(
            command("[apps]\nterminal = \"/usr/bin/alacritty -o x=1\"\n"),
            "/usr/bin/alacritty --class StScratchpad -o x=1"
        );
        // Unknown or empty terminals fall back to st.
        assert_eq!(
            command("[apps]\nterminal = \"myterm\"\n"),
            "st -c StScratchpad"
        );
        assert_eq!(command("[apps]\nterminal = \"\"\n"), "st -c StScratchpad");
    }

    #[test]
    fn scratchpad_of_its_own() {
        let c = scratchpad(
            r#"
            [apps]
            terminal = "xterm"
            [scratchpad]
            command = "st -c Notes -e vim"
            class = "Notes"
        "#,
        );
        assert_eq!(c.command, "st -c Notes -e vim");
        assert_eq!(c.class, "Notes");
        let c = scratchpad("[scratchpad]\ncommand = \"\"\nclass = \" \"\n");
        assert_eq!(c, Scratchpad::default());
    }
}
