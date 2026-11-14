#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod novaeangliae;

use tauri::Manager;

fn swisscows_search_url(query: &str) -> Result<url::Url, String> {
    let query = query.trim();
    if query.is_empty() {
        return Err("Enter a search phrase before opening Swisscows.".to_string());
    }

    let mut url = url::Url::parse("https://swisscows.com/en/web")
        .map_err(|error| format!("Could not create the Swisscows URL: {error}"))?;
    url.query_pairs_mut().append_pair("query", query);
    Ok(url)
}

#[tauri::command]
fn open_swisscows_search_command(query: String) -> Result<(), String> {
    let url = swisscows_search_url(&query)?;
    open::that(url.as_str())
        .map_err(|error| format!("Could not open Swisscows in your browser: {error}"))
}

#[tauri::command]
async fn save_export_file(
    window: tauri::WebviewWindow,
    filename: String,
    content: String,
) -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(move || {
        if filename.is_empty() || filename.contains('/') || filename.contains('\\') {
            return Err("Choose a filename without directory separators.".to_string());
        }
        let extension = std::path::Path::new(&filename)
            .extension()
            .and_then(std::ffi::OsStr::to_str)
            .map(str::to_ascii_lowercase)
            .ok_or_else(|| "Choose a .md or .json export filename.".to_string())?;
        let (filter_name, filter_extension) = match extension.as_str() {
            "md" => ("Markdown", "md"),
            "json" => ("JSON", "json"),
            _ => return Err("Only Markdown and JSON exports are supported.".to_string()),
        };
        let mut path = match rfd::FileDialog::new()
            .set_title("Save Sophia export")
            .set_parent(&window)
            .set_file_name(&filename)
            .add_filter(filter_name, &[filter_extension])
            .save_file()
        {
            Some(path) => path,
            None => return Ok(false),
        };
        if path.extension().is_none() {
            path.set_extension(filter_extension);
        }
        std::fs::write(&path, content)
            .map_err(|error| format!("Could not save export to '{}': {error}", path.display()))?;
        Ok(true)
    })
    .await
    .map_err(|error| format!("Export save task failed: {error}"))?
}

// ----- API key storage (Windows Credential Manager / OS keychain) -----
const KEY_SERVICE: &str = "com.sophia.app";

#[tauri::command]
fn set_api_key(provider: String, key: String) -> Result<(), String> {
    let entry = keyring::Entry::new(KEY_SERVICE, &provider).map_err(|error| error.to_string())?;
    entry.set_password(&key).map_err(|error| error.to_string())
}

#[tauri::command]
fn get_api_key(provider: String) -> Result<Option<String>, String> {
    let entry = keyring::Entry::new(KEY_SERVICE, &provider).map_err(|error| error.to_string())?;
    match entry.get_password() {
        Ok(key) => Ok(Some(key)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}

#[tauri::command]
fn delete_api_key(provider: String) -> Result<(), String> {
    let entry = keyring::Entry::new(KEY_SERVICE, &provider).map_err(|error| error.to_string())?;
    match entry.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(error) => Err(error.to_string()),
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::new().build())
        .setup(|app| {
            let workspace = app.path().app_local_data_dir()?.join("workspace");
            std::fs::create_dir_all(&workspace).map_err(|error| {
                std::io::Error::new(
                    error.kind(),
                    format!(
                        "Could not create workspace '{}': {error}",
                        workspace.display()
                    ),
                )
            })?;
            let memory_dir = workspace.join(".novaeangliae");
            std::fs::create_dir_all(&memory_dir).map_err(|error| {
                std::io::Error::new(
                    error.kind(),
                    format!(
                        "Could not create Novaeangliae memory directory '{}': {error}",
                        memory_dir.display()
                    ),
                )
            })?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            open_swisscows_search_command,
            save_export_file,
            set_api_key,
            get_api_key,
            delete_api_key,
            novaeangliae::store_novaeangliae_memory,
            novaeangliae::search_novaeangliae_memory,
            novaeangliae::list_novaeangliae_memories
        ])
        .run(tauri::generate_context!())
        .expect("failed to run Sophia");
}