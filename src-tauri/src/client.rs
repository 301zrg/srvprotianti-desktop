use crate::settings::{self, Settings};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClientKind {
    #[serde(rename = "vanilla")]
    VanillaYgoPro,
    #[serde(rename = "koishipro")]
    KoishiPro,
    #[serde(rename = "ygopro2")]
    YgoPro2,
    #[serde(rename = "mdpro3")]
    MdPro3,
}

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScriptStrategy {
    MergedUtility,
    DirectSpecial,
    SplitUtilityAndProcedure,
}

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnvironmentStrategy {
    VanillaBackupReplace,
    KoishiLocale,
    YgoPro2BackupReplace,
    MdPro3WhitelistYpk,
}

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClientProfile {
    pub kind: ClientKind,
    pub default_executable: &'static str,
    pub supports_cli_k: bool,
    pub card_image_dirs: &'static [&'static str],
    pub deck_dir: &'static str,
    pub replay_dir: &'static str,
    pub script_strategy: ScriptStrategy,
    pub script_target_dir: &'static str,
    pub environment_strategy: EnvironmentStrategy,
    pub language_config_path: Option<&'static str>,
}

const VANILLA_PROFILE: ClientProfile = ClientProfile {
    kind: ClientKind::VanillaYgoPro,
    default_executable: settings::DEFAULT_EXECUTABLE,
    supports_cli_k: true,
    card_image_dirs: &["pics", "expansions/pics"],
    deck_dir: "deck",
    replay_dir: "replay",
    script_strategy: ScriptStrategy::MergedUtility,
    script_target_dir: "expansions/script",
    environment_strategy: EnvironmentStrategy::VanillaBackupReplace,
    language_config_path: None,
};

const KOISHI_PROFILE: ClientProfile = ClientProfile {
    kind: ClientKind::KoishiPro,
    default_executable: settings::DEFAULT_EXECUTABLE,
    supports_cli_k: true,
    card_image_dirs: &["pics", "expansions/pics"],
    deck_dir: "deck",
    replay_dir: "replay",
    script_strategy: ScriptStrategy::DirectSpecial,
    script_target_dir: "expansions/script",
    environment_strategy: EnvironmentStrategy::KoishiLocale,
    language_config_path: Some("system.conf"),
};

const YGOPRO2_PROFILE: ClientProfile = ClientProfile {
    kind: ClientKind::YgoPro2,
    default_executable: "YGOPro2.exe",
    supports_cli_k: false,
    card_image_dirs: &["picture/card", "expansions/pics", "pics"],
    deck_dir: "deck",
    replay_dir: "replay",
    script_strategy: ScriptStrategy::SplitUtilityAndProcedure,
    script_target_dir: "script",
    environment_strategy: EnvironmentStrategy::YgoPro2BackupReplace,
    language_config_path: Some("config/config.conf"),
};

const MDPRO3_PROFILE: ClientProfile = ClientProfile {
    kind: ClientKind::MdPro3,
    default_executable: "MDPro3.exe",
    supports_cli_k: false,
    card_image_dirs: &["Picture/Art", "pics", "expansions/pics"],
    deck_dir: "Deck",
    replay_dir: "Replay",
    script_strategy: ScriptStrategy::SplitUtilityAndProcedure,
    script_target_dir: "script",
    environment_strategy: EnvironmentStrategy::MdPro3WhitelistYpk,
    language_config_path: Some("Data/config.conf"),
};

impl ClientKind {
    #[allow(dead_code)]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::VanillaYgoPro => "vanilla",
            Self::KoishiPro => "koishipro",
            Self::YgoPro2 => "ygopro2",
            Self::MdPro3 => "mdpro3",
        }
    }

    pub const fn profile(self) -> &'static ClientProfile {
        match self {
            Self::VanillaYgoPro => &VANILLA_PROFILE,
            Self::KoishiPro => &KOISHI_PROFILE,
            Self::YgoPro2 => &YGOPRO2_PROFILE,
            Self::MdPro3 => &MDPRO3_PROFILE,
        }
    }

    pub const fn default_executable(self) -> &'static str {
        self.profile().default_executable
    }
}

