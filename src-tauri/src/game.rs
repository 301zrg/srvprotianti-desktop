use crate::client::{self, ClientKind};
use crate::environment;
use crate::settings::{self, Settings};
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn executable(root: &Path, settings: &Settings) -> Result<PathBuf, String> {
    client::resolve_executable(root, settings)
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
    match kind {
        "deck-editor" => Ok(vec!["-d".into()]),
        "replay-list" => Ok(vec!["-r".into()]),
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
                    values.extend(["-w".into(), "TT".into(), "-j".into()]);
                }
            } else if kind == "join" || kind == "watch" {
                let room = room_name.ok_or("Missing room name")?;
                if room.is_empty() || room.contains(['\0', '\n', '\r']) || room.len() > 160 {
                    return Err("Invalid room name".into());
                }
                values.extend(["-w".into(), room.into(), "-j".into()]);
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
    let arguments = args_for_client(client_kind, settings, kind, room_name)?;
    spawn(root, settings, &arguments)
}

pub fn spawn(root: &Path, settings: &Settings, arguments: &[String]) -> Result<(), String> {
    let program = executable(root, settings)?;
    environment::prepare_launch(root, settings)?;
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
            assert_eq!(
                args_for_client(kind, &config, "deck-editor", None).unwrap(),
                vec!["-d"]
            );
            assert_eq!(
                args_for_client(kind, &config, "replay-list", None).unwrap(),
                vec!["-r"]
            );
        }
        let koishi_ladder =
            args_for_client(ClientKind::KoishiPro, &config, "ladder", None).unwrap();
        assert_eq!(&koishi_ladder[6..], &["-w", "TT", "-k", "-j"]);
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
