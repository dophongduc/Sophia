use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{atomic::AtomicU64, Mutex, MutexGuard},
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::Manager;

const INDEX_FORMAT: &str = "sophia-novaeangliae";
const INDEX_VERSION: u32 = 1;
const VECTOR_DIMENSIONS: usize = 512;
const MAX_RECORDS: usize = 2_000;
const MAX_TEXT_BYTES: usize = 16 * 1024;
const MAX_SOURCE_BYTES: usize = 256;
const MAX_INDEX_BYTES: u64 = 32 * 1024 * 1024;
const DEFAULT_SEARCH_LIMIT: usize = 5;
const MAX_SEARCH_LIMIT: usize = 10;
const DEFAULT_VAULT_PAGE_SIZE: usize = 50;
const MAX_VAULT_PAGE_SIZE: usize = 100;

static INDEX_LOCK: Mutex<()> = Mutex::new(());
static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

#[derive(Serialize, Deserialize)]
struct MemoryIndex {
    format: String,
    version: u32,
    embedding: String,
    records: Vec<MemoryRecord>,
}

#[derive(Clone, Serialize, Deserialize)]
struct MemoryRecord {
    id: String,
    text: String,
    source: String,
    created_at: u64,
    vector: Vec<f32>,
}

#[derive(Clone, Serialize)]
pub struct MemoryMatch {
    pub id: String,
    pub text: String,
    pub source: String,
    pub created_at: u64,
    pub score: f32,
}

#[derive(Serialize)]
pub struct MemoryVaultItem {
    pub id: String,
    pub text: String,
    pub source: String,
    pub created_at: u64,
}

#[derive(Serialize)]
pub struct MemoryVaultPage {
    pub storage: String,
    pub embedding: String,
    pub total: usize,
    pub offset: usize,
    pub items: Vec<MemoryVaultItem>,
}

pub struct NovaeangliaeEngine {
    directory: PathBuf,
}

impl NovaeangliaeEngine {
    pub fn new(directory: impl Into<PathBuf>) -> Result<Self, String> {
        let directory = directory.into();
        fs::create_dir_all(&directory).map_err(|error| {
            format!(
                "Could not create Novaeangliae memory directory '{}': {error}",
                directory.display()
            )
        })?;
        Ok(Self { directory })
    }

    pub fn store(&self, text: &str, source: &str) -> Result<String, String> {
        let text = text.trim();
        if text.is_empty() {
            return Err("Memory text cannot be empty.".to_string());
        }
        if text.len() > MAX_TEXT_BYTES {
            return Err("Memory text is limited to 16 KiB.".to_string());
        }
        if source.len() > MAX_SOURCE_BYTES {
            return Err("Memory source is limited to 256 bytes.".to_string());
        }

        let _guard = index_lock()?;
        let mut index = self.load_index()?;
        let vector = embed(text);
        if vector.iter().all(|value| *value == 0.0) {
            return Err("Memory text did not contain searchable content.".to_string());
        }

        if let Some(record) = index
            .records
            .iter_mut()
            .find(|record| record.text == text && record.source == source)
        {
            record.created_at = now_unix_seconds();
            record.vector = vector;
            let id = record.id.clone();
            self.save_index(&index)?;
            return Ok(id);
        }

        let created_at = now_unix_seconds();
        let id = format!(
            "{created_at}-{}",
            NEXT_TEMP_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        );
        index.records.push(MemoryRecord {
            id: id.clone(),
            text: text.to_string(),
            source: source.to_string(),
            created_at,
            vector,
        });
        if index.records.len() > MAX_RECORDS {
            let remove_count = index.records.len() - MAX_RECORDS;
            index.records.drain(0..remove_count);
        }
        self.save_index(&index)?;
        Ok(id)
    }

    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<MemoryMatch>, String> {
        let query = query.trim();
        if query.is_empty() {
            return Ok(Vec::new());
        }
        if query.len() > MAX_TEXT_BYTES {
            return Err("Memory query is limited to 16 KiB.".to_string());
        }
        let limit = if limit == 0 {
            DEFAULT_SEARCH_LIMIT
        } else {
            limit.min(MAX_SEARCH_LIMIT)
        };
        let query_vector = embed(query);
        let _guard = index_lock()?;
        let index = self.load_index()?;
        let mut results = index
            .records
            .iter()
            .map(|record| MemoryMatch {
                id: record.id.clone(),
                text: record.text.clone(),
                source: record.source.clone(),
                created_at: record.created_at,
                score: cosine_similarity(&query_vector, &record.vector),
            })
            .filter(|result| result.score > 0.0)
            .collect::<Vec<_>>();
        results.sort_by(|left, right| {
            right
                .score
                .total_cmp(&left.score)
                .then_with(|| right.created_at.cmp(&left.created_at))
        });
        results.truncate(limit);
        Ok(results)
    }

