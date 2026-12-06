use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::entry::{Date, Entry, merge_tags, normalize_notebook, tags_from_storage, tags_to_storage};

pub const CURRENT_SCHEMA_VERSION: i64 = 4;
const MAX_ROLLING_BACKUPS: usize = 7;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImportStats {
    pub added: usize,
    pub skipped_duplicates: usize,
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
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;")
            .map_err(|e| format!("Failed to configure SQLite pragmas: {e}"))?;

        let user_version: i64 = conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap_or(0);

        if user_version == 1 {
            Self::migrate_v1_to_v2(&mut conn)?;
            Self::migrate_v2_to_v3(&mut conn)?;
            Self::migrate_v3_to_v4(&mut conn)?;
            Self::ensure_device_id(&conn)?;
            return Ok(());
        }

        if user_version == 2 {
            Self::migrate_v2_to_v3(&mut conn)?;
            Self::migrate_v3_to_v4(&mut conn)?;
            Self::ensure_device_id(&conn)?;
            return Ok(());
        }

        if user_version == 3 {
            Self::migrate_v3_to_v4(&mut conn)?;
            Self::ensure_device_id(&conn)?;
            return Ok(());
        }

        if user_version == 0 {
            conn.execute_batch(
                "CREATE TABLE IF NOT EXISTS entries (
                     id TEXT PRIMARY KEY NOT NULL,
                     title TEXT NOT NULL DEFAULT '',
                     date TEXT NOT NULL,
                     updated_at TEXT,
                     deleted_at TEXT,
                     content TEXT NOT NULL DEFAULT '',
                     is_pinned INTEGER NOT NULL DEFAULT 0,
                     tags TEXT NOT NULL DEFAULT '',
                     notebook TEXT NOT NULL DEFAULT ''
                 );
                 CREATE INDEX IF NOT EXISTS idx_entries_date ON entries(date DESC);
                 CREATE INDEX IF NOT EXISTS idx_entries_updated ON entries(updated_at DESC);
                 CREATE INDEX IF NOT EXISTS idx_entries_pinned ON entries(is_pinned DESC, date DESC);
                 CREATE INDEX IF NOT EXISTS idx_entries_notebook ON entries(notebook, is_pinned DESC, date DESC);
                 CREATE TABLE IF NOT EXISTS sync_meta (
                     key TEXT PRIMARY KEY NOT NULL,
                     value TEXT NOT NULL
                 );
                 CREATE TABLE IF NOT EXISTS sync_peers (
                     peer_id TEXT PRIMARY KEY NOT NULL,
                     device_name TEXT NOT NULL,
                     shared_key TEXT NOT NULL,
                     last_endpoint TEXT,
                     paired_at TEXT NOT NULL,
                     last_synced_at TEXT
                 );",
            )
            .map_err(|e| format!("Failed to initialize SQLite v4 schema: {e}"))?;

            Self::install_fts5(&conn)?;
            conn.execute_batch("PRAGMA user_version = 4;")
                .map_err(|e| format!("Failed to set user_version 4: {e}"))?;
        } else {
            Self::ensure_notebook_column(&conn)?;
        }

        Self::ensure_device_id(&conn)?;
        Ok(())
    }

    fn ensure_notebook_column(conn: &Connection) -> Result<(), String> {
        if !Self::table_has_column(conn, "entries", "notebook")? {
            conn.execute_batch(
                "ALTER TABLE entries ADD COLUMN notebook TEXT NOT NULL DEFAULT '';
                 CREATE INDEX IF NOT EXISTS idx_entries_notebook ON entries(notebook, is_pinned DESC, date DESC);",
            )
            .map_err(|e| format!("Failed to add notebook column: {e}"))?;
        }
        Ok(())
    }

    fn install_fts5(conn: &Connection) -> Result<(), String> {
        conn.execute_batch(
            "CREATE VIRTUAL TABLE IF NOT EXISTS entries_fts USING fts5(
                 entry_id UNINDEXED,
                 title,
                 content,
                 tags,
                 date,
                 tokenize='unicode61 remove_diacritics 2'
             );
             CREATE TRIGGER IF NOT EXISTS trg_entries_ai AFTER INSERT ON entries WHEN NEW.deleted_at IS NULL BEGIN
                 INSERT INTO entries_fts(entry_id, title, content, tags, date)
                 VALUES (NEW.id, NEW.title, NEW.content, NEW.tags, NEW.date);
             END;
             CREATE TRIGGER IF NOT EXISTS trg_entries_ad AFTER DELETE ON entries BEGIN
                 DELETE FROM entries_fts WHERE entry_id = OLD.id;
             END;
             CREATE TRIGGER IF NOT EXISTS trg_entries_au AFTER UPDATE ON entries BEGIN
                 DELETE FROM entries_fts WHERE entry_id = OLD.id;
                 INSERT INTO entries_fts(entry_id, title, content, tags, date)
                 SELECT NEW.id, NEW.title, NEW.content, NEW.tags, NEW.date WHERE NEW.deleted_at IS NULL;
             END;",
        )
        .map_err(|e| format!("Failed to install FTS5 index & triggers: {e}"))
    }

    fn ensure_device_id(conn: &Connection) -> Result<Uuid, String> {
        let existing: Option<String> = conn
            .query_row(
                "SELECT value FROM sync_meta WHERE key = 'device_id'",
                [],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| format!("Failed to read device_id: {e}"))?;

        if let Some(raw) = existing {
            if let Ok(id) = Uuid::parse_str(&raw) {
                return Ok(id);
            }
        }

        let new_id = Uuid::now_v7();
        conn.execute(
            "INSERT OR REPLACE INTO sync_meta (key, value) VALUES ('device_id', ?1)",
            params![new_id.to_string()],
        )
        .map_err(|e| format!("Failed to store device_id: {e}"))?;
        Ok(new_id)
    }

    fn migrate_v1_to_v2(conn: &mut Connection) -> Result<(), String> {
        let old_rows: Vec<(String, String, Option<String>, String)> = {
            let mut stmt = conn
                .prepare(
                    "SELECT title, date, updated_at, content FROM entries ORDER BY date ASC, id ASC",
                )
                .map_err(|e| format!("Failed to read v1 entries: {e}"))?;
            let rows = stmt
                .query_map([], |row| {
                    Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
                })
                .map_err(|e| format!("Failed to query v1 entries: {e}"))?;
            rows.filter_map(Result::ok).collect()
        };

        let tx = conn
            .transaction()
            .map_err(|e| format!("Failed to start v1->v2 migration transaction: {e}"))?;

        tx.execute_batch(
            "CREATE TABLE entries_v2 (
                 id TEXT PRIMARY KEY NOT NULL,
                 title TEXT NOT NULL DEFAULT '',
                 date TEXT NOT NULL,
                 updated_at TEXT,
                 content TEXT NOT NULL DEFAULT ''
             );",
        )
        .map_err(|e| format!("Failed to create entries_v2 table: {e}"))?;

        for (title, raw_date, raw_updated, content) in old_rows {
            let id = Uuid::now_v7().to_string();
            let date_iso = Date::parse_flexible(&raw_date)
                .unwrap_or_else(Date::now)
                .to_iso8601();
            let updated_iso = raw_updated
                .as_deref()
                .and_then(Date::parse_flexible)
                .map(|d| d.to_iso8601());

            tx.execute(
                "INSERT INTO entries_v2 (id, title, date, updated_at, content) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![id, title, date_iso, updated_iso, content],
            )
            .map_err(|e| format!("Failed to migrate entry row: {e}"))?;
        }

        tx.execute_batch(
            "DROP TABLE IF EXISTS voice_notes;
             DROP TABLE entries;
             ALTER TABLE entries_v2 RENAME TO entries;
             CREATE INDEX IF NOT EXISTS idx_entries_date ON entries(date DESC);
             PRAGMA user_version = 2;",
        )
        .map_err(|e| format!("Failed to finalize v2 schema swap: {e}"))?;

        tx.commit()
            .map_err(|e| format!("Failed to commit v1->v2 migration: {e}"))?;

        Ok(())
    }

    fn migrate_v2_to_v3(conn: &mut Connection) -> Result<(), String> {
        let has_deleted_at = Self::table_has_column(conn, "entries", "deleted_at")?;
        let tx = conn
            .transaction()
            .map_err(|e| format!("Failed to start v2->v3 migration transaction: {e}"))?;

        if !has_deleted_at {
            tx.execute_batch("ALTER TABLE entries ADD COLUMN deleted_at TEXT;")
                .map_err(|e| format!("Failed to add deleted_at column: {e}"))?;
        }

        tx.execute_batch(
            "CREATE INDEX IF NOT EXISTS idx_entries_updated ON entries(updated_at DESC);
             CREATE TABLE IF NOT EXISTS sync_meta (
                 key TEXT PRIMARY KEY NOT NULL,
                 value TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS sync_peers (
                 peer_id TEXT PRIMARY KEY NOT NULL,
                 device_name TEXT NOT NULL,
                 shared_key TEXT NOT NULL,
                 last_endpoint TEXT,
                 paired_at TEXT NOT NULL,
                 last_synced_at TEXT
             );
             PRAGMA user_version = 3;",
        )
        .map_err(|e| format!("Failed to finalize v3 schema migration: {e}"))?;

        tx.commit()
            .map_err(|e| format!("Failed to commit v2->v3 migration: {e}"))?;
        Ok(())
    }

    /// Migrates v3 SQLite schema to v4 (adds `is_pinned`, `tags`, backfills inline `#tags`,
    /// installs FTS5 full-text search virtual table + triggers, and indexes all active entries).
    fn migrate_v3_to_v4(conn: &mut Connection) -> Result<(), String> {
        let has_pinned = Self::table_has_column(conn, "entries", "is_pinned")?;
        let has_tags = Self::table_has_column(conn, "entries", "tags")?;
        let has_notebook = Self::table_has_column(conn, "entries", "notebook")?;

        let tx = conn
            .transaction()
            .map_err(|e| format!("Failed to start v3->v4 migration transaction: {e}"))?;

        if !has_pinned {
            tx.execute_batch("ALTER TABLE entries ADD COLUMN is_pinned INTEGER NOT NULL DEFAULT 0;")
                .map_err(|e| format!("Failed to add is_pinned column: {e}"))?;
        }
        if !has_tags {
            tx.execute_batch("ALTER TABLE entries ADD COLUMN tags TEXT NOT NULL DEFAULT '';")
                .map_err(|e| format!("Failed to add tags column: {e}"))?;
        }
        if !has_notebook {
            tx.execute_batch("ALTER TABLE entries ADD COLUMN notebook TEXT NOT NULL DEFAULT '';")
                .map_err(|e| format!("Failed to add notebook column: {e}"))?;
        }

        // Backfill inline #tags for existing active entries
        let rows_to_tag: Vec<(String, String, String)> = {
            let mut stmt = tx
                .prepare("SELECT id, title, content FROM entries WHERE deleted_at IS NULL")
                .map_err(|e| format!("Failed to scan entries for tag backfill: {e}"))?;
            let mapped = stmt
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
                .map_err(|e| format!("Failed to query entries for tag backfill: {e}"))?;
            mapped.filter_map(Result::ok).collect()
        };

        for (id, title, content) in rows_to_tag {
            let extracted = merge_tags(&[], &title, &content);
            if !extracted.is_empty() {
                tx.execute(
                    "UPDATE entries SET tags = ?1 WHERE id = ?2",
                    params![tags_to_storage(&extracted), id],
                )
                .map_err(|e| format!("Failed to backfill tags: {e}"))?;
            }
        }

        tx.execute_batch(
            "CREATE INDEX IF NOT EXISTS idx_entries_pinned ON entries(is_pinned DESC, date DESC);
             CREATE INDEX IF NOT EXISTS idx_entries_notebook ON entries(notebook, is_pinned DESC, date DESC);",
        )
        .map_err(|e| format!("Failed to create pinned/notebook indexes: {e}"))?;

        Self::install_fts5(&tx)?;

        tx.execute_batch(
            "DELETE FROM entries_fts;
             INSERT INTO entries_fts(entry_id, title, content, tags, date)
             SELECT id, title, content, tags, date FROM entries WHERE deleted_at IS NULL;
             PRAGMA user_version = 4;",
        )
        .map_err(|e| format!("Failed to populate FTS5 index: {e}"))?;

        tx.commit()
            .map_err(|e| format!("Failed to commit v3->v4 migration: {e}"))?;
        Ok(())
    }

    fn table_has_column(conn: &Connection, table: &str, col: &str) -> Result<bool, String> {
        let mut stmt = conn
            .prepare(&format!("PRAGMA table_info({table})"))
            .map_err(|e| format!("Failed to inspect table {table}: {e}"))?;
        let cols: Vec<String> = stmt
            .query_map([], |row| row.get(1))
            .map_err(|e| format!("Failed to query table_info: {e}"))?
            .filter_map(Result::ok)
            .collect();
        Ok(cols.iter().any(|c| c == col))
    }

    /// Creates a daily atomic SQLite snapshot in `<db_dir>/backups/journal_YYYY-MM-DD.db`
    /// using `VACUUM INTO`, retaining the latest 7 rolling snapshots.
    pub fn create_rolling_backup_if_needed(&self) -> Result<Option<PathBuf>, String> {
        if self.db_path == ":memory:" {
            return Ok(None);
        }
        let db = Path::new(&self.db_path);
        let Some(parent) = db.parent() else {
            return Ok(None);
        };
        let backups_dir = parent.join("backups");
        fs::create_dir_all(&backups_dir)
            .map_err(|e| format!("Failed to create backups directory: {e}"))?;

        let today = Date::now().date_input_value();
        let snapshot_path = backups_dir.join(format!("journal_{today}.db"));
        if snapshot_path.exists() {
            return Ok(None);
        }

        let tmp_snapshot = backups_dir.join(format!(".journal_{today}.db.tmp"));
        let _ = fs::remove_file(&tmp_snapshot);

        {
            let conn = self.conn.lock().map_err(|e| e.to_string())?;
            conn.execute(
                "VACUUM INTO ?1",
                params![tmp_snapshot.to_string_lossy().as_ref()],
            )
            .map_err(|e| format!("SQLite rolling backup failed: {e}"))?;
        }

        fs::rename(&tmp_snapshot, &snapshot_path)
            .map_err(|e| format!("Failed to finalize rolling backup: {e}"))?;

        Self::prune_old_backups(&backups_dir, MAX_ROLLING_BACKUPS);
        Ok(Some(snapshot_path))
    }

    fn prune_old_backups(backups_dir: &Path, keep: usize) {
        let Ok(read_dir) = fs::read_dir(backups_dir) else {
            return;
        };
        let mut files: Vec<PathBuf> = read_dir
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .map(|n| n.starts_with("journal_") && n.ends_with(".db"))
                    .unwrap_or(false)
            })
            .collect();
        files.sort();
        if files.len() > keep {
            for old in &files[..files.len() - keep] {
                let _ = fs::remove_file(old);
            }
        }
    }

    /// Full-text BM25 search via SQLite FTS5 (`unicode61 remove_diacritics 2`),
    /// optionally filtered by a specific `#tag` and/or notebook (`None` = all notebooks,
    /// `Some("")` = default personal notebook, `Some(name)` = named notebook).
    pub fn search_entries(
        &self,
        query: &str,
        tag_filter: Option<&str>,
        notebook_filter: Option<&str>,
    ) -> Result<Vec<SearchHit>, String> {
        let normalized_tag = tag_filter.and_then(crate::entry::normalize_tag);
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

    /// Toggles pin state on an entry and updates `updated_at` so it syncs cleanly.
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

    /// Moves an entry into a lightweight notebook (`""` = default personal journal)
    /// and bumps `updated_at` so LAN sync propagates the change.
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

    /// Creates a new entry directly inside the specified lightweight notebook (`""` = default).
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

    /// Updates an entry including its notebook and inline `#tags`.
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

    /// Returns all active custom (non-empty) notebook names paired with entry counts,
    /// sorted by count DESC then name ASC.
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

    /// Updates an entry including explicit tags (automatically merged with inline `#tags`).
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

    /// Returns all active tags paired with their entry counts, sorted by frequency DESC then name ASC.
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

    /// Returns this device's persistent UUIDv7 identifier.
    pub fn device_id(&self) -> Result<Uuid, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        Self::ensure_device_id(&conn)
    }

    /// Returns true once at least one peer has been paired.
    pub fn has_paired_peers(&self) -> Result<bool, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        Self::has_paired_peers_conn(&conn)
    }

    fn has_paired_peers_conn(conn: &Connection) -> Result<bool, String> {
        let exists: i64 = conn
            .query_row("SELECT EXISTS(SELECT 1 FROM sync_peers LIMIT 1)", [], |r| {
                r.get(0)
            })
            .map_err(|e| format!("Failed to check sync_peers: {e}"))?;
        Ok(exists != 0)
    }

    pub fn list_peers(&self) -> Result<Vec<SyncPeer>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare(
                "SELECT peer_id, device_name, shared_key, last_endpoint, paired_at, last_synced_at
                 FROM sync_peers ORDER BY paired_at ASC",
            )
            .map_err(|e| format!("Failed to query sync_peers: {e}"))?;

        let peers = stmt
            .query_map([], |row| {
                let id_str: String = row.get(0)?;
                let paired_str: String = row.get(4)?;
                let synced_str: Option<String> = row.get(5)?;
                Ok(SyncPeer {
                    peer_id: Uuid::parse_str(&id_str).unwrap_or_else(|_| Uuid::nil()),
                    device_name: row.get(1)?,
                    shared_key_hex: row.get(2)?,
                    last_endpoint: row.get(3)?,
                    paired_at: Date::parse_flexible(&paired_str).unwrap_or_else(Date::now),
                    last_synced_at: synced_str.and_then(|s| Date::parse_flexible(&s)),
                })
            })
            .map_err(|e| format!("Failed to read sync_peers: {e}"))?
            .filter_map(Result::ok)
            .collect();

        Ok(peers)
    }

    pub fn upsert_peer(&self, peer: &SyncPeer) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT INTO sync_peers (peer_id, device_name, shared_key, last_endpoint, paired_at, last_synced_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(peer_id) DO UPDATE SET
                 device_name = excluded.device_name,
                 shared_key = excluded.shared_key,
                 last_endpoint = excluded.last_endpoint,
                 last_synced_at = COALESCE(excluded.last_synced_at, sync_peers.last_synced_at)",
            params![
                peer.peer_id.to_string(),
                peer.device_name,
                peer.shared_key_hex,
                peer.last_endpoint,
                peer.paired_at.to_iso8601(),
                peer.last_synced_at.map(|d| d.to_iso8601()),
            ],
        )
        .map_err(|e| format!("Failed to save sync peer: {e}"))?;
        Ok(())
    }

    pub fn remove_peer(&self, peer_id: Uuid) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "DELETE FROM sync_peers WHERE peer_id = ?1",
            params![peer_id.to_string()],
        )
        .map_err(|e| format!("Failed to remove sync peer: {e}"))?;
        Ok(())
    }

    pub fn touch_peer_sync(
        &self,
        peer_id: Uuid,
        synced_at: Date,
        endpoint: Option<&str>,
    ) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        if let Some(ep) = endpoint {
            conn.execute(
                "UPDATE sync_peers SET last_synced_at = ?1, last_endpoint = ?2 WHERE peer_id = ?3",
                params![synced_at.to_iso8601(), ep, peer_id.to_string()],
            )
            .map_err(|e| format!("Failed to update peer sync timestamp: {e}"))?;
        } else {
            conn.execute(
                "UPDATE sync_peers SET last_synced_at = ?1 WHERE peer_id = ?2",
                params![synced_at.to_iso8601(), peer_id.to_string()],
            )
            .map_err(|e| format!("Failed to update peer sync timestamp: {e}"))?;
        }
        Ok(())
    }

    /// Exports all sync records (active entries AND tombstones) modified strictly after `since`,
    /// or all records when `since` is `None`.
    pub fn export_sync_records_since(&self, since: Option<Date>) -> Result<Vec<SyncRecord>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare(
                "SELECT id, title, date, updated_at, deleted_at, content, is_pinned, tags, notebook
                 FROM entries",
            )
            .map_err(|e| format!("Failed to prepare sync export query: {e}"))?;

        let mut records: Vec<SyncRecord> = stmt
            .query_map([], |row| {
                let id_str: String = row.get(0)?;
                let date_str: String = row.get(2)?;
                let updated_str: Option<String> = row.get(3)?;
                let deleted_str: Option<String> = row.get(4)?;
                let is_pinned_i: i64 = row.get(6)?;
                let tags_raw: String = row.get(7)?;
                let notebook_raw: String = row.get(8)?;
                let date = Date::parse_flexible(&date_str).unwrap_or_else(Date::now);
                let deleted_at = deleted_str.and_then(|s| Date::parse_flexible(&s));
                let updated_at = updated_str
                    .and_then(|s| Date::parse_flexible(&s))
                    .or(deleted_at)
                    .unwrap_or(date);
                Ok(SyncRecord {
                    id: Uuid::parse_str(&id_str).unwrap_or_else(|_| Uuid::now_v7()),
                    title: row.get(1)?,
                    date,
                    updated_at,
                    deleted_at,
                    content: row.get(5)?,
                    is_pinned: is_pinned_i != 0,
                    tags: tags_from_storage(&tags_raw),
                    notebook: normalize_notebook(&notebook_raw),
                })
            })
            .map_err(|e| format!("Failed to export sync records: {e}"))?
            .filter_map(Result::ok)
            .filter(|rec| match since {
                Some(cutoff) => rec.effective_timestamp() > cutoff,
                None => true,
            })
            .collect();

        records.sort_by(|a, b| {
            a.effective_timestamp()
                .cmp(&b.effective_timestamp())
                .then_with(|| a.id.cmp(&b.id))
        });
        Ok(records)
    }

    pub fn apply_sync_records(&self, incoming: Vec<SyncRecord>) -> Result<SyncApplyStats, String> {
        self.apply_sync_records_for_peer(incoming, "Peer", None)
    }

    /// Merges incoming sync records using deterministic LWW with content-wiped tombstones AND
    /// automatic conflict-copy preservation when both devices concurrently edited the same entry
    /// offline after `peer_last_synced`.
    pub fn apply_sync_records_for_peer(
        &self,
        incoming: Vec<SyncRecord>,
        peer_name: &str,
        peer_last_synced: Option<Date>,
    ) -> Result<SyncApplyStats, String> {
        let mut conn = self.conn.lock().map_err(|e| e.to_string())?;
        let tx = conn
            .transaction()
            .map_err(|e| format!("Failed to start sync merge transaction: {e}"))?;
        let mut stats = SyncApplyStats::default();

        for inc in incoming {
            let id_str = inc.id.to_string();
            let inc_ts = inc.effective_timestamp();
            let inc_tags = merge_tags(&inc.tags, &inc.title, &inc.content);
            let inc_notebook = normalize_notebook(&inc.notebook);

            let local_opt: Option<SyncRecord> = tx
                .query_row(
                    "SELECT id, title, date, updated_at, deleted_at, content, is_pinned, tags, notebook
                     FROM entries WHERE id = ?1",
                    params![id_str],
                    |row| {
                        let date_str: String = row.get(2)?;
                        let updated_str: Option<String> = row.get(3)?;
                        let deleted_str: Option<String> = row.get(4)?;
                        let is_pinned_i: i64 = row.get(6)?;
                        let tags_raw: String = row.get(7)?;
                        let notebook_raw: String = row.get(8)?;
                        let date = Date::parse_flexible(&date_str).unwrap_or_else(Date::now);
                        let deleted_at = deleted_str.and_then(|s| Date::parse_flexible(&s));
                        let updated_at = updated_str
                            .and_then(|s| Date::parse_flexible(&s))
                            .or(deleted_at)
                            .unwrap_or(date);
                        Ok(SyncRecord {
                            id: inc.id,
                            title: row.get(1)?,
                            date,
                            updated_at,
                            deleted_at,
                            content: row.get(5)?,
                            is_pinned: is_pinned_i != 0,
                            tags: tags_from_storage(&tags_raw),
                            notebook: normalize_notebook(&notebook_raw),
                        })
                    },
                )
                .optional()
                .map_err(|e| format!("Failed to read local record during sync: {e}"))?;

            match local_opt {
                None => {
                    if inc.is_tombstone() {
                        tx.execute(
                            "INSERT INTO entries (id, title, date, updated_at, deleted_at, content, is_pinned, tags, notebook)
                             VALUES (?1, '', ?2, ?3, ?4, '', 0, '', '')",
                            params![
                                id_str,
                                inc.date.to_iso8601(),
                                inc_ts.to_iso8601(),
                                inc_ts.to_iso8601()
                            ],
                        )
                        .map_err(|e| format!("Failed to insert sync tombstone: {e}"))?;
                        stats.deleted += 1;
                    } else {
                        tx.execute(
                            "INSERT INTO entries (id, title, date, updated_at, deleted_at, content, is_pinned, tags, notebook)
                             VALUES (?1, ?2, ?3, ?4, NULL, ?5, ?6, ?7, ?8)",
                            params![
                                id_str,
                                inc.title,
                                inc.date.to_iso8601(),
                                inc_ts.to_iso8601(),
                                inc.content,
                                if inc.is_pinned { 1_i64 } else { 0_i64 },
                                tags_to_storage(&inc_tags),
                                inc_notebook,
                            ],
                        )
                        .map_err(|e| format!("Failed to insert synced entry: {e}"))?;
                        stats.added += 1;
                    }
                }
                Some(local) => {
                    let local_ts = local.effective_timestamp();

                    // Check for true concurrent offline text divergence (both active, both edited
                    // since last sync, and actual text differs): preserve loser as conflict copy!
                    let both_active = !local.is_tombstone() && !inc.is_tombstone();
                    let text_diverged = local.title != inc.title || local.content != inc.content;
                    let both_modified_since_sync = peer_last_synced
                        .map(|cutoff| local_ts > cutoff && inc_ts > cutoff)
                        .unwrap_or(false);

                    let incoming_wins = match inc_ts.cmp(&local_ts) {
                        Ordering::Greater => true,
                        Ordering::Less => false,
                        Ordering::Equal => match (local.is_tombstone(), inc.is_tombstone()) {
                            (false, true) => true,
                            (true, _) => false,
                            (false, false) => {
                                (&inc.content, &inc.title, inc.date)
                                    > (&local.content, &local.title, local.date)
                            }
                        },
                    };

                    if both_active && text_diverged && both_modified_since_sync {
                        let (
                            loser_title,
                            loser_date,
                            loser_content,
                            loser_tags,
                            loser_notebook,
                            source_label,
                        ) = if incoming_wins {
                            (
                                local.title.clone(),
                                local.date,
                                local.content.clone(),
                                local.tags.clone(),
                                local.notebook.clone(),
                                "Local",
                            )
                        } else {
                            (
                                inc.title.clone(),
                                inc.date,
                                inc.content.clone(),
                                inc_tags.clone(),
                                inc_notebook.clone(),
                                peer_name,
                            )
                        };

                        let conflict_id = Uuid::now_v7();
                        let base_title = if loser_title.trim().is_empty() {
                            loser_date.date_input_value()
                        } else {
                            loser_title.trim().to_string()
                        };
                        let conflict_title = format!("{base_title} [Conflict — {source_label}]");
                        let mut conflict_tags = loser_tags;
                        conflict_tags.push("conflict".to_string());
                        let merged_conflict_tags =
                            merge_tags(&conflict_tags, &conflict_title, &loser_content);
                        let now_iso = Date::now().to_iso8601();

                        tx.execute(
                            "INSERT INTO entries (id, title, date, updated_at, deleted_at, content, is_pinned, tags, notebook)
                             VALUES (?1, ?2, ?3, ?4, NULL, ?5, 0, ?6, ?7)",
                            params![
                                conflict_id.to_string(),
                                conflict_title,
                                loser_date.to_iso8601(),
                                now_iso,
                                loser_content,
                                tags_to_storage(&merged_conflict_tags),
                                loser_notebook,
                            ],
                        )
                        .map_err(|e| format!("Failed to save conflict copy: {e}"))?;
                        stats.conflicts += 1;
                    }

                    if !incoming_wins {
                        stats.skipped += 1;
                        continue;
                    }

                    if inc.is_tombstone() {
                        tx.execute(
                            "UPDATE entries SET title = '', content = '', updated_at = ?1, deleted_at = ?1, is_pinned = 0, tags = '', notebook = '' WHERE id = ?2",
                            params![inc_ts.to_iso8601(), id_str],
                        )
                        .map_err(|e| format!("Failed to apply sync tombstone: {e}"))?;
                        if !local.is_tombstone() {
                            stats.deleted += 1;
                        } else {
                            stats.skipped += 1;
                        }
                    } else {
                        tx.execute(
                            "UPDATE entries SET title = ?1, date = ?2, updated_at = ?3, deleted_at = NULL, content = ?4, is_pinned = ?5, tags = ?6, notebook = ?7 WHERE id = ?8",
                            params![
                                inc.title,
                                inc.date.to_iso8601(),
                                inc_ts.to_iso8601(),
                                inc.content,
                                if inc.is_pinned { 1_i64 } else { 0_i64 },
                                tags_to_storage(&inc_tags),
                                inc_notebook,
                                id_str
                            ],
                        )
                        .map_err(|e| format!("Failed to apply synced update: {e}"))?;
                        stats.updated += 1;
                    }
                }
            }
        }

        tx.commit()
            .map_err(|e| format!("Failed to commit sync merge: {e}"))?;
        Ok(stats)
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
        if Self::has_paired_peers_conn(&conn)? {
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

        // Pin older entry -> must sort first
        storage.set_entry_pinned(e1.id, true).unwrap();
        let all = storage.load_all().unwrap();
        assert_eq!(all[0].id, e1.id);
        assert!(all[0].is_pinned);

        // FTS5 diacritic-insensitive search (Polish ksiazki -> książki) and Ukrainian prefix
        let hit_pl = storage.search_entries("ksiazki", None, None).unwrap();
        assert_eq!(hit_pl.len(), 1);
        assert_eq!(hit_pl[0].entry.id, e1.id);

        let hit_uk = storage.search_entries("світан", None, None).unwrap();
        assert_eq!(hit_uk.len(), 1);
        assert_eq!(hit_uk[0].entry.id, e1.id);

        // Tag filter + tag counts
        let work_only = storage.search_entries("", Some("work"), None).unwrap();
        assert_eq!(work_only.len(), 1);
        assert_eq!(work_only[0].entry.id, e2.id);
        assert_eq!(storage.all_tags().unwrap().len(), 3);

        // Standalone delete physically deletes row and clears FTS5
        storage.delete_entry(e1.id).unwrap();
        assert!(storage.search_entries("світан", None, None).unwrap().is_empty());
        assert_eq!(storage.tombstone_count().unwrap(), 0);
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

        // Both had entry at t0, then desktop edited it at t_local (after last_sync)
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

        // Phone also edited the SAME entry offline at t_phone (> t_local > last_sync)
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
        assert!(all.iter().any(|e| e.id == id && e.content == "Phone offline thoughts" && e.notebook == "Work"));
        assert!(all.iter().any(|e| e.content == "Desktop offline thoughts"
            && e.title.contains("[Conflict")
            && e.notebook == "Work"
            && e.tags.contains(&"conflict".to_string())));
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
        let st1 = phone.apply_sync_records(batch1).unwrap();
        assert_eq!(st1.added, 1);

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
        assert!(desktop.load_all().unwrap().is_empty());

        let desktop_recs = desktop.export_sync_records_since(None).unwrap();
        assert_eq!(phone.apply_sync_records(desktop_recs).unwrap().deleted, 1);
        assert!(phone.load_all().unwrap().is_empty());
    }

    #[test]
    fn test_lightweight_notebooks_filter_and_sync() {
        let desktop = SqliteStorage::in_memory().unwrap();
        let phone = SqliteStorage::in_memory().unwrap();

        let t = Date::parse_iso8601("2026-12-06T12:00:00+01:00").unwrap();
        let personal = desktop
            .create_entry("Особистий запис".to_string(), t, "Спокійний ранок".to_string())
            .unwrap();
        let dream = desktop
            .create_entry_in_notebook("Дивний сон".to_string(), t, "Літав над горами".to_string(), "Сни")
            .unwrap();

        assert_eq!(personal.notebook, "");
        assert_eq!(dream.notebook, "Сни");
        assert_eq!(desktop.all_notebooks().unwrap(), vec![("Сни".to_string(), 1)]);

        // Filter by default notebook (""), named notebook ("Сни"), and all (None)
        assert_eq!(desktop.search_entries("", None, Some("")).unwrap().len(), 1);
        assert_eq!(desktop.search_entries("", None, Some("Сни")).unwrap().len(), 1);
        assert_eq!(desktop.search_entries("", None, None).unwrap().len(), 2);

        // Sync to phone preserves notebooks automatically
        let recs = desktop.export_sync_records_since(None).unwrap();
        phone.apply_sync_records(recs).unwrap();
        assert_eq!(phone.all_notebooks().unwrap(), vec![("Сни".to_string(), 1)]);

        // Move personal entry into "Робота"
        desktop.set_entry_notebook(personal.id, "  Робота  ").unwrap();
        assert_eq!(desktop.all_notebooks().unwrap().len(), 2);
    }

    #[test]
    fn test_rolling_backup_creation() {
        let dir = std::env::temp_dir().join(format!("journal_bk_test_{}", Uuid::now_v7()));
        let db_path = dir.join("journal.db");
        let storage = SqliteStorage::open_at(&db_path).unwrap();
        storage
            .create_entry("Note".to_string(), Date::now(), "Safe data".to_string())
            .unwrap();

        let backups_dir = dir.join("backups");
        let count = fs::read_dir(&backups_dir).unwrap().count();
        assert_eq!(count, 1);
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
