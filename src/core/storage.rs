use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;
use crate::core::entry::{Date, Entry};

#[derive(Debug, Clone, Default)]
pub struct ImportStats {
    pub added: usize,
    pub skipped_duplicates: usize,
}

/// Abstract storage backend trait for journal entries.
pub trait JournalStorage: Send + Sync {
    fn load_all(&self) -> Result<Vec<Entry>, String>;
    fn create_entry(&self, title: String, date: Date, content: String) -> Result<Entry, String>;
    fn update_entry(&self, id: Uuid, title: String, date: Date, content: String) -> Result<Date, String>;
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

#[derive(Clone)]
pub struct SqliteStorage {
    conn: Arc<Mutex<Connection>>,
    pub db_path: String,
}

impl SqliteStorage {
    pub fn open_default() -> Result<Self, String> {
        let path = database_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create data directory: {e}"))?;
        }
        let conn = Connection::open(&path)
            .map_err(|e| format!("Failed to open SQLite database: {e}"))?;
        let storage = Self {
            conn: Arc::new(Mutex::new(conn)),
            db_path: path.to_string_lossy().into_owned(),
        };
        storage.init_schema()?;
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
            return Ok(());
        }

        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS entries (
                 id TEXT PRIMARY KEY NOT NULL,
                 title TEXT NOT NULL DEFAULT '',
                 date TEXT NOT NULL,
                 updated_at TEXT,
                 content TEXT NOT NULL DEFAULT ''
             );
             CREATE INDEX IF NOT EXISTS idx_entries_date ON entries(date DESC);
             PRAGMA user_version = 2;",
        )
        .map_err(|e| format!("Failed to initialize SQLite v2 schema: {e}"))?;

        Ok(())
    }

    /// Migrates an existing v1 SQLite database (INTEGER id + YYYY-MM-DD HH:MM + voice_notes)
    /// to v2 (UUIDv7 TEXT id + ISO-8601 timestamps, dropping voice_notes).
    fn migrate_v1_to_v2(conn: &mut Connection) -> Result<(), String> {
        let old_rows: Vec<(String, String, Option<String>, String)> = {
            let mut stmt = conn
                .prepare("SELECT title, date, updated_at, content FROM entries ORDER BY date ASC, id ASC")
                .map_err(|e| format!("Failed to read v1 entries: {e}"))?;
            let rows = stmt
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)))
                .map_err(|e| format!("Failed to query v1 entries: {e}"))?;
            rows.filter_map(Result::ok).collect()
        };

        let tx = conn
            .transaction()
            .map_err(|e| format!("Failed to start migration transaction: {e}"))?;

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
}

impl JournalStorage for SqliteStorage {
    fn load_all(&self) -> Result<Vec<Entry>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT id, title, date, updated_at, content FROM entries ORDER BY date DESC, id DESC")
            .map_err(|e| e.to_string())?;

        let mut entries: Vec<Entry> = stmt
            .query_map([], |row| {
                let id_str: String = row.get(0)?;
                let date_str: String = row.get(2)?;
                let updated_str: Option<String> = row.get(3)?;
                let id = Uuid::parse_str(&id_str).unwrap_or_else(|_| Uuid::now_v7());
                Ok(Entry {
                    id,
                    title: row.get(1)?,
                    date: Date::parse_flexible(&date_str).unwrap_or_else(Date::now),
                    updated_at: updated_str.and_then(|s| Date::parse_flexible(&s)),
                    content: row.get(4)?,
                })
            })
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
            .collect();

