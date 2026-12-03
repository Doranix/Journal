use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use bitcode::{Decode, Encode};
use rusqlite::{Connection, OptionalExtension, params};
use crate::core::entry::{Date, Entry, VoiceNote};

#[derive(Debug, Clone, Default)]
pub struct ImportStats {
    pub added: usize,
    pub skipped_duplicates: usize,
}

/// Abstract storage backend trait for journal entries and voice notes.
pub trait JournalStorage: Send + Sync {
    fn load_all(&self) -> Result<Vec<Entry>, String>;
    fn create_entry(&self, title: String, date: Date, content: String) -> Result<Entry, String>;
    fn update_entry(&self, id: u64, title: String, date: Date, content: String) -> Result<Date, String>;
    fn delete_entry(&self, id: u64) -> Result<Vec<String>, String>;
    fn import_entries(&self, entries: Vec<Entry>) -> Result<ImportStats, String>;
    fn add_voice_note(
        &self,
        entry_id: u64,
        filename: String,
        duration_secs: u32,
        created_at: Date,
        transcript: Option<String>,
    ) -> Result<VoiceNote, String>;
    fn update_voice_transcript(&self, voice_id: u64, transcript: String) -> Result<(), String>;
    fn delete_voice_note(&self, voice_id: u64) -> Result<Option<String>, String>;
}

// Legacy bitcode structs solely for one-time migration from journal.bin
#[derive(Decode, Encode)]
struct LegacyDate {
    year: u16,
    month: u16,
    day: u16,
    hour: u16,
    minute: u16,
}

#[derive(Decode, Encode)]
struct LegacyEntry {
    id: u64,
    title: String,
    date: LegacyDate,
    content: String,
}

#[derive(Decode, Encode)]
struct LegacyJournal {
    entries: Vec<LegacyEntry>,
    next_id: u64,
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

pub fn audio_dir() -> PathBuf {
    let dir = app_data_dir().join("audio");
    let _ = fs::create_dir_all(&dir);
    dir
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
            fs::create_dir_all(parent).map_err(|e| format!("Failed to create data directory: {e}"))?;
        }
        let conn = Connection::open(&path)
            .map_err(|e| format!("Failed to open SQLite database: {e}"))?;
        let storage = Self {
            conn: Arc::new(Mutex::new(conn)),
            db_path: path.to_string_lossy().into_owned(),
        };
        storage.init_schema()?;
        storage.migrate_legacy_bin_if_needed();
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
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute_batch(
            "PRAGMA foreign_keys = ON;
             PRAGMA journal_mode = WAL;
             CREATE TABLE IF NOT EXISTS entries (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 title TEXT NOT NULL DEFAULT '',
                 date TEXT NOT NULL,
                 updated_at TEXT,
                 content TEXT NOT NULL DEFAULT ''
             );
             CREATE TABLE IF NOT EXISTS voice_notes (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 entry_id INTEGER NOT NULL,
                 filename TEXT NOT NULL,
                 duration_secs INTEGER NOT NULL DEFAULT 0,
                 created_at TEXT NOT NULL,
                 transcript TEXT,
                 FOREIGN KEY (entry_id) REFERENCES entries(id) ON DELETE CASCADE
             );
             CREATE INDEX IF NOT EXISTS idx_entries_date ON entries(date DESC);
             CREATE INDEX IF NOT EXISTS idx_voice_notes_entry ON voice_notes(entry_id);
             PRAGMA user_version = 1;",
        )
        .map_err(|e| format!("Failed to initialize SQLite schema: {e}"))?;
        Ok(())
    }

    fn migrate_legacy_bin_if_needed(&self) {
        let legacy_path = app_data_dir().join("journal.bin");
        if !legacy_path.exists() {
            return;
        }
        let existing_count: i64 = {
            let Ok(conn) = self.conn.lock() else { return };
            conn.query_row("SELECT COUNT(*) FROM entries", [], |r| r.get(0))
                .unwrap_or(1)
        };
        if existing_count > 0 {
            return;
        }
        if let Ok(bytes) = fs::read(&legacy_path) {
            if let Ok(legacy) = bitcode::decode::<LegacyJournal>(&bytes) {
                let converted: Vec<Entry> = legacy
                    .entries
                    .into_iter()
                    .map(|e| Entry {
                        id: 0,
                        title: e.title,
                        date: Date::new(
                            e.date.year,
                            e.date.month,
                            e.date.day,
                            e.date.hour,
                            e.date.minute,
                        ),
                        updated_at: None,
                        content: e.content,
                        voice_notes: Vec::new(),
                    })
                    .collect();
                if self.import_entries(converted).is_ok() {
                    let backup_path = app_data_dir().join("journal.bin.migrated");
                    let _ = fs::rename(&legacy_path, &backup_path);
                }
            }
        }
    }
}

