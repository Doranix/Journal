//! UniFFI bridge exposing `journal-core` to Kotlin/Android.
//!
//! Why `JournalFfiError::Failed { reason }` instead of `{ message }`:
//! UniFFI generates a Kotlin `Exception` subclass, where a field named `message` collides
//! with `Throwable.message` and fails Kotlin compilation.

use std::fmt;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use journal_core::data::{
    export_to_json, export_to_markdown, parse_json_export, parse_markdown_export,
};
use journal_core::entry::{Date, Entry};
use journal_core::i18n::Language;
use journal_core::importers::{import_auto_from_bytes, suggested_export_filename};
use journal_core::markdown::{MdFormat, apply_markdown_wrap_utf16, format_entry_for_clipboard};
use journal_core::pdf::export_entries_to_pdf;
use journal_core::storage::{JournalStorage, SqliteStorage, SyncPeer};
use journal_core::sync::{
    SyncServerEvent, SyncServerHandle, pair_with_uri, sync_all_reachable_peers, sync_with_peer,
};
use journal_core::updater::{
    DEFAULT_MANIFEST_URL, ReleaseAsset, UpdateCheckResult, UpdateTarget, check_for_update,
    download_and_verify_asset,
};
use uuid::Uuid;

uniffi::setup_scaffolding!();

#[derive(Debug, uniffi::Error)]
pub enum JournalFfiError {
    Failed { reason: String },
}

impl fmt::Display for JournalFfiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JournalFfiError::Failed { reason } => f.write_str(reason),
        }
    }
}

impl std::error::Error for JournalFfiError {}

