//! Local SQLite v4 storage engine with FTS5 full-text search, `#tags`, pins,
//! lightweight notebooks, batch actions, and import preview.
//!
//! Submodules:
//! - `migrations`: schema v1→v4 upgrade chain, FTS5 triggers, and daily rolling backups.
//! - `sync_merge`: peer registry, delta export, LWW merge, and conflict-copy preservation.

mod migrations;
mod sync_merge;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::entry::{
    Date, Entry, merge_tags, normalize_notebook, normalize_tag, tags_from_storage, tags_to_storage,
};

pub use migrations::CURRENT_SCHEMA_VERSION;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImportStats {
    pub added: usize,
    pub skipped_duplicates: usize,
}

/// Dry-run preview produced before writing imported entries to SQLite.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImportPreview {
    pub total: usize,
    pub new_count: usize,
    pub duplicate_count: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncApplyStats {
    pub added: usize,
    pub updated: usize,
    pub deleted: usize,
    pub skipped: usize,
    #[serde(default)]
    pub conflicts: usize,
}

impl SyncApplyStats {
    pub fn total_changes(&self) -> usize {
        self.added + self.updated + self.deleted + self.conflicts
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SearchHit {
    pub entry: Entry,
    pub snippet: String,
}

/// Wire-ready entry representation for LAN delta sync, including tombstones, pins, tags, and notebook.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncRecord {
    pub id: Uuid,
    pub title: String,
    pub date: Date,
    pub updated_at: Date,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deleted_at: Option<Date>,
    pub content: String,
    #[serde(default)]
    pub is_pinned: bool,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notebook: String,
}

impl SyncRecord {
    pub fn effective_timestamp(&self) -> Date {
        match self.deleted_at {
            Some(del) if del > self.updated_at => del,
            _ => self.updated_at,
        }
    }

    pub fn is_tombstone(&self) -> bool {
        self.deleted_at.is_some()
    }
}

/// Trusted paired device stored in `sync_peers`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncPeer {
    pub peer_id: Uuid,
    pub device_name: String,
    /// Hex-encoded 256-bit shared secret established during QR pairing.
    pub shared_key_hex: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_endpoint: Option<String>,
    pub paired_at: Date,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_synced_at: Option<Date>,
}

/// Abstract storage backend trait for journal entries.
pub trait JournalStorage: Send + Sync {
    fn load_all(&self) -> Result<Vec<Entry>, String>;
    fn create_entry(&self, title: String, date: Date, content: String) -> Result<Entry, String>;
    fn update_entry(
        &self,
        id: Uuid,
        title: String,
        date: Date,
        content: String,
    ) -> Result<Date, String>;
    fn delete_entry(&self, id: Uuid) -> Result<(), String>;
    fn import_entries(&self, entries: Vec<Entry>) -> Result<ImportStats, String>;
}

