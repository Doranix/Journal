//! SQLite schema initialization, v1→v4 migrations, FTS5 triggers, and daily rolling backups.
//!
//! Why migrations are strictly linear (v1→v2→v3→v4): every older user database upgrades
//! deterministically inside a transaction, and `ensure_notebook_column` self-heals early v4
//! databases without requiring a schema version bump.

use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use crate::entry::{Date, merge_tags, tags_to_storage};

pub const CURRENT_SCHEMA_VERSION: i64 = 4;
const MAX_ROLLING_BACKUPS: usize = 7;

pub(crate) fn init_schema(conn: &mut Connection) -> Result<(), String> {
    conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;")
        .map_err(|e| format!("Failed to configure SQLite pragmas: {e}"))?;

    let user_version: i64 = conn
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap_or(0);

    if user_version == 1 {
        migrate_v1_to_v2(conn)?;
        migrate_v2_to_v3(conn)?;
        migrate_v3_to_v4(conn)?;
        ensure_device_id(conn)?;
        return Ok(());
    }
    if user_version == 2 {
        migrate_v2_to_v3(conn)?;
        migrate_v3_to_v4(conn)?;
        ensure_device_id(conn)?;
        return Ok(());
    }
    if user_version == 3 {
        migrate_v3_to_v4(conn)?;
        ensure_device_id(conn)?;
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

        install_fts5(conn)?;
        conn.execute_batch("PRAGMA user_version = 4;")
            .map_err(|e| format!("Failed to set user_version 4: {e}"))?;
    } else {
        ensure_notebook_column(conn)?;
    }

    ensure_device_id(conn)?;
    Ok(())
}

pub(crate) fn ensure_device_id(conn: &Connection) -> Result<Uuid, String> {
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

fn ensure_notebook_column(conn: &Connection) -> Result<(), String> {
    if !table_has_column(conn, "entries", "notebook")? {
        conn.execute_batch(
            "ALTER TABLE entries ADD COLUMN notebook TEXT NOT NULL DEFAULT '';
             CREATE INDEX IF NOT EXISTS idx_entries_notebook ON entries(notebook, is_pinned DESC, date DESC);",
        )
        .map_err(|e| format!("Failed to add notebook column: {e}"))?;
    }
    Ok(())
}

/// Installs the FTS5 virtual table and sync triggers.
/// Why triggers filter `NEW.deleted_at IS NULL`: tombstones must never leak into search results.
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

fn migrate_v1_to_v2(conn: &mut Connection) -> Result<(), String> {
    let old_rows: Vec<(String, String, Option<String>, String)> = {
        let mut stmt = conn
            .prepare("SELECT title, date, updated_at, content FROM entries ORDER BY date ASC, id ASC")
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
        .map_err(|e| format!("Failed to commit v1->v2 migration: {e}"))
}

fn migrate_v2_to_v3(conn: &mut Connection) -> Result<(), String> {
    let has_deleted_at = table_has_column(conn, "entries", "deleted_at")?;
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
        .map_err(|e| format!("Failed to commit v2->v3 migration: {e}"))
}

fn migrate_v3_to_v4(conn: &mut Connection) -> Result<(), String> {
    let has_pinned = table_has_column(conn, "entries", "is_pinned")?;
    let has_tags = table_has_column(conn, "entries", "tags")?;
    let has_notebook = table_has_column(conn, "entries", "notebook")?;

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

    install_fts5(&tx)?;

    tx.execute_batch(
        "DELETE FROM entries_fts;
         INSERT INTO entries_fts(entry_id, title, content, tags, date)
         SELECT id, title, content, tags, date FROM entries WHERE deleted_at IS NULL;
         PRAGMA user_version = 4;",
    )
    .map_err(|e| format!("Failed to populate FTS5 index: {e}"))?;

    tx.commit()
        .map_err(|e| format!("Failed to commit v3->v4 migration: {e}"))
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
pub(crate) fn create_rolling_backup_if_needed(
    conn: &Connection,
    db_path: &str,
) -> Result<Option<PathBuf>, String> {
    if db_path == ":memory:" {
        return Ok(None);
    }
    let db = Path::new(db_path);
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

    conn.execute(
        "VACUUM INTO ?1",
        params![tmp_snapshot.to_string_lossy().as_ref()],
    )
    .map_err(|e| format!("SQLite rolling backup failed: {e}"))?;

    fs::rename(&tmp_snapshot, &snapshot_path)
        .map_err(|e| format!("Failed to finalize rolling backup: {e}"))?;

    prune_old_backups(&backups_dir, MAX_ROLLING_BACKUPS);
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