impl JournalStorage for SqliteStorage {
    fn load_all(&self) -> Result<Vec<Entry>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;

        let mut voice_stmt = conn
            .prepare(
                "SELECT id, entry_id, filename, duration_secs, created_at, transcript
                 FROM voice_notes ORDER BY id ASC",
            )
            .map_err(|e| e.to_string())?;

        let voices: Vec<VoiceNote> = voice_stmt
            .query_map([], |row| {
                let created_str: String = row.get(4)?;
                Ok(VoiceNote {
                    id: row.get::<_, i64>(0)? as u64,
                    entry_id: row.get::<_, i64>(1)? as u64,
                    filename: row.get(2)?,
                    duration_secs: row.get::<_, i64>(3)? as u32,
                    created_at: Date::from_iso(&created_str).unwrap_or_else(Date::now),
                    transcript: row.get(5)?,
                })
            })
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
            .collect();

        let mut stmt = conn
            .prepare("SELECT id, title, date, updated_at, content FROM entries ORDER BY date DESC, id DESC")
            .map_err(|e| e.to_string())?;

        let entries: Vec<Entry> = stmt
            .query_map([], |row| {
                let id = row.get::<_, i64>(0)? as u64;
                let date_str: String = row.get(2)?;
                let updated_str: Option<String> = row.get(3)?;
                let entry_voices = voices
                    .iter()
                    .filter(|v| v.entry_id == id)
                    .cloned()
                    .collect();

                Ok(Entry {
                    id,
                    title: row.get(1)?,
                    date: Date::from_iso(&date_str).unwrap_or_else(Date::now),
                    updated_at: updated_str.and_then(|s| Date::from_iso(&s)),
                    content: row.get(4)?,
                    voice_notes: entry_voices,
                })
            })
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
            .collect();