pub fn detect_client(root: &Path) -> ClientKind {
    if root.join("MDPro3.exe").is_file() || root.join("MDPro3_Data").is_dir() {
        return ClientKind::MdPro3;
    }
    if root.join("YGOPro2.exe").is_file() || root.join("YGOPro2_Data").is_dir() {
        return ClientKind::YgoPro2;
    }
    if root.join("locales").is_dir() {
        return ClientKind::KoishiPro;
    }
    ClientKind::VanillaYgoPro
}

#[allow(dead_code)]
pub fn has_koishi_marker(bytes: &[u8]) -> bool {
    let marker: Vec<u8> = "KoishiPro"
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    bytes
        .windows(marker.len())
        .any(|window| window.eq_ignore_ascii_case(&marker))
        || bytes
            .windows(9)
            .any(|window| window.eq_ignore_ascii_case(b"KoishiPro"))
}

#[allow(dead_code)]
pub fn detect_client_with_executable(root: &Path, executable: &Path) -> ClientKind {
    let detected = detect_client(root);
    if detected != ClientKind::VanillaYgoPro {
        return detected;
    }
    if fs::read(executable).is_ok_and(|bytes| has_koishi_marker(&bytes)) {
        return ClientKind::KoishiPro;
    }
    ClientKind::VanillaYgoPro
}

pub fn profile_for(root: &Path) -> &'static ClientProfile {
    detect_client(root).profile()
}

pub fn resolve_executable_name(root: &Path, configured: &str) -> String {
    if configured.eq_ignore_ascii_case(settings::DEFAULT_EXECUTABLE)
        && !root.join(configured).is_file()
    {
        return detect_client(root).default_executable().to_string();
    }
    configured.to_string()
}

pub fn resolve_executable(root: &Path, settings: &Settings) -> Result<PathBuf, String> {
    let name = resolve_executable_name(root, &settings.game.executable);
    let candidate = root.join(name);
    let root = root.canonicalize().map_err(|error| error.to_string())?;
    let resolved = candidate
        .canonicalize()
        .map_err(|_| "Game executable was not found beside the desktop program")?;
    if !resolved.starts_with(&root) || !resolved.is_file() {
        return Err("Game executable is outside the game directory".into());
    }
    if resolved == std::env::current_exe().unwrap_or_default() {
        return Err("The desktop program cannot launch itself as the game".into());
    }
    Ok(resolved)
}

#[allow(dead_code)]
fn normalize_language_code(raw: &str) -> Option<&'static str> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let normalized = trimmed
        .strip_prefix("1103_")
        .unwrap_or(trimmed)
        .to_ascii_lowercase();
    if normalized.starts_with("zh") {
        Some("zh")
    } else if normalized.starts_with("ja") || normalized.starts_with("jp") {
        Some("ja")
    } else if normalized.starts_with("en") {
        Some("en")
    } else if normalized.starts_with("ko") || normalized.starts_with("kr") {
        Some("ko")
    } else {
        None
    }
}

