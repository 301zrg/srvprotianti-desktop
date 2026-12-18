use crate::{game, scripts, settings};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Component, Path, PathBuf};
use uuid::Uuid;

const REVISION: &str = "1103-201103-v8";
/// Older installed revisions this build upgrades in place.
const PREVIOUS_REVISIONS: &[&str] = &[
    "1103-201103-v1",
    "1103-201103-v2",
    "1103-201103-v3",
    "1103-201103-v4",
    "1103-201103-v5",
    "1103-201103-v6",
    "1103-201103-v7",
];
/// Upgrade only known, unmodified database and dictionary bytes.
/// v1 and v2 share en-US/ja-JP/ko-KR bytes and differ only in zh-CN.
/// v8 also updates KoishiPro locale dictionaries.
const PREVIOUS_REPLACEMENTS: &[(&str, &str)] = &[
    (
        "74d86a08815739ae2f5be0a0cd0a208f748129409e462fbdfc93a9f7704b749f",
        "zh-CN/cards.cdb",
    ),
    (
        "1312428d46115a71ac09d35a304a7f7452592a08c2d454e0179d9d25452e245d",
        "zh-CN/cards.cdb",
    ),
    (
        "d2467aab14bce45b43849540bc56574a2d9a4858ab5ea7942d7f7312b419242d",
        "en-US/cards.cdb",
    ),
    (
        "944b10f9594dbf6effba2cd3c739d61853f4688ba2ca0fe41bdc2b329ac740dd",
        "ja-JP/cards.cdb",
    ),
    (
        "6863eadb4b646c78d70e614cdd1464b9e24671833d6d16214dee90780788627e",
        "ko-KR/cards.cdb",
    ),
    (
        "a418dcf0f90686e056bd057d5001a783768fe4380745ed99d09204f0f356037f",
        "zh-CN/cards.cdb",
    ),
    (
        "b6065aae20f9c913b8b10de8690d385c9f4d8aa543dac57f2fd1fef5419974aa",
        "en-US/cards.cdb",
    ),
    (
        "d6b8be0668c531140a9ccad8f7e11f8d490d0ade2d45cbadf19531c2869a3e20",
        "ja-JP/cards.cdb",
    ),
    (
        "28fd0cc6f7c3d811cd2ebdf06fcb09e111898bbd5df3cfd335778fae49a5e082",
        "ko-KR/cards.cdb",
    ),
    (
        "dbe04ae2111503b3586fd07223b4f56f1e47419a40773a7a7c5ca82fd3ce6f7c",
        "en-US/cards.cdb",
    ),
    (
        "726f9467495e8ed271035d712f2584b6e981539690cbf4237f50229d9b0bc823",
        "en-US/strings.conf",
    ),
    (
        "5d3ee83941f2cbf2ff7cf3bc452be4210c5f0273af41a9a0f0a5bf2854bbf5d6",
        "ja-JP/cards.cdb",
    ),
    (
        "54718ad6eb701f2bbe1ec07fb0a52c09c4378a050a877857af555a1a1c77ef67",
        "ja-JP/strings.conf",
    ),
    (
        "a9b9d046a56c1e0f3fee1a17a4d59f26df378fab84f4e66d0268d0834d954a28",
        "ko-KR/cards.cdb",
    ),
    (
        "2e7f725d7a6ba9db978a70cb738559a47de6a6f8e7bad11cc33fc9e1bfa2cf44",
        "ko-KR/strings.conf",
    ),
    (
        "3b086ea654e2412e0b8a204a095372b8c7c8358e7fb3e7c5ecb135bb9be56d8a",
        "zh-CN/cards.cdb",
    ),
    (
        "f387fb5904f9e2c6977470f1240bf2ef68bf1d453b9cffa4b4f7711767a08191",
        "zh-CN/strings.conf",
    ),
    (
        "391486dc31dde9852a9f6baf3125ff534dd780f5b3598f458c19c292c2ff5d40",
        "en-US/cards.cdb",
    ),
    (
        "52459e1394f399b7e344ef64351a18a3cc4323466f8eeb47e6404611fc65d845",
        "ja-JP/cards.cdb",
    ),
    (
        "43189d29601a29c9deca37d8cdd7e20f055a89f84ab33fc06936dc42df570827",
        "ko-KR/cards.cdb",
    ),
    (
        "bb134201a3c0d00bf3877958e27209f304e46145171db3f6147da0fcd8a9618b",
        "zh-CN/cards.cdb",
    ),
    (
        "33522c40a160597e4d4d22bae642bef41b1e85e68c5502b9dd415e4d6f386ffd",
        "en-US/cards.cdb",
    ),
    (
        "8c508baabd25a0b668e5994c7f6df8bcf7fae232aad1f15331da17ccc142db46",
        "ja-JP/cards.cdb",
    ),
    (
        "60cd691a907a216b8115a22555a071d1fe79614f8d15815a12eff65cd7e53488",
        "ko-KR/cards.cdb",
    ),
    (
        "ce358393cf90618e461217edf27e866b04f000694b3a61c1b6edcef865ed4a0a",
        "zh-CN/cards.cdb",
    ),
    (
        "2792fef1da2eaec8a3afd96c14107f87ad301ffdfe1e6cfa155078018402ba07",
        "en-US/cards.cdb",
    ),
    (
        "4985f1bf6d1795cbab28295db862205b5cba3e7e69db0cb1d5873aa667139c1d",
        "ja-JP/cards.cdb",
    ),
    (
        "63f5ab8c53d88f1c5f7644588b2cb4e9903038fbeaa62792d6a8e6c73402c34c",
        "ko-KR/cards.cdb",
    ),
    (
        "b23ee33e0bba77e3d5d3d1d04e2b94b420c7609369784f88ce96b3be0426f438",
        "zh-CN/cards.cdb",
    ),
];
const LANGUAGES: [(&str, &str); 4] = [
    ("zh", "zh-CN"),
    ("ja", "ja-JP"),
    ("en", "en-US"),
    ("ko", "ko-KR"),
];

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    path: String,
    original_sha256: Option<String>,
    managed_sha256: Option<String>,
    #[serde(default)]
    pending_previous_sha256: Option<String>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct InstallState {
    schema_version: u32,
    revision: String,
    kind: String,
    backup_id: String,
    phase: String,
    entries: Vec<Entry>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StateView {
    installed: bool,
    revision: Option<String>,
    kind: Option<String>,
    needs_recovery: bool,
}

fn state_path(root: &Path) -> PathBuf {
    settings::data_dir(root).join("environment-state.json")
}

fn backup_root(root: &Path, state: &InstallState) -> Result<PathBuf, String> {
    Uuid::parse_str(&state.backup_id).map_err(|_| "Invalid environment backup ID")?;
    checked_path(
        root,
        &format!(
            "srvprotianti-desktop-data/environment-backups/{}",
            state.backup_id
        ),
    )
}

fn asset_root(root: &Path) -> (PathBuf, bool) {
    let portable = settings::data_dir(root).join("resources").join(REVISION);
    if portable.exists() || !cfg!(debug_assertions) {
        (portable, true)
    } else {
        #[cfg(debug_assertions)]
        {
            (
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("resources")
                    .join("environment")
                    .join(REVISION),
                false,
            )
        }
        #[cfg(not(debug_assertions))]
        {
            (portable, true)
        }
    }
}

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn validate_relative(relative: &str) -> Result<(), String> {
    let path = Path::new(relative);
    if path.as_os_str().is_empty()
        || path
            .components()
            .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err("Invalid environment file path".into());
    }
    Ok(())
}

