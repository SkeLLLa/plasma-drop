use crate::hotkey::Hotkey;
use anyhow::{Context, Result, anyhow, bail};
use regex::Regex;
use serde::Deserialize;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// `animation.duration_ms` when unset.
const DEFAULT_ANIMATION_DURATION_MS: u16 = 150;
/// `animation.frame_delay_ms` when unset: one frame at about 60 Hz.
const DEFAULT_ANIMATION_FRAME_DELAY_MS: u16 = 16;
/// Upper bound on `animation.duration_ms`; longer animations are rejected at load time.
const MAX_ANIMATION_DURATION_MS: u16 = 2_000;
/// Upper bound on `hotkey_debounce_ms`; longer windows are rejected at load time.
const MAX_HOTKEY_DEBOUNCE_MS: u16 = 5_000;
/// Hotkey debounce window used when the config does not set one.
pub const DEFAULT_HOTKEY_DEBOUNCE: Duration = Duration::from_millis(400);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttachMode {
    Find,
    FindOrStart,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HideBehavior {
    Offscreen,
    Minimize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlacementMetric {
    Percent(i16),
    Pixels(i32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlacementPosition {
    TopLeft,
    Top,
    TopRight,
    Left,
    Center,
    Right,
    BottomLeft,
    Bottom,
    BottomRight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimationStyle {
    None,
    Slide,
    Fade,
    SlideFade,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimationEasing {
    Linear,
    EaseOut,
    EaseInOut,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimationDirection {
    Top,
    Bottom,
    Left,
    Right,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacementConfig {
    pub width: PlacementMetric,
    pub height: PlacementMetric,
    pub position: PlacementPosition,
    pub offset_x: PlacementMetric,
    pub offset_y: PlacementMetric,
    pub screen: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimationConfig {
    pub style: AnimationStyle,
    pub easing: AnimationEasing,
    pub direction: AnimationDirection,
    pub duration_ms: u16,
    pub frame_delay_ms: u16,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub apps: Vec<AppConfig>,
    pub log_level: String,
    /// Repeated presses of the same hotkey within this window are ignored.
    pub hotkey_debounce: Duration,
}

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub name: String,
    pub hotkey: Hotkey,
    pub filename: Option<String>,
    pub command: Vec<String>,
    pub process_name: Option<Regex>,
    pub window_title: Option<Regex>,
    pub attach_mode: AttachMode,
    pub working_directory: Option<PathBuf>,
    pub hide_decorations: bool,
    pub hide_behavior: HideBehavior,
    pub hide_on_focus_lost: bool,
    pub follow_current_desktop: bool,
    pub placement: PlacementConfig,
    pub animation: AnimationConfig,
}

#[derive(Debug, Deserialize)]
struct RawConfig {
    #[serde(rename = "app", default)]
    apps: Vec<RawAppConfig>,
    log_level: Option<String>,
    hotkey_debounce_ms: Option<u16>,
}

#[derive(Debug, Deserialize)]
struct RawAppConfig {
    name: String,
    hotkey: String,
    filename: Option<String>,
    command: Option<Vec<String>>,
    process_name: Option<String>,
    window_title: Option<String>,
    attach_mode: Option<String>,
    arguments: Option<Vec<String>>,
    working_directory: Option<PathBuf>,
    hide_decorations: Option<bool>,
    hide_behavior: Option<String>,
    hide_on_focus_lost: Option<bool>,
    follow_current_desktop: Option<bool>,
    placement: Option<RawPlacementConfig>,
    animation: Option<RawAnimationConfig>,
}

#[derive(Debug, Deserialize)]
struct RawPlacementConfig {
    width: Option<String>,
    height: Option<String>,
    position: Option<String>,
    offset_x: Option<String>,
    offset_y: Option<String>,
    screen: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawAnimationConfig {
    style: Option<String>,
    easing: Option<String>,
    direction: Option<String>,
    duration_ms: Option<u16>,
    frame_delay_ms: Option<u16>,
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let text = fs::read_to_string(path)
            .with_context(|| format!("failed to read config '{}'", path.display()))?;
        let raw: RawConfig = toml::from_str(&text)
            .with_context(|| format!("failed to parse config '{}'", path.display()))?;
        Self::from_raw(raw)
    }

    fn from_raw(raw: RawConfig) -> Result<Self> {
        if raw.apps.is_empty() {
            bail!("config must contain at least one [[app]] entry");
        }

        let log_level = parse_log_level(raw.log_level.as_deref())?;
        let hotkey_debounce = parse_hotkey_debounce(raw.hotkey_debounce_ms)?;
        let mut names = HashSet::new();
        let mut hotkeys = HashSet::new();
        let mut apps = Vec::with_capacity(raw.apps.len());

        for app in raw.apps {
            let name = app.name.trim().to_string();
            if name.is_empty() {
                bail!("app name must not be empty");
            }
            if name.len() > 64 {
                bail!("app name '{name}' exceeds 64 characters");
            }
            if !names.insert(name.clone()) {
                bail!("duplicate app name '{name}'");
            }

            let hotkey = Hotkey::parse(&app.hotkey)
                .with_context(|| format!("invalid hotkey for app '{name}'"))?;
            if !hotkeys.insert(hotkey.sequence().to_string()) {
                bail!("duplicate hotkey '{}'", hotkey.raw());
            }

            if app.filename.is_none() && app.process_name.is_none() && app.window_title.is_none() {
                bail!(
                    "app '{name}' must set at least one of filename, process_name, or window_title"
                );
            }

            let attach_mode = match app.attach_mode.as_deref().unwrap_or("find-or-start") {
                "find" => AttachMode::Find,
                "find-or-start" => AttachMode::FindOrStart,
                other => bail!("app '{name}' has invalid attach_mode '{other}'"),
            };
            let hide_behavior =
                HideBehavior::parse(&name, app.hide_behavior.as_deref().unwrap_or("offscreen"))?;

            let arguments = app.arguments.unwrap_or_default();
            let command = build_spawn_command(
                &name,
                app.command.as_deref(),
                &arguments,
                app.filename.as_deref(),
            )?;
            let process_name =
                compile_optional_regex(&name, "process_name", app.process_name.as_deref())?;
            let window_title =
                compile_optional_regex(&name, "window_title", app.window_title.as_deref())?;
            let placement = PlacementConfig::from_raw(app.placement.as_ref(), &name)?;
            let animation = AnimationConfig::from_raw(app.animation.as_ref(), &name)?;

            if let Some(dir) = app.working_directory.as_ref() {
                if !dir.is_absolute() {
                    bail!(
                        "app '{name}' has non-absolute working_directory '{}'",
                        dir.display()
                    );
                }
                if !dir.exists() {
                    bail!(
                        "app '{name}' working_directory does not exist: '{}'",
                        dir.display()
                    );
                }
            }

            apps.push(AppConfig {
                name,
                hotkey,
                filename: app.filename,
                command,
                process_name,
                window_title,
                attach_mode,
                working_directory: app.working_directory,
                hide_decorations: app.hide_decorations.unwrap_or(false),
                hide_behavior,
                hide_on_focus_lost: app.hide_on_focus_lost.unwrap_or(false),
                follow_current_desktop: app.follow_current_desktop.unwrap_or(false),
                placement,
                animation,
            });
        }

        Ok(Self {
            apps,
            log_level,
            hotkey_debounce,
        })
    }
}

fn parse_log_level(raw: Option<&str>) -> Result<String> {
    let Some(level) = raw else {
        return Ok("error".to_string());
    };
    let lower = level.trim().to_ascii_lowercase();
    match lower.as_str() {
        "error" | "warn" | "info" | "debug" | "trace" | "off" => Ok(lower),
        other => bail!("invalid log_level '{other}' (expected error/warn/info/debug/trace/off)"),
    }
}

fn parse_hotkey_debounce(raw_ms: Option<u16>) -> Result<Duration> {
    match raw_ms {
        None => Ok(DEFAULT_HOTKEY_DEBOUNCE),
        Some(ms) if ms > MAX_HOTKEY_DEBOUNCE_MS => {
            bail!("hotkey_debounce_ms must not exceed {MAX_HOTKEY_DEBOUNCE_MS}")
        }
        Some(ms) => Ok(Duration::from_millis(u64::from(ms))),
    }
}

pub fn default_config_path() -> Result<PathBuf> {
    let home = std::env::var_os("HOME").context("HOME environment variable is not set")?;
    Ok(PathBuf::from(home).join(".config/plasma-drop/config.toml"))
}

fn compile_optional_regex(
    app_name: &str,
    field: &str,
    pattern: Option<&str>,
) -> Result<Option<Regex>> {
    pattern
        .map(|raw| {
            Regex::new(&format!("(?i){raw}"))
                .with_context(|| format!("app '{app_name}' has invalid {field} regex"))
        })
        .transpose()
}

fn build_spawn_command(
    app_name: &str,
    explicit_command: Option<&[String]>,
    arguments: &[String],
    filename: Option<&str>,
) -> Result<Vec<String>> {
    if let Some(command) = explicit_command {
        if command.is_empty() {
            bail!("app '{app_name}' has empty command");
        }
        if command[0].trim().is_empty() {
            bail!("app '{app_name}' has invalid command program");
        }
        if !arguments.is_empty() {
            bail!("app '{app_name}' cannot set both command and arguments");
        }
        return Ok(command.to_vec());
    }

    let mut command = Vec::with_capacity(usize::from(filename.is_some()) + arguments.len());
    if let Some(filename) = filename {
        command.push(filename.to_string());
    }
    command.extend(arguments.iter().cloned());
    Ok(command)
}

impl AppConfig {
    pub fn sanitized_name(&self) -> String {
        self.name
            .chars()
            .map(|ch| {
                let lower = ch.to_ascii_lowercase();
                if lower.is_ascii_lowercase() || lower.is_ascii_digit() {
                    lower
                } else {
                    '_'
                }
            })
            .collect()
    }
}

impl PlacementConfig {
    fn from_raw(raw: Option<&RawPlacementConfig>, app_name: &str) -> Result<Self> {
        let Some(raw) = raw else {
            return Ok(Self::default());
        };

        Ok(Self {
            width: parse_metric(
                app_name,
                "width",
                raw.width.as_deref().unwrap_or("100%"),
                MetricKind::Size,
            )?,
            height: parse_metric(
                app_name,
                "height",
                raw.height.as_deref().unwrap_or("100%"),
                MetricKind::Size,
            )?,
            position: PlacementPosition::parse(
                app_name,
                raw.position.as_deref().unwrap_or("top-left"),
            )?,
            offset_x: parse_metric(
                app_name,
                "offset_x",
                raw.offset_x.as_deref().unwrap_or("0px"),
                MetricKind::Offset,
            )?,
            offset_y: parse_metric(
                app_name,
                "offset_y",
                raw.offset_y.as_deref().unwrap_or("0px"),
                MetricKind::Offset,
            )?,
            screen: parse_screen_name(app_name, raw.screen.as_deref())?,
        })
    }
}

impl AnimationConfig {
    /// Whether shows and hides are animated at all.
    pub const fn animates(&self) -> bool {
        !matches!(self.style, AnimationStyle::None) && self.duration_ms > 0
    }

    fn from_raw(raw: Option<&RawAnimationConfig>, app_name: &str) -> Result<Self> {
        let Some(raw) = raw else {
            return Ok(Self::default());
        };

        let style = AnimationStyle::parse(app_name, raw.style.as_deref().unwrap_or("none"))?;
        let easing = AnimationEasing::parse(app_name, raw.easing.as_deref().unwrap_or("ease-out"))?;
        let direction =
            AnimationDirection::parse(app_name, raw.direction.as_deref().unwrap_or("top"))?;
        let duration_ms = raw.duration_ms.unwrap_or(DEFAULT_ANIMATION_DURATION_MS);
        let frame_delay_ms = raw
            .frame_delay_ms
            .unwrap_or(DEFAULT_ANIMATION_FRAME_DELAY_MS);

        if duration_ms > MAX_ANIMATION_DURATION_MS {
            bail!(
                "app '{app_name}' has animation.duration_ms larger than {MAX_ANIMATION_DURATION_MS}: '{duration_ms}'"
            );
        }
        if frame_delay_ms == 0 {
            bail!("app '{app_name}' has animation.frame_delay_ms that must be greater than 0");
        }

        Ok(Self {
            style,
            easing,
            direction,
            duration_ms,
            frame_delay_ms,
        })
    }
}

impl Default for PlacementConfig {
    fn default() -> Self {
        Self {
            width: PlacementMetric::Percent(100),
            height: PlacementMetric::Percent(100),
            position: PlacementPosition::TopLeft,
            offset_x: PlacementMetric::Pixels(0),
            offset_y: PlacementMetric::Pixels(0),
            screen: None,
        }
    }
}

impl Default for AnimationConfig {
    fn default() -> Self {
        Self {
            style: AnimationStyle::None,
            easing: AnimationEasing::EaseOut,
            direction: AnimationDirection::Top,
            duration_ms: DEFAULT_ANIMATION_DURATION_MS,
            frame_delay_ms: DEFAULT_ANIMATION_FRAME_DELAY_MS,
        }
    }
}

impl PlacementPosition {
    fn parse(app_name: &str, raw: &str) -> Result<Self> {
        match raw {
            "top-left" => Ok(Self::TopLeft),
            "top" => Ok(Self::Top),
            "top-right" => Ok(Self::TopRight),
            "left" => Ok(Self::Left),
            "center" => Ok(Self::Center),
            "right" => Ok(Self::Right),
            "bottom-left" => Ok(Self::BottomLeft),
            "bottom" => Ok(Self::Bottom),
            "bottom-right" => Ok(Self::BottomRight),
            other => bail!("app '{app_name}' has invalid position '{other}'"),
        }
    }
}

impl HideBehavior {
    fn parse(app_name: &str, raw: &str) -> Result<Self> {
        match raw {
            "offscreen" => Ok(Self::Offscreen),
            "minimize" => Ok(Self::Minimize),
            other => bail!("app '{app_name}' has invalid hide_behavior '{other}'"),
        }
    }
}

impl AnimationStyle {
    fn parse(app_name: &str, raw: &str) -> Result<Self> {
        match raw {
            "none" => Ok(Self::None),
            "slide" => Ok(Self::Slide),
            "fade" => Ok(Self::Fade),
            "slide-fade" => Ok(Self::SlideFade),
            other => bail!("app '{app_name}' has invalid animation.style '{other}'"),
        }
    }
}

impl AnimationEasing {
    fn parse(app_name: &str, raw: &str) -> Result<Self> {
        match raw {
            "linear" => Ok(Self::Linear),
            "ease-out" => Ok(Self::EaseOut),
            "ease-in-out" => Ok(Self::EaseInOut),
            other => bail!("app '{app_name}' has invalid animation.easing '{other}'"),
        }
    }
}

impl AnimationDirection {
    fn parse(app_name: &str, raw: &str) -> Result<Self> {
        match raw {
            "top" => Ok(Self::Top),
            "bottom" => Ok(Self::Bottom),
            "left" => Ok(Self::Left),
            "right" => Ok(Self::Right),
            other => bail!("app '{app_name}' has invalid animation.direction '{other}'"),
        }
    }
}

#[derive(Clone, Copy)]
enum MetricKind {
    Size,
    Offset,
}

fn parse_metric(
    app_name: &str,
    field: &str,
    raw: &str,
    kind: MetricKind,
) -> Result<PlacementMetric> {
    if raw.is_empty() || raw.trim() != raw {
        bail!("app '{app_name}' has invalid {field} metric '{raw}'");
    }

    let (value, is_percent) = if let Some(value) = raw.strip_suffix('%') {
        (value, true)
    } else if let Some(value) = raw.strip_suffix("px") {
        (value, false)
    } else {
        bail!("app '{app_name}' has invalid {field} metric '{raw}'");
    };

    if value.is_empty() || value.contains(char::is_whitespace) {
        bail!("app '{app_name}' has invalid {field} metric '{raw}'");
    }

    let number = value
        .parse::<i32>()
        .with_context(|| format!("app '{app_name}' has invalid {field} metric '{raw}'"))?;

    if matches!(kind, MetricKind::Size) && number <= 0 {
        bail!("app '{app_name}' has non-positive {field} metric '{raw}'");
    }

    if !is_percent {
        return Ok(PlacementMetric::Pixels(number));
    }
    if matches!(kind, MetricKind::Size) && number > 100 {
        bail!("app '{app_name}' has {field} percentage larger than 100: '{raw}'");
    }
    let percent = i16::try_from(number)
        .map_err(|_| anyhow!("app '{app_name}' has out-of-range {field} metric '{raw}'"))?;
    Ok(PlacementMetric::Percent(percent))
}

fn parse_screen_name(app_name: &str, raw: Option<&str>) -> Result<Option<String>> {
    raw.map(|name| {
        if name.is_empty() || name.trim() != name {
            bail!("app '{app_name}' has invalid screen '{name}'");
        }
        Ok(name.to_string())
    })
    .transpose()
}

#[cfg(test)]
mod tests {
    use super::{
        AnimationConfig, AnimationDirection, AnimationEasing, AnimationStyle, Config, HideBehavior,
        PlacementConfig, PlacementMetric, PlacementPosition, RawAppConfig, RawConfig,
    };
    use std::path::PathBuf;
    use std::time::Duration;

    const fn make_raw(apps: Vec<RawAppConfig>) -> RawConfig {
        RawConfig {
            apps,
            log_level: None,
            hotkey_debounce_ms: None,
        }
    }

    fn app(name: &str, hotkey: &str) -> RawAppConfig {
        RawAppConfig {
            name: name.to_string(),
            hotkey: hotkey.to_string(),
            filename: Some("kitty".into()),
            command: None,
            process_name: None,
            window_title: None,
            attach_mode: None,
            arguments: None,
            working_directory: None,
            hide_decorations: None,
            hide_behavior: None,
            hide_on_focus_lost: None,
            follow_current_desktop: None,
            placement: None,
            animation: None,
        }
    }

    #[test]
    fn rejects_duplicate_name() {
        let err = Config::from_raw(make_raw(vec![
            app("terminal", "ctrl+grave"),
            app("terminal", "ctrl+e"),
        ]))
        .unwrap_err();
        assert!(err.to_string().contains("duplicate app name"));
    }

    #[test]
    fn rejects_duplicate_hotkey() {
        let err = Config::from_raw(make_raw(vec![
            app("terminal", "ctrl+grave"),
            app("files", "ctrl+grave"),
        ]))
        .unwrap_err();
        assert!(err.to_string().contains("duplicate hotkey"));
    }

    #[test]
    fn rejects_duplicate_modifier_only_hotkey() {
        let err = Config::from_raw(make_raw(vec![
            app("terminal", "super"),
            app("files", "meta"),
        ]))
        .unwrap_err();
        assert!(err.to_string().contains("duplicate hotkey"));
    }

    #[test]
    fn modifier_only_hotkey_coexists_with_its_combos() {
        let config = Config::from_raw(make_raw(vec![
            app("terminal", "super"),
            app("files", "super+k"),
        ]))
        .unwrap();
        assert_eq!(config.apps[0].hotkey.sequence(), "Meta");
        assert_eq!(config.apps[1].hotkey.sequence(), "Meta+K");
    }

    #[test]
    fn hotkey_debounce_defaults_to_400ms() {
        let config = Config::from_raw(make_raw(vec![app("terminal", "ctrl+grave")])).unwrap();
        assert_eq!(config.hotkey_debounce, Duration::from_millis(400));
    }

    #[test]
    fn accepts_hotkey_debounce_ms() {
        let mut raw = make_raw(vec![app("terminal", "ctrl+grave")]);
        raw.hotkey_debounce_ms = Some(50);
        let config = Config::from_raw(raw).unwrap();
        assert_eq!(config.hotkey_debounce, Duration::from_millis(50));
    }

    #[test]
    fn rejects_hotkey_debounce_above_limit() {
        let mut raw = make_raw(vec![app("terminal", "ctrl+grave")]);
        raw.hotkey_debounce_ms = Some(5_001);
        let err = Config::from_raw(raw).unwrap_err();
        assert!(err.to_string().contains("hotkey_debounce_ms"));
    }

    #[test]
    fn example_config_is_valid() {
        let raw = toml::from_str(crate::embedded_assets::EXAMPLE_CONFIG).unwrap();
        Config::from_raw(raw).unwrap();
    }

    #[test]
    fn rejects_missing_matcher() {
        let mut raw = app("terminal", "ctrl+grave");
        raw.filename = None;
        let err = Config::from_raw(make_raw(vec![raw])).unwrap_err();
        assert!(err.to_string().contains("at least one of"));
    }

    #[test]
    fn rejects_bad_regex() {
        let mut raw = app("terminal", "ctrl+grave");
        raw.process_name = Some("[".into());
        let err = Config::from_raw(make_raw(vec![raw])).unwrap_err();
        assert!(err.to_string().contains("invalid process_name regex"));
    }

    #[test]
    fn rejects_relative_working_directory() {
        let mut raw = app("terminal", "ctrl+grave");
        raw.working_directory = Some(PathBuf::from("relative"));
        let err = Config::from_raw(make_raw(vec![raw])).unwrap_err();
        assert!(err.to_string().contains("non-absolute working_directory"));
    }

    #[test]
    fn rejects_name_longer_than_sixty_four_characters() {
        let long_name = "a".repeat(65);
        let err = Config::from_raw(make_raw(vec![app(&long_name, "ctrl+grave")])).unwrap_err();
        assert!(err.to_string().contains("exceeds 64 characters"));
    }

    #[test]
    fn omitted_placement_uses_defaults() {
        let config = Config::from_raw(make_raw(vec![app("terminal", "ctrl+grave")])).unwrap();
        assert_eq!(config.apps[0].placement, PlacementConfig::default());
        assert_eq!(config.apps[0].animation, AnimationConfig::default());
        assert!(!config.apps[0].hide_decorations);
        assert_eq!(config.apps[0].hide_behavior, HideBehavior::Offscreen);
        assert!(!config.apps[0].hide_on_focus_lost);
        assert!(!config.apps[0].follow_current_desktop);
    }

    #[test]
    fn accepts_hide_decorations_option() {
        let mut raw = app("terminal", "ctrl+grave");
        raw.hide_decorations = Some(true);

        let config = Config::from_raw(make_raw(vec![raw])).unwrap();
        assert!(config.apps[0].hide_decorations);
    }

    #[test]
    fn accepts_follow_current_desktop_option() {
        let mut raw = app("terminal", "ctrl+grave");
        raw.follow_current_desktop = Some(true);

        let config = Config::from_raw(make_raw(vec![raw])).unwrap();
        assert!(config.apps[0].follow_current_desktop);
    }

    #[test]
    fn accepts_hiding_options() {
        let mut raw = app("terminal", "ctrl+grave");
        raw.hide_behavior = Some("minimize".into());
        raw.hide_on_focus_lost = Some(true);

        let config = Config::from_raw(make_raw(vec![raw])).unwrap();
        assert_eq!(config.apps[0].hide_behavior, HideBehavior::Minimize);
        assert!(config.apps[0].hide_on_focus_lost);
    }

    #[test]
    fn rejects_invalid_hide_behavior() {
        let mut raw = app("terminal", "ctrl+grave");
        raw.hide_behavior = Some("close".into());

        let err = Config::from_raw(make_raw(vec![raw])).unwrap_err();
        assert!(err.to_string().contains("invalid hide_behavior"));
    }

    #[test]
    fn filename_and_arguments_build_spawn_command() {
        let mut raw = app("terminal", "ctrl+grave");
        raw.arguments = Some(vec!["--single-instance".into()]);

        let config = Config::from_raw(make_raw(vec![raw])).unwrap();
        assert_eq!(
            config.apps[0].command,
            vec!["kitty".to_string(), "--single-instance".to_string()]
        );
    }

    #[test]
    fn explicit_command_overrides_spawn_target() {
        let mut raw = app("browser", "ctrl+b");
        raw.filename = Some("chromium".into());
        raw.command = Some(vec![
            "/usr/bin/flatpak".into(),
            "run".into(),
            "--branch=stable".into(),
            "io.github.ungoogled_software.ungoogled_chromium".into(),
        ]);

        let config = Config::from_raw(make_raw(vec![raw])).unwrap();
        assert_eq!(
            config.apps[0].command,
            vec![
                "/usr/bin/flatpak".to_string(),
                "run".to_string(),
                "--branch=stable".to_string(),
                "io.github.ungoogled_software.ungoogled_chromium".to_string(),
            ]
        );
        assert_eq!(config.apps[0].filename.as_deref(), Some("chromium"));
    }

    #[test]
    fn rejects_empty_command() {
        let mut raw = app("browser", "ctrl+b");
        raw.command = Some(Vec::new());

        let err = Config::from_raw(make_raw(vec![raw])).unwrap_err();
        assert!(err.to_string().contains("empty command"));
    }

    #[test]
    fn rejects_command_and_arguments_together() {
        let mut raw = app("browser", "ctrl+b");
        raw.command = Some(vec!["/usr/bin/flatpak".into(), "run".into()]);
        raw.arguments = Some(vec!["--verbose".into()]);

        let err = Config::from_raw(make_raw(vec![raw])).unwrap_err();
        assert!(err.to_string().contains("both command and arguments"));
    }

    #[test]
    fn accepts_percent_and_pixel_metrics() {
        let mut raw = app("terminal", "ctrl+grave");
        raw.placement = Some(super::RawPlacementConfig {
            width: Some("50%".into()),
            height: Some("640px".into()),
            position: Some("right".into()),
            offset_x: Some("-2%".into()),
            offset_y: Some("16px".into()),
            screen: None,
        });

        let config = Config::from_raw(make_raw(vec![raw])).unwrap();
        assert_eq!(config.apps[0].placement.width, PlacementMetric::Percent(50));
        assert_eq!(
            config.apps[0].placement.height,
            PlacementMetric::Pixels(640)
        );
        assert_eq!(config.apps[0].placement.position, PlacementPosition::Right);
        assert_eq!(
            config.apps[0].placement.offset_x,
            PlacementMetric::Percent(-2)
        );
        assert_eq!(
            config.apps[0].placement.offset_y,
            PlacementMetric::Pixels(16)
        );
    }

    #[test]
    fn rejects_malformed_metric() {
        let mut raw = app("terminal", "ctrl+grave");
        raw.placement = Some(super::RawPlacementConfig {
            width: Some("50".into()),
            height: None,
            position: None,
            offset_x: None,
            offset_y: None,
            screen: None,
        });

        let err = Config::from_raw(make_raw(vec![raw])).unwrap_err();
        assert!(err.to_string().contains("invalid width metric"));
    }

    #[test]
    fn rejects_zero_sized_percent_metric() {
        let mut raw = app("terminal", "ctrl+grave");
        raw.placement = Some(super::RawPlacementConfig {
            width: Some("0%".into()),
            height: None,
            position: None,
            offset_x: None,
            offset_y: None,
            screen: None,
        });

        let err = Config::from_raw(make_raw(vec![raw])).unwrap_err();
        assert!(err.to_string().contains("non-positive width metric"));
    }

    #[test]
    fn rejects_zero_sized_pixel_metric() {
        let mut raw = app("terminal", "ctrl+grave");
        raw.placement = Some(super::RawPlacementConfig {
            width: None,
            height: Some("0px".into()),
            position: None,
            offset_x: None,
            offset_y: None,
            screen: None,
        });

        let err = Config::from_raw(make_raw(vec![raw])).unwrap_err();
        assert!(err.to_string().contains("non-positive height metric"));
    }

    #[test]
    fn rejects_unknown_position() {
        let mut raw = app("terminal", "ctrl+grave");
        raw.placement = Some(super::RawPlacementConfig {
            width: None,
            height: None,
            position: Some("right-half".into()),
            offset_x: None,
            offset_y: None,
            screen: None,
        });

        let err = Config::from_raw(make_raw(vec![raw])).unwrap_err();
        assert!(err.to_string().contains("invalid position"));
    }

    #[test]
    fn parses_screen_per_app() {
        let raw: RawConfig = toml::from_str(
            r#"
            [[app]]
            name = "terminal"
            hotkey = "ctrl+grave"
            filename = "konsole"

            [app.placement]
            screen = 'eDP-1'

            [[app]]
            name = "files"
            hotkey = "super+f9"
            filename = "dolphin"
            "#,
        )
        .unwrap();

        let config = Config::from_raw(raw).unwrap();
        assert_eq!(config.apps[0].placement.screen.as_deref(), Some("eDP-1"));
        assert_eq!(config.apps[1].placement.screen, None);
    }

    #[test]
    fn rejects_blank_screen() {
        let mut raw = app("terminal", "ctrl+grave");
        raw.placement = Some(super::RawPlacementConfig {
            width: None,
            height: None,
            position: None,
            offset_x: None,
            offset_y: None,
            screen: Some(" ".into()),
        });

        let err = Config::from_raw(make_raw(vec![raw])).unwrap_err();
        assert!(err.to_string().contains("invalid screen"));
    }

    #[test]
    fn accepts_animation_config() {
        let mut raw = app("terminal", "ctrl+grave");
        raw.animation = Some(super::RawAnimationConfig {
            style: Some("slide-fade".into()),
            easing: Some("ease-in-out".into()),
            direction: Some("left".into()),
            duration_ms: Some(220),
            frame_delay_ms: Some(8),
        });

        let config = Config::from_raw(make_raw(vec![raw])).unwrap();
        assert_eq!(config.apps[0].animation.style, AnimationStyle::SlideFade);
        assert_eq!(config.apps[0].animation.easing, AnimationEasing::EaseInOut);
        assert_eq!(config.apps[0].animation.direction, AnimationDirection::Left);
        assert_eq!(config.apps[0].animation.duration_ms, 220);
        assert_eq!(config.apps[0].animation.frame_delay_ms, 8);
    }

    #[test]
    fn animation_direction_defaults_to_top() {
        let config = Config::from_raw(make_raw(vec![app("terminal", "ctrl+grave")])).unwrap();
        assert_eq!(config.apps[0].animation.direction, AnimationDirection::Top);
    }

    #[test]
    fn accepts_all_animation_directions() {
        for (raw_direction, expected) in [
            ("top", AnimationDirection::Top),
            ("bottom", AnimationDirection::Bottom),
            ("left", AnimationDirection::Left),
            ("right", AnimationDirection::Right),
        ] {
            let mut raw = app("terminal", "ctrl+grave");
            raw.animation = Some(super::RawAnimationConfig {
                style: Some("slide".into()),
                easing: None,
                direction: Some(raw_direction.into()),
                duration_ms: None,
                frame_delay_ms: None,
            });

            let config = Config::from_raw(make_raw(vec![raw])).unwrap();
            assert_eq!(config.apps[0].animation.direction, expected);
        }
    }

    #[test]
    fn rejects_invalid_animation_direction() {
        let mut raw = app("terminal", "ctrl+grave");
        raw.animation = Some(super::RawAnimationConfig {
            style: Some("slide".into()),
            easing: None,
            direction: Some("diagonal".into()),
            duration_ms: None,
            frame_delay_ms: None,
        });

        let err = Config::from_raw(make_raw(vec![raw])).unwrap_err();
        assert!(err.to_string().contains("invalid animation.direction"));
    }

    #[test]
    fn rejects_invalid_animation_style() {
        let mut raw = app("terminal", "ctrl+grave");
        raw.animation = Some(super::RawAnimationConfig {
            style: Some("bounce".into()),
            easing: None,
            direction: None,
            duration_ms: None,
            frame_delay_ms: None,
        });

        let err = Config::from_raw(make_raw(vec![raw])).unwrap_err();
        assert!(err.to_string().contains("invalid animation.style"));
    }

    #[test]
    fn rejects_animation_duration_above_limit() {
        let mut raw = app("terminal", "ctrl+grave");
        raw.animation = Some(super::RawAnimationConfig {
            style: Some("slide".into()),
            easing: None,
            direction: None,
            duration_ms: Some(2_001),
            frame_delay_ms: None,
        });

        let err = Config::from_raw(make_raw(vec![raw])).unwrap_err();
        assert!(
            err.to_string()
                .contains("animation.duration_ms larger than 2000")
        );
    }

    #[test]
    fn rejects_zero_animation_frame_delay() {
        let mut raw = app("terminal", "ctrl+grave");
        raw.animation = Some(super::RawAnimationConfig {
            style: Some("slide".into()),
            easing: None,
            direction: None,
            duration_ms: None,
            frame_delay_ms: Some(0),
        });

        let err = Config::from_raw(make_raw(vec![raw])).unwrap_err();
        assert!(
            err.to_string()
                .contains("animation.frame_delay_ms that must be greater than 0")
        );
    }
}