    pub fn list(&self, offset: usize, limit: usize) -> Result<MemoryVaultPage, String> {
        let _guard = index_lock()?;
        let index = self.load_index()?;
        let total = index.records.len();
        let limit = if limit == 0 {
            DEFAULT_VAULT_PAGE_SIZE
        } else {
            limit.min(MAX_VAULT_PAGE_SIZE)
        };
        let mut records = index.records;
        records.sort_by(|left, right| {
            right
                .created_at
                .cmp(&left.created_at)
                .then_with(|| right.id.cmp(&left.id))
        });
        let items = records
            .into_iter()
            .skip(offset)
            .take(limit)
            .map(|record| MemoryVaultItem {
                id: record.id,
                text: record.text,
                source: record.source,
                created_at: record.created_at,
            })
            .collect();
        Ok(MemoryVaultPage {
            storage: "workspace/.novaeangliae/index.json".to_string(),
            embedding: index.embedding,
            total,
            offset,
            items,
        })
    }

    fn index_path(&self) -> PathBuf {
        self.directory.join("index.json")
    }

    fn load_index(&self) -> Result<MemoryIndex, String> {
        let path = self.index_path();
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(empty_index()),
            Err(error) => {
                return Err(format!(
                    "Could not read Novaeangliae index '{}': {error}",
                    path.display()
                ))
            }
        };
        if bytes.len() as u64 > MAX_INDEX_BYTES {
            return Err(format!(
                "Novaeangliae index '{}' exceeds the 32 MiB size limit.",
                path.display()
            ));
        }
        let index: MemoryIndex = serde_json::from_slice(&bytes).map_err(|error| {
            format!(
                "Novaeangliae index '{}' is invalid and was not overwritten: {error}",
                path.display()
            )
        })?;
        validate_index(&index, &path)?;
        Ok(index)
    }

    fn save_index(&self, index: &MemoryIndex) -> Result<(), String> {
        let path = self.index_path();
        let bytes = serde_json::to_vec(index)
            .map_err(|error| format!("Could not encode Novaeangliae index: {error}"))?;
        if bytes.len() as u64 > MAX_INDEX_BYTES {
            return Err("Novaeangliae index would exceed 32 MiB.".to_string());
        }
        let temporary_path = self.directory.join(format!(
            "index-{}-{}.tmp",
            std::process::id(),
            NEXT_TEMP_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        fs::write(&temporary_path, bytes).map_err(|error| {
            format!(
                "Could not write temporary Novaeangliae index '{}': {error}",
                temporary_path.display()
            )
        })?;
        if let Err(error) = fs::rename(&temporary_path, &path) {
            let _ = fs::remove_file(&temporary_path);
            return Err(format!(
                "Could not replace Novaeangliae index '{}': {error}",
                path.display()
            ));
        }
        Ok(())
    }
}

fn empty_index() -> MemoryIndex {
    MemoryIndex {
        format: INDEX_FORMAT.to_string(),
        version: INDEX_VERSION,
        embedding: "local-feature-hash-512-v1".to_string(),
        records: Vec::new(),
    }
}

fn validate_index(index: &MemoryIndex, path: &Path) -> Result<(), String> {
    if index.format != INDEX_FORMAT
        || index.version != INDEX_VERSION
        || index.embedding != "local-feature-hash-512-v1"
    {
        return Err(format!(
            "Novaeangliae index '{}' has an unsupported format/version and was not overwritten.",
            path.display()
        ));
    }
    if index.records.len() > MAX_RECORDS {
        return Err(format!(
            "Novaeangliae index '{}' contains more than {MAX_RECORDS} records.",
            path.display()
        ));
    }
    for record in &index.records {
        if record.id.is_empty()
            || record.text.is_empty()
            || record.text.len() > MAX_TEXT_BYTES
            || record.source.len() > MAX_SOURCE_BYTES
            || record.vector.len() != VECTOR_DIMENSIONS
            || record.vector.iter().any(|value| !value.is_finite())
        {
            return Err(format!(
                "Novaeangliae index '{}' contains an invalid record and was not overwritten.",
                path.display()
            ));
        }
    }
    Ok(())
}

fn index_lock() -> Result<MutexGuard<'static, ()>, String> {
    INDEX_LOCK
        .lock()
        .map_err(|_| "Novaeangliae index lock is unavailable.".to_string())
}

fn now_unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn embed(text: &str) -> Vec<f32> {
    let tokens = text
        .split(|character: char| !character.is_alphanumeric())
        .filter(|token| token.chars().count() > 1)
        .map(|token| token.to_lowercase())
        .take(4_000)
        .collect::<Vec<_>>();
    let mut vector = vec![0.0; VECTOR_DIMENSIONS];

    for token in &tokens {
        add_feature(&mut vector, token, 1.0);
        let characters = token.chars().collect::<Vec<_>>();
        for width in 3..=4 {
            if characters.len() < width {
                continue;
            }
            for window in characters.windows(width) {
                let ngram = window.iter().collect::<String>();
                add_feature(&mut vector, &format!("~{ngram}"), 0.2);
            }
        }
    }
    for pair in tokens.windows(2) {
        add_feature(&mut vector, &format!("{} {}", pair[0], pair[1]), 0.5);
    }

    let magnitude = vector.iter().map(|value| value * value).sum::<f32>().sqrt();
    if magnitude > 0.0 {
        vector.iter_mut().for_each(|value| *value /= magnitude);
    }
    vector
}

