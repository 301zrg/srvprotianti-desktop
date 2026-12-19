mod api;
mod card_images;
mod client;
mod downloads;
mod environment;
mod extra_deck_ids;
mod game;
#[cfg(windows)]
mod instance;
mod pages_cache;
mod pages_package;
mod pages_runtime;
mod release_http;
mod reports;
mod scripts;
mod settings;
mod updater;
#[cfg(windows)]
mod webview;

use api::ApiResponse;
use reqwest::blocking::Client;
use settings::Settings;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Manager, State};

struct AppState {
    root: PathBuf,
    client: Client,
    config_lock: Mutex<()>,
    file_lock: Mutex<()>,
    script_lock: Mutex<()>,
    updater: updater::Updater,
}

fn game_root() -> PathBuf {
    #[cfg(debug_assertions)]
    {
        // The desktop executable is copied beside ygopro.exe in release builds.
        // During development, use this project root unless a test fixture is selected.
        if let Some(path) = std::env::var_os("SRVPRO_DESKTOP_GAME_ROOT") {
            return PathBuf::from(path);
        }
        return PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("Cargo manifest has a parent")
            .to_path_buf();
    }
    #[cfg(not(debug_assertions))]
    {
        std::env::current_exe()
            .expect("Cannot locate desktop executable")
            .parent()
            .expect("Desktop executable has no parent")
            .to_path_buf()
    }
}

#[tauri::command]
fn get_settings(state: State<'_, AppState>) -> Result<Settings, String> {
    settings::load(&state.root)
}

#[tauri::command]
fn save_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: Settings,
) -> Result<Settings, String> {
    let _guard = state
        .config_lock
        .lock()
        .map_err(|_| "Settings lock is unavailable")?;
    let saved = settings::save(&state.root, &settings)?;
    pages_runtime::refresh_menu_language(&app, &saved.ui.language);
    Ok(saved)
}

#[tauri::command]
fn reset_settings(app: AppHandle, state: State<'_, AppState>) -> Result<Settings, String> {
    let _guard = state
        .config_lock
        .lock()
        .map_err(|_| "Settings lock is unavailable")?;
    let saved = settings::reset(&state.root)?;
    pages_runtime::refresh_menu_language(&app, &saved.ui.language);
    Ok(saved)
}

#[tauri::command]
fn set_language(
    app: AppHandle,
    state: State<'_, AppState>,
    language: String,
) -> Result<(), String> {
    let _guard = state
        .config_lock
        .lock()
        .map_err(|_| "Settings lock is unavailable")?;
    let mut settings = settings::load(&state.root)?;
    settings.ui.language = language;
    let saved = settings::save(&state.root, &settings)?;
    pages_runtime::refresh_menu_language(&app, &saved.ui.language);
    Ok(())
}

#[tauri::command]
fn save_csv(
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
    filename: String,
    contents: String,
) -> Result<Option<String>, String> {
    let _guard = state
        .file_lock
        .lock()
        .map_err(|_| "File action lock is unavailable")?;
    let language = settings::load(&state.root)?.ui.language;
    #[cfg(windows)]
    let owner = window.hwnd().map_err(|error| error.to_string())?.0 as isize;
    #[cfg(not(windows))]
    let owner = {
        let _ = window;
        0
    };
    reports::save(owner, &filename, &contents, &language)
}

#[tauri::command]
fn save_xlsx(
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
    filename: String,
    bytes_base64: String,
) -> Result<Option<String>, String> {
    let _guard = state
        .file_lock
        .lock()
        .map_err(|_| "File action lock is unavailable")?;
    let language = settings::load(&state.root)?.ui.language;
    #[cfg(windows)]
    let owner = window.hwnd().map_err(|error| error.to_string())?.0 as isize;
    #[cfg(not(windows))]
    let owner = {
        let _ = window;
        0
    };
    reports::save_xlsx(owner, &filename, &bytes_base64, &language)
}