impl From<String> for JournalFfiError {
    fn from(reason: String) -> Self {
        Self::Failed { reason }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiEntry {
    pub id: String,
    pub title: String,
    pub date_iso: String,
    pub date_human: String,
    pub date_ymd: String,
    pub time_hms: String,
    pub updated_at_iso: Option<String>,
    pub content: String,
    pub is_pinned: bool,
    pub tags: Vec<String>,
    pub notebook: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiTagCount {
    pub tag: String,
    pub count: u32,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiNotebookCount {
    pub name: String,
    pub count: u32,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiPeer {
    pub peer_id: String,
    pub device_name: String,
    pub last_endpoint: Option<String>,
    pub paired_at_iso: String,
    pub last_synced_human: Option<String>,
    pub last_synced_time: Option<String>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiSyncReport {
    pub peer_name: String,
    pub local_added: u32,
    pub local_updated: u32,
    pub local_deleted: u32,
    pub local_conflicts: u32,
    pub remote_added: u32,
    pub remote_updated: u32,
    pub remote_deleted: u32,
    pub remote_conflicts: u32,
    pub synced_at_time: String,
    pub synced_at_human: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiImportStats {
    pub added: u32,
    pub skipped_duplicates: u32,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiImportPreview {
    pub total: u32,
    pub new_count: u32,
    pub duplicate_count: u32,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiMarkdownWrapResult {
    pub text: String,
    pub sel_start: u32,
    pub sel_end: u32,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiUpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub release_url: String,
    pub notes: String,
    pub apk_filename: Option<String>,
    pub apk_url: Option<String>,
    pub apk_sha256: Option<String>,
    pub apk_size: u64,
}

fn parse_lang(code: &str) -> Language {
    match code.trim().to_ascii_lowercase().as_str() {
        "en" => Language::En,
        "pl" => Language::Pl,
        "ru" => Language::Ru,
        "kk" => Language::Kk,
        _ => Language::Uk,
    }
}

fn parse_md_format(code: &str) -> MdFormat {
    match code.trim().to_ascii_lowercase().as_str() {
        "h1" => MdFormat::H1,
        "h2" => MdFormat::H2,
        "bold" | "b" => MdFormat::Bold,
        "italic" | "i" => MdFormat::Italic,
        "quote" | ">" => MdFormat::Quote,
        "code" => MdFormat::Code,
        "bullet" => MdFormat::Bullet,
        "checkbox" | "todo" => MdFormat::Checkbox,
        "rule" | "hr" => MdFormat::Rule,
        _ => MdFormat::Bold,
    }
}

fn format_hhmm(d: Date) -> String {
    format!("{:02}:{:02}", d.hour(), d.minute())
}

fn to_ffi_entry(entry: &Entry, lang: Language) -> FfiEntry {
    FfiEntry {
        id: entry.id.to_string(),
        title: entry.title.clone(),
        date_iso: entry.date.to_iso8601(),
        date_human: entry.date.format_human(lang),
        date_ymd: entry.date.date_input_value(),
        time_hms: entry.date.time_input_value(),
        updated_at_iso: entry.updated_at.map(|d| d.to_iso8601()),
        content: entry.content.clone(),
        is_pinned: entry.is_pinned,
        tags: entry.tags.clone(),
        notebook: entry.notebook.clone(),
    }
}

fn to_ffi_peer(peer: &SyncPeer, lang: Language) -> FfiPeer {
    FfiPeer {
        peer_id: peer.peer_id.to_string(),
        device_name: peer.device_name.clone(),
        last_endpoint: peer.last_endpoint.clone(),
        paired_at_iso: peer.paired_at.to_iso8601(),
        last_synced_human: peer.last_synced_at.map(|d| d.format_human(lang)),
        last_synced_time: peer.last_synced_at.map(format_hhmm),
    }
}

fn parse_uuids(ids: &[String]) -> Result<Vec<Uuid>, JournalFfiError> {
    ids.iter()
        .map(|s| Uuid::parse_str(s).map_err(|e| JournalFfiError::from(format!("Invalid UUID: {e}"))))
        .collect()
}

#[derive(uniffi::Object)]
pub struct JournalCore {
    storage: SqliteStorage,
    runtime: tokio::runtime::Runtime,
    foreground_server: Mutex<Option<SyncServerHandle>>,
}

impl JournalCore {
    fn resolve_export_subset(
        &self,
        ids: Option<Vec<String>>,
        notebook_filter: Option<String>,
        tag_filter: Option<String>,
    ) -> Result<Vec<Entry>, JournalFfiError> {
        if let Some(id_list) = ids {
            let wanted = parse_uuids(&id_list)?;
            let all = self.storage.load_all()?;
            return Ok(all.into_iter().filter(|e| wanted.contains(&e.id)).collect());
        }
        if notebook_filter.is_some() || tag_filter.is_some() {
            let hits = self
                .storage
                .search_entries("", tag_filter.as_deref(), notebook_filter.as_deref())?;
            return Ok(hits.into_iter().map(|h| h.entry).collect());
        }
        Ok(self.storage.load_all()?)
    }
}

#[uniffi::export]
impl JournalCore {
    #[uniffi::constructor]
    pub fn open(db_path: String) -> Result<Arc<Self>, JournalFfiError> {
        let storage = SqliteStorage::open_at(db_path)?;
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .map_err(|e| JournalFfiError::Failed {
                reason: format!("Failed to initialize Tokio runtime: {e}"),
            })?;
        Ok(Arc::new(Self {
            storage,
            runtime,
            foreground_server: Mutex::new(None),
        }))
    }

    pub fn core_version(&self) -> String {
        env!("CARGO_PKG_VERSION").to_string()
    }

    pub fn now_iso8601(&self) -> String {
        Date::now().to_iso8601()
    }

    pub fn list_entries(&self, lang_code: String) -> Result<Vec<FfiEntry>, JournalFfiError> {
        let lang = parse_lang(&lang_code);
        let entries = self.storage.load_all()?;
        Ok(entries.iter().map(|e| to_ffi_entry(e, lang)).collect())
    }

    pub fn search_entries(
        &self,
        query: String,
        tag_filter: Option<String>,
        notebook_filter: Option<String>,
        lang_code: String,
    ) -> Result<Vec<FfiEntry>, JournalFfiError> {
        let lang = parse_lang(&lang_code);
        let hits = self.storage.search_entries(
            &query,
            tag_filter.as_deref(),
            notebook_filter.as_deref(),
        )?;
        Ok(hits
            .iter()
            .map(|h| to_ffi_entry(&h.entry, lang))
            .collect())
    }

    pub fn all_tags(&self) -> Result<Vec<FfiTagCount>, JournalFfiError> {
        let tags = self.storage.all_tags()?;
        Ok(tags
            .into_iter()
            .map(|(tag, count)| FfiTagCount {
                tag,
                count: count as u32,
            })
            .collect())
    }

    pub fn all_notebooks(&self) -> Result<Vec<FfiNotebookCount>, JournalFfiError> {
        let notebooks = self.storage.all_notebooks()?;
        Ok(notebooks
            .into_iter()
            .map(|(name, count)| FfiNotebookCount {
                name,
                count: count as u32,
            })
            .collect())
    }

    pub fn set_entry_pinned(&self, id: String, pinned: bool) -> Result<(), JournalFfiError> {
        let uuid = Uuid::parse_str(&id).map_err(|e| format!("Invalid entry UUID: {e}"))?;
        self.storage.set_entry_pinned(uuid, pinned)?;
        Ok(())
    }

    pub fn set_entry_notebook(&self, id: String, notebook: String) -> Result<(), JournalFfiError> {
        let uuid = Uuid::parse_str(&id).map_err(|e| format!("Invalid entry UUID: {e}"))?;
        self.storage.set_entry_notebook(uuid, &notebook)?;
        Ok(())
    }

    pub fn create_entry(
        &self,
        title: String,
        content: String,
        date_iso: Option<String>,
        notebook: Option<String>,
        lang_code: String,
    ) -> Result<FfiEntry, JournalFfiError> {
        let lang = parse_lang(&lang_code);
        let date = match date_iso {
            Some(ref raw) if !raw.trim().is_empty() => Date::parse_flexible(raw)
                .ok_or_else(|| format!("Invalid ISO-8601 date: {raw}"))?,
            _ => Date::now(),
        };
        let nb = notebook.unwrap_or_default();
        let created = self
            .storage
            .create_entry_in_notebook(title, date, content, &nb)?;
        Ok(to_ffi_entry(&created, lang))
    }

    pub fn update_entry(
        &self,
        id: String,
        title: String,
        date_iso: String,
        content: String,
        notebook: Option<String>,
    ) -> Result<(), JournalFfiError> {
        let uuid = Uuid::parse_str(&id).map_err(|e| format!("Invalid entry UUID: {e}"))?;
        let date = Date::parse_flexible(&date_iso)
            .ok_or_else(|| format!("Invalid ISO-8601 date: {date_iso}"))?;
        if let Some(nb) = notebook {
            self.storage
                .update_entry_with_notebook(uuid, title, date, content, &nb)?;
        } else {
            self.storage.update_entry(uuid, title, date, content)?;
        }
        Ok(())
    }

    pub fn delete_entry(&self, id: String) -> Result<(), JournalFfiError> {
        let uuid = Uuid::parse_str(&id).map_err(|e| format!("Invalid entry UUID: {e}"))?;
        self.storage.delete_entry(uuid)?;
        Ok(())
    }

    // --- v4: Markdown wrapping, clipboard & batch actions ---

    pub fn apply_markdown_wrap(
        &self,
        text: String,
        sel_start: u32,
        sel_end: u32,
        format_code: String,
    ) -> FfiMarkdownWrapResult {
        let res = apply_markdown_wrap_utf16(
            &text,
            sel_start as usize,
            sel_end as usize,
            parse_md_format(&format_code),
        );
        FfiMarkdownWrapResult {
            text: res.text,
            sel_start: res.sel_start as u32,
            sel_end: res.sel_end as u32,
        }
    }

    pub fn format_entry_clipboard(
        &self,
        id: String,
        lang_code: String,
    ) -> Result<String, JournalFfiError> {
        let uuid = Uuid::parse_str(&id).map_err(|e| format!("Invalid entry UUID: {e}"))?;
        let lang = parse_lang(&lang_code);
        let entry = self
            .storage
            .load_all()?
            .into_iter()
            .find(|e| e.id == uuid)
            .ok_or_else(|| "Entry not found".to_string())?;
        Ok(format_entry_for_clipboard(&entry, lang))
    }

    pub fn batch_delete_entries(&self, ids: Vec<String>) -> Result<u32, JournalFfiError> {
        let uuids = parse_uuids(&ids)?;
        Ok(self.storage.batch_delete_entries(&uuids)? as u32)
    }

    pub fn batch_set_notebook(
        &self,
        ids: Vec<String>,
        notebook: String,
    ) -> Result<u32, JournalFfiError> {
        let uuids = parse_uuids(&ids)?;
        Ok(self.storage.batch_set_notebook(&uuids, &notebook)? as u32)
    }

    pub fn batch_set_pinned(
        &self,
        ids: Vec<String>,
        pinned: bool,
    ) -> Result<u32, JournalFfiError> {
        let uuids = parse_uuids(&ids)?;
        Ok(self.storage.batch_set_pinned(&uuids, pinned)? as u32)
    }

    // --- Export & Import (scoped + preview) ---

    pub fn suggested_export_filename(&self, scope_label: String, ext: String) -> String {
        suggested_export_filename(&scope_label, &ext)
    }

    pub fn export_json(&self) -> Result<String, JournalFfiError> {
        let entries = self.storage.load_all()?;
        Ok(export_to_json(&entries)?)
    }

    pub fn export_markdown(&self) -> Result<String, JournalFfiError> {
        let entries = self.storage.load_all()?;
        Ok(export_to_markdown(&entries))
    }

    pub fn export_entries_json(
        &self,
        ids: Option<Vec<String>>,
        notebook_filter: Option<String>,
        tag_filter: Option<String>,
    ) -> Result<String, JournalFfiError> {
        let entries = self.resolve_export_subset(ids, notebook_filter, tag_filter)?;
        Ok(export_to_json(&entries)?)
    }

    pub fn export_entries_markdown(
        &self,
        ids: Option<Vec<String>>,
        notebook_filter: Option<String>,
        tag_filter: Option<String>,
    ) -> Result<String, JournalFfiError> {
        let entries = self.resolve_export_subset(ids, notebook_filter, tag_filter)?;
        Ok(export_to_markdown(&entries))
    }

    #[allow(clippy::too_many_arguments)]
    pub fn export_entries_pdf_bytes(
        &self,
        title: String,
        lang_code: String,
        ids: Option<Vec<String>>,
        notebook_filter: Option<String>,
        tag_filter: Option<String>,
        font_regular: Vec<u8>,
        font_bold: Vec<u8>,
        font_italic: Vec<u8>,
        font_bold_italic: Vec<u8>,
    ) -> Result<Vec<u8>, JournalFfiError> {
        let lang = parse_lang(&lang_code);
        let entries = self.resolve_export_subset(ids, notebook_filter, tag_filter)?;
        let bytes = export_entries_to_pdf(
            &entries,
            &title,
            lang,
            &font_regular,
            &font_bold,
            &font_italic,
            &font_bold_italic,
        )?;
        Ok(bytes)
    }

    pub fn export_pdf_bytes(
        &self,
        title: String,
        lang_code: String,
        font_regular: Vec<u8>,
        font_bold: Vec<u8>,
        font_italic: Vec<u8>,
        font_bold_italic: Vec<u8>,
    ) -> Result<Vec<u8>, JournalFfiError> {
        self.export_entries_pdf_bytes(
            title,
            lang_code,
            None,
            None,
            None,
            font_regular,
            font_bold,
            font_italic,
            font_bold_italic,
        )
    }

    pub fn import_json(&self, json_str: String) -> Result<FfiImportStats, JournalFfiError> {
        let parsed = parse_json_export(&json_str)?;
        let stats = self.storage.import_entries(parsed)?;
        Ok(FfiImportStats {
            added: stats.added as u32,
            skipped_duplicates: stats.skipped_duplicates as u32,
        })
    }

    pub fn import_markdown(&self, md_str: String) -> Result<FfiImportStats, JournalFfiError> {
        let parsed = parse_markdown_export(&md_str)?;
        let stats = self.storage.import_entries(parsed)?;
        Ok(FfiImportStats {
            added: stats.added as u32,
            skipped_duplicates: stats.skipped_duplicates as u32,
        })
    }

    pub fn preview_import_bytes(
        &self,
        filename: String,
        bytes: Vec<u8>,
    ) -> Result<FfiImportPreview, JournalFfiError> {
        let parsed = import_auto_from_bytes(&filename, &bytes)?;
        let prev = self.storage.preview_import(&parsed)?;
        Ok(FfiImportPreview {
            total: prev.total as u32,
            new_count: prev.new_count as u32,
            duplicate_count: prev.duplicate_count as u32,
        })
    }

    pub fn import_auto_bytes(
        &self,
        filename: String,
        bytes: Vec<u8>,
    ) -> Result<FfiImportStats, JournalFfiError> {
        self.import_auto_bytes_with_options(filename, bytes, None, None)
    }

    pub fn import_auto_bytes_with_options(
        &self,
        filename: String,
        bytes: Vec<u8>,
        target_notebook: Option<String>,
        extra_tag: Option<String>,
    ) -> Result<FfiImportStats, JournalFfiError> {
        let parsed = import_auto_from_bytes(&filename, &bytes)?;
        let stats = self.storage.import_entries_with_options(
            parsed,
            target_notebook.as_deref(),
            extra_tag.as_deref(),
        )?;
        Ok(FfiImportStats {
            added: stats.added as u32,
            skipped_duplicates: stats.skipped_duplicates as u32,
        })
    }

    // --- LAN Sync (manual, silent auto-sync, and foreground listener) ---

    pub fn has_paired_peers(&self) -> Result<bool, JournalFfiError> {
        Ok(self.storage.has_paired_peers()?)
    }

    pub fn list_peers(&self, lang_code: String) -> Result<Vec<FfiPeer>, JournalFfiError> {
        let lang = parse_lang(&lang_code);
        let peers = self.storage.list_peers()?;
        Ok(peers.iter().map(|p| to_ffi_peer(p, lang)).collect())
    }

    pub fn pair_with_qr(
        &self,
        device_name: String,
        qr_uri: String,
        lang_code: String,
    ) -> Result<FfiPeer, JournalFfiError> {
        let lang = parse_lang(&lang_code);
        let storage = self.storage.clone();
        let peer = self
            .runtime
            .block_on(async move { pair_with_uri(&storage, &device_name, &qr_uri).await })?;
        Ok(to_ffi_peer(&peer, lang))
    }

    pub fn sync_peer(
        &self,
        peer_id: String,
        lang_code: String,
    ) -> Result<FfiSyncReport, JournalFfiError> {
        let lang = parse_lang(&lang_code);
        let uuid = Uuid::parse_str(&peer_id).map_err(|e| format!("Invalid peer UUID: {e}"))?;
        let peer = self
            .storage
            .list_peers()?
            .into_iter()
            .find(|p| p.peer_id == uuid)
            .ok_or_else(|| "Paired device not found".to_string())?;
        let storage = self.storage.clone();
        let report = self
            .runtime
            .block_on(async move { sync_with_peer(&storage, &peer).await })?;
        Ok(FfiSyncReport {
            peer_name: report.peer_name,
            local_added: report.local_applied.added as u32,
            local_updated: report.local_applied.updated as u32,
            local_deleted: report.local_applied.deleted as u32,
            local_conflicts: report.local_applied.conflicts as u32,
            remote_added: report.remote_applied.added as u32,
            remote_updated: report.remote_applied.updated as u32,
            remote_deleted: report.remote_applied.deleted as u32,
            remote_conflicts: report.remote_applied.conflicts as u32,
            synced_at_time: format_hhmm(report.synced_at),
            synced_at_human: report.synced_at.format_human(lang),
        })
    }

    /// Fast silent auto-sync against every reachable paired peer (2.5s timeout; offline peers skipped).
    pub fn sync_all_peers_silent(&self, lang_code: String) -> Vec<FfiSyncReport> {
        let lang = parse_lang(&lang_code);
        let storage = self.storage.clone();
        let reports = self.runtime.block_on(async move {
            sync_all_reachable_peers(&storage, Duration::from_millis(2500)).await
        });
        reports
            .into_iter()
            .map(|r| FfiSyncReport {
                peer_name: r.peer_name,
                local_added: r.local_applied.added as u32,
                local_updated: r.local_applied.updated as u32,
                local_deleted: r.local_applied.deleted as u32,
                local_conflicts: r.local_applied.conflicts as u32,
                remote_added: r.remote_applied.added as u32,
                remote_updated: r.remote_applied.updated as u32,
                remote_deleted: r.remote_applied.deleted as u32,
                remote_conflicts: r.remote_applied.conflicts as u32,
                synced_at_time: format_hhmm(r.synced_at),
                synced_at_human: r.synced_at.format_human(lang),
            })
            .collect()
    }

    /// Starts a lightweight LAN sync listener while Android is in foreground so Desktop can
    /// push edits live to the open phone app.
    pub fn start_foreground_sync_server(
        &self,
        device_name: String,
    ) -> Result<String, JournalFfiError> {
        if !self.storage.has_paired_peers()? {
            return Ok(String::new());
        }
        let mut guard = self
            .foreground_server
            .lock()
            .map_err(|e| format!("Sync server lock error: {e}"))?;
        if let Some(ref existing) = *guard {
            return Ok(existing.local_endpoint());
        }
        let storage = self.storage.clone();
        let handle = self
            .runtime
            .block_on(async move { SyncServerHandle::start(storage, device_name, None).await })?;
        let ep = handle.local_endpoint();
        *guard = Some(handle);
        Ok(ep)
    }

    pub fn stop_foreground_sync_server(&self) {
        if let Ok(mut guard) = self.foreground_server.lock() {
            if let Some(srv) = guard.take() {
                srv.stop();
            }
        }
    }

    pub fn drain_sync_server_events(&self, lang_code: String) -> Vec<FfiSyncReport> {
        let lang = parse_lang(&lang_code);
        let Ok(guard) = self.foreground_server.lock() else {
            return Vec::new();
        };
        let Some(ref srv) = *guard else {
            return Vec::new();
        };
        srv.drain_events()
            .into_iter()
            .filter_map(|ev| match ev {
                SyncServerEvent::Synced {
                    peer_name,
                    stats,
                    synced_at,
                } => Some(FfiSyncReport {
                    peer_name,
                    local_added: stats.added as u32,
                    local_updated: stats.updated as u32,
                    local_deleted: stats.deleted as u32,
                    local_conflicts: stats.conflicts as u32,
                    remote_added: 0,
                    remote_updated: 0,
                    remote_deleted: 0,
                    remote_conflicts: 0,
                    synced_at_time: format_hhmm(synced_at),
                    synced_at_human: synced_at.format_human(lang),
                }),
                SyncServerEvent::Paired(_) => None,
            })
            .collect()
    }

    pub fn unpair_peer(&self, peer_id: String) -> Result<(), JournalFfiError> {
        let uuid = Uuid::parse_str(&peer_id).map_err(|e| format!("Invalid peer UUID: {e}"))?;
        self.storage.remove_peer(uuid)?;
        Ok(())
    }

    pub fn check_for_update(
        &self,
        current_version: String,
    ) -> Result<Option<FfiUpdateInfo>, JournalFfiError> {
        let res = self.runtime.block_on(async move {
            check_for_update(
                &current_version,
                DEFAULT_MANIFEST_URL,
                &UpdateTarget::AndroidArm64,
            )
            .await
        })?;

        match res {
            UpdateCheckResult::UpToDate { .. } => Ok(None),
            UpdateCheckResult::UpdateAvailable(upd) => {
                let (apk_filename, apk_url, apk_sha256, apk_size) = match upd.asset {
                    Some(a) => (Some(a.filename), Some(a.url), Some(a.sha256), a.size),
                    None => (None, None, None, 0),
                };
                Ok(Some(FfiUpdateInfo {
                    current_version: upd.current_version,
                    latest_version: upd.latest_version,
                    release_url: upd.release_url,
                    notes: upd.notes,
                    apk_filename,
                    apk_url,
                    apk_sha256,
                    apk_size,
                }))
            }
        }
    }

    pub fn download_verified_apk(
        &self,
        current_version: String,
        filename: String,
        url: String,
        sha256: String,
        size: u64,
        dest_dir: String,
    ) -> Result<String, JournalFfiError> {
        let asset = ReleaseAsset {
            filename,
            url,
            sha256,
            size,
        };
        let dest = PathBuf::from(dest_dir);
        let path = self.runtime.block_on(async move {
            download_and_verify_asset(&current_version, &asset, &dest, |_, _| {}).await
        })?;
        Ok(path.to_string_lossy().into_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ffi_v4_crud_wrap_batch_preview_and_scoped_export() {
        let tmp_dir = std::env::temp_dir().join(format!("journal_ffi_v4_{}", Uuid::now_v7()));
        let tmp_db = tmp_dir.join("journal.db");
        let core = JournalCore::open(tmp_db.to_string_lossy().into_owned()).unwrap();

        let created = core
            .create_entry(
                "Android Test".to_string(),
                "Hello from UniFFI #mobile".to_string(),
                None,
                Some("Work".to_string()),
                "uk".to_string(),
            )
            .unwrap();
        assert_eq!(created.notebook, "Work");
        assert_eq!(core.all_notebooks().unwrap().len(), 1);

        // Markdown wrap & toggle
        let wrapped = core.apply_markdown_wrap("Hello world".into(), 6, 11, "bold".into());
        assert_eq!(wrapped.text, "Hello **world**");
        let toggled =
            core.apply_markdown_wrap(wrapped.text, wrapped.sel_start, wrapped.sel_end, "bold".into());
        assert_eq!(toggled.text, "Hello world");

        // Clipboard format
        let clip = core
            .format_entry_clipboard(created.id.clone(), "uk".into())
            .unwrap();
        assert!(clip.contains("Android Test") && clip.contains("Work"));

        // Scoped export + dry-run preview
        let json = core
            .export_entries_json(None, Some("Work".into()), None)
            .unwrap();
        let preview = core
            .preview_import_bytes("backup.json".into(), json.clone().into_bytes())
            .unwrap();
        assert_eq!(preview.duplicate_count, 1);
        assert_eq!(preview.new_count, 0);

        // Batch ops
        assert_eq!(core.batch_set_pinned(vec![created.id.clone()], true).unwrap(), 1);
        assert_eq!(core.batch_delete_entries(vec![created.id]).unwrap(), 1);
        assert!(core.list_entries("uk".into()).unwrap().is_empty());

        let stats = core
            .import_auto_bytes_with_options(
                "backup.json".into(),
                json.into_bytes(),
                Some("Imported".into()),
                Some("restored".into()),
            )
            .unwrap();
        assert_eq!(stats.added, 1);
        assert_eq!(
            core.search_entries("".into(), Some("restored".into()), Some("Imported".into()), "uk".into())
                .unwrap()
                .len(),
            1
        );

        let _ = std::fs::remove_dir_all(&tmp_dir);
    }
}
