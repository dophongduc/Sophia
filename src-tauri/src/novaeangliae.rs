// Novaeangliae: the local memory vault.
// Finished chats are stored on this computer as a JSON file. Search is keyword-based.

use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Manager};

const FILE_NAME: &str = "memories.json";
const MAX_ITEMS: usize = 5000;
const MAX_TEXT_CHARS: usize = 20_000;

#[derive(Serialize, Deserialize, Clone)]
pub struct MemoryItem {
    pub id: String,
    pub text: String,
    pub source: String,
    pub created_at: u64,
}

#[derive(Serialize)]
pub struct SearchHit {
    pub text: String,
    pub source: String,
    pub score: f64,
    pub created_at: u64,
}

#[derive(Serialize)]
pub struct MemoryPage {
    pub total: usize,
    pub items: Vec<MemoryItem>,
    pub embedding: String,
    pub storage: String,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn vault_file(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_local_data_dir()
        .map_err(|error| error.to_string())?
        .join("workspace")
        .join(".novaeangliae");
    fs::create_dir_all(&dir)
        .map_err(|error| format!("Could not create the memory folder: {error}"))?;
    Ok(dir.join(FILE_NAME))
}

fn load(path: &PathBuf) -> Result<Vec<MemoryItem>, String> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(path).map_err(|error| error.to_string())?;
    if raw.trim().is_empty() {
        return Ok(Vec::new());
    }
    serde_json::from_str(&raw).map_err(|error| format!("The memory file is damaged: {error}"))
}

// Writes to a temporary file first, so a crash cannot leave a half-written vault.
fn save(path: &PathBuf, items: &[MemoryItem]) -> Result<(), String> {
    let temp = path.with_extension("json.tmp");
    let raw = serde_json::to_string(items).map_err(|error| error.to_string())?;
    fs::write(&temp, raw).map_err(|error| error.to_string())?;
    fs::rename(&temp, path).map_err(|error| error.to_string())
}

fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| word.chars().count() > 1)
        .map(String::from)
        .collect()
}

#[tauri::command]
pub fn store_novaeangliae_memory(
    app: AppHandle,
    text: String,
    source: String,
) -> Result<(), String> {
    let text: String = text.trim().chars().take(MAX_TEXT_CHARS).collect();
    if text.is_empty() {
        return Err("There is nothing to store.".to_string());
    }
    let path = vault_file(&app)?;
    let mut items = load(&path)?;
    // The same text from the same chat is stored only once.
    if items.iter().any(|item| item.text == text && item.source == source) {
        return Ok(());
    }
    let created_at = now();
    let id = format!("{created_at}-{}", items.len());
    items.push(MemoryItem {
        id,
        text,
        source,
        created_at,
    });
    if items.len() > MAX_ITEMS {
        let extra = items.len() - MAX_ITEMS;
        items.drain(0..extra);
    }
    save(&path, &items)
}

#[tauri::command]
pub fn search_novaeangliae_memory(
    app: AppHandle,
    query: String,
    limit: Option<usize>,
) -> Result<Vec<SearchHit>, String> {
    let wanted = words(&query);
    if wanted.is_empty() {
        return Ok(Vec::new());
    }
    let items = load(&vault_file(&app)?)?;
    let mut hits: Vec<SearchHit> = items
        .into_iter()
        .filter_map(|item| {
            let found = words(&item.text);
            let matched = wanted.iter().filter(|word| found.contains(word)).count();
            if matched == 0 {
                return None;
            }
            Some(SearchHit {
                score: matched as f64 / wanted.len() as f64,
                text: item.text,
                source: item.source,
                created_at: item.created_at,
            })
        })
        .collect();
    hits.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(b.created_at.cmp(&a.created_at))
    });
    hits.truncate(limit.unwrap_or(5).clamp(1, 20));
    Ok(hits)
}

#[tauri::command]
pub fn list_novaeangliae_memories(
    app: AppHandle,
    offset: usize,
    limit: usize,
) -> Result<MemoryPage, String> {
    let mut items = load(&vault_file(&app)?)?;
    items.reverse(); // newest first
    let total = items.len();
    let page: Vec<MemoryItem> = items
        .into_iter()
        .skip(offset)
        .take(limit.clamp(1, 200))
        .collect();
    Ok(MemoryPage {
        total,
        items: page,
        embedding: "Keyword index".to_string(),
        storage: "Saved on this device".to_string(),
    })
}