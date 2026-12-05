use std::cmp::Ordering;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::entry::{Date, Entry};

pub const CURRENT_SCHEMA_VERSION: i64 = 3;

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
}

impl SyncApplyStats {
    pub fn total_changes(&self) -> usize {
        self.added + self.updated + self.deleted
    }
}

/// Wire-ready entry representation for LAN delta sync, including tombstones.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncRecord {
    pub id: Uuid,
    pub title: String,
    pub date: Date,
    pub updated_at: Date,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deleted_at: Option<Date>,
    pub content: String,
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
            Self::ensure_device_id(&conn)?;
            return Ok(());
        }

        if user_version == 2 {
            Self::migrate_v2_to_v3(&mut conn)?;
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
                     content TEXT NOT NULL DEFAULT ''
                 );
                 CREATE INDEX IF NOT EXISTS idx_entries_date ON entries(date DESC);
                 CREATE INDEX IF NOT EXISTS idx_entries_updated ON entries(updated_at DESC);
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
            .map_err(|e| format!("Failed to initialize SQLite v3 schema: {e}"))?;
        }

        Self::ensure_device_id(&conn)?;
        Ok(())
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

    /// Migrates an existing v1 SQLite database (INTEGER id + YYYY-MM-DD HH:MM + voice_notes)
    /// to v2 (UUIDv7 TEXT id + ISO-8601 timestamps, dropping voice_notes).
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

    /// Migrates v2 SQLite schema to v3 (adds `deleted_at` tombstones, `sync_meta`, `sync_peers`).
    fn migrate_v2_to_v3(conn: &mut Connection) -> Result<(), String> {
        let has_deleted_at: bool = {
            let mut stmt = conn
                .prepare("PRAGMA table_info(entries)")
                .map_err(|e| format!("Failed to inspect entries table: {e}"))?;
            let cols: Vec<String> = stmt
                .query_map([], |row| row.get(1))
                .map_err(|e| format!("Failed to query table_info: {e}"))?
                .filter_map(Result::ok)
                .collect();
            cols.iter().any(|c| c == "deleted_at")
        };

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

    /// Returns this device's persistent UUIDv7 identifier.
    pub fn device_id(&self) -> Result<Uuid, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        Self::ensure_device_id(&conn)
    }

    /// Returns true once at least one peer has been paired.
    /// Before pairing, Journal runs 100% standalone with zero sync listeners or tombstone bloat.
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
            .prepare("SELECT id, title, date, updated_at, deleted_at, content FROM entries")
            .map_err(|e| format!("Failed to prepare sync export query: {e}"))?;

        let mut records: Vec<SyncRecord> = stmt
            .query_map([], |row| {
                let id_str: String = row.get(0)?;
                let date_str: String = row.get(2)?;
                let updated_str: Option<String> = row.get(3)?;
                let deleted_str: Option<String> = row.get(4)?;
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

    /// Merges incoming sync records using deterministic Last-Write-Wins (LWW) with
    /// content-wiped tombstones to prevent zombie resurrections.
    pub fn apply_sync_records(&self, incoming: Vec<SyncRecord>) -> Result<SyncApplyStats, String> {
        let mut conn = self.conn.lock().map_err(|e| e.to_string())?;
        let tx = conn
            .transaction()
            .map_err(|e| format!("Failed to start sync merge transaction: {e}"))?;
        let mut stats = SyncApplyStats::default();

        for inc in incoming {
            let id_str = inc.id.to_string();
            let inc_ts = inc.effective_timestamp();

            let local_opt: Option<SyncRecord> = tx
                .query_row(
                    "SELECT id, title, date, updated_at, deleted_at, content FROM entries WHERE id = ?1",
                    params![id_str],
                    |row| {
                        let date_str: String = row.get(2)?;
                        let updated_str: Option<String> = row.get(3)?;
                        let deleted_str: Option<String> = row.get(4)?;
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
                        })
                    },
                )
                .optional()
                .map_err(|e| format!("Failed to read local record during sync: {e}"))?;

            match local_opt {
                None => {
                    if inc.is_tombstone() {
                        tx.execute(
                            "INSERT INTO entries (id, title, date, updated_at, deleted_at, content)
                             VALUES (?1, '', ?2, ?3, ?4, '')",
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
                            "INSERT INTO entries (id, title, date, updated_at, deleted_at, content)
                             VALUES (?1, ?2, ?3, ?4, NULL, ?5)",
                            params![
                                id_str,
                                inc.title,
                                inc.date.to_iso8601(),
                                inc_ts.to_iso8601(),
                                inc.content
                            ],
                        )
                        .map_err(|e| format!("Failed to insert synced entry: {e}"))?;
                        stats.added += 1;
                    }
                }
                Some(local) => {
                    let local_ts = local.effective_timestamp();
                    let incoming_wins = match inc_ts.cmp(&local_ts) {
                        Ordering::Greater => true,
                        Ordering::Less => false,
                        Ordering::Equal => {
                            // Deterministic tie-break: tombstone always beats active at identical timestamp
                            match (local.is_tombstone(), inc.is_tombstone()) {
                                (false, true) => true,
                                (true, _) => false,
                                (false, false) => {
                                    (&inc.content, &inc.title, inc.date)
                                        > (&local.content, &local.title, local.date)
                                }
                            }
                        }
                    };

                    if !incoming_wins {
                        stats.skipped += 1;
                        continue;
                    }

                    if inc.is_tombstone() {
                        tx.execute(
                            "UPDATE entries SET title = '', content = '', updated_at = ?1, deleted_at = ?1 WHERE id = ?2",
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
                            "UPDATE entries SET title = ?1, date = ?2, updated_at = ?3, deleted_at = NULL, content = ?4 WHERE id = ?5",
                            params![
                                inc.title,
                                inc.date.to_iso8601(),
                                inc_ts.to_iso8601(),
                                inc.content,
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

    /// Helper for diagnostics / tests: counts active tombstones currently stored.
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

impl JournalStorage for SqliteStorage {
    fn load_all(&self) -> Result<Vec<Entry>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare(
                "SELECT id, title, date, updated_at, content
                 FROM entries
                 WHERE deleted_at IS NULL
                 ORDER BY date DESC, id DESC",
            )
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
            "INSERT INTO entries (id, title, date, updated_at, deleted_at, content)
             VALUES (?1, ?2, ?3, NULL, NULL, ?4)",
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

    fn update_entry(
        &self,
        id: Uuid,
        title: String,
        date: Date,
        content: String,
    ) -> Result<Date, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let now = Date::now();
        conn.execute(
            "UPDATE entries
             SET title = ?1, date = ?2, updated_at = ?3, deleted_at = NULL, content = ?4
             WHERE id = ?5",
            params![
                title,
                date.to_iso8601(),
                now.to_iso8601(),
                content,
                id.to_string()
            ],
        )
        .map_err(|e| format!("Failed to update entry: {e}"))?;
        Ok(now)
    }

    fn delete_entry(&self, id: Uuid) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        if Self::has_paired_peers_conn(&conn)? {
            // Paired mode: convert into a content-wiped tombstone to prevent zombie entries.
            let now = Date::now().to_iso8601();
            conn.execute(
                "UPDATE entries
                 SET title = '', content = '', updated_at = ?1, deleted_at = ?1
                 WHERE id = ?2 AND deleted_at IS NULL",
                params![now, id.to_string()],
            )
            .map_err(|e| format!("Failed to tombstone entry: {e}"))?;
        } else {
            // Standalone mode (never paired): physical delete, zero tombstone overhead.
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

            // If an entry with this ID was previously tombstoned, explicit backup import restores it
            // with a fresh updated_at so it cleanly propagates if synced later.
            let restored_updated_at = entry
                .updated_at
                .map(|d| d.to_iso8601())
                .unwrap_or_else(|| Date::now().to_iso8601());

            tx.execute(
                "INSERT INTO entries (id, title, date, updated_at, deleted_at, content)
                 VALUES (?1, ?2, ?3, ?4, NULL, ?5)
                 ON CONFLICT(id) DO UPDATE SET
                     title = excluded.title,
                     date = excluded.date,
                     updated_at = ?6,
                     deleted_at = NULL,
                     content = excluded.content",
                params![
                    id_str,
                    entry.title,
                    date_str,
                    entry.updated_at.map(|d| d.to_iso8601()),
                    entry.content,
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
    fn test_sqlite_v3_crud_uuidv7_standalone_hard_delete() {
        let storage = SqliteStorage::in_memory().unwrap();
        assert!(!storage.has_paired_peers().unwrap());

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
            .update_entry(
                created.id,
                "Updated".to_string(),
                date,
                "Edited body".to_string(),
            )
            .unwrap();
        let reloaded = storage.load_all().unwrap();
        assert_eq!(reloaded[0].title, "Updated");
        assert!(reloaded[0].updated_at.is_some());

        // Standalone delete physically deletes row (0 tombstones)
        storage.delete_entry(created.id).unwrap();
        assert!(storage.load_all().unwrap().is_empty());
        assert_eq!(storage.tombstone_count().unwrap(), 0);
    }

    #[test]
    fn test_sqlite_v3_tombstone_delete_when_paired() {
        let storage = SqliteStorage::in_memory().unwrap();
        storage.upsert_peer(&sample_peer("Pixel 9")).unwrap();
        assert!(storage.has_paired_peers().unwrap());

        let date = Date::parse_iso8601("2026-12-05T19:28:00+01:00").unwrap();
        let created = storage
            .create_entry(
                "Secret title".to_string(),
                date,
                "Private content".to_string(),
            )
            .unwrap();

        storage.delete_entry(created.id).unwrap();
        assert!(storage.load_all().unwrap().is_empty());
        assert_eq!(storage.tombstone_count().unwrap(), 1);

        // Exported sync record must be a content-wiped tombstone
        let records = storage.export_sync_records_since(None).unwrap();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].id, created.id);
        assert!(records[0].is_tombstone());
        assert_eq!(records[0].title, "");
        assert_eq!(records[0].content, "");
    }

    #[test]
    fn test_sync_lww_and_no_zombie_deletions() {
        let desktop = SqliteStorage::in_memory().unwrap();
        let phone = SqliteStorage::in_memory().unwrap();
        desktop.upsert_peer(&sample_peer("Phone")).unwrap();
        phone.upsert_peer(&sample_peer("Desktop")).unwrap();

        // 1. Entry created on Desktop at T1 and synced to Phone
        let t1 = Date::parse_iso8601("2026-12-05T10:00:00+01:00").unwrap();
        let entry = desktop
            .create_entry("Morning".to_string(), t1, "Coffee walk".to_string())
            .unwrap();
        let batch1 = desktop.export_sync_records_since(None).unwrap();
        let st1 = phone.apply_sync_records(batch1).unwrap();
        assert_eq!(st1.added, 1);
        assert_eq!(phone.load_all().unwrap().len(), 1);

        // 2. Entry deleted on Desktop at T2 (> T1)
        let t2 = Date::parse_iso8601("2026-12-05T11:00:00+01:00").unwrap();
        let tombstone = SyncRecord {
            id: entry.id,
            title: String::new(),
            date: t1,
            updated_at: t2,
            deleted_at: Some(t2),
            content: String::new(),
        };
        desktop.apply_sync_records(vec![tombstone]).unwrap();
        assert!(desktop.load_all().unwrap().is_empty());

        // 3. Phone tries to push its older copy to Desktop -> Desktop must NOT resurrect zombie!
        let phone_old_records = phone.export_sync_records_since(None).unwrap();
        let st_back = desktop.apply_sync_records(phone_old_records).unwrap();
        assert_eq!(st_back.skipped, 1);
        assert!(desktop.load_all().unwrap().is_empty());

        // 4. Desktop pushes tombstone to Phone -> Phone deletes entry and wipes text
        let desktop_records = desktop.export_sync_records_since(None).unwrap();
        let st_fwd = phone.apply_sync_records(desktop_records).unwrap();
        assert_eq!(st_fwd.deleted, 1);
        assert!(phone.load_all().unwrap().is_empty());
        assert_eq!(phone.tombstone_count().unwrap(), 1);
        let phone_rec = &phone.export_sync_records_since(None).unwrap()[0];
        assert!(phone_rec.content.is_empty());
        assert!(phone_rec.title.is_empty());
    }

    #[test]
    fn test_sync_tiebreak_tombstone_wins_and_newer_edit_beats_older_delete() {
        let storage = SqliteStorage::in_memory().unwrap();
        let id = Uuid::now_v7();
        let t1 = Date::parse_iso8601("2026-12-05T12:00:00+01:00").unwrap();
        let t2 = Date::parse_iso8601("2026-12-05T12:05:00+01:00").unwrap();

        // Active entry at T1
        storage
            .apply_sync_records(vec![SyncRecord {
                id,
                title: "Draft".to_string(),
                date: t1,
                updated_at: t1,
                deleted_at: None,
                content: "Body".to_string(),
            }])
            .unwrap();

        // Tombstone at exact same timestamp T1 -> tombstone wins deterministically
        let tie = storage
            .apply_sync_records(vec![SyncRecord {
                id,
                title: String::new(),
                date: t1,
                updated_at: t1,
                deleted_at: Some(t1),
                content: String::new(),
            }])
            .unwrap();
        assert_eq!(tie.deleted, 1);
        assert!(storage.load_all().unwrap().is_empty());

        // Newer offline edit at T2 (> T1) -> LWW keeps newer edit
        let revive = storage
            .apply_sync_records(vec![SyncRecord {
                id,
                title: "Recovered".to_string(),
                date: t1,
                updated_at: t2,
                deleted_at: None,
                content: "Newer offline thoughts".to_string(),
            }])
            .unwrap();
        assert_eq!(revive.updated, 1);
        let all = storage.load_all().unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].content, "Newer offline thoughts");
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
    fn test_v1_to_v3_migration() {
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
        assert!(!storage.has_paired_peers().unwrap());
        assert_eq!(storage.device_id().unwrap().get_version_num(), 7);
    }

    #[test]
    fn test_v2_to_v3_migration() {
        let conn = Connection::open_in_memory().unwrap();
        let id = Uuid::now_v7();
        conn.execute_batch(
            "CREATE TABLE entries (
                 id TEXT PRIMARY KEY NOT NULL,
                 title TEXT NOT NULL DEFAULT '',
                 date TEXT NOT NULL,
                 updated_at TEXT,
                 content TEXT NOT NULL DEFAULT ''
             );
             PRAGMA user_version = 2;",
        )
        .unwrap();
        conn.execute(
            "INSERT INTO entries (id, title, date, updated_at, content)
             VALUES (?1, 'V2 note', '2026-12-05T19:28:00+01:00', NULL, 'Still intact')",
            params![id.to_string()],
        )
        .unwrap();

        let storage = SqliteStorage {
            conn: Arc::new(Mutex::new(conn)),
            db_path: ":memory:".to_string(),
        };
        storage.init_schema().unwrap();

        let loaded = storage.load_all().unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].id, id);
        assert_eq!(loaded[0].content, "Still intact");
        assert!(!storage.has_paired_peers().unwrap());
    }
}