#[tauri::command]
fn api_request(
    state: State<'_, AppState>,
    route: String,
    method: String,
    body: String,
) -> Result<ApiResponse, String> {
    api::request(&state.root, &state.client, &method, &route, &body)
}

#[tauri::command]
async fn read_card_images(
    state: State<'_, AppState>,
    card_id: u32,
) -> Result<Vec<card_images::CardImage>, String> {
    let root = state.root.clone();
    tauri::async_runtime::spawn_blocking(move || card_images::read(&root, card_id))
        .await
        .map_err(|_| "Could not read local card images".to_string())
}

#[tauri::command]
fn launch_game(
    state: State<'_, AppState>,
    kind: String,
    room_name: Option<String>,
) -> Result<(), String> {
    let _guard = state
        .file_lock
        .lock()
        .map_err(|_| "Game action lock is unavailable")?;
    if scripts::has_pending(&state.root) {
        return Err("A script update needs recovery before starting the game".into());
    }
    let settings = settings::load(&state.root)?;
    game::launch(&state.root, &settings, &kind, room_name.as_deref())
}

#[tauri::command]
fn save_and_open(
    state: State<'_, AppState>,
    kind: String,
    filename: String,
    route: Option<String>,
    bytes_base64: Option<String>,
    launch: Option<bool>,
) -> Result<downloads::SaveOutcome, String> {
    let _guard = state
        .file_lock
        .lock()
        .map_err(|_| "Game action lock is unavailable")?;
    downloads::save_and_open(
        &state.root,
        &state.client,
        &kind,
        &filename,
        route.as_deref(),
        bytes_base64.as_deref(),
        // Older pages omit it and keep save-then-launch.
        launch.unwrap_or(true),
    )
}

#[tauri::command]
fn open_saved(state: State<'_, AppState>, kind: String, filename: String) -> Result<(), String> {
    let _guard = state
        .file_lock
        .lock()
        .map_err(|_| "Game action lock is unavailable")?;
    if scripts::has_pending(&state.root) {
        return Err("A script update needs recovery before starting the game".into());
    }
    game::launch_saved(&state.root, &kind, &filename)
}

#[tauri::command]
fn script_state(state: State<'_, AppState>) -> Result<scripts::StateView, String> {
    scripts::state(&state.root)
}

#[tauri::command]
fn update_scripts(
    state: State<'_, AppState>,
    app: AppHandle,
    overwrite_conflicts: bool,
    environment_id: Option<String>,
    allow_backup_confirmation: Option<bool>,
    backup_decisions: Option<std::collections::BTreeMap<String, scripts::BackupDecision>>,
) -> Result<scripts::UpdateResult, String> {
    let _guard = state
        .script_lock
        .lock()
        .map_err(|_| "Script updater is unavailable")?;
    // Older pages omit environmentId and keep the saved choice (02 §4.1).
    scripts::update(
        &state.root,
        &state.client,
        &state.file_lock,
        &app,
        overwrite_conflicts,
        environment_id.as_deref(),
        backup_decisions.as_ref(),
    )?
    .for_pages(allow_backup_confirmation)
}

#[tauri::command]
fn script_environments() -> Result<Option<scripts::EnvironmentList>, String> {
    scripts::environments()
}

#[tauri::command]
fn restore_scripts(state: State<'_, AppState>) -> Result<scripts::UpdateResult, String> {
    let _guard = state
        .script_lock
        .lock()
        .map_err(|_| "Script updater is unavailable")?;
    scripts::restore(&state.root, &state.file_lock)
}

#[tauri::command]
fn client_kind(state: State<'_, AppState>) -> client::ClientKind {
    environment::detected_client_kind(&state.root)
}

#[tauri::command]
fn environment_state(state: State<'_, AppState>) -> Result<environment::StateView, String> {
    environment::state(&state.root)
}

#[tauri::command]
fn install_environment(state: State<'_, AppState>) -> Result<environment::StateView, String> {
    let _guard = state
        .file_lock
        .lock()
        .map_err(|_| "Game action lock is unavailable")?;
    environment::install(&state.root)
}