pub fn app_data_dir() -> PathBuf {
    let dir = dirs::data_dir()
        .map(|p| p.join("Journal"))
        .unwrap_or_else(|| PathBuf::from("journal_data"));
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn database_path() -> PathBuf {
    app_data_dir().join("journal.db")
}

pub fn models_dir() -> PathBuf {
    let dir = app_data_dir().join("models");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn updates_dir() -> PathBuf {
    let dir = app_data_dir().join("updates");
    let _ = fs::create_dir_all(&dir);
    dir
}

#[derive(Clone)]
pub struct SqliteStorage {
    conn: Arc<Mutex<Connection>>,
    pub db_path: String,
}

impl SqliteStorage {
    pub fn open_default() -> Result<Self, String> {
        Self::open_at(database_path())
    }

    pub fn open_at(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("Failed to create data directory: {e}"))?;
            }
        }
        let conn = Connection::open(path)
            .map_err(|e| format!("Failed to open SQLite database: {e}"))?;
        let storage = Self {
            conn: Arc::new(Mutex::new(conn)),
            db_path: path.to_string_lossy().into_owned(),
        };
        storage.init_schema()?;
        let _ = storage.create_rolling_backup_if_needed();
        Ok(storage)
    }

    pub fn in_memory() -> Result<Self, String> {
        let conn = Connection::open_in_memory()
            .map_err(|e| format!("Failed to open in-memory SQLite: {e}"))?;
        let storage = Self {
            conn: Arc::new(Mutex::new(conn)),
            db_path: ":memory:".to_string(),
        };
        storage.init_schema()?;
        Ok(storage)
    }

    fn init_schema(&self) -> Result<(), String> {
        let mut conn = self.conn.lock().map_err(|e| e.to_string())?;
        migrations::init_schema(&mut conn)
    }

    pub fn create_rolling_backup_if_needed(&self) -> Result<Option<PathBuf>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        migrations::create_rolling_backup_if_needed(&conn, &self.db_path)
    }

    /// Full-text BM25 search via SQLite FTS5 (`unicode61 remove_diacritics 2`),
    /// optionally filtered by `#tag` and/or notebook (`None` = all, `Some("")` = Personal).
    pub fn search_entries(
        &self,
        query: &str,
        tag_filter: Option<&str>,
        notebook_filter: Option<&str>,
    ) -> Result<Vec<SearchHit>, String> {
        let normalized_tag = tag_filter.and_then(normalize_tag);
        let normalized_nb = notebook_filter.map(normalize_notebook);
        let fts_query = build_fts5_query(query);

        if fts_query.is_none() {
            let entries = self.load_all()?;
            return Ok(entries
                .into_iter()
                .filter(|e| match &normalized_tag {
                    Some(t) => e.tags.iter().any(|et| et == t),
                    None => true,
                })
                .filter(|e| match &normalized_nb {
                    Some(nb) => &e.notebook == nb,
                    None => true,
                })
                .map(|entry| SearchHit {
                    entry,
                    snippet: String::new(),
                })
                .collect());
        }

        let fts_expr = fts_query.unwrap();
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare(
                "SELECT e.id, e.title, e.date, e.updated_at, e.content, e.is_pinned, e.tags, e.notebook,
                        snippet(entries_fts, 2, '«', '»', '…', 18) AS snip
                 FROM entries_fts
                 JOIN entries e ON e.id = entries_fts.entry_id
                 WHERE entries_fts MATCH ?1 AND e.deleted_at IS NULL
                 ORDER BY e.is_pinned DESC, bm25(entries_fts, 4.0, 1.0, 2.5, 1.5), e.date DESC",
            )
            .map_err(|e| format!("FTS5 search query failed: {e}"))?;

        let hits: Vec<SearchHit> = stmt
            .query_map(params![fts_expr], |row| {
                let entry = row_to_entry(row)?;
                let snippet: String = row.get(8).unwrap_or_default();
                Ok(SearchHit { entry, snippet })
            })
            .map_err(|e| format!("FTS5 search execution failed: {e}"))?
            .filter_map(Result::ok)
            .filter(|hit| match &normalized_tag {
                Some(t) => hit.entry.tags.iter().any(|et| et == t),
                None => true,
            })
            .filter(|hit| match &normalized_nb {
                Some(nb) => &hit.entry.notebook == nb,
                None => true,
            })
            .collect();

        Ok(hits)
    }

    pub fn set_entry_pinned(&self, id: Uuid, pinned: bool) -> Result<Date, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let now = Date::now();
        conn.execute(
            "UPDATE entries SET is_pinned = ?1, updated_at = ?2 WHERE id = ?3 AND deleted_at IS NULL",
            params![if pinned { 1_i64 } else { 0_i64 }, now.to_iso8601(), id.to_string()],
        )
        .map_err(|e| format!("Failed to update pin status: {e}"))?;
        Ok(now)
    }

    pub fn set_entry_notebook(&self, id: Uuid, notebook: &str) -> Result<(Date, String), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let now = Date::now();
        let norm = normalize_notebook(notebook);
        conn.execute(
            "UPDATE entries SET notebook = ?1, updated_at = ?2 WHERE id = ?3 AND deleted_at IS NULL",
            params![norm, now.to_iso8601(), id.to_string()],
        )
        .map_err(|e| format!("Failed to update notebook: {e}"))?;
        Ok((now, norm))
    }

    pub fn create_entry_in_notebook(
        &self,
        title: String,
        date: Date,
        content: String,
        notebook: &str,
    ) -> Result<Entry, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let id = Uuid::now_v7();
        let date_str = date.to_iso8601();
        let tags = merge_tags(&[], &title, &content);
        let tags_str = tags_to_storage(&tags);
        let norm_nb = normalize_notebook(notebook);
        conn.execute(
            "INSERT INTO entries (id, title, date, updated_at, deleted_at, content, is_pinned, tags, notebook)
             VALUES (?1, ?2, ?3, NULL, NULL, ?4, 0, ?5, ?6)",
            params![id.to_string(), title, date_str, content, tags_str, norm_nb],
        )
        .map_err(|e| format!("Failed to create entry: {e}"))?;

        Ok(Entry {
            id,
            title,
            date,
            updated_at: None,
            content,
            is_pinned: false,
            tags,
            notebook: norm_nb,
        })
    }

    pub fn update_entry_with_tags(
        &self,
        id: Uuid,
        title: String,
        date: Date,
        content: String,
        explicit_tags: &[String],
    ) -> Result<(Date, Vec<String>), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let now = Date::now();
        let merged = merge_tags(explicit_tags, &title, &content);
        let tags_str = tags_to_storage(&merged);
        conn.execute(
            "UPDATE entries
             SET title = ?1, date = ?2, updated_at = ?3, deleted_at = NULL, content = ?4, tags = ?5
             WHERE id = ?6",
            params![
                title,
                date.to_iso8601(),
                now.to_iso8601(),
                content,
                tags_str,
                id.to_string()
            ],
        )
        .map_err(|e| format!("Failed to update entry: {e}"))?;
        Ok((now, merged))
    }

    pub fn update_entry_with_notebook(
        &self,
        id: Uuid,
        title: String,
        date: Date,
        content: String,
        notebook: &str,
    ) -> Result<(Date, Vec<String>, String), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let now = Date::now();
        let merged = merge_tags(&[], &title, &content);
        let tags_str = tags_to_storage(&merged);
        let norm_nb = normalize_notebook(notebook);
        conn.execute(
            "UPDATE entries
             SET title = ?1, date = ?2, updated_at = ?3, deleted_at = NULL, content = ?4, tags = ?5, notebook = ?6
             WHERE id = ?7",
            params![
                title,
                date.to_iso8601(),
                now.to_iso8601(),
                content,
                tags_str,
                norm_nb,
                id.to_string()
            ],
        )
        .map_err(|e| format!("Failed to update entry: {e}"))?;
        Ok((now, merged, norm_nb))
    }

    // --- Batch operations (multi-select support) ---

    pub fn batch_delete_entries(&self, ids: &[Uuid]) -> Result<usize, String> {
        if ids.is_empty() {
            return Ok(0);
        }
        let mut conn = self.conn.lock().map_err(|e| e.to_string())?;
        let has_peers = sync_merge::has_paired_peers_conn(&conn)?;
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        let now = Date::now().to_iso8601();
        let mut affected = 0usize;
        for id in ids {
            let n = if has_peers {
                tx.execute(
                    "UPDATE entries
                     SET title = '', content = '', updated_at = ?1, deleted_at = ?1, is_pinned = 0, tags = '', notebook = ''
                     WHERE id = ?2 AND deleted_at IS NULL",
                    params![now, id.to_string()],
                )
            } else {
                tx.execute("DELETE FROM entries WHERE id = ?1", params![id.to_string()])
            }
            .map_err(|e| format!("Batch delete failed: {e}"))?;
            affected += n;
        }
        tx.commit().map_err(|e| e.to_string())?;
        Ok(affected)
    }

    pub fn batch_set_notebook(&self, ids: &[Uuid], notebook: &str) -> Result<usize, String> {
        if ids.is_empty() {
            return Ok(0);
        }
        let mut conn = self.conn.lock().map_err(|e| e.to_string())?;
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        let now = Date::now().to_iso8601();
        let norm = normalize_notebook(notebook);
        let mut affected = 0usize;
        for id in ids {
            let n = tx
                .execute(
                    "UPDATE entries SET notebook = ?1, updated_at = ?2 WHERE id = ?3 AND deleted_at IS NULL",
                    params![norm, now, id.to_string()],
                )
                .map_err(|e| format!("Batch notebook update failed: {e}"))?;
            affected += n;
        }
        tx.commit().map_err(|e| e.to_string())?;
        Ok(affected)
    }

    pub fn batch_set_pinned(&self, ids: &[Uuid], pinned: bool) -> Result<usize, String> {
        if ids.is_empty() {
            return Ok(0);
        }
        let mut conn = self.conn.lock().map_err(|e| e.to_string())?;
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        let now = Date::now().to_iso8601();
        let val = if pinned { 1_i64 } else { 0_i64 };
        let mut affected = 0usize;
        for id in ids {
            let n = tx
                .execute(
                    "UPDATE entries SET is_pinned = ?1, updated_at = ?2 WHERE id = ?3 AND deleted_at IS NULL",
                    params![val, now, id.to_string()],
                )
                .map_err(|e| format!("Batch pin update failed: {e}"))?;
            affected += n;
        }
        tx.commit().map_err(|e| e.to_string())?;
        Ok(affected)
    }

    /// Dry-run duplicate check so Import Preview shows exact counts before mutating SQLite.
    pub fn preview_import(&self, entries: &[Entry]) -> Result<ImportPreview, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut new_count = 0usize;
        let mut duplicate_count = 0usize;
        for entry in entries {
            let id_str = entry.id.to_string();
            let date_str = entry.date.to_iso8601();
            let active_dup: Option<String> = conn
                .query_row(
                    "SELECT id FROM entries
                     WHERE deleted_at IS NULL AND (id = ?1 OR (date = ?2 AND content = ?3))
                     LIMIT 1",
                    params![id_str, date_str, entry.content],
                    |r| r.get(0),
                )
                .optional()
                .map_err(|e| e.to_string())?;
            if active_dup.is_some() {
                duplicate_count += 1;
            } else {
                new_count += 1;
            }
        }
        Ok(ImportPreview {
            total: entries.len(),
            new_count,
            duplicate_count,
        })
    }

    /// Imports entries with optional notebook override and optional extra `#tag` applied to all new rows.
    pub fn import_entries_with_options(
        &self,
        entries: Vec<Entry>,
        target_notebook: Option<&str>,
        extra_tag: Option<&str>,
    ) -> Result<ImportStats, String> {
        let forced_nb = target_notebook
            .map(normalize_notebook)
            .filter(|s| !s.is_empty());
        let forced_tag = extra_tag.and_then(normalize_tag);

        let prepared: Vec<Entry> = entries
            .into_iter()
            .map(|mut e| {
                if let Some(ref nb) = forced_nb {
                    e.notebook = nb.clone();
                }
                if let Some(ref t) = forced_tag {
                    if !e.tags.iter().any(|existing| existing == t) {
                        e.tags.push(t.clone());
                    }
                }
                e
            })
            .collect();

        self.import_entries(prepared)
    }

    pub fn all_notebooks(&self) -> Result<Vec<(String, usize)>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare(
                "SELECT notebook, COUNT(*) FROM entries
                 WHERE deleted_at IS NULL AND notebook != ''
                 GROUP BY notebook
                 ORDER BY COUNT(*) DESC, notebook ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                let name: String = r.get(0)?;
                let count: i64 = r.get(1)?;
                Ok((name, count.max(0) as usize))
            })
            .map_err(|e| e.to_string())?;
        Ok(rows.filter_map(Result::ok).collect())
    }

    pub fn all_tags(&self) -> Result<Vec<(String, usize)>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT tags FROM entries WHERE deleted_at IS NULL AND tags != ''")
            .map_err(|e| e.to_string())?;
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        let rows = stmt
            .query_map([], |r| r.get::<_, String>(0))
            .map_err(|e| e.to_string())?;
        for raw in rows.filter_map(Result::ok) {
            for tag in tags_from_storage(&raw) {
                *counts.entry(tag).or_insert(0) += 1;
            }
        }
        let mut list: Vec<(String, usize)> = counts.into_iter().collect();
        list.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        Ok(list)
    }

    // --- Sync & peer registry delegates ---

    pub fn device_id(&self) -> Result<Uuid, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        migrations::ensure_device_id(&conn)
    }

    pub fn has_paired_peers(&self) -> Result<bool, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        sync_merge::has_paired_peers_conn(&conn)
    }

    pub fn list_peers(&self) -> Result<Vec<SyncPeer>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        sync_merge::list_peers(&conn)
    }

    pub fn upsert_peer(&self, peer: &SyncPeer) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        sync_merge::upsert_peer(&conn, peer)
    }

    pub fn remove_peer(&self, peer_id: Uuid) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        sync_merge::remove_peer(&conn, peer_id)
    }

    pub fn touch_peer_sync(
        &self,
        peer_id: Uuid,
        synced_at: Date,
        endpoint: Option<&str>,
    ) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        sync_merge::touch_peer_sync(&conn, peer_id, synced_at, endpoint)
    }

    pub fn export_sync_records_since(&self, since: Option<Date>) -> Result<Vec<SyncRecord>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        sync_merge::export_sync_records_since(&conn, since)
    }

    pub fn apply_sync_records(&self, incoming: Vec<SyncRecord>) -> Result<SyncApplyStats, String> {
        self.apply_sync_records_for_peer(incoming, "Peer", None)
    }

    pub fn apply_sync_records_for_peer(
        &self,
        incoming: Vec<SyncRecord>,
        peer_name: &str,
        peer_last_synced: Option<Date>,
    ) -> Result<SyncApplyStats, String> {
        let mut conn = self.conn.lock().map_err(|e| e.to_string())?;
        sync_merge::apply_sync_records_for_peer(&mut conn, incoming, peer_name, peer_last_synced)
    }

    pub fn tombstone_count(&self) -> Result<usize, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM entries WHERE deleted_at IS NOT NULL",
                [],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?;
        Ok(count as usize)
    }
}