fn checked_path(root: &Path, relative: &str) -> Result<PathBuf, String> {
    validate_relative(relative)?;
    let mut path = root.to_path_buf();
    for component in Path::new(relative).components() {
        path.push(component.as_os_str());
        if let Ok(metadata) = fs::symlink_metadata(&path) {
            if settings::is_link_or_reparse(&metadata) {
                return Err(format!("Environment path is a link: {relative}"));
            }
        }
    }
    Ok(path)
}

/// Returns a server list with exactly one 706 Ladder entry for the configured game address.
fn with_ladder_server(original: &[u8], host: &str, port: u16) -> Result<String, String> {
    let text = std::str::from_utf8(original).map_err(|_| "servers.conf is not UTF-8")?;
    let mut updated = text
        .lines()
        .filter(|line| !line.starts_with("706 Ladder|"))
        .collect::<Vec<_>>()
        .join("\n");
    if !updated.is_empty() {
        updated.push('\n');
    }
    updated.push_str(&format!("706 Ladder|{host}:{port}\n"));
    Ok(updated)
}

fn read_if_exists(path: &Path) -> Result<Option<Vec<u8>>, String> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("Cannot read {}: {error}", path.display())),
    }
}

fn save_state(root: &Path, state: &InstallState) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(state).map_err(|error| error.to_string())?;
    settings::atomic_write(&state_path(root), &bytes)
}

fn load_state(root: &Path) -> Result<Option<InstallState>, String> {
    let path = state_path(root);
    let Some(bytes) = read_if_exists(&path)? else {
        return Ok(None);
    };
    let state: InstallState = serde_json::from_slice(&bytes)
        .map_err(|error| format!("Environment state is damaged; keep its backups: {error}"))?;
    if state.schema_version != 1
        || (state.revision != REVISION && !PREVIOUS_REVISIONS.contains(&state.revision.as_str()))
    {
        return Err("Unsupported environment state; keep its backups".into());
    }
    backup_root(root, &state)?;
    for entry in &state.entries {
        validate_relative(&entry.path)?;
    }
    Ok(Some(state))
}

pub fn state(root: &Path) -> Result<StateView, String> {
    let state = load_state(root)?;
    Ok(StateView {
        installed: state.as_ref().is_some_and(|value| value.phase == "active"),
        revision: state.as_ref().map(|value| value.revision.clone()),
        kind: state.as_ref().map(|value| value.kind.clone()),
        needs_recovery: state.as_ref().is_some_and(|value| value.phase != "active"),
    })
}

fn ensure_stopped(root: &Path) -> Result<settings::Settings, String> {
    let config = settings::load(root)?;
    game::executable(root, &config)?;
    if scripts::game_running(root, &config.game.executable) {
        return Err("Close the game before changing the 1103 environment".into());
    }
    Ok(config)
}

fn asset(root: &Path, name: &str) -> Result<Vec<u8>, String> {
    validate_relative(name)?;
    let (base, portable) = asset_root(root);
    let relative = format!("srvprotianti-desktop-data/resources/{REVISION}/{name}");
    let path = if portable {
        checked_path(root, &relative)?
    } else {
        let mut path = base.clone();
        for component in Path::new(name).components() {
            path.push(component.as_os_str());
            let metadata = fs::symlink_metadata(&path)
                .map_err(|error| format!("Missing bundled environment resource: {error}"))?;
            if settings::is_link_or_reparse(&metadata) {
                return Err("Bundled resource path is a link".into());
            }
        }
        path
    };
    fs::read(path).map_err(|error| format!("Missing bundled environment resource: {error}"))
}

fn verified_assets(root: &Path) -> Result<(), String> {
    let manifest: serde_json::Value = serde_json::from_slice(&asset(root, "manifest.json")?)
        .map_err(|error| format!("Invalid environment manifest: {error}"))?;
    if manifest["revision"] != REVISION || manifest["cardCount"] != 5392 {
        return Err("Unexpected environment resource version".into());
    }
    let banlist = asset(root, "lflist.conf")?;
    if manifest["banlistSha256"].as_str() != Some(hash(&banlist).as_str()) {
        return Err("Bundled banlist failed integrity check".into());
    }
    for (_, locale) in LANGUAGES {
        for (name, key) in [
            ("cards.cdb", "cardsSha256"),
            ("strings.conf", "stringsSha256"),
        ] {
            let bytes = asset(root, &format!("{locale}/{name}"))?;
            if manifest["locales"][locale][key].as_str() != Some(hash(&bytes).as_str()) {
                return Err(format!("Bundled {locale}/{name} failed integrity check"));
            }
        }
    }
    Ok(())
}

fn snapshot(root: &Path, state: &mut InstallState, relative: &str) -> Result<(), String> {
    if state.entries.iter().any(|entry| entry.path == relative) {
        return Ok(());
    }
    let path = checked_path(root, relative)?;
    let original = read_if_exists(&path)?;
    if let Some(bytes) = &original {
        if !path.is_file() {
            return Err(format!("Environment target is not a file: {relative}"));
        }
        let backup = checked_path(&backup_root(root, state)?, relative)?;
        settings::atomic_write(&backup, bytes)?;
    }
    state.entries.push(Entry {
        path: relative.into(),
        original_sha256: original.as_ref().map(|bytes| hash(bytes)),
        managed_sha256: original.as_ref().map(|bytes| hash(bytes)),
        pending_previous_sha256: None,
    });
    save_state(root, state)
}

fn verify_managed(root: &Path, entry: &Entry) -> Result<(), String> {
    let path = checked_path(root, &entry.path)?;
    if entry.path == "system_user.conf" {
        // The game rewrites this file on exit (for example, after changing nickname).
        // We own only the environment keys, so unrelated edits must not block recovery.
        if let Some(bytes) = read_if_exists(&path)? {
            std::str::from_utf8(&bytes).map_err(|_| "Game configuration is not UTF-8")?;
        }
        return Ok(());
    }
    let current = read_if_exists(&path)?.as_ref().map(|bytes| hash(bytes));
    if current != entry.managed_sha256 {
        return Err(format!(
            "Environment file changed outside the assistant: {}. Restore it manually or keep the backup before retrying",
            entry.path
        ));
    }
    Ok(())
}

fn verify_recoverable(root: &Path, entry: &Entry) -> Result<(), String> {
    let path = checked_path(root, &entry.path)?;
    let current = read_if_exists(&path)?.as_ref().map(|bytes| hash(bytes));
    let previous = entry
        .pending_previous_sha256
        .as_ref()
        .map(|value| {
            if value == "__missing__" {
                None
            } else {
                Some(value.clone())
            }
        })
        .unwrap_or(None);
    if current == entry.managed_sha256
        || current == entry.original_sha256
        || (entry.pending_previous_sha256.is_some() && current == previous)
    {
        Ok(())
    } else {
        Err(format!(
            "Environment file changed outside the assistant: {}. Keep its backup and review before restoring",
            entry.path
        ))
    }
}