#[allow(dead_code)]
pub fn read_client_language(root: &Path, kind: ClientKind) -> Option<&'static str> {
    let relative = kind.profile().language_config_path?;
    let text = fs::read_to_string(root.join(relative)).ok()?;
    match kind {
        ClientKind::MdPro3 => {
            let mut ui_lang = None;
            for line in text.lines() {
                if let Some((key, value)) = line.split_once("->") {
                    let key = key.trim();
                    if key.eq_ignore_ascii_case("CardLanguage") {
                        if let Some(code) = normalize_language_code(value) {
                            return Some(code);
                        }
                    } else if key.eq_ignore_ascii_case("Language") && ui_lang.is_none() {
                        ui_lang = normalize_language_code(value);
                    }
                }
            }
            ui_lang
        }
        ClientKind::KoishiPro => {
            for line in text.lines() {
                let line = line.trim();
                if line.starts_with('#') {
                    continue;
                }
                if let Some((key, value)) = line.split_once('=') {
                    if key.trim().eq_ignore_ascii_case("locale") {
                        return normalize_language_code(value);
                    }
                }
            }
            None
        }
        ClientKind::YgoPro2 | ClientKind::VanillaYgoPro => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    struct Fixture(PathBuf);

    impl Fixture {
        fn new() -> Self {
            let root = std::env::temp_dir().join(format!("srvpro-client-test-{}", Uuid::new_v4()));
            fs::create_dir_all(&root).unwrap();
            Self(root)
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn default_settings() -> Settings {
        serde_json::from_str(settings::DEFAULT_CONFIG).unwrap()
    }

    #[test]
    fn detects_vanilla_ygopro_by_default() {
        let fixture = Fixture::new();
        fs::write(fixture.0.join("ygopro.exe"), b"vanilla-binary").unwrap();
        assert_eq!(detect_client(&fixture.0), ClientKind::VanillaYgoPro);
        let profile = profile_for(&fixture.0);
        assert!(profile.supports_cli_k);
        assert_eq!(profile.default_executable, "ygopro.exe");
        assert_eq!(profile.card_image_dirs, &["pics", "expansions/pics"]);
        assert_eq!(profile.deck_dir, "deck");
        assert_eq!(profile.replay_dir, "replay");
        assert_eq!(profile.script_strategy, ScriptStrategy::MergedUtility);
        assert_eq!(profile.script_target_dir, "expansions/script");
        assert_eq!(
            profile.environment_strategy,
            EnvironmentStrategy::VanillaBackupReplace
        );
    }

    #[test]
    fn detects_koishipro_from_locales_or_executable_marker() {
        let fixture = Fixture::new();
        fs::create_dir_all(fixture.0.join("locales/zh-CN")).unwrap();
        fs::write(fixture.0.join("ygopro.exe"), b"binary").unwrap();
        assert_eq!(detect_client(&fixture.0), ClientKind::KoishiPro);
        let profile = profile_for(&fixture.0);
        assert!(profile.supports_cli_k);
        assert_eq!(profile.script_strategy, ScriptStrategy::DirectSpecial);
        assert_eq!(
            profile.environment_strategy,
            EnvironmentStrategy::KoishiLocale
        );

        let marker_only = Fixture::new();
        let exe = marker_only.0.join("ygopro.exe");
        fs::write(&exe, b"xxKoishiProyy").unwrap();
        assert_eq!(detect_client(&marker_only.0), ClientKind::VanillaYgoPro);
        assert_eq!(
            detect_client_with_executable(&marker_only.0, &exe),
            ClientKind::KoishiPro
        );
    }

    #[test]
    fn detects_ygopro2_and_resolves_default_executable() {
        let fixture = Fixture::new();
        fs::write(fixture.0.join("YGOPro2.exe"), b"ygopro2").unwrap();
        fs::create_dir_all(fixture.0.join("YGOPro2_Data")).unwrap();
        assert_eq!(detect_client(&fixture.0), ClientKind::YgoPro2);

        let profile = profile_for(&fixture.0);
        assert!(!profile.supports_cli_k);
        assert_eq!(profile.default_executable, "YGOPro2.exe");
        assert_eq!(
            profile.card_image_dirs,
            &["picture/card", "expansions/pics", "pics"]
        );
        assert_eq!(profile.deck_dir, "deck");
        assert_eq!(profile.replay_dir, "replay");
        assert_eq!(
            profile.script_strategy,
            ScriptStrategy::SplitUtilityAndProcedure
        );
        assert_eq!(profile.script_target_dir, "script");
        assert_eq!(
            profile.environment_strategy,
            EnvironmentStrategy::YgoPro2BackupReplace
        );

        let settings = default_settings();
        assert_eq!(
            resolve_executable_name(&fixture.0, &settings.game.executable),
            "YGOPro2.exe"
        );
        let resolved = resolve_executable(&fixture.0, &settings).unwrap();
        assert_eq!(
            resolved.file_name().and_then(|name| name.to_str()),
            Some("YGOPro2.exe")
        );
    }

    #[test]
    fn detects_mdpro3_with_priority_and_resolves_default_executable() {
        let fixture = Fixture::new();
        fs::write(fixture.0.join("MDPro3.exe"), b"mdpro3").unwrap();
        fs::create_dir_all(fixture.0.join("MDPro3_Data")).unwrap();
        // Even if locales/ exists, MDPro3 takes precedence.
        fs::create_dir_all(fixture.0.join("locales")).unwrap();
        assert_eq!(detect_client(&fixture.0), ClientKind::MdPro3);

        let profile = profile_for(&fixture.0);
        assert!(!profile.supports_cli_k);
        assert_eq!(profile.default_executable, "MDPro3.exe");
        assert_eq!(
            profile.card_image_dirs,
            &["Picture/Art", "pics", "expansions/pics"]
        );
        assert_eq!(profile.deck_dir, "Deck");
        assert_eq!(profile.replay_dir, "Replay");
        assert_eq!(
            profile.script_strategy,
            ScriptStrategy::SplitUtilityAndProcedure
        );
        assert_eq!(profile.script_target_dir, "script");
        assert_eq!(
            profile.environment_strategy,
            EnvironmentStrategy::MdPro3WhitelistYpk
        );

        let settings = default_settings();
        let resolved = resolve_executable(&fixture.0, &settings).unwrap();
        assert_eq!(
            resolved.file_name().and_then(|name| name.to_str()),
            Some("MDPro3.exe")
        );
    }

    #[test]
    fn respects_custom_executable_or_existing_ygopro_exe() {
        let fixture = Fixture::new();
        fs::write(fixture.0.join("MDPro3.exe"), b"mdpro3").unwrap();
        fs::write(fixture.0.join("custom.exe"), b"custom").unwrap();

        let mut custom_settings = default_settings();
        custom_settings.game.executable = "custom.exe".into();
        let resolved = resolve_executable(&fixture.0, &custom_settings).unwrap();
        assert_eq!(
            resolved.file_name().and_then(|name| name.to_str()),
            Some("custom.exe")
        );

        // If ygopro.exe is actually present, default "ygopro.exe" is preserved.
        fs::write(fixture.0.join("ygopro.exe"), b"ygopro").unwrap();
        let default_cfg = default_settings();
        assert_eq!(
            resolve_executable_name(&fixture.0, &default_cfg.game.executable),
            "ygopro.exe"
        );
    }

    #[test]
    fn reads_client_language_from_mdpro3_and_koishipro_configs() {
        let md = Fixture::new();
        fs::create_dir_all(md.0.join("Data")).unwrap();
        fs::write(
            md.0.join("Data/config.conf"),
            "Language->en-US\nCardLanguage->ja-JP\n",
        )
        .unwrap();
        assert_eq!(read_client_language(&md.0, ClientKind::MdPro3), Some("ja"));

        let md_fallback = Fixture::new();
        fs::create_dir_all(md_fallback.0.join("Data")).unwrap();
        fs::write(md_fallback.0.join("Data/config.conf"), "Language->ko-KR\n").unwrap();
        assert_eq!(
            read_client_language(&md_fallback.0, ClientKind::MdPro3),
            Some("ko")
        );

        let koishi = Fixture::new();
        fs::write(koishi.0.join("system.conf"), "locale = 1103_en-US\n").unwrap();
        assert_eq!(
            read_client_language(&koishi.0, ClientKind::KoishiPro),
            Some("en")
        );
    }
}