fn add_feature(vector: &mut [f32], feature: &str, weight: f32) {
    let mut hash = 0x811c9dc5u32;
    for byte in feature.bytes() {
        hash ^= u32::from(byte);
        hash = hash.wrapping_mul(0x01000193);
    }
    let bucket = hash as usize % vector.len();
    vector[bucket] += weight;
}

fn cosine_similarity(left: &[f32], right: &[f32]) -> f32 {
    if left.len() != right.len() {
        return 0.0;
    }
    left.iter()
        .zip(right)
        .map(|(left, right)| left * right)
        .sum::<f32>()
        .clamp(0.0, 1.0)
}

#[tauri::command]
pub async fn store_novaeangliae_memory(
    app_handle: tauri::AppHandle,
    text: String,
    source: Option<String>,
) -> Result<String, String> {
    let directory = app_handle
        .path()
        .app_local_data_dir()
        .map_err(|error| format!("Could not resolve app data directory: {error}"))?
        .join("workspace")
        .join(".novaeangliae");
    tauri::async_runtime::spawn_blocking(move || {
        NovaeangliaeEngine::new(directory)?.store(&text, source.as_deref().unwrap_or("chat"))
    })
    .await
    .map_err(|error| format!("Novaeangliae store task failed: {error}"))?
}

#[tauri::command]
pub async fn search_novaeangliae_memory(
    app_handle: tauri::AppHandle,
    query: String,
    limit: Option<usize>,
) -> Result<Vec<MemoryMatch>, String> {
    let directory = app_handle
        .path()
        .app_local_data_dir()
        .map_err(|error| format!("Could not resolve app data directory: {error}"))?
        .join("workspace")
        .join(".novaeangliae");
    tauri::async_runtime::spawn_blocking(move || {
        NovaeangliaeEngine::new(directory)?.search(&query, limit.unwrap_or(DEFAULT_SEARCH_LIMIT))
    })
    .await
    .map_err(|error| format!("Novaeangliae search task failed: {error}"))?
}

#[tauri::command]
pub async fn list_novaeangliae_memories(
    app_handle: tauri::AppHandle,
    offset: Option<usize>,
    limit: Option<usize>,
) -> Result<MemoryVaultPage, String> {
    let directory = app_handle
        .path()
        .app_local_data_dir()
        .map_err(|error| format!("Could not resolve app data directory: {error}"))?
        .join("workspace")
        .join(".novaeangliae");
    tauri::async_runtime::spawn_blocking(move || {
        NovaeangliaeEngine::new(directory)?.list(
            offset.unwrap_or(0),
            limit.unwrap_or(DEFAULT_VAULT_PAGE_SIZE),
        )
    })
    .await
    .map_err(|error| format!("Novaeangliae list task failed: {error}"))?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_engine(name: &str) -> NovaeangliaeEngine {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let directory = std::env::temp_dir().join(format!(
            "sophia-novaeangliae-{}-{}-{}",
            std::process::id(),
            name,
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        NovaeangliaeEngine::new(directory).expect("create test engine")
    }

    #[test]
    fn stores_and_retrieves_relevant_local_memory() {
        let engine = test_engine("search");
        engine
            .store(
                "The project workspace uses Rust and Tauri for its desktop backend.",
                "test",
            )
            .expect("store memory");
        engine
            .store("Favorite color is green.", "test")
            .expect("store other memory");

        let result = engine
            .search("Which Rust framework is used for the desktop app?", 5)
            .expect("search memories");
        assert!(!result.is_empty());
        assert!(result[0].text.contains("Rust and Tauri"));
    }

    #[test]
    fn validates_and_preserves_corrupt_index() {
        let engine = test_engine("corrupt");
        fs::write(engine.index_path(), b"{invalid").expect("write corrupt index");
        assert!(engine.store("must not overwrite data", "test").is_err());
        assert_eq!(
            fs::read(engine.index_path()).expect("read corrupt index"),
            b"{invalid"
        );
    }

    #[test]
    fn deduplicates_same_text_and_source() {
        let engine = test_engine("dedupe");
        let first = engine.store("same memory", "source").expect("store");
        let second = engine.store("same memory", "source").expect("update");
        assert_eq!(first, second);
        assert_eq!(engine.search("same memory", 5).expect("search").len(), 1);
    }

    #[test]
    fn lists_memories_in_bounded_pages_with_vault_metadata() {
        let engine = test_engine("list");
        engine
            .store("First stored item", "chat:first")
            .expect("store");
        engine
            .store("Second stored item", "chat:second")
            .expect("store");

        let first_page = engine.list(0, 1).expect("first page");
        assert_eq!(first_page.total, 2);
        assert_eq!(first_page.items.len(), 1);
        assert_eq!(first_page.storage, "workspace/.novaeangliae/index.json");
        assert_eq!(first_page.embedding, "local-feature-hash-512-v1");

        let second_page = engine.list(1, 1).expect("second page");
        assert_eq!(second_page.items.len(), 1);
        assert_ne!(first_page.items[0].id, second_page.items[0].id);
    }
}