fn put(root: &Path, state: &mut InstallState, relative: &str, bytes: &[u8]) -> Result<(), String> {
    snapshot(root, state, relative)?;
    let entry = state
        .entries
        .iter_mut()
        .find(|entry| entry.path == relative)
        .unwrap();
    verify_managed(root, entry)?;
    entry.pending_previous_sha256 = Some(
        entry
            .managed_sha256
            .clone()
            .unwrap_or_else(|| "__missing__".into()),
    );
    entry.managed_sha256 = Some(hash(bytes));
    save_state(root, state)?; // Journal the intended bytes before replacing the target.
    let path = checked_path(root, relative)?;
    settings::atomic_write(&path, bytes)?;
    let entry = state
        .entries
        .iter_mut()
        .find(|entry| entry.path == relative)
        .unwrap();
    entry.pending_previous_sha256 = None;
    save_state(root, state)
}

fn stage_cdb(root: &Path, state: &mut InstallState, relative: &str) -> Result<(), String> {
    snapshot(root, state, relative)?;
    let entry = state
        .entries
        .iter_mut()
        .find(|entry| entry.path == relative)
        .unwrap();
    verify_managed(root, entry)?;
    entry.pending_previous_sha256 = Some(
        entry
            .managed_sha256
            .clone()
            .unwrap_or_else(|| "__missing__".into()),
    );
    entry.managed_sha256 = None;
    save_state(root, state)?;
    let path = checked_path(root, relative)?;
    if path.exists() {
        fs::remove_file(&path).map_err(|error| format!("Cannot stage {relative}: {error}"))?;
    }
    let entry = state
        .entries
        .iter_mut()
        .find(|entry| entry.path == relative)
        .unwrap();
    entry.pending_previous_sha256 = None;
    save_state(root, state)
}

fn collect_files(root: &Path, directory: &str, output: &mut Vec<String>) -> Result<(), String> {
    let path = checked_path(root, directory)?;
    for item in fs::read_dir(&path).map_err(|error| format!("Cannot read {directory}: {error}"))? {
        let item = item.map_err(|error| error.to_string())?;
        let name = item.file_name().to_string_lossy().into_owned();
        let relative = format!("{directory}/{name}");
        let metadata = fs::symlink_metadata(item.path()).map_err(|error| error.to_string())?;
        if settings::is_link_or_reparse(&metadata) {
            return Err(format!("Locale path is a link: {relative}"));
        }
        if metadata.is_dir() {
            collect_files(root, &relative, output)?;
        } else if metadata.is_file() {
            output.push(relative);
        } else {
            return Err(format!("Unsupported locale item: {relative}"));
        }
    }
    Ok(())
}

fn config_values(original: &[u8], updates: &[(&str, String)]) -> Result<Vec<u8>, String> {
    let text = std::str::from_utf8(original).map_err(|_| "Game configuration is not UTF-8")?;
    let mut result = String::new();
    let mut found = vec![false; updates.len()];
    for line in text.lines() {
        let key = line.split_once('=').map(|(key, _)| key.trim());
        if let Some((index, (_, value))) = updates
            .iter()
            .enumerate()
            .find(|(_, (candidate, _))| Some(*candidate) == key)
        {
            if !found[index] {
                result.push_str(&format!("{} = {value}\n", updates[index].0));
                found[index] = true;
            }
        } else {
            result.push_str(line);
            result.push('\n');
        }
    }
    for (index, (key, value)) in updates.iter().enumerate() {
        if !found[index] {
            result.push_str(&format!("{key} = {value}\n"));
        }
    }
    Ok(result.into_bytes())
}

fn config_key(line: &str) -> Option<&str> {
    line.split_once('=')
        .map(|(key, _)| key.trim().trim_start_matches('\u{feff}'))
}

fn restored_config_values(
    current: &[u8],
    original: Option<&[u8]>,
    kind: &str,
) -> Result<Vec<u8>, String> {
    let current = std::str::from_utf8(current).map_err(|_| "Game configuration is not UTF-8")?;
    let original = original
        .map(|bytes| {
            std::str::from_utf8(bytes).map_err(|_| "Original game configuration is not UTF-8")
        })
        .transpose()?
        .unwrap_or("");
    let keys: &[&str] = if kind == "koishipro" {
        &["use_lflist", "default_lflist", "locale"]
    } else {
        &["use_lflist", "default_lflist"]
    };
    let original_lines: Vec<Vec<&str>> = keys
        .iter()
        .map(|key| {
            original
                .lines()
                .filter(|line| config_key(line) == Some(*key))
                .collect()
        })
        .collect();
    let mut inserted = vec![false; keys.len()];
    let mut lines = Vec::new();
    for line in current.lines() {
        if let Some(index) = keys.iter().position(|key| config_key(line) == Some(*key)) {
            if !inserted[index] {
                lines.extend(original_lines[index].iter().copied());
                inserted[index] = true;
            }
        } else {
            lines.push(line);
        }
    }
    for (index, originals) in original_lines.iter().enumerate() {
        if !inserted[index] {
            lines.extend(originals.iter().copied());
        }
    }
    let newline = if current.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let mut result = lines.join(newline);
    if current.ends_with('\n') && !lines.is_empty() {
        result.push_str(newline);
    }
    Ok(result.into_bytes())
}

fn restored_config_file(
    root: &Path,
    state: &InstallState,
    entry: &Entry,
) -> Result<Option<Vec<u8>>, String> {
    let original = if let Some(expected) = &entry.original_sha256 {
        let backup = checked_path(&backup_root(root, state)?, &entry.path)?;
        let bytes =
            fs::read(&backup).map_err(|error| format!("Missing environment backup: {error}"))?;
        if hash(&bytes) != *expected {
            return Err(format!(
                "Environment backup checksum mismatch: {}",
                entry.path
            ));
        }
        Some(bytes)
    } else {
        None
    };
    let current = read_if_exists(&checked_path(root, &entry.path)?)?;
    match current {
        None => Ok(original),
        Some(bytes) => {
            let merged = restored_config_values(&bytes, original.as_deref(), &state.kind)?;
            if original.is_none() && merged.iter().all(|byte| byte.is_ascii_whitespace()) {
                Ok(None)
            } else {
                Ok(Some(merged))
            }
        }
    }
}

fn ensure_banlist(root: &Path, state: &mut InstallState) -> Result<(), String> {
    let relative = "expansions/lflist.conf";
    let existing = if let Some(entry) = state.entries.iter().find(|entry| entry.path == relative) {
        if entry.original_sha256.is_some() {
            fs::read(checked_path(&backup_root(root, state)?, relative)?)
                .map_err(|error| format!("Missing original banlist backup: {error}"))?
        } else {
            Vec::new()
        }
    } else {
        read_if_exists(&checked_path(root, relative)?)?.unwrap_or_default()
    };
    let mut result = asset(root, "lflist.conf")?;
    if existing.starts_with(&result) {
        return put(root, state, relative, &existing);
    }
    if !result.ends_with(b"\n") {
        result.push(b'\n');
    }
    result.extend_from_slice(&existing);
    put(root, state, relative, &result)
}