#[tauri::command]
fn restore_environment(state: State<'_, AppState>) -> Result<environment::StateView, String> {
    let _guard = state
        .file_lock
        .lock()
        .map_err(|_| "Game action lock is unavailable")?;
    environment::restore(&state.root)
}

#[tauri::command]
fn open_external(url: String) -> Result<(), String> {
    let parsed = reqwest::Url::parse(&url).map_err(|_| "Invalid external link")?;
    if !matches!(parsed.scheme(), "http" | "https")
        || parsed.host().is_none()
        || !parsed.username().is_empty()
        || parsed.password().is_some()
    {
        return Err("External link is not allowed".into());
    }
    open::that(url).map_err(|error| format!("Could not open browser: {error}"))
}

#[tauri::command]
fn check_desktop_update(
    state: State<'_, AppState>,
) -> Result<updater::UpdateView, updater::CheckError> {
    state.updater.check()
}

#[tauri::command]
fn page_update_status(
    state: State<'_, pages_runtime::Pages>,
) -> Result<pages_runtime::View, String> {
    state.status()
}
#[tauri::command]
async fn check_page_update(app: AppHandle) -> Result<pages_runtime::View, String> {
    tauri::async_runtime::spawn_blocking(move || pages_runtime::check(&app))
        .await
        .map_err(|_| "page_update_unavailable")?
}
#[tauri::command]
fn page_ready(app: AppHandle, state: State<'_, pages_runtime::Pages>) -> Result<(), String> {
    state.ready(&app)
}
#[tauri::command]
fn recover_builtin_pages(
    state: State<'_, pages_runtime::Pages>,
) -> Result<pages_runtime::View, String> {
    state.recover()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(windows)]
    if !webview::runtime_ready() {
        return;
    }
    let root = game_root();
    #[cfg(windows)]
    let (instance_guard, window_title) = match instance::acquire(&root) {
        Ok(Some(value)) => value,
        Ok(None) => return,
        Err(error) => panic!("Cannot protect game directory against duplicate clients: {error}"),
    };
    #[cfg(windows)]
    let mut instance_guard = Some(instance_guard);
    let pages = pages_runtime::Pages::new(&root);
    let state = AppState {
        root,
        client: api::client().expect("Cannot create HTTP client"),
        config_lock: Mutex::new(()),
        file_lock: Mutex::new(()),
        script_lock: Mutex::new(()),
        updater: updater::Updater::default(),
    };
    let app = tauri::Builder::default()
        .register_uri_scheme_protocol("tauri", |context, request| {
            pages_runtime::serve(context.app_handle(), request)
        })
        .plugin(tauri_plugin_clipboard_manager::init())
        .manage(pages)
        .manage(state)
        .setup(move |app| {
            #[cfg(windows)]
            if let Some(window) = app.get_webview_window("main") {
                window.set_title(&window_title)?;
            }
            let state = app.state::<AppState>();
            settings::initialise(&state.root).map_err(std::io::Error::other)?;
            pages_runtime::setup(app.handle())?;
            if let Err(error) = scripts::recover_pending(&state.root) {
                eprintln!("Script recovery requires attention: {error}");
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_settings,
            save_settings,
            reset_settings,
            set_language,
            api_request,
            read_card_images,
            save_csv,
            save_xlsx,
            launch_game,
            save_and_open,
            open_saved,
            script_state,
            update_scripts,
            script_environments,
            restore_scripts,
            client_kind,
            environment_state,
            install_environment,
            restore_environment,
            check_desktop_update,
            page_update_status,
            check_page_update,
            page_ready,
            recover_builtin_pages,
            open_external
        ])
        .build(tauri::generate_context!())
        .expect("Tauri application error");
    app.run(move |_handle, event| {
        #[cfg(windows)]
        if matches!(event, tauri::RunEvent::Exit) {
            // Tauri spawns the replacement before process exit. Release the old directory guard
            // in its Exit callback so the successor cannot mistake recovery for a duplicate launch.
            drop(instance_guard.take());
        }
    });
}