fn row_to_entry(row: &rusqlite::Row<'_>) -> rusqlite::Result<Entry> {
    let id_str: String = row.get(0)?;
    let date_str: String = row.get(2)?;
    let updated_str: Option<String> = row.get(3)?;
    let is_pinned_i: i64 = row.get(5)?;
    let tags_raw: String = row.get(6)?;
    let notebook_raw: String = row.get(7)?;
    let id = Uuid::parse_str(&id_str).unwrap_or_else(|_| Uuid::now_v7());
    Ok(Entry {
        id,
        title: row.get(1)?,
        date: Date::parse_flexible(&date_str).unwrap_or_else(Date::now),
        updated_at: updated_str.and_then(|s| Date::parse_flexible(&s)),
        content: row.get(4)?,
        is_pinned: is_pinned_i != 0,
        tags: tags_from_storage(&tags_raw),
        notebook: normalize_notebook(&notebook_raw),
    })
}

/// Converts arbitrary user input into a safe FTS5 prefix MATCH expression.
/// Never produces syntax errors on punctuation, quotes, or FTS5 reserved keywords.
fn build_fts5_query(raw: &str) -> Option<String> {
    let mut terms: Vec<String> = Vec::new();
    for piece in raw.split_whitespace() {
        let cleaned: String = piece
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        let trimmed = cleaned.trim_matches('-').trim_matches('_');
        if !trimmed.is_empty() {
            let escaped = trimmed.replace('"', "\"\"");
            terms.push(format!("\"{escaped}\"*"));
        }
    }
    if terms.is_empty() {
        None
    } else {
        Some(terms.join(" "))
    }
}

