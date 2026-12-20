use crate::client::{self, ClientKind};
use crate::environment;
use crate::settings::{self, Settings};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const MDPRO3_MAX_ROOM_UTF16_LEN: usize = 19;

pub fn executable(root: &Path, settings: &Settings) -> Result<PathBuf, String> {
    client::resolve_executable(root, settings)
}

fn read_arrow_config_value(path: &Path, key: &str) -> Option<String> {
    let content = fs::read_to_string(path).ok()?;
    let prefix = format!("{key}->");
    for line in content.lines() {
        let trimmed = line.trim_end_matches('\r');
        if let Some(rest) = trimmed.strip_prefix(&prefix) {
            let value = rest.trim();
            if !value.is_empty() && value != "@ui" {
                return Some(value.to_string());
            }
            return None;
        }
    }
    None
}

pub(crate) fn locale_for_ui_language(language: &str) -> Option<&'static str> {
    match language {
        "zh" => Some("zh-CN"),
        "ja" => Some("ja-JP"),
        "en" => Some("en-US"),
        "ko" => Some("ko-KR"),
        _ => None,
    }
}

pub(crate) fn update_arrow_config(path: &Path, updates: &[(&str, String)]) {
    let Ok(content) = fs::read_to_string(path) else {
        return;
    };
    let line_ending = if content.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let had_trailing_newline = content.ends_with('\n');
    let mut seen = vec![false; updates.len()];
    let mut lines: Vec<String> = content
        .lines()
        .map(|raw| {
            let line = raw.trim_end_matches('\r');
            for (index, (key, value)) in updates.iter().enumerate() {
                if line
                    .strip_prefix(key)
                    .is_some_and(|rest| rest.starts_with("->"))
                {
                    seen[index] = true;
                    return format!("{key}->{value}");
                }
            }
            line.to_string()
        })
        .collect();
    for (index, (key, value)) in updates.iter().enumerate() {
        if !seen[index] {
            lines.push(format!("{key}->{value}"));
        }
    }
    let mut next = lines.join(line_ending);
    if had_trailing_newline && !next.is_empty() {
        next.push_str(line_ending);
    }
    let _ = fs::write(path, next);
}

pub fn resolve_default_deck(root: &Path, client_kind: ClientKind) -> Option<String> {
    let deck_dir = root.join(client_kind.profile().deck_dir);
    let configured = match client_kind {
        ClientKind::MdPro3 => read_arrow_config_value(&root.join("Data/config.conf"), "DeckInUse"),
        ClientKind::YgoPro2 => {
            read_arrow_config_value(&root.join("config/config.conf"), "deckInUse")
        }
        ClientKind::VanillaYgoPro | ClientKind::KoishiPro => None,
    };
    if let Some(name) = configured {
        if deck_dir.join(format!("{name}.ydk")).is_file() {
            return Some(name);
        }
    }
    let mut candidates: Vec<String> = fs::read_dir(&deck_dir)
        .ok()?
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().is_file())
        .filter_map(|entry| {
            let file_name = entry.file_name().to_str()?.to_string();
            let lower = file_name.to_ascii_lowercase();
            if lower.ends_with(".ydk") && file_name.len() > 4 {
                Some(file_name[..file_name.len() - 4].to_string())
            } else {
                None
            }
        })
        .collect();
    candidates.sort();
    candidates.into_iter().next()
}

pub fn prefill_client_config(
    root: &Path,
    client_kind: ClientKind,
    settings: &Settings,
    room_name: Option<&str>,
) {
    match client_kind {
        ClientKind::MdPro3 => {
            let mut updates = vec![
                ("Host", settings.server.game_host.clone()),
                ("Port", settings.server.game_port.to_string()),
                (
                    "Password",
                    room_name
                        .filter(|value| !value.is_empty())
                        .unwrap_or("@ui")
                        .to_string(),
                ),
            ];
            if !settings.player.launch_name.trim().is_empty() {
                updates.insert(0, ("DuelPlayerName0", settings.player.launch_name.clone()));
            }
            update_arrow_config(&root.join("Data/config.conf"), &updates);
        }
        ClientKind::YgoPro2 => {
            if !settings.player.launch_name.trim().is_empty() {
                update_arrow_config(
                    &root.join("config/config.conf"),
                    &[("name", settings.player.launch_name.clone())],
                );
            }
        }
        ClientKind::VanillaYgoPro | ClientKind::KoishiPro => {}
    }
}