        Ok(entries)
    }

    fn create_entry(&self, title: String, date: Date, content: String) -> Result<Entry, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let date_str = date.get_date();
        conn.execute(
            "INSERT INTO entries (title, date, updated_at, content) VALUES (?1, ?2, NULL, ?3)",
            params![title, date_str, content],
        )
        .map_err(|e| format!("Failed to create entry: {e}"))?;

        let id = conn.last_insert_rowid() as u64;
        Ok(Entry {
            id,
            title,
            date,
            updated_at: None,
            content,
            voice_notes: Vec::new(),
        })
    }

    fn update_entry(&self, id: u64, title: String, date: Date, content: String) -> Result<Date, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let now = Date::now();
        conn.execute(
            "UPDATE entries SET title = ?1, date = ?2, updated_at = ?3, content = ?4 WHERE id = ?5",
            params![title, date.get_date(), now.get_date(), content, id as i64],
        )
        .map_err(|e| format!("Failed to update entry: {e}"))?;
        Ok(now)
    }

    fn delete_entry(&self, id: u64) -> Result<Vec<String>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT filename FROM voice_notes WHERE entry_id = ?1")
            .map_err(|e| e.to_string())?;
        let filenames: Vec<String> = stmt
            .query_map(params![id as i64], |r| r.get(0))
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
            .collect();

        conn.execute("DELETE FROM entries WHERE id = ?1", params![id as i64])
            .map_err(|e| format!("Failed to delete entry: {e}"))?;

        Ok(filenames)
    }

    fn import_entries(&self, entries: Vec<Entry>) -> Result<ImportStats, String> {
        let mut conn = self.conn.lock().map_err(|e| e.to_string())?;
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        let mut stats = ImportStats::default();

        for entry in entries {
            let date_str = entry.date.get_date();
            let exists: Option<i64> = tx
                .query_row(
                    "SELECT id FROM entries WHERE date = ?1 AND content = ?2 LIMIT 1",
                    params![date_str, entry.content],
                    |r| r.get(0),
                )
                .optional()
                .map_err(|e| e.to_string())?;

            if exists.is_some() {
                stats.skipped_duplicates += 1;
                continue;
            }

            tx.execute(
                "INSERT INTO entries (title, date, updated_at, content) VALUES (?1, ?2, ?3, ?4)",
                params![
                    entry.title,
                    date_str,
                    entry.updated_at.map(|d| d.get_date()),
                    entry.content
                ],
            )
            .map_err(|e| e.to_string())?;
            stats.added += 1;
        }

        tx.commit().map_err(|e| e.to_string())?;
        Ok(stats)
    }

    fn add_voice_note(
        &self,
        entry_id: u64,
        filename: String,
        duration_secs: u32,
        created_at: Date,
        transcript: Option<String>,
    ) -> Result<VoiceNote, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT INTO voice_notes (entry_id, filename, duration_secs, created_at, transcript)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                entry_id as i64,
                filename,
                duration_secs as i64,
                created_at.get_date(),
                transcript
            ],
        )
        .map_err(|e| format!("Failed to save voice note: {e}"))?;

        let id = conn.last_insert_rowid() as u64;
        Ok(VoiceNote {
            id,
            entry_id,
            filename,
            duration_secs,
            created_at,
            transcript,
        })
    }

    fn update_voice_transcript(&self, voice_id: u64, transcript: String) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE voice_notes SET transcript = ?1 WHERE id = ?2",
            params![transcript, voice_id as i64],
        )
        .map_err(|e| format!("Failed to update transcript: {e}"))?;
        Ok(())
    }

    fn delete_voice_note(&self, voice_id: u64) -> Result<Option<String>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let filename: Option<String> = conn
            .query_row(
                "SELECT filename FROM voice_notes WHERE id = ?1",
                params![voice_id as i64],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;

        conn.execute("DELETE FROM voice_notes WHERE id = ?1", params![voice_id as i64])
            .map_err(|e| format!("Failed to delete voice note: {e}"))?;

        Ok(filename)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sqlite_crud_and_voice_cascade() {
        let storage = SqliteStorage::in_memory().unwrap();
        let date = Date::new(2026, 3, 15, 14, 20);
        let created = storage
            .create_entry("".to_string(), date, "Перший запис".to_string())
            .unwrap();
        assert_eq!(created.id, 1);

        let vn = storage
            .add_voice_note(created.id, "test.wav".to_string(), 12, date, None)
            .unwrap();
        storage
            .update_voice_transcript(vn.id, "Привіт світ".to_string())
            .unwrap();

        let all = storage.load_all().unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].voice_notes.len(), 1);
        assert_eq!(all[0].voice_notes[0].transcript.as_deref(), Some("Привіт світ"));

        let removed_files = storage.delete_entry(created.id).unwrap();
        assert_eq!(removed_files, vec!["test.wav".to_string()]);
        assert!(storage.load_all().unwrap().is_empty());
    }

    #[test]
    fn test_import_deduplication() {
        let storage = SqliteStorage::in_memory().unwrap();
        let entry = Entry {
            id: 99,
            title: String::new(),
            date: Date::new(2026, 3, 1, 20, 25),
            updated_at: None,
            content: "Унікальний текст".to_string(),
            voice_notes: Vec::new(),
        };
        let stats1 = storage.import_entries(vec![entry.clone()]).unwrap();
        assert_eq!(stats1.added, 1);
        assert_eq!(stats1.skipped_duplicates, 0);

        let stats2 = storage.import_entries(vec![entry]).unwrap();
        assert_eq!(stats2.added, 0);
        assert_eq!(stats2.skipped_duplicates, 1);
    }
}