fn install_koishi(
    root: &Path,
    state: &mut InstallState,
    config: &settings::Settings,
) -> Result<(), String> {
    for (_, locale) in LANGUAGES {
        let source = format!("locales/{locale}");
        let target = format!("locales/1103_{locale}");
        let mut files = Vec::new();
        collect_files(root, &source, &mut files)?;
        if !files
            .iter()
            .any(|file| file == &format!("{source}/cards.cdb"))
        {
            return Err(format!("Missing base locale card database: {source}"));
        }
        for file in files {
            let suffix = file.strip_prefix(&source).unwrap();
            let content =
                fs::read(checked_path(root, &file)?).map_err(|error| error.to_string())?;
            put(root, state, &format!("{target}{suffix}"), &content)?;
        }
        put(
            root,
            state,
            &format!("{target}/cards.cdb"),
            &asset(root, &format!("{locale}/cards.cdb"))?,
        )?;
        put(
            root,
            state,
            &format!("{target}/strings.conf"),
            &asset(root, &format!("{locale}/strings.conf"))?,
        )?;
        let server_file = format!("{target}/servers.conf");
        let original = read_if_exists(&checked_path(root, &server_file)?)?.unwrap_or_default();
        let updated =
            with_ladder_server(&original, &config.server.game_host, config.server.game_port)?;
        put(root, state, &server_file, updated.as_bytes())?;
    }
    Ok(())
}

fn apply_locale_and_config(
    root: &Path,
    state: &mut InstallState,
    config: &settings::Settings,
) -> Result<(), String> {
    let locale = LANGUAGES
        .iter()
        .find(|(language, _)| *language == config.ui.language.as_str())
        .map(|(_, locale)| *locale)
        .ok_or("Unsupported resource language")?;
    if state.kind == "ygopro" {
        put(
            root,
            state,
            "cards.cdb",
            &asset(root, &format!("{locale}/cards.cdb"))?,
        )?;
    }
    let relative = "system_user.conf";
    let old = read_if_exists(&checked_path(root, relative)?)?.unwrap_or_default();
    let mut updates = vec![
        ("use_lflist", "1".to_string()),
        ("default_lflist", "0".to_string()),
    ];
    if state.kind == "koishipro" {
        updates.push(("locale", format!("1103_{locale}")));
    }
    put(root, state, relative, &config_values(&old, &updates)?)?;
    Ok(())
}

fn stage_expansion_databases(root: &Path, state: &mut InstallState) -> Result<(), String> {
    let directory = checked_path(root, "expansions")?;
    fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    for item in fs::read_dir(directory).map_err(|error| error.to_string())? {
        let item = item.map_err(|error| error.to_string())?;
        let name = item.file_name().to_string_lossy().into_owned();
        if name.to_ascii_lowercase().ends_with(".cdb") {
            let relative = format!("expansions/{name}");
            stage_cdb(root, state, &relative)?;
        }
    }
    Ok(())
}

/// Upgrades an active legacy installation in place. Nothing is written unless every
/// managed file still matches its record and the game is closed; a failed write
/// falls back to the player's original files, like any other environment write.
fn migrate(
    root: &Path,
    state: &mut InstallState,
    replacements: &[(&str, &str)],
    running: &dyn Fn() -> bool,
) -> Result<(), String> {
    if state.revision == REVISION {
        return Ok(());
    }
    if state.phase != "active" {
        return Err("The 1103 environment needs recovery. Close the game, then use Settings > Restore original environment before launching".into());
    }
    verified_assets(root)?;
    for entry in &state.entries {
        verify_managed(root, entry)?;
    }
    let targets: Vec<(String, String)> = state
        .entries
        .iter()
        .filter_map(|entry| {
            let managed = entry.managed_sha256.as_deref()?;
            replacements
                .iter()
                .find(|(sha256, _)| *sha256 == managed)
                .map(|(_, name)| (entry.path.clone(), (*name).to_string()))
        })
        .collect();
    if targets.is_empty() {
        state.revision = REVISION.into();
        return save_state(root, state);
    }
    if running() {
        return Err("Close the running game before updating the 1103 card database".into());
    }
    state.phase = "installing".into();
    save_state(root, state)?;
    let result = (|| {
        for (path, name) in &targets {
            let bytes = asset(root, name)?;
            put(root, state, path, &bytes)?;
        }
        state.revision = REVISION.into();
        state.phase = "active".into();
        save_state(root, state)
    })();
    if let Err(error) = result {
        let rollback = restore_inner(root, state);
        return Err(match rollback {
            Ok(()) => format!("1103 card database update rolled back to the original files; reinstall the environment: {error}"),
            Err(recovery) => {
                format!("1103 card database update stopped: {error}; recovery needed: {recovery}")
            }
        });
    }
    Ok(())
}

pub fn install(root: &Path) -> Result<StateView, String> {
    let config = ensure_stopped(root)?;
    verified_assets(root)?;
    let kind = if scripts::is_koishipro(root)? {
        "koishipro"
    } else {
        "ygopro"
    };
    let mut state = if let Some(mut state) = load_state(root)? {
        if state.phase != "active" || state.kind != kind {
            return Err("Environment needs recovery or the game executable changed".into());
        }
        migrate(root, &mut state, PREVIOUS_REPLACEMENTS, &|| {
            scripts::game_running(root, &config.game.executable)
        })?;
        for entry in &state.entries {
            verify_managed(root, entry)?;
        }
        state
    } else {
        InstallState {
            schema_version: 1,
            revision: REVISION.into(),
            kind: kind.into(),
            backup_id: Uuid::new_v4().to_string(),
            phase: "installing".into(),
            entries: Vec::new(),
        }
    };
    state.phase = "installing".into();
    save_state(root, &state)?;
    let result = (|| {
        stage_expansion_databases(root, &mut state)?;
        if kind == "koishipro" {
            install_koishi(root, &mut state, &config)?;
        }
        ensure_banlist(root, &mut state)?;
        apply_locale_and_config(root, &mut state, &config)?;
        state.phase = "active".into();
        save_state(root, &state)
    })();
    if let Err(error) = result {
        let rollback = restore_inner(root, &mut state);
        return Err(match rollback {
            Ok(()) => format!("Environment installation rolled back: {error}"),
            Err(recovery) => {
                format!("Environment installation stopped: {error}; recovery needed: {recovery}")
            }
        });
    }
    self::state(root)
}

fn restore_inner(root: &Path, state: &mut InstallState) -> Result<(), String> {
    state.phase = "restoring".into();
    save_state(root, state)?;
    let config_restore = state
        .entries
        .iter()
        .find(|entry| entry.path == "system_user.conf")
        .map(|entry| restored_config_file(root, state, entry))
        .transpose()?;
    // Check immutable resources before touching any target. The game's mutable
    // configuration was merged above so unrelated player settings survive.
    for entry in &state.entries {
        if entry.path != "system_user.conf" {
            verify_recoverable(root, entry)?;
        }
    }
    for entry in state.entries.iter().rev() {
        let path = checked_path(root, &entry.path)?;
        if entry.path == "system_user.conf" {
            match config_restore
                .as_ref()
                .expect("configuration restore was prepared")
            {
                Some(bytes) => settings::atomic_write(&path, bytes)?,
                None if path.exists() => {
                    fs::remove_file(&path).map_err(|error| error.to_string())?
                }
                None => {}
            }
            continue;
        }
        if entry.original_sha256.is_some() {
            let backup = checked_path(&backup_root(root, state)?, &entry.path)?;
            let bytes = fs::read(&backup)
                .map_err(|error| format!("Missing environment backup: {error}"))?;
            if Some(hash(&bytes)) != entry.original_sha256 {
                return Err(format!(
                    "Environment backup checksum mismatch: {}",
                    entry.path
                ));
            }
            settings::atomic_write(&path, &bytes)?;
        } else if path.exists() {
            fs::remove_file(&path).map_err(|error| error.to_string())?;
        }
    }
    for (_, locale) in LANGUAGES {
        let directory = checked_path(root, &format!("locales/1103_{locale}"))?;
        if directory.exists() {
            let _ = fs::remove_dir(&directory); // Only remove a directory that became empty.
        }
    }
    fs::remove_file(state_path(root)).map_err(|error| error.to_string())?;
    Ok(())
}

