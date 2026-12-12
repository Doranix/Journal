//! Deterministic LWW sync merge, peer registry persistence, and conflict-copy preservation.
//!
//! Key invariants:
//! - Content-wiped tombstones (`deleted_at IS NOT NULL`, empty title/content) prevent deleted
//!   entries from resurrecting ("zombies") on offline peers without retaining deleted private text.
//! - True concurrent offline edits (both active, both modified strictly after `peer_last_synced`,
//!   and differing text) preserve the losing text as a `[Conflict — <source>]` copy tagged `conflict`.

use std::cmp::Ordering;

use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use crate::entry::{Date, merge_tags, normalize_notebook, tags_from_storage, tags_to_storage};
use crate::storage::{SyncApplyStats, SyncPeer, SyncRecord};

pub(crate) fn has_paired_peers_conn(conn: &Connection) -> Result<bool, String> {
    let exists: i64 = conn
        .query_row("SELECT EXISTS(SELECT 1 FROM sync_peers LIMIT 1)", [], |r| {
            r.get(0)
        })
        .map_err(|e| format!("Failed to check sync_peers: {e}"))?;
    Ok(exists != 0)
}

pub(crate) fn list_peers(conn: &Connection) -> Result<Vec<SyncPeer>, String> {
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

pub(crate) fn upsert_peer(conn: &Connection, peer: &SyncPeer) -> Result<(), String> {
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

pub(crate) fn remove_peer(conn: &Connection, peer_id: Uuid) -> Result<(), String> {
    conn.execute(
        "DELETE FROM sync_peers WHERE peer_id = ?1",
        params![peer_id.to_string()],
    )
    .map_err(|e| format!("Failed to remove sync peer: {e}"))?;
    Ok(())
}

pub(crate) fn touch_peer_sync(
    conn: &Connection,
    peer_id: Uuid,
    synced_at: Date,
    endpoint: Option<&str>,
) -> Result<(), String> {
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

pub(crate) fn export_sync_records_since(
    conn: &Connection,
    since: Option<Date>,
) -> Result<Vec<SyncRecord>, String> {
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

pub(crate) fn apply_sync_records_for_peer(
    conn: &mut Connection,
    incoming: Vec<SyncRecord>,
    peer_name: &str,
    peer_last_synced: Option<Date>,
) -> Result<SyncApplyStats, String> {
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