pub fn sync_client_language(root: &Path, client_kind: ClientKind, settings: &Settings) {
    if client_kind != ClientKind::MdPro3 {
        return;
    }
    let Some(locale) = locale_for_ui_language(settings.ui.language.as_str()) else {
        return;
    };
    update_arrow_config(
        &root.join("Data/config.conf"),
        &[
            ("Language", locale.to_string()),
            ("CardLanguage", locale.to_string()),
            ("PrereleaseLanguage", locale.to_string()),
        ],
    );
}

pub fn prefill_ygopro2_replay_config(root: &Path) {
    update_arrow_config(
        &root.join("config/config.conf"),
        &[("replayShowAll", "1".into())],
    );
}

pub fn args(
    settings: &Settings,
    kind: &str,
    room_name: Option<&str>,
) -> Result<Vec<String>, String> {
    args_for_client(ClientKind::VanillaYgoPro, settings, kind, room_name)
}

pub fn args_for_client(
    client_kind: ClientKind,
    settings: &Settings,
    kind: &str,
    room_name: Option<&str>,
) -> Result<Vec<String>, String> {
    args_for_client_in_root(None, client_kind, settings, kind, room_name)
}

pub fn args_for_client_in_root(
    root: Option<&Path>,
    client_kind: ClientKind,
    settings: &Settings,
    kind: &str,
    room_name: Option<&str>,
) -> Result<Vec<String>, String> {
    let is_unity_client = matches!(client_kind, ClientKind::YgoPro2 | ClientKind::MdPro3);
    match kind {
        "deck-editor" => {
            if is_unity_client {
                if let Some(deck) = root.and_then(|dir| resolve_default_deck(dir, client_kind)) {
                    Ok(vec!["-d".into(), deck])
                } else {
                    Ok(Vec::new())
                }
            } else {
                Ok(vec!["-d".into()])
            }
        }
        "replay-list" => {
            if is_unity_client {
                Ok(Vec::new())
            } else {
                Ok(vec!["-r".into()])
            }
        }
        "regular" | "ladder" | "join" | "watch" => {
            if settings.player.launch_name.trim().is_empty() {
                return Err("Set a game login name in Settings first".into());
            }
            let mut values = vec![
                "-n".into(),
                settings.player.launch_name.clone(),
                "-h".into(),
                settings.server.game_host.clone(),
                "-p".into(),
                settings.server.game_port.to_string(),
            ];
            if kind == "ladder" {
                if client_kind.profile().supports_cli_k {
                    values.extend(["-w".into(), "TT".into(), "-k".into(), "-j".into()]);
                } else {
                    values.extend(["-w".into(), "TT".into()]);
                    if let Some(deck) = root.and_then(|dir| resolve_default_deck(dir, client_kind))
                    {
                        values.extend(["-d".into(), deck]);
                    }
                    values.push("-j".into());
                }
            } else if kind == "join" || kind == "watch" {
                let room = room_name.ok_or("Missing room name")?;
                if room.is_empty() || room.contains(['\0', '\n', '\r']) || room.len() > 160 {
                    return Err("Invalid room name".into());
                }
                if client_kind == ClientKind::MdPro3
                    && room.encode_utf16().count() > MDPRO3_MAX_ROOM_UTF16_LEN
                {
                    return Err(
                        "MDPro3 cannot pass room passwords of 20 or more characters via CLI; enter the room manually in MDPro3 or shorten the room name"
                            .into(),
                    );
                }
                values.extend(["-w".into(), room.into()]);
                if is_unity_client {
                    if let Some(deck) = root.and_then(|dir| resolve_default_deck(dir, client_kind))
                    {
                        values.extend(["-d".into(), deck]);
                    }
                }
                values.push("-j".into());
            }
            Ok(values)
        }
        _ => Err("Unknown game action".into()),
    }
}

pub fn launch(
    root: &Path,
    settings: &Settings,
    kind: &str,
    room_name: Option<&str>,
) -> Result<(), String> {
    let client_kind = client::detect_client(root);
    let arguments = args_for_client_in_root(Some(root), client_kind, settings, kind, room_name)?;
    if matches!(kind, "regular" | "ladder" | "join" | "watch") {
        let effective_room = match kind {
            "ladder" => Some("TT"),
            "join" | "watch" => room_name,
            _ => None,
        };
        prefill_client_config(root, client_kind, settings, effective_room);
    }
    spawn(root, settings, &arguments)
}