pub fn restore(root: &Path) -> Result<StateView, String> {
    ensure_stopped(root)?;
    let Some(mut state) = load_state(root)? else {
        return self::state(root);
    };
    restore_inner(root, &mut state)?;
    self::state(root)
}

pub fn prepare_launch(root: &Path, config: &settings::Settings) -> Result<(), String> {
    let Some(mut state) = load_state(root)? else {
        return Ok(());
    };
    if state.phase != "active" {
        return Err("The 1103 environment needs recovery. Close the game, then use Settings > Restore original environment before launching".into());
    }
    migrate(root, &mut state, PREVIOUS_REPLACEMENTS, &|| {
        scripts::game_running(root, &config.game.executable)
    })?;
    verified_assets(root)?;
    for entry in &state.entries {
        verify_managed(root, entry)?;
    }
    // A live game may read the same files; launch without rewriting only when the
    // selected language and server are already synchronized.
    let locale = LANGUAGES
        .iter()
        .find(|(language, _)| *language == config.ui.language.as_str())
        .map(|(_, locale)| *locale)
        .ok_or("Unsupported resource language")?;
    let old_config = read_if_exists(&checked_path(root, "system_user.conf")?)?.unwrap_or_default();
    let mut updates = vec![
        ("use_lflist", "1".to_string()),
        ("default_lflist", "0".to_string()),
    ];
    if state.kind == "koishipro" {
        updates.push(("locale", format!("1103_{locale}")));
    }
    let mut needs_sync = config_values(&old_config, &updates)? != old_config;
    if state.kind == "ygopro" {
        needs_sync |= read_if_exists(&checked_path(root, "cards.cdb")?)?
            != Some(asset(root, &format!("{locale}/cards.cdb"))?);
    }
    let expansion_dir = checked_path(root, "expansions")?;
    if expansion_dir.exists() {
        for item in fs::read_dir(expansion_dir).map_err(|error| error.to_string())? {
            let name = item
                .map_err(|error| error.to_string())?
                .file_name()
                .to_string_lossy()
                .into_owned();
            if name.to_ascii_lowercase().ends_with(".cdb") {
                needs_sync = true;
            }
        }
    }
    if state.kind == "koishipro" {
        for (_, locale) in LANGUAGES {
            let relative = format!("locales/1103_{locale}/servers.conf");
            let old = read_if_exists(&checked_path(root, &relative)?)?.unwrap_or_default();
            let expected =
                with_ladder_server(&old, &config.server.game_host, config.server.game_port)?;
            if expected.as_bytes() != old.as_slice() {
                needs_sync = true;
            }
        }
    }
    if !needs_sync {
        return Ok(());
    }
    if scripts::game_running(root, &config.game.executable) {
        return Err(
            "Close the running game before changing 1103 language or server resources".into(),
        );
    }
    state.phase = "installing".into();
    save_state(root, &state)?;
    let result = (|| {
        stage_expansion_databases(root, &mut state)?;
        if state.kind == "koishipro" {
            // Refresh all four server lists when the saved game address changes.
            for (_, locale) in LANGUAGES {
                let relative = format!("locales/1103_{locale}/servers.conf");
                let old = read_if_exists(&checked_path(root, &relative)?)?.unwrap_or_default();
                let result =
                    with_ladder_server(&old, &config.server.game_host, config.server.game_port)?;
                put(root, &mut state, &relative, result.as_bytes())?;
            }
        }
        apply_locale_and_config(root, &mut state, config)?;
        state.phase = "active".into();
        save_state(root, &state)
    })();
    if let Err(error) = result {
        let recovery = restore_inner(root, &mut state);
        return Err(match recovery {
            Ok(()) => format!("Environment update rolled back: {error}"),
            Err(failure) => {
                format!("Environment update failed: {error}; recovery needed: {failure}")
            }
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn server_list_keeps_other_entries_and_replaces_the_ladder_address() {
        assert_eq!(
            with_ladder_server(b"", "example.test", 7911).unwrap(),
            "706 Ladder|example.test:7911\n"
        );
        assert_eq!(
            with_ladder_server(b"Other|a:1\n706 Ladder|old:1\nMore|b:2", "new.test", 7912).unwrap(),
            "Other|a:1\nMore|b:2\n706 Ladder|new.test:7912\n"
        );
        assert!(with_ladder_server(&[0xff], "x", 1).is_err());
    }

    #[test]
    fn config_keys_are_replaced_without_erasing_other_settings() {
        let original = b"sound = 1\nlocale = old\nuse_lflist = 0\n";
        let output = config_values(
            original,
            &[
                ("locale", "1103_zh-CN".into()),
                ("default_lflist", "0".into()),
            ],
        )
        .unwrap();
        let text = String::from_utf8(output).unwrap();
        assert!(text.contains("sound = 1\n"));
        assert!(text.contains("locale = 1103_zh-CN\n"));
        assert!(text.contains("default_lflist = 0\n"));
        assert!(!text.contains("locale = old"));
    }

    #[test]
    fn unsafe_relative_path_is_rejected() {
        for path in ["../cards.cdb", "/cards.cdb", "locales/../cards.cdb", ""] {
            assert!(validate_relative(path).is_err());
        }
    }

    fn fixture(koishi: bool) -> PathBuf {
        let root = std::env::temp_dir().join(format!("srvpro-environment-test-{}", Uuid::new_v4()));
        fs::create_dir_all(root.join("expansions")).unwrap();
        fs::write(
            root.join("ygopro.exe"),
            if koishi {
                &b"MZ KoishiPro"[..]
            } else {
                &b"MZ"[..]
            },
        )
        .unwrap();
        fs::write(root.join("cards.cdb"), b"original root database").unwrap();
        fs::write(
            root.join("system_user.conf"),
            b"sound = 1\nlocale = zh-CN\n",
        )
        .unwrap();
        fs::write(root.join("expansions/extra.cdb"), b"extra database").unwrap();
        fs::write(root.join("expansions/lflist.conf"), b"!Other list\n123 0\n").unwrap();
        if koishi {
            for (_, locale) in LANGUAGES {
                let path = root.join("locales").join(locale);
                fs::create_dir_all(&path).unwrap();
                fs::write(path.join("cards.cdb"), b"base database").unwrap();
                fs::write(path.join("strings.conf"), b"base strings").unwrap();
                fs::write(path.join("servers.conf"), b"Existing|host:123\n").unwrap();
                fs::write(path.join("bot.conf"), b"bot config").unwrap();
            }
        }
        root
    }

    #[test]
    fn original_ygopro_files_survive_install_language_change_and_restore() {
        let root = fixture(false);
        let mut config = settings::load(&root).unwrap();
        assert!(install(&root).unwrap().installed);
        assert!(!root.join("expansions/extra.cdb").exists());
        assert_eq!(
            fs::read(root.join("cards.cdb")).unwrap(),
            asset(&root, "zh-CN/cards.cdb").unwrap()
        );
        let installed_banlist = fs::read(root.join("expansions/lflist.conf")).unwrap();
        assert!(installed_banlist.starts_with(&asset(&root, "lflist.conf").unwrap()));
        assert!(installed_banlist.ends_with(b"!Other list\n123 0\n"));
        config.ui.language = "ja".into();
        prepare_launch(&root, &config).unwrap();
        assert_eq!(
            fs::read(root.join("cards.cdb")).unwrap(),
            asset(&root, "ja-JP/cards.cdb").unwrap()
        );
        assert!(!prepare_launch(&root, &config).is_err());
        restore(&root).unwrap();
        assert_eq!(
            fs::read(root.join("cards.cdb")).unwrap(),
            b"original root database"
        );
        assert_eq!(
            fs::read(root.join("expansions/extra.cdb")).unwrap(),
            b"extra database"
        );
        assert_eq!(
            fs::read(root.join("expansions/lflist.conf")).unwrap(),
            b"!Other list\n123 0\n"
        );
        assert_eq!(
            fs::read(root.join("system_user.conf")).unwrap(),
            b"sound = 1\nlocale = zh-CN\n"
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn koishi_clones_four_locales_and_restores_existing_custom_locale() {
        let root = fixture(true);
        let custom = root.join("locales/1103_zh-CN");
        fs::create_dir_all(&custom).unwrap();
        fs::write(custom.join("cards.cdb"), b"existing custom database").unwrap();
        install(&root).unwrap();
        for (_, locale) in LANGUAGES {
            let path = root.join("locales").join(format!("1103_{locale}"));
            assert_eq!(
                fs::read(path.join("cards.cdb")).unwrap(),
                asset(&root, &format!("{locale}/cards.cdb")).unwrap()
            );
            assert!(fs::read_to_string(path.join("servers.conf"))
                .unwrap()
                .contains("706 Ladder|121.4.34.71:7911"));
            assert_eq!(fs::read(path.join("bot.conf")).unwrap(), b"bot config");
        }
        assert!(fs::read_to_string(root.join("system_user.conf"))
            .unwrap()
            .contains("locale = 1103_zh-CN"));
        restore(&root).unwrap();
        assert_eq!(
            fs::read(custom.join("cards.cdb")).unwrap(),
            b"existing custom database"
        );
        assert!(!root.join("locales/1103_ja-JP/cards.cdb").exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn koishi_game_config_changes_do_not_block_launch_sync() {
        let root = fixture(true);
        fs::write(
            root.join("system_user.conf"),
            b"nickname = before\nsound = 1\nlocale = zh-CN\n",
        )
        .unwrap();
        install(&root).unwrap();
        fs::write(
            root.join("system_user.conf"),
            b"nickname = after\nsound = 1\nlocale = zh-CN\nuse_lflist = 1\ndefault_lflist = 0\n",
        )
        .unwrap();
        let config = settings::load(&root).unwrap();
        prepare_launch(&root, &config).unwrap();
        let active = fs::read_to_string(root.join("system_user.conf")).unwrap();
        assert!(active.contains("nickname = after\n"));
        assert!(active.contains("locale = 1103_zh-CN\n"));
        restore(&root).unwrap();
        let restored = fs::read_to_string(root.join("system_user.conf")).unwrap();
        assert_eq!(restored, "nickname = after\nsound = 1\nlocale = zh-CN\n");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn interrupted_restore_preserves_nickname_and_restores_environment_keys() {
        let root = fixture(true);
        fs::write(
            root.join("system_user.conf"),
            b"nickname = before\nsound = 1\nlocale = zh-CN\nuse_lflist = 0\ndefault_lflist = 1\n",
        )
        .unwrap();
        install(&root).unwrap();
        fs::write(
            root.join("system_user.conf"),
            b"nickname = after\nsound = 1\nlocale = zh-CN\nuse_lflist = 1\ndefault_lflist = 0\n",
        )
        .unwrap();
        let mut pending = load_state(&root).unwrap().unwrap();
        pending.phase = "restoring".into();
        save_state(&root, &pending).unwrap();
        restore(&root).unwrap();
        assert!(!state_path(&root).exists());
        assert_eq!(
            fs::read(root.join("system_user.conf")).unwrap(),
            b"nickname = after\nsound = 1\nlocale = zh-CN\nuse_lflist = 0\ndefault_lflist = 1\n"
        );
        assert_eq!(
            fs::read(root.join("expansions/extra.cdb")).unwrap(),
            b"extra database"
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn edited_managed_file_blocks_restore_and_preserves_backup() {
        let root = fixture(false);
        install(&root).unwrap();
        fs::write(root.join("cards.cdb"), b"player edit").unwrap();
        assert!(restore(&root).is_err());
        assert_eq!(fs::read(root.join("cards.cdb")).unwrap(), b"player edit");
        assert!(state_path(&root).exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn existing_matching_banlist_is_not_duplicated() {
        let root = fixture(false);
        let banlist = asset(&root, "lflist.conf").unwrap();
        fs::write(root.join("expansions/lflist.conf"), &banlist).unwrap();
        install(&root).unwrap();
        assert_eq!(
            fs::read(root.join("expansions/lflist.conf")).unwrap(),
            banlist
        );
        restore(&root).unwrap();
        assert_eq!(
            fs::read(root.join("expansions/lflist.conf")).unwrap(),
            banlist
        );
        fs::remove_dir_all(root).unwrap();
    }

    const FAKE_V1_ZH: &[u8] = b"v1 zh-CN database";
    const FAKE_V2_JA: &[u8] = b"v2 ja-JP database";

    /// Turns a fresh install into an older active state whose managed zh-CN
    /// database holds old bytes. Returns their hash for the migration table.
    fn as_previous_install(root: &Path, revision: &str) -> String {
        let fake = hash(FAKE_V1_ZH);
        let zh = hash(&asset(root, "zh-CN/cards.cdb").unwrap());
        let mut state = load_state(root).unwrap().unwrap();
        for entry in &mut state.entries {
            if entry.managed_sha256.as_deref() == Some(zh.as_str()) {
                fs::write(root.join(&entry.path), FAKE_V1_ZH).unwrap();
                entry.managed_sha256 = Some(fake.clone());
            }
        }
        state.revision = revision.into();
        save_state(root, &state).unwrap();
        fake
    }

    fn as_v1_install(root: &Path) -> String {
        as_previous_install(root, PREVIOUS_REVISIONS[0])
    }

    fn migrate_with(root: &Path, table: &[(&str, &str)], running: bool) -> Result<(), String> {
        let mut state = load_state(root).unwrap().unwrap();
        migrate(root, &mut state, table, &|| running)
    }

    #[test]
    fn previous_table_targets_all_four_legacy_resources_and_differs_from_v8() {
        assert_eq!(PREVIOUS_REPLACEMENTS.len(), 29);
        let root = fixture(false);
        for (old_sha, name) in PREVIOUS_REPLACEMENTS {
            assert_ne!(hash(&asset(&root, name).unwrap()), *old_sha, "{name}");
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn ygopro_previous_databases_are_replaced_and_still_restore_originals() {
        for prev in PREVIOUS_REVISIONS {
            let root = fixture(false);
            install(&root).unwrap();
            let fake = as_previous_install(&root, prev);
            migrate_with(&root, &[(fake.as_str(), "zh-CN/cards.cdb")], false).unwrap();
            assert_eq!(
                fs::read(root.join("cards.cdb")).unwrap(),
                asset(&root, "zh-CN/cards.cdb").unwrap()
            );
            let state = load_state(&root).unwrap().unwrap();
            assert_eq!(state.revision, REVISION);
            assert_eq!(state.phase, "active");
            assert!(state
                .entries
                .iter()
                .all(|e| e.pending_previous_sha256.is_none()));
            let config = settings::load(&root).unwrap();
            prepare_launch(&root, &config).unwrap();
            restore(&root).unwrap();
            assert_eq!(
                fs::read(root.join("cards.cdb")).unwrap(),
                b"original root database"
            );
            assert_eq!(
                fs::read(root.join("expansions/extra.cdb")).unwrap(),
                b"extra database"
            );
            fs::remove_dir_all(root).unwrap();
        }
    }

    #[test]
    fn ygopro_v2_non_zh_database_is_replaced_and_restores_originals() {
        let root = fixture(false);
        install(&root).unwrap();
        let mut config = settings::load(&root).unwrap();
        config.ui.language = "ja".into();
        prepare_launch(&root, &config).unwrap();
        let fake_ja = hash(FAKE_V2_JA);
        let ja_v3 = hash(&asset(&root, "ja-JP/cards.cdb").unwrap());
        let mut state = load_state(&root).unwrap().unwrap();
        for entry in &mut state.entries {
            if entry.managed_sha256.as_deref() == Some(ja_v3.as_str()) {
                fs::write(root.join(&entry.path), FAKE_V2_JA).unwrap();
                entry.managed_sha256 = Some(fake_ja.clone());
            }
        }
        state.revision = PREVIOUS_REVISIONS[1].into();
        save_state(&root, &state).unwrap();
        migrate_with(&root, &[(fake_ja.as_str(), "ja-JP/cards.cdb")], false).unwrap();
        assert_eq!(load_state(&root).unwrap().unwrap().revision, REVISION);
        assert_eq!(
            fs::read(root.join("cards.cdb")).unwrap(),
            asset(&root, "ja-JP/cards.cdb").unwrap()
        );
        config.ui.language = "zh".into();
        prepare_launch(&root, &config).unwrap();
        assert_eq!(
            fs::read(root.join("cards.cdb")).unwrap(),
            asset(&root, "zh-CN/cards.cdb").unwrap()
        );
        restore(&root).unwrap();
        assert_eq!(
            fs::read(root.join("cards.cdb")).unwrap(),
            b"original root database"
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn koishi_v2_replaces_all_four_locale_databases() {
        let root = fixture(true);
        install(&root).unwrap();
        let mut state = load_state(&root).unwrap().unwrap();
        let mut table: Vec<(String, String)> = Vec::new();
        for (_, locale) in LANGUAGES {
            let asset_name = format!("{locale}/cards.cdb");
            let current_sha = hash(&asset(&root, &asset_name).unwrap());
            let old_bytes = format!("old {locale} db").into_bytes();
            let old_sha = hash(&old_bytes);
            for entry in &mut state.entries {
                if entry.managed_sha256.as_deref() == Some(current_sha.as_str()) {
                    fs::write(root.join(&entry.path), &old_bytes).unwrap();
                    entry.managed_sha256 = Some(old_sha.clone());
                }
            }
            table.push((old_sha, asset_name));
        }
        state.revision = PREVIOUS_REVISIONS[1].into();
        save_state(&root, &state).unwrap();
        let refs: Vec<(&str, &str)> = table
            .iter()
            .map(|(s, n)| (s.as_str(), n.as_str()))
            .collect();
        migrate_with(&root, &refs, false).unwrap();
        for (_, locale) in LANGUAGES {
            assert_eq!(
                fs::read(root.join(format!("locales/1103_{locale}/cards.cdb"))).unwrap(),
                asset(&root, &format!("{locale}/cards.cdb")).unwrap()
            );
        }
        assert_eq!(
            fs::read(root.join("locales/zh-CN/cards.cdb")).unwrap(),
            b"base database"
        );
        assert_eq!(load_state(&root).unwrap().unwrap().revision, REVISION);
        restore(&root).unwrap();
        assert!(!root.join("locales/1103_zh-CN").exists());
        assert_eq!(
            fs::read(root.join("locales/zh-CN/cards.cdb")).unwrap(),
            b"base database"
        );
        fs::remove_dir_all(root).unwrap();
    }

    fn published_v3_database(locale: &str) -> Vec<u8> {
        let reference = format!(
            "c2faf62ad3963e0c139df63424ccf26d0f2a9ff8:src-tauri/resources/environment/1103-201103-v3/{locale}/cards.cdb"
        );
        let output = std::process::Command::new("git")
            .arg("-C")
            .arg(env!("CARGO_MANIFEST_DIR"))
            .arg("show")
            .arg(reference)
            .output()
            .expect("git is required for the real v3 migration regression");
        assert!(
            output.status.success(),
            "Fetch the published v0.2.8 commit first"
        );
        output.stdout
    }

    #[test]
    fn published_v3_ygopro_and_koishi_migrate_to_v8_and_keep_original_backups() {
        for koishi in [false, true] {
            let root = fixture(koishi);
            install(&root).unwrap();
            let mut state = load_state(&root).unwrap().unwrap();
            let backup_id = state.backup_id.clone();
            for (_, locale) in LANGUAGES {
                let name = format!("{locale}/cards.cdb");
                let bytes = published_v3_database(locale);
                let old_hash = hash(&bytes);
                assert!(PREVIOUS_REPLACEMENTS
                    .iter()
                    .any(|(old, target)| *old == old_hash.as_str() && *target == name.as_str()));
                let relative = if koishi {
                    format!("locales/1103_{locale}/cards.cdb")
                } else if locale == "zh-CN" {
                    "cards.cdb".to_string()
                } else {
                    continue;
                };
                let entry = state
                    .entries
                    .iter_mut()
                    .find(|entry| entry.path == relative)
                    .unwrap();
                fs::write(root.join(&relative), bytes).unwrap();
                entry.managed_sha256 = Some(old_hash);
            }
            state.revision = "1103-201103-v3".into();
            save_state(&root, &state).unwrap();
            let old_state = fs::read(state_path(&root)).unwrap();
            assert!(migrate_with(&root, PREVIOUS_REPLACEMENTS, true).is_err());
            assert_eq!(fs::read(state_path(&root)).unwrap(), old_state);
            migrate_with(&root, PREVIOUS_REPLACEMENTS, false).unwrap();
            let migrated = load_state(&root).unwrap().unwrap();
            assert_eq!(migrated.revision, REVISION);
            assert_eq!(migrated.backup_id, backup_id);
            assert_eq!(migrated.phase, "active");
            for (_, locale) in LANGUAGES {
                let relative = if koishi {
                    format!("locales/1103_{locale}/cards.cdb")
                } else if locale == "zh-CN" {
                    "cards.cdb".to_string()
                } else {
                    continue;
                };
                assert_eq!(
                    fs::read(root.join(relative)).unwrap(),
                    asset(&root, &format!("{locale}/cards.cdb")).unwrap()
                );
            }
            restore(&root).unwrap();
            assert_eq!(
                fs::read(root.join("cards.cdb")).unwrap(),
                b"original root database"
            );
            assert_eq!(
                fs::read(root.join("expansions/extra.cdb")).unwrap(),
                b"extra database"
            );
            if koishi {
                for (_, locale) in LANGUAGES {
                    assert!(!root.join(format!("locales/1103_{locale}")).exists());
                    assert_eq!(
                        fs::read(root.join(format!("locales/{locale}/cards.cdb"))).unwrap(),
                        b"base database"
                    );
                }
            }
            fs::remove_dir_all(root).unwrap();
        }
    }

    #[test]
    fn v7_ygopro_and_koishi_migrate_databases_and_strings_to_v8_and_keep_backups() {
        let v7_entries: [(&str, &str); 8] = [
            (
                "dbe04ae2111503b3586fd07223b4f56f1e47419a40773a7a7c5ca82fd3ce6f7c",
                "en-US/cards.cdb",
            ),
            (
                "726f9467495e8ed271035d712f2584b6e981539690cbf4237f50229d9b0bc823",
                "en-US/strings.conf",
            ),
            (
                "5d3ee83941f2cbf2ff7cf3bc452be4210c5f0273af41a9a0f0a5bf2854bbf5d6",
                "ja-JP/cards.cdb",
            ),
            (
                "54718ad6eb701f2bbe1ec07fb0a52c09c4378a050a877857af555a1a1c77ef67",
                "ja-JP/strings.conf",
            ),
            (
                "a9b9d046a56c1e0f3fee1a17a4d59f26df378fab84f4e66d0268d0834d954a28",
                "ko-KR/cards.cdb",
            ),
            (
                "2e7f725d7a6ba9db978a70cb738559a47de6a6f8e7bad11cc33fc9e1bfa2cf44",
                "ko-KR/strings.conf",
            ),
            (
                "3b086ea654e2412e0b8a204a095372b8c7c8358e7fb3e7c5ecb135bb9be56d8a",
                "zh-CN/cards.cdb",
            ),
            (
                "f387fb5904f9e2c6977470f1240bf2ef68bf1d453b9cffa4b4f7711767a08191",
                "zh-CN/strings.conf",
            ),
        ];
        for (old_sha, name) in v7_entries {
            assert!(
                PREVIOUS_REPLACEMENTS
                    .iter()
                    .any(|(sha, target)| *sha == old_sha && *target == name),
                "missing v7 replacement entry for {name}"
            );
        }
        for koishi in [false, true] {
            let root = fixture(koishi);
            install(&root).unwrap();
            let mut state = load_state(&root).unwrap().unwrap();
            let backup_id = state.backup_id.clone();
            let mut table: Vec<(String, String)> = Vec::new();
            for (_, locale) in LANGUAGES {
                for file in ["cards.cdb", "strings.conf"] {
                    let asset_name = format!("{locale}/{file}");
                    let relative = if koishi {
                        format!("locales/1103_{locale}/{file}")
                    } else if locale == "zh-CN" && file == "cards.cdb" {
                        file.to_string()
                    } else {
                        continue;
                    };
                    let old_bytes = format!("simulated v7 {locale}/{file}").into_bytes();
                    let old_sha = hash(&old_bytes);
                    let entry = state
                        .entries
                        .iter_mut()
                        .find(|entry| entry.path == relative)
                        .unwrap();
                    fs::write(root.join(&relative), &old_bytes).unwrap();
                    entry.managed_sha256 = Some(old_sha.clone());
                    table.push((old_sha, asset_name));
                }
            }
            state.revision = "1103-201103-v7".into();
            save_state(&root, &state).unwrap();
            let refs: Vec<(&str, &str)> = table
                .iter()
                .map(|(s, n)| (s.as_str(), n.as_str()))
                .collect();
            let old_state = fs::read(state_path(&root)).unwrap();
            assert!(migrate_with(&root, &refs, true).is_err());
            assert_eq!(fs::read(state_path(&root)).unwrap(), old_state);
            migrate_with(&root, &refs, false).unwrap();
            let migrated = load_state(&root).unwrap().unwrap();
            assert_eq!(migrated.revision, REVISION);
            assert_eq!(migrated.backup_id, backup_id);
            assert_eq!(migrated.phase, "active");
            for (_, locale) in LANGUAGES {
                for file in ["cards.cdb", "strings.conf"] {
                    let relative = if koishi {
                        format!("locales/1103_{locale}/{file}")
                    } else if locale == "zh-CN" && file == "cards.cdb" {
                        file.to_string()
                    } else {
                        continue;
                    };
                    assert_eq!(
                        fs::read(root.join(relative)).unwrap(),
                        asset(&root, &format!("{locale}/{file}")).unwrap()
                    );
                }
            }
            restore(&root).unwrap();
            assert_eq!(
                fs::read(root.join("cards.cdb")).unwrap(),
                b"original root database"
            );
            if koishi {
                for (_, locale) in LANGUAGES {
                    assert!(!root.join(format!("locales/1103_{locale}")).exists());
                    assert_eq!(
                        fs::read(root.join(format!("locales/{locale}/cards.cdb"))).unwrap(),
                        b"base database"
                    );
                }
            }
            fs::remove_dir_all(root).unwrap();
        }
    }

    #[test]
    fn edited_v1_file_or_running_game_blocks_migration_without_writing() {
        for edited in [true, false] {
            let root = fixture(false);
            install(&root).unwrap();
            let fake = as_v1_install(&root);
            let expected: &[u8] = if edited {
                fs::write(root.join("cards.cdb"), b"player edit").unwrap();
                b"player edit"
            } else {
                FAKE_V1_ZH
            };
            let running = !edited;
            assert!(migrate_with(&root, &[(fake.as_str(), "zh-CN/cards.cdb")], running).is_err());
            assert_eq!(fs::read(root.join("cards.cdb")).unwrap(), expected);
            let state = load_state(&root).unwrap().unwrap();
            assert_eq!(state.revision, PREVIOUS_REVISIONS[0]);
            assert_eq!(state.phase, "active");
            fs::remove_dir_all(root).unwrap();
        }
    }

    #[test]
    fn failed_migration_write_restores_original_files() {
        let root = fixture(false);
        install(&root).unwrap();
        let fake = as_v1_install(&root);
        let error =
            migrate_with(&root, &[(fake.as_str(), "zh-CN/missing.cdb")], false).unwrap_err();
        assert!(error.contains("rolled back"), "{error}");
        assert!(!state_path(&root).exists());
        assert_eq!(
            fs::read(root.join("cards.cdb")).unwrap(),
            b"original root database"
        );
        assert_eq!(
            fs::read(root.join("system_user.conf")).unwrap(),
            b"sound = 1\nlocale = zh-CN\n"
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn interrupted_v1_migration_needs_recovery_and_restores() {
        let root = fixture(false);
        install(&root).unwrap();
        as_v1_install(&root);
        let mut state = load_state(&root).unwrap().unwrap();
        state.phase = "installing".into();
        save_state(&root, &state).unwrap();
        let config = settings::load(&root).unwrap();
        assert!(prepare_launch(&root, &config)
            .unwrap_err()
            .contains("needs recovery"));
        assert!(install(&root).is_err());
        restore(&root).unwrap();
        assert_eq!(
            fs::read(root.join("cards.cdb")).unwrap(),
            b"original root database"
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn v1_state_restores_without_migrating_and_unknown_revision_is_kept() {
        let root = fixture(false);
        install(&root).unwrap();
        as_v1_install(&root);
        assert!(state(&root).unwrap().installed);
        restore(&root).unwrap();
        assert_eq!(
            fs::read(root.join("cards.cdb")).unwrap(),
            b"original root database"
        );
        install(&root).unwrap();
        let mut unknown = load_state(&root).unwrap().unwrap();
        unknown.revision = "1103-201103-v0".into();
        save_state(&root, &unknown).unwrap();
        assert!(load_state(&root).is_err());
        assert!(restore(&root).is_err());
        assert!(state_path(&root).exists());
        fs::remove_dir_all(root).unwrap();
    }
}