        entries.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| b.id.cmp(&a.id)));
        Ok(entries)
    }

    fn create_entry(&self, title: String, date: Date, content: String) -> Result<Entry, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let id = Uuid::now_v7();
        let date_str = date.to_iso8601();
        conn.execute(
            "INSERT INTO entries (id, title, date, updated_at, content) VALUES (?1, ?2, ?3, NULL, ?4)",
            params![id.to_string(), title, date_str, content],
        )
        .map_err(|e| format!("Failed to create entry: {e}"))?;

        Ok(Entry {
            id,
            title,
            date,
            updated_at: None,
            content,
        })
    }

    fn update_entry(&self, id: Uuid, title: String, date: Date, content: String) -> Result<Date, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let now = Date::now();
        conn.execute(
            "UPDATE entries SET title = ?1, date = ?2, updated_at = ?3, content = ?4 WHERE id = ?5",
            params![title, date.to_iso8601(), now.to_iso8601(), content, id.to_string()],
        )
        .map_err(|e| format!("Failed to update entry: {e}"))?;
        Ok(now)
    }

    fn delete_entry(&self, id: Uuid) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM entries WHERE id = ?1", params![id.to_string()])
            .map_err(|e| format!("Failed to delete entry: {e}"))?;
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

            let exists: Option<String> = tx
                .query_row(
                    "SELECT id FROM entries WHERE id = ?1 OR (date = ?2 AND content = ?3) LIMIT 1",
                    params![id_str, date_str, entry.content],
                    |r| r.get(0),
                )
                .optional()
                .map_err(|e| e.to_string())?;

            if exists.is_some() {
                stats.skipped_duplicates += 1;
                continue;
            }

            tx.execute(
                "INSERT INTO entries (id, title, date, updated_at, content) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    id_str,
                    entry.title,
                    date_str,
                    entry.updated_at.map(|d| d.to_iso8601()),
                    entry.content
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

    #[test]
    fn test_sqlite_v2_crud_uuidv7() {
        let storage = SqliteStorage::in_memory().unwrap();
        let date = Date::parse_iso8601("2026-12-05T19:28:00+01:00").unwrap();
        let created = storage
            .create_entry("".to_string(), date, "First entry".to_string())
            .unwrap();
        assert_eq!(created.id.get_version_num(), 7);

        let all = storage.load_all().unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].id, created.id);
        assert_eq!(all[0].date.to_iso8601(), "2026-12-05T19:28:00+01:00");

        storage
            .update_entry(created.id, "Updated".to_string(), date, "Edited body".to_string())
            .unwrap();
        let reloaded = storage.load_all().unwrap();
        assert_eq!(reloaded[0].title, "Updated");
        assert!(reloaded[0].updated_at.is_some());

        storage.delete_entry(created.id).unwrap();
        assert!(storage.load_all().unwrap().is_empty());
    }

    #[test]
    fn test_import_deduplication_by_id_and_content() {
        let storage = SqliteStorage::in_memory().unwrap();
        let entry = Entry {
            id: Uuid::now_v7(),
            title: String::new(),
            date: Date::parse_iso8601("2026-12-05T20:25:10+01:00").unwrap(),
            updated_at: None,
            content: "Unique text".to_string(),
        };
        let stats1 = storage.import_entries(vec![entry.clone()]).unwrap();
        assert_eq!(stats1.added, 1);
        assert_eq!(stats1.skipped_duplicates, 0);

        let stats2 = storage.import_entries(vec![entry]).unwrap();
        assert_eq!(stats2.added, 0);
        assert_eq!(stats2.skipped_duplicates, 1);
    }

    #[test]
    fn test_v1_to_v2_migration() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE entries (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 title TEXT NOT NULL DEFAULT '',
                 date TEXT NOT NULL,
                 updated_at TEXT,
                 content TEXT NOT NULL DEFAULT ''
             );
             CREATE TABLE voice_notes (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 entry_id INTEGER NOT NULL,
                 filename TEXT NOT NULL
             );
             INSERT INTO entries (title, date, updated_at, content)
             VALUES ('Old note', '2026-03-15 14:20', NULL, 'Legacy body');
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
        assert_eq!(loaded[0].id.get_version_num(), 7);
        assert_eq!(loaded[0].title, "Old note");
        assert_eq!(loaded[0].date.date_input_value(), "2026-03-15");
        assert_eq!(loaded[0].date.hour(), 14);
        assert_eq!(loaded[0].date.minute(), 20);
    }
}