impl JournalStorage for SqliteStorage {
    fn load_all(&self) -> Result<Vec<Entry>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare(
                "SELECT id, title, date, updated_at, content, is_pinned, tags, notebook
                 FROM entries
                 WHERE deleted_at IS NULL
                 ORDER BY is_pinned DESC, date DESC, id DESC",
            )
            .map_err(|e| e.to_string())?;

        let mut entries: Vec<Entry> = stmt
            .query_map([], row_to_entry)
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
            .collect();

        entries.sort_by(|a, b| {
            b.is_pinned
                .cmp(&a.is_pinned)
                .then_with(|| b.date.cmp(&a.date))
                .then_with(|| b.id.cmp(&a.id))
        });
        Ok(entries)
    }

    fn create_entry(&self, title: String, date: Date, content: String) -> Result<Entry, String> {
        self.create_entry_in_notebook(title, date, content, "")
    }

    fn update_entry(
        &self,
        id: Uuid,
        title: String,
        date: Date,
        content: String,
    ) -> Result<Date, String> {
        let (now, _) = self.update_entry_with_tags(id, title, date, content, &[])?;
        Ok(now)
    }

    fn delete_entry(&self, id: Uuid) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        if sync_merge::has_paired_peers_conn(&conn)? {
            let now = Date::now().to_iso8601();
            conn.execute(
                "UPDATE entries
                 SET title = '', content = '', updated_at = ?1, deleted_at = ?1, is_pinned = 0, tags = '', notebook = ''
                 WHERE id = ?2 AND deleted_at IS NULL",
                params![now, id.to_string()],
            )
            .map_err(|e| format!("Failed to tombstone entry: {e}"))?;
        } else {
            conn.execute("DELETE FROM entries WHERE id = ?1", params![id.to_string()])
                .map_err(|e| format!("Failed to delete entry: {e}"))?;
        }
        Ok(())
    }

    fn import_entries(&self, entries: Vec<Entry>) -> Result<ImportStats, String> {
        let mut conn = self.conn.lock().map_err(|e| e.to_string())?;
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        let mut stats = ImportStats::default();

        for entry in entries {
            let id = if entry.id.is_nil() {
                Uuid::now_v7()
            } else {
                entry.id
            };
            let id_str = id.to_string();
            let date_str = entry.date.to_iso8601();

            let active_dup: Option<String> = tx
                .query_row(
                    "SELECT id FROM entries
                     WHERE deleted_at IS NULL AND (id = ?1 OR (date = ?2 AND content = ?3))
                     LIMIT 1",
                    params![id_str, date_str, entry.content],
                    |r| r.get(0),
                )
                .optional()
                .map_err(|e| e.to_string())?;

            if active_dup.is_some() {
                stats.skipped_duplicates += 1;
                continue;
            }

            let merged = merge_tags(&entry.tags, &entry.title, &entry.content);
            let tags_str = tags_to_storage(&merged);
            let notebook = normalize_notebook(&entry.notebook);
            let pinned_i = if entry.is_pinned { 1_i64 } else { 0_i64 };
            let restored_updated_at = entry
                .updated_at
                .map(|d| d.to_iso8601())
                .unwrap_or_else(|| Date::now().to_iso8601());

            tx.execute(
                "INSERT INTO entries (id, title, date, updated_at, deleted_at, content, is_pinned, tags, notebook)
                 VALUES (?1, ?2, ?3, ?4, NULL, ?5, ?6, ?7, ?8)
                 ON CONFLICT(id) DO UPDATE SET
                     title = excluded.title,
                     date = excluded.date,
                     updated_at = ?9,
                     deleted_at = NULL,
                     content = excluded.content,
                     is_pinned = excluded.is_pinned,
                     tags = excluded.tags,
                     notebook = excluded.notebook",
                params![
                    id_str,
                    entry.title,
                    date_str,
                    entry.updated_at.map(|d| d.to_iso8601()),
                    entry.content,
                    pinned_i,
                    tags_str,
                    notebook,
                    restored_updated_at
                ],
            )
            .map_err(|e| e.to_string())?;
            stats.added += 1;
        }

        tx.commit().map_err(|e| e.to_string())?;
        Ok(stats)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_peer(name: &str) -> SyncPeer {
        SyncPeer {
            peer_id: Uuid::now_v7(),
            device_name: name.to_string(),
            shared_key_hex: "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff"
                .to_string(),
            last_endpoint: Some("192.168.1.50:48721".to_string()),
            paired_at: Date::parse_iso8601("2026-12-05T19:00:00+01:00").unwrap(),
            last_synced_at: None,
        }
    }

    #[test]
    fn test_sqlite_v4_crud_uuidv7_pins_tags_and_fts5() {
        let storage = SqliteStorage::in_memory().unwrap();
        assert!(!storage.has_paired_peers().unwrap());

        let d1 = Date::parse_iso8601("2026-12-05T19:28:00+01:00").unwrap();
        let d2 = Date::parse_iso8601("2026-12-06T10:00:00+01:00").unwrap();
        let e1 = storage
            .create_entry(
                "Подорож у гори".to_string(),
                d1,
                "Неймовірний світанок #подорож #książki".to_string(),
            )
            .unwrap();
        let e2 = storage
            .create_entry("Звичайний день".to_string(), d2, "Кава і код #work".to_string())
            .unwrap();

        assert_eq!(e1.id.get_version_num(), 7);
        assert_eq!(e1.tags, vec!["książki".to_string(), "подорож".to_string()]);

        storage.set_entry_pinned(e1.id, true).unwrap();
        let all = storage.load_all().unwrap();
        assert_eq!(all[0].id, e1.id);
        assert!(all[0].is_pinned);

        assert_eq!(storage.search_entries("ksiazki", None, None).unwrap().len(), 1);
        assert_eq!(storage.search_entries("світан", None, None).unwrap().len(), 1);
        assert_eq!(storage.search_entries("", Some("work"), None).unwrap()[0].entry.id, e2.id);

        storage.delete_entry(e1.id).unwrap();
        assert!(storage.search_entries("світан", None, None).unwrap().is_empty());
        assert_eq!(storage.tombstone_count().unwrap(), 0);
    }

    #[test]
    fn test_batch_operations_and_import_preview() {
        let storage = SqliteStorage::in_memory().unwrap();
        let t = Date::parse_iso8601("2026-12-12T10:00:00+01:00").unwrap();
        let a = storage.create_entry("A".into(), t, "Alpha".into()).unwrap();
        let b = storage.create_entry("B".into(), t, "Beta".into()).unwrap();

        assert_eq!(storage.batch_set_notebook(&[a.id, b.id], "Читання").unwrap(), 2);
        assert_eq!(storage.batch_set_pinned(&[a.id], true).unwrap(), 1);
        let all = storage.load_all().unwrap();
        assert!(all.iter().all(|e| e.notebook == "Читання"));

        // Preview import: 1 duplicate (a) + 1 new entry
        let fresh = Entry {
            id: Uuid::now_v7(),
            title: "C".into(),
            date: t,
            updated_at: None,
            content: "Gamma".into(),
            is_pinned: false,
            tags: vec![],
            notebook: String::new(),
        };
        let preview = storage.preview_import(&[a.clone(), fresh.clone()]).unwrap();
        assert_eq!(preview, ImportPreview { total: 2, new_count: 1, duplicate_count: 1 });

        let stats = storage
            .import_entries_with_options(vec![a, fresh], Some("Архів"), Some("imported"))
            .unwrap();
        assert_eq!(stats.added, 1);
        assert_eq!(stats.skipped_duplicates, 1);
        let imported = storage.search_entries("", Some("imported"), Some("Архів")).unwrap();
        assert_eq!(imported.len(), 1);

        assert_eq!(storage.batch_delete_entries(&[b.id]).unwrap(), 1);
        assert_eq!(storage.load_all().unwrap().len(), 2);
    }

    #[test]
    fn test_sqlite_v4_tombstone_delete_removes_from_fts5() {
        let storage = SqliteStorage::in_memory().unwrap();
        storage.upsert_peer(&sample_peer("Pixel 9")).unwrap();
        let date = Date::parse_iso8601("2026-12-05T19:28:00+01:00").unwrap();
        let created = storage
            .create_entry("Secret title".to_string(), date, "Private #secret".to_string())
            .unwrap();
        assert_eq!(storage.search_entries("Private", None, None).unwrap().len(), 1);
        storage.delete_entry(created.id).unwrap();
        assert!(storage.load_all().unwrap().is_empty());
        assert!(storage.search_entries("Private", None, None).unwrap().is_empty());
        assert_eq!(storage.tombstone_count().unwrap(), 1);
    }

    #[test]
    fn test_sync_concurrent_edit_creates_conflict_copy() {
        let desktop = SqliteStorage::in_memory().unwrap();
        let id = Uuid::now_v7();
        let t0 = Date::parse_iso8601("2026-12-05T10:00:00+01:00").unwrap();
        let last_sync = Date::parse_iso8601("2026-12-05T10:05:00+01:00").unwrap();
        let t_local = Date::parse_iso8601("2026-12-05T10:10:00+01:00").unwrap();
        let t_phone = Date::parse_iso8601("2026-12-05T10:12:00+01:00").unwrap();

        desktop
            .apply_sync_records(vec![SyncRecord {
                id,
                title: "Evening".to_string(),
                date: t0,
                updated_at: t_local,
                deleted_at: None,
                content: "Desktop offline thoughts".to_string(),
                is_pinned: false,
                tags: vec![],
                notebook: "Work".to_string(),
            }])
            .unwrap();

        let stats = desktop
            .apply_sync_records_for_peer(
                vec![SyncRecord {
                    id,
                    title: "Evening".to_string(),
                    date: t0,
                    updated_at: t_phone,
                    deleted_at: None,
                    content: "Phone offline thoughts".to_string(),
                    is_pinned: false,
                    tags: vec![],
                    notebook: "Work".to_string(),
                }],
                "Pixel 9",
                Some(last_sync),
            )
            .unwrap();

        assert_eq!(stats.updated, 1);
        assert_eq!(stats.conflicts, 1);
        let all = desktop.load_all().unwrap();
        assert_eq!(all.len(), 2);
        assert!(all.iter().any(|e| e.content == "Desktop offline thoughts" && e.title.contains("[Conflict")));
    }

    #[test]
    fn test_sync_lww_and_no_zombie_deletions() {
        let desktop = SqliteStorage::in_memory().unwrap();
        let phone = SqliteStorage::in_memory().unwrap();
        desktop.upsert_peer(&sample_peer("Phone")).unwrap();
        phone.upsert_peer(&sample_peer("Desktop")).unwrap();

        let t1 = Date::parse_iso8601("2026-12-05T10:00:00+01:00").unwrap();
        let entry = desktop
            .create_entry("Morning".to_string(), t1, "Coffee walk".to_string())
            .unwrap();
        let batch1 = desktop.export_sync_records_since(None).unwrap();
        assert_eq!(phone.apply_sync_records(batch1).unwrap().added, 1);

        let t2 = Date::parse_iso8601("2026-12-05T11:00:00+01:00").unwrap();
        desktop
            .apply_sync_records(vec![SyncRecord {
                id: entry.id,
                title: String::new(),
                date: t1,
                updated_at: t2,
                deleted_at: Some(t2),
                content: String::new(),
                is_pinned: false,
                tags: vec![],
                notebook: String::new(),
            }])
            .unwrap();

        let phone_old = phone.export_sync_records_since(None).unwrap();
        assert_eq!(desktop.apply_sync_records(phone_old).unwrap().skipped, 1);
        let desktop_recs = desktop.export_sync_records_since(None).unwrap();
        assert_eq!(phone.apply_sync_records(desktop_recs).unwrap().deleted, 1);
        assert!(phone.load_all().unwrap().is_empty());
    }

    #[test]
    fn test_lightweight_notebooks_filter_and_sync() {
        let desktop = SqliteStorage::in_memory().unwrap();
        let phone = SqliteStorage::in_memory().unwrap();
        let t = Date::parse_iso8601("2026-12-06T12:00:00+01:00").unwrap();
        let personal = desktop.create_entry("Особистий".into(), t, "Ранок".into()).unwrap();
        let dream = desktop
            .create_entry_in_notebook("Сон".into(), t, "Гори".into(), "Сни")
            .unwrap();
        assert_eq!(dream.notebook, "Сни");
        assert_eq!(desktop.search_entries("", None, Some("")).unwrap().len(), 1);
        assert_eq!(desktop.search_entries("", None, Some("Сни")).unwrap().len(), 1);

        phone.apply_sync_records(desktop.export_sync_records_since(None).unwrap()).unwrap();
        assert_eq!(phone.all_notebooks().unwrap(), vec![("Сни".to_string(), 1)]);
        desktop.set_entry_notebook(personal.id, "  Робота  ").unwrap();
        assert_eq!(desktop.all_notebooks().unwrap().len(), 2);
    }

    #[test]
    fn test_rolling_backup_creation() {
        let dir = std::env::temp_dir().join(format!("journal_bk_test_{}", Uuid::now_v7()));
        let db_path = dir.join("journal.db");
        let storage = SqliteStorage::open_at(&db_path).unwrap();
        storage.create_entry("Note".into(), Date::now(), "Safe data".into()).unwrap();
        assert_eq!(fs::read_dir(dir.join("backups")).unwrap().count(), 1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_v1_v2_v3_to_v4_migrations() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE entries (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 title TEXT NOT NULL DEFAULT '',
                 date TEXT NOT NULL,
                 updated_at TEXT,
                 content TEXT NOT NULL DEFAULT ''
             );
             CREATE TABLE voice_notes (id INTEGER PRIMARY KEY, entry_id INTEGER, filename TEXT);
             INSERT INTO entries (title, date, updated_at, content)
             VALUES ('Old note', '2026-03-15 14:20', NULL, 'Legacy body #retro');
             PRAGMA user_version = 1;",
        )
        .unwrap();

        let storage = SqliteStorage {
            conn: Arc::new(Mutex::new(conn)),
            db_path: ":memory:".to_string(),
        };
        storage.init_schema().unwrap();
        let loaded = storage.load_all().unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].tags, vec!["retro".to_string()]);
        assert_eq!(loaded[0].notebook, "");
        assert_eq!(storage.search_entries("Legacy", None, None).unwrap().len(), 1);
    }
}