pub fn spawn(root: &Path, settings: &Settings, arguments: &[String]) -> Result<(), String> {
    let program = executable(root, settings)?;
    environment::prepare_launch(root, settings)?;
    let client_kind = client::detect_client(root);
    sync_client_language(root, client_kind, settings);
    Command::new(program)
        .current_dir(root)
        .args(arguments)
        .spawn()
        .map_err(|error| format!("Could not start the game: {error}"))?;
    Ok(())
}

pub fn launch_saved(root: &Path, kind: &str, filename: &str) -> Result<(), String> {
    let config = settings::load(root)?;
    if filename.contains(['/', '\\', '\0']) || filename.is_empty() {
        return Err("Invalid saved file name".into());
    }
    let argument = if kind == "deck" {
        filename
            .strip_suffix(".ydk")
            .ok_or("Deck name must end in .ydk")?
            .to_string()
    } else if kind == "replay" {
        if !filename.to_ascii_lowercase().ends_with(".yrp") {
            return Err("Replay name must end in .yrp".into());
        }
        filename.to_string()
    } else {
        return Err("Unknown saved file type".into());
    };
    let profile = client::profile_for(root);
    let directory = root.join(if kind == "deck" {
        profile.deck_dir
    } else {
        profile.replay_dir
    });
    let candidate = directory.join(filename);
    let resolved = candidate
        .canonicalize()
        .map_err(|_| "Saved file is missing")?;
    let allowed = directory
        .canonicalize()
        .map_err(|_| "Saved directory is missing")?;
    if !resolved.starts_with(&allowed) || !resolved.is_file() {
        return Err("Saved file is outside its directory".into());
    }
    if kind == "replay" && profile.kind == ClientKind::YgoPro2 {
        prefill_ygopro2_replay_config(root);
    }
    spawn(
        root,
        &config,
        &[
            if kind == "deck" {
                "-d".into()
            } else {
                "-r".into()
            },
            argument,
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> Settings {
        serde_json::from_str(settings::DEFAULT_CONFIG).unwrap()
    }

    #[test]
    fn launch_argument_order_is_stable() {
        let mut config = settings();
        config.player.launch_name = "玩家$secret with space".into();
        let regular = args(&config, "regular", None).unwrap();
        assert_eq!(
            regular,
            vec![
                "-n",
                "玩家$secret with space",
                "-h",
                "121.4.34.71",
                "-p",
                "7911"
            ]
        );
        let ladder = args(&config, "ladder", None).unwrap();
        assert_eq!(&ladder[6..], &["-w", "TT", "-k", "-j"]);
        let watch = args(&config, "watch", Some("M#Room")).unwrap();
        assert_eq!(&watch[6..], &["-w", "M#Room", "-j"]);
        let join = args(&config, "join", Some("M#Room")).unwrap();
        assert_eq!(join, watch);
        let protected = args(&config, "watch", Some("M#Room$secret with space")).unwrap();
        assert_eq!(&protected[6..], &["-w", "M#Room$secret with space", "-j"]);
        config.player.launch_name.clear();
        assert_eq!(args(&config, "deck-editor", None).unwrap(), vec!["-d"]);
        assert_eq!(args(&config, "replay-list", None).unwrap(), vec!["-r"]);
        assert!(args(&config, "ladder", None).is_err());
    }

    #[test]
    fn ygopro2_and_mdpro3_omit_k_for_ladder_but_keep_other_flags() {
        let mut config = settings();
        config.player.launch_name = "Duelist".into();
        for kind in [ClientKind::YgoPro2, ClientKind::MdPro3] {
            let ladder = args_for_client(kind, &config, "ladder", None).unwrap();
            assert_eq!(
                ladder,
                vec![
                    "-n",
                    "Duelist",
                    "-h",
                    "121.4.34.71",
                    "-p",
                    "7911",
                    "-w",
                    "TT",
                    "-j"
                ]
            );
            assert!(!ladder.iter().any(|arg| arg == "-k"));
            assert_eq!(
                args_for_client(kind, &config, "watch", Some("M#1")).unwrap(),
                vec![
                    "-n",
                    "Duelist",
                    "-h",
                    "121.4.34.71",
                    "-p",
                    "7911",
                    "-w",
                    "M#1",
                    "-j"
                ]
            );
            assert!(args_for_client(kind, &config, "deck-editor", None)
                .unwrap()
                .is_empty());
            assert!(args_for_client(kind, &config, "replay-list", None)
                .unwrap()
                .is_empty());
        }
        let koishi_ladder =
            args_for_client(ClientKind::KoishiPro, &config, "ladder", None).unwrap();
        assert_eq!(&koishi_ladder[6..], &["-w", "TT", "-k", "-j"]);
    }

    #[test]
    fn unity_clients_resolve_default_deck_for_editor_and_join_args() {
        let mut config = settings();
        config.player.launch_name = "Duelist".into();

        // MDPro3: uses DeckInUse from Data/config.conf when present in Deck/
        let md_root =
            std::env::temp_dir().join(format!("srvpro-mdpro3-deck-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(md_root.join("Data")).unwrap();
        fs::create_dir_all(md_root.join("Deck")).unwrap();
        fs::write(
            md_root.join("Data/config.conf"),
            "DuelPlayerName0->Old\r\nDeckInUse->八杰-HB\r\n",
        )
        .unwrap();
        fs::write(md_root.join("Deck/八杰-HB.ydk"), "#main\n").unwrap();
        fs::write(md_root.join("Deck/AAA.ydk"), "#main\n").unwrap();

        assert_eq!(
            args_for_client_in_root(
                Some(&md_root),
                ClientKind::MdPro3,
                &config,
                "deck-editor",
                None
            )
            .unwrap(),
            vec!["-d", "八杰-HB"]
        );
        assert_eq!(
            args_for_client_in_root(Some(&md_root), ClientKind::MdPro3, &config, "ladder", None)
                .unwrap(),
            vec![
                "-n",
                "Duelist",
                "-h",
                "121.4.34.71",
                "-p",
                "7911",
                "-w",
                "TT",
                "-d",
                "八杰-HB",
                "-j"
            ]
        );
        assert_eq!(
            args_for_client_in_root(
                Some(&md_root),
                ClientKind::MdPro3,
                &config,
                "watch",
                Some("M#Room")
            )
            .unwrap(),
            vec![
                "-n",
                "Duelist",
                "-h",
                "121.4.34.71",
                "-p",
                "7911",
                "-w",
                "M#Room",
                "-d",
                "八杰-HB",
                "-j"
            ]
        );
        let _ = fs::remove_dir_all(&md_root);

        // YGOPro2: falls back to first sorted .ydk when deckInUse is missing or invalid
        let y2_root =
            std::env::temp_dir().join(format!("srvpro-ygopro2-deck-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(y2_root.join("config")).unwrap();
        fs::create_dir_all(y2_root.join("deck")).unwrap();
        fs::write(y2_root.join("config/config.conf"), "deckInUse->Missing\n").unwrap();
        fs::write(y2_root.join("deck/beta.ydk"), "#main\n").unwrap();
        fs::write(y2_root.join("deck/alpha.ydk"), "#main\n").unwrap();

        assert_eq!(
            args_for_client_in_root(
                Some(&y2_root),
                ClientKind::YgoPro2,
                &config,
                "deck-editor",
                None
            )
            .unwrap(),
            vec!["-d", "alpha"]
        );
        let _ = fs::remove_dir_all(&y2_root);
    }

    #[test]
    fn mdpro3_rejects_room_passwords_of_20_or_more_utf16_units() {
        let mut config = settings();
        config.player.launch_name = "Duelist".into();
        let room_19 = "M#12345678901234567"; // 19 UTF-16 code units
        let room_20 = "M#123456789012345678"; // 20 UTF-16 code units
        assert_eq!(room_19.encode_utf16().count(), 19);
        assert_eq!(room_20.encode_utf16().count(), 20);

        assert!(args_for_client(ClientKind::MdPro3, &config, "watch", Some(room_19)).is_ok());
        assert!(args_for_client(ClientKind::MdPro3, &config, "watch", Some(room_20)).is_err());
        assert!(args_for_client(ClientKind::MdPro3, &config, "join", Some(room_20)).is_err());
        assert!(args_for_client(ClientKind::YgoPro2, &config, "watch", Some(room_20)).is_ok());
        assert!(
            args_for_client(ClientKind::VanillaYgoPro, &config, "watch", Some(room_20)).is_ok()
        );
    }

    #[test]
    fn prefill_client_config_updates_mdpro3_and_ygopro2_arrow_configs() {
        let mut config = settings();
        config.player.launch_name = "Player$123".into();
        config.server.game_host = "121.4.34.71".into();
        config.server.game_port = 7911;

        let md_root =
            std::env::temp_dir().join(format!("srvpro-mdpro3-cfg-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(md_root.join("Data")).unwrap();
        fs::write(
            md_root.join("Data/config.conf"),
            "Language->zh-CN\r\nDuelPlayerName0->Old\r\nHost->koishi.momobako.com\r\nPort->706\r\nPassword->OLD\r\n",
        )
        .unwrap();

        prefill_client_config(&md_root, ClientKind::MdPro3, &config, None);
        let updated = fs::read_to_string(md_root.join("Data/config.conf")).unwrap();
        assert!(updated.contains("Language->zh-CN\r\n"));
        assert!(updated.contains("DuelPlayerName0->Player$123\r\n"));
        assert!(updated.contains("Host->121.4.34.71\r\n"));
        assert!(updated.contains("Port->7911\r\n"));
        assert!(updated.contains("Password->@ui\r\n"));

        prefill_client_config(&md_root, ClientKind::MdPro3, &config, Some("TT"));
        let updated_tt = fs::read_to_string(md_root.join("Data/config.conf")).unwrap();
        assert!(updated_tt.contains("Password->TT\r\n"));
        let _ = fs::remove_dir_all(&md_root);

        let y2_root =
            std::env::temp_dir().join(format!("srvpro-ygopro2-cfg-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(y2_root.join("config")).unwrap();
        fs::write(
            y2_root.join("config/config.conf"),
            "name->OldName\nreplayShowAll->0\n",
        )
        .unwrap();
        prefill_client_config(&y2_root, ClientKind::YgoPro2, &config, Some("TT"));
        prefill_ygopro2_replay_config(&y2_root);
        let y2_updated = fs::read_to_string(y2_root.join("config/config.conf")).unwrap();
        assert_eq!(y2_updated, "name->Player$123\nreplayShowAll->1\n");
        let _ = fs::remove_dir_all(&y2_root);
    }

    #[test]
    fn sync_client_language_updates_all_mdpro3_language_keys() {
        let mut config = settings();
        config.ui.language = "ja".into();
        let md_root =
            std::env::temp_dir().join(format!("srvpro-mdpro3-lang-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(md_root.join("Data")).unwrap();
        fs::write(
            md_root.join("Data/config.conf"),
            "Language->zh-CN\r\nCardLanguage->zh-CN\r\nPrereleaseLanguage->zh-CN\r\nVoiceVol->0.8\r\n",
        )
        .unwrap();

        sync_client_language(&md_root, ClientKind::MdPro3, &config);
        let updated = fs::read_to_string(md_root.join("Data/config.conf")).unwrap();
        assert!(updated.contains("Language->ja-JP\r\n"));
        assert!(updated.contains("CardLanguage->ja-JP\r\n"));
        assert!(updated.contains("PrereleaseLanguage->ja-JP\r\n"));
        assert!(updated.contains("VoiceVol->0.8\r\n"));
        let _ = fs::remove_dir_all(&md_root);
    }

    #[test]
    fn executable_auto_resolves_for_ygopro2_and_mdpro3() {
        let config = settings();
        for (exe_name, data_dir) in [
            ("YGOPro2.exe", "YGOPro2_Data"),
            ("MDPro3.exe", "MDPro3_Data"),
        ] {
            let root =
                std::env::temp_dir().join(format!("srvpro-game-test-{}", uuid::Uuid::new_v4()));
            std::fs::create_dir_all(root.join(data_dir)).unwrap();
            std::fs::write(root.join(exe_name), b"stub").unwrap();
            let resolved = executable(&root, &config).unwrap();
            assert_eq!(
                resolved.file_name().and_then(|n| n.to_str()),
                Some(exe_name)
            );
            let _ = std::fs::remove_dir_all(root);
        }
    }
}
