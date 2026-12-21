//! Desktop application shell, state container, subscriptions, and top-level view composition.
//!
//! Submodules:
//! - `sidebar`: entry list with 2-line wrapped titles, notebook filter, multi-select batch bar,
//!   and quiet sync status footer.
//! - `update`: event handlers for editing, clipboard, export/import modals, Drag & Drop,
//!   Whisper dictation, auto-updates, and automatic LAN sync (open/save/mDNS).

mod sidebar;
mod update;

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use iced::keyboard;
use iced::widget::{Id, canvas, column, container, markdown, row, stack, text_editor};
use iced::window;
use iced::{Element, Length, Padding, Size, Subscription, Task, Theme};
use uuid::Uuid;

use journal_core::importers::ExportFileFormat;
use journal_core::storage::ImportPreview;
use journal_core::sync::{MdnsPeerWatcher, sync_all_reachable_peers};

use crate::core::audio::RecordingHandle;
use crate::core::configuration::ExConfig;
use crate::core::entry::{Date, Entry};
use crate::core::i18n::{I18n, Language};
use crate::core::journal::Journal;
use crate::core::storage::SyncPeer;
use crate::core::sync::{
    PairingSession, SyncServerHandle, SyncSessionReport, default_device_name,
};
use crate::core::updater::{
    AvailableUpdate, DEFAULT_MANIFEST_URL, UpdateApplyOutcome, UpdateCheckResult,
    check_for_update, detect_desktop_target,
};
use crate::ui::data_modals::{
    ExportModalActions, ExportModalProps, ExportScope, ImportModalActions, ImportModalProps,
    export_modal, import_modal,
};
use crate::ui::design::canvas_bg::AtmosphericBg;
use crate::ui::design::fonts::{self, FONT_LORA_REGULAR, FONT_LORA_SEMIBOLD};
use crate::ui::design::theme::{SystemMode, ThemePalette};
use crate::ui::design::window_frame::{resize_overlay, titlebar_island};
use crate::ui::editor::{EditorActions, EditorStateView, MdFormat, view_editor};
use crate::ui::modals::{
    AboutUpdateProps, ConfirmDialog, ModelOption, PendingAction, SettingsActions,
    SettingsViewProps, SttLangOption, SyncModalActions, SyncModalProps, about_modal,
    app_menu_overlay, confirm_modal, date_picker_overlay, settings_modal, sync_modal,
    toast_banner, update_banner_island,
};

const APP_ICON_PNG: &[u8] = include_bytes!("../../data/assets/Journal_Icon.png");
const SEARCH_INPUT_ID: &str = "journal_search_input";

pub struct AppState {
    pub(super) journal: Journal,
    pub(super) config: ExConfig,
    pub(super) palette: ThemePalette,
    pub(super) bg_cache: canvas::Cache,

    pub(super) selected_id: Option<Uuid>,
    pub(super) search_query: String,
    pub(super) search_id: Id,
    pub(super) selected_tag: Option<String>,
    pub(super) selected_notebook: Option<String>,
    pub(super) cached_notebooks: Vec<(String, usize)>,
    pub(super) cached_tags: Vec<(String, usize)>,
    pub(super) fts_hit_ids: Option<Vec<Uuid>>,

    // Multi-select & batch operations (v4 #9)
    pub(super) selection_mode: bool,
    pub(super) selected_ids: HashSet<Uuid>,
    pub(super) batch_notebook_draft: String,

    pub(super) show_calendar: bool,
    pub(super) cal_year: i32,
    pub(super) cal_month: u32,
    pub(super) selected_day: Option<(i32, u32, u32)>,

    pub(super) is_editing: bool,
    pub(super) is_preview: bool,
    pub(super) is_dirty: bool,
    pub(super) draft_title: String,
    pub(super) draft_date: String,
    pub(super) draft_time: String,
    pub(super) draft_notebook: String,
    pub(super) editor_content: text_editor::Content,
    pub(super) markdown_items: Vec<markdown::Item>,
    pub(super) preview_items: Vec<markdown::Item>,

    pub(super) date_picker_open: bool,
    pub(super) picker_year: i32,
    pub(super) picker_month: u32,
    pub(super) autosave_seq: u64,
    pub(super) autosync_seq: u64,

    pub(super) menu_open: bool,
    pub(super) sync_open: bool,
    pub(super) settings_open: bool,
    pub(super) about_open: bool,
    pub(super) confirm_dialog: Option<ConfirmDialog>,
    pub(super) toast: Option<(String, bool, Instant)>,

    // Unified Export & Import Preview modals (v4 #7, #10, #11, #12)
    pub(super) export_open: bool,
    pub(super) export_scope: ExportScope,
    pub(super) export_format: ExportFileFormat,
    pub(super) export_separate: bool,

    pub(super) import_open: bool,
    pub(super) import_source_label: Option<String>,
    pub(super) import_staged_entries: Vec<Entry>,
    pub(super) import_preview: Option<ImportPreview>,
    pub(super) import_target_notebook: String,
    pub(super) import_extra_tag: String,

    // LAN Sync & automatic mDNS discovery (v4 #1, #2)
    pub(super) sync_peers: Vec<SyncPeer>,
    pub(super) sync_server: Option<Arc<SyncServerHandle>>,
    pub(super) mdns_watcher: Option<MdnsPeerWatcher>,
    pub(super) qr_session: Option<PairingSession>,
    pub(super) qr_secs_left: u64,
    pub(super) manual_pair_uri: String,
    pub(super) sync_busy: bool,
    pub(super) last_sync_time: Option<String>,

    pub(super) recording_handle: Option<RecordingHandle>,
    pub(super) recording_started_at: Option<Instant>,
    pub(super) recording_secs: u32,
    pub(super) dictation_transcribing: bool,

    pub(super) downloading_model: Option<String>,
    pub(super) download_progress_shared: Option<Arc<Mutex<(u64, u64)>>>,
    pub(super) download_progress: Option<(u64, u64)>,

    pub(super) checking_updates: bool,
    pub(super) available_update: Option<AvailableUpdate>,
    pub(super) update_dismissed: bool,
    pub(super) update_downloading: bool,
    pub(super) update_progress_shared: Option<Arc<Mutex<(u64, u64)>>>,
    pub(super) update_progress: Option<(u64, u64)>,
    pub(super) update_status_note: Option<String>,

    pub(super) last_titlebar_click: Option<Instant>,
    pub(super) window_size: Size,
    pub(super) format_bar_reveal: f32,
    pub(super) format_bar_target: f32,
}

#[derive(Debug, Clone)]
pub enum Message {
    Noop,
    CloseOverlays,

    // Window shell & Drag-and-Drop
    TitlebarPressed,
    MinimizeWindow,
    ToggleMaximize,
    DragResize(window::Direction),
    FileDropped(PathBuf),
    RequestCloseApp,
    CloseRequested(window::Id),

    // Navigation & sidebar
    NewEntryClicked,
    SelectEntry(Uuid),
    SearchChanged(String),
    ClearSearch,
    SelectTagFilter(Option<String>),
    SelectTagFromEntry(String),
    SelectNotebookFilter(Option<String>),
    SelectNotebookFromEntry(String),
    ToggleCalendar,
    CalPrevMonth,
    CalNextMonth,
    CalToday,
    CalShowAll,
    CalSelectDay(i32, u32, u32),

    // Multi-select & batch operations (v4 #9)
    ToggleSelectionMode,
    ToggleSelectEntry(Uuid),
    SelectAllFiltered,
    ClearSelection,
    BatchNotebookDraftChanged(String),
    BatchApplyNotebook,
    BatchPinSelected,
    BatchDeleteClicked,
    ConfirmBatchDelete(Vec<Uuid>),

    // Editor
    StartEdit,
    CancelEdit,
    SaveButtonClicked,
    SaveInPlace,
    TogglePreview,
    TogglePinActive,
    CopyActiveEntry,
    DeleteEntryClicked,
    TitleChanged(String),
    TimeChanged(String),
    NotebookChanged(String),
    EditorAction(text_editor::Action),
    ApplyMdFormat(MdFormat),
    LinkClicked(markdown::Uri),
    AutoSaveTick(u64),

    // Date picker dropdown
    ToggleDatePicker,
    PickerPrevMonth,
    PickerNextMonth,
    PickerPickToday,
    PickerSelectDay(i32, u32, u32),

    // Offline Whisper dictation
    ToggleDictation,
    DictationFinished(Result<String, String>),
    InsertTranscript(String),

    // Modals & settings
    ToggleMenu,
    OpenSettings,
    CloseSettings,
    OpenAbout,
    CloseAbout,
    ConfirmCancel,
    ConfirmDelete(Uuid),
    SaveAndProceed(PendingAction),
    DiscardAndProceed(PendingAction),

    SelectTheme(SystemMode),
    SelectLanguage(Language),
    ToggleAutoSave(bool),
    ToggleFormatBarAlwaysVisible(bool),
    CursorMoved(iced::Point),
    CursorLeft,
    WindowResized(Size),
    FormatBarFrame,
    AutoSaveDelayDec,
    AutoSaveDelayInc,
    SelectWhisperModel(ModelOption),
    SelectSttLanguage(SttLangOption),
    DownloadWhisperModel,
    ModelDownloadFinished(Result<PathBuf, String>),

    // Unified Export Modal (v4 #7, #10, #11)
    OpenExportModal(Option<ExportScope>),
    CloseExportModal,
    ExportScopeChanged(ExportScope),
    ExportFormatChanged(ExportFileFormat),
    ExportSeparateChanged(bool),
    SubmitExport,
    ExportFinished(Result<bool, String>),

    // Symmetric Import Preview Modal (v4 #12)
    OpenImportModal,
    CloseImportModal,
    PickImportFiles,
    PickImportFolder,
    ImportStagedResult(Result<Option<(String, Vec<Entry>)>, String>),
    ImportTargetNotebookChanged(String),
    ImportExtraTagChanged(String),
    ConfirmStagedImport,

    // Auto-updates (GitHub latest.json)
    CheckUpdatesManual,
    UpdateCheckFinished {
        manual: bool,
        result: Result<UpdateCheckResult, String>,
    },
    DismissUpdateBanner,
    StartUpdateInstall,
    UpdateInstallFinished(Result<UpdateApplyOutcome, String>),

    // LAN Sync, QR Pairing & Automatic Background Sync (v4 #1, #2)
    OpenSync,
    CloseSync,
    StartQrPairing,
    CloseQrPairing,
    SyncServerStarted {
        open_qr: bool,
        result: Result<Arc<SyncServerHandle>, String>,
    },
    ManualPairUriChanged(String),
    PairManualSubmit,
    PairManualFinished(Result<SyncPeer, String>),
    SyncPeerNow(Uuid),
    SyncPeerFinished(Result<SyncSessionReport, String>),
    AutoSyncTick(u64),
    AutoSyncFinished(Vec<SyncSessionReport>),
    UnpairPeer(Uuid),

    // Subscriptions
    Tick(Instant),
    KeyboardEvent(keyboard::Event),
}

impl AppState {
    fn boot() -> (Self, Task<Message>) {
        let config = ExConfig::load();
        let palette = config.theme.palette();
        let journal = Journal::load_or_fallback();
        let now = Date::now();

        let first_id = journal.entries.first().map(|e| e.id);
        let sync_peers = journal.list_peers().unwrap_or_default();
        let last_sync_time = latest_peer_sync_hhmm(&sync_peers);
        let cached_notebooks = journal.all_notebooks();
        let cached_tags = journal.all_tags();
        let has_peers = !sync_peers.is_empty();
        let storage_for_sync = journal.storage().clone();
        let storage_for_auto = journal.storage().clone();
        let mdns_watcher = if has_peers {
            journal
                .storage()
                .device_id()
                .ok()
                .and_then(MdnsPeerWatcher::start)
        } else {
            None
        };

        let format_bar_reveal = if config.format_bar_always_visible {
            1.0
        } else {
            0.0
        };
        let mut state = Self {
            journal,
            config,
            palette,
            bg_cache: canvas::Cache::new(),
            selected_id: first_id,
            search_query: String::new(),
            search_id: Id::new(SEARCH_INPUT_ID),
            selected_tag: None,
            selected_notebook: None,
            cached_notebooks,
            cached_tags,
            fts_hit_ids: None,
            selection_mode: false,
            selected_ids: HashSet::new(),
            batch_notebook_draft: String::new(),
            show_calendar: false,
            cal_year: now.year(),
            cal_month: now.month(),
            selected_day: None,
            is_editing: false,
            is_preview: false,
            is_dirty: false,
            draft_title: String::new(),
            draft_date: now.date_input_value(),
            draft_time: now.time_input_value(),
            draft_notebook: String::new(),
            editor_content: text_editor::Content::new(),
            markdown_items: Vec::new(),
            preview_items: Vec::new(),
            date_picker_open: false,
            picker_year: now.year(),
            picker_month: now.month(),
            autosave_seq: 0,
            autosync_seq: 0,
            menu_open: false,
            sync_open: false,
            settings_open: false,
            about_open: false,
            confirm_dialog: None,
            toast: None,
            export_open: false,
            export_scope: ExportScope::All,
            export_format: ExportFileFormat::Pdf,
            export_separate: false,
            import_open: false,
            import_source_label: None,
            import_staged_entries: Vec::new(),
            import_preview: None,
            import_target_notebook: String::new(),
            import_extra_tag: String::new(),
            sync_peers,
            sync_server: None,
            mdns_watcher,
            qr_session: None,
            qr_secs_left: 0,
            manual_pair_uri: String::new(),
            sync_busy: false,
            last_sync_time,
            recording_handle: None,
            recording_started_at: None,
            recording_secs: 0,
            dictation_transcribing: false,
            downloading_model: None,
            download_progress_shared: None,
            download_progress: None,
            checking_updates: true,
            available_update: None,
            update_dismissed: false,
            update_downloading: false,
            update_progress_shared: None,
            update_progress: None,
            update_status_note: None,
            last_titlebar_click: None,
            window_size: Size::new(1180.0, 760.0),
            format_bar_reveal,
            format_bar_target: format_bar_reveal,
        };

        if let Some(id) = first_id {
            state.sync_draft_from_entry(id);
        }

        let boot_update_check = Task::perform(
            async move {
                let target = detect_desktop_target();
                check_for_update(env!("CARGO_PKG_VERSION"), DEFAULT_MANIFEST_URL, &target).await
            },
            |result| Message::UpdateCheckFinished {
                manual: false,
                result,
            },
        );

        let boot_sync_task = if has_peers {
            Task::batch([
                Task::perform(
                    async move {
                        SyncServerHandle::start(storage_for_sync, default_device_name(), None)
                            .await
                            .map(Arc::new)
                    },
                    |result| Message::SyncServerStarted {
                        open_qr: false,
                        result,
                    },
                ),
                // Silent auto-sync on startup (2.5s timeout; completely quiet if peer is offline)
                Task::perform(
                    async move {
                        sync_all_reachable_peers(&storage_for_auto, Duration::from_millis(2500))
                            .await
                    },
                    Message::AutoSyncFinished,
                ),
            ])
        } else {
            Task::none()
        };

        (state, Task::batch([boot_update_check, boot_sync_task]))
    }

    fn title(&self) -> String {
        I18n::AppTitle.tr(self.config.language).to_string()
    }

    fn theme(&self) -> Theme {
        self.palette.to_iced_theme()
    }

    fn subscription(&self) -> Subscription<Message> {
        let track_cursor =
            self.is_editing && !self.is_preview && !self.config.format_bar_always_visible;
        let mut subs = vec![
            keyboard::listen().map(Message::KeyboardEvent),
            window::close_requests().map(Message::CloseRequested),
            iced::event::listen_with(|ev, _, _| match ev {
                iced::Event::Window(window::Event::FileDropped(path)) => {
                    Some(Message::FileDropped(path))
                }
                iced::Event::Window(window::Event::Resized(size)) => {
                    Some(Message::WindowResized(size))
                }
                _ => None,
            }),
        ];

        if track_cursor {
            subs.push(iced::event::listen_with(|ev, _, _| match ev {
                iced::Event::Mouse(iced::mouse::Event::CursorMoved { position }) => {
                    Some(Message::CursorMoved(position))
                }
                iced::Event::Mouse(iced::mouse::Event::CursorLeft) => Some(Message::CursorLeft),
                _ => None,
            }));
            if (self.format_bar_reveal - self.format_bar_target).abs() > 0.005 {
                subs.push(window::frames().map(|_| Message::FormatBarFrame));
            }
        }

        if self.recording_handle.is_some()
            || self.downloading_model.is_some()
            || self.update_downloading
            || self.sync_server.is_some()
            || self.mdns_watcher.is_some()
            || self.toast.is_some()
        {
            subs.push(iced::time::every(Duration::from_millis(250)).map(Message::Tick));
        }

        Subscription::batch(subs)
    }

    pub(super) fn active_entry(&self) -> Option<&Entry> {
        let id = self.selected_id?;
        self.journal.entries.iter().find(|e| e.id == id)
    }

    pub(super) fn sync_draft_from_entry(&mut self, entry_id: Uuid) {
        if let Some(entry) = self
            .journal
            .entries
            .iter()
            .find(|e| e.id == entry_id)
            .cloned()
        {
            self.selected_id = Some(entry.id);
            self.draft_title = entry.title.clone();
            self.draft_date = entry.date.date_input_value();
            self.draft_time = entry.date.time_input_value();
            self.draft_notebook = entry.notebook.clone();
            self.picker_year = entry.date.year();
            self.picker_month = entry.date.month();
            self.editor_content = text_editor::Content::with_text(&entry.content);
            self.markdown_items = markdown::parse(&entry.content).collect();
            self.preview_items.clear();
            self.is_dirty = false;
            self.date_picker_open = false;
        }
    }

    pub(super) fn show_toast(&mut self, msg: impl Into<String>, is_error: bool) {
        self.toast = Some((msg.into(), is_error, Instant::now()));
    }

    pub(super) fn refresh_metadata_caches(&mut self) {
        self.cached_notebooks = self.journal.all_notebooks();
        self.cached_tags = self.journal.all_tags();
        if let Some(ref sel) = self.selected_notebook {
            if !sel.is_empty() && !self.cached_notebooks.iter().any(|(n, _)| n == sel) {
                self.selected_notebook = None;
            }
        }
    }

    pub(super) fn refresh_fts_cache(&mut self) {
        if self.search_query.trim().is_empty()
            && self.selected_tag.is_none()
            && self.selected_notebook.is_none()
        {
            self.fts_hit_ids = None;
            return;
        }
        match self.journal.search(
            &self.search_query,
            self.selected_tag.as_deref(),
            self.selected_notebook.as_deref(),
        ) {
            Ok(hits) => {
                self.fts_hit_ids = Some(hits.into_iter().map(|h| h.entry.id).collect());
            }
            Err(_) => {
                self.fts_hit_ids = None;
            }
        }
    }

    pub(super) fn filtered_entries(&self) -> Vec<&Entry> {
        let day_ok = |e: &Entry| match self.selected_day {
            Some((y, m, d)) => e.date.same_calendar_day(y, m, d),
            None => true,
        };

        if let Some(ref ids) = self.fts_hit_ids {
            return ids
                .iter()
                .filter_map(|id| self.journal.entries.iter().find(|e| e.id == *id))
                .filter(|e| day_ok(e))
                .collect();
        }

        let q = self.search_query.trim().to_lowercase();
        let lang = self.config.language;
        self.journal
            .entries
            .iter()
            .filter(|e| {
                if !day_ok(e) {
                    return false;
                }
                if let Some(ref nb) = self.selected_notebook {
                    if &e.notebook != nb {
                        return false;
                    }
                }
                if let Some(ref tag) = self.selected_tag {
                    if !e.tags.iter().any(|t| t == tag) {
                        return false;
                    }
                }
                if q.is_empty() {
                    return true;
                }
                e.title.to_lowercase().contains(&q)
                    || e.content.to_lowercase().contains(&q)
                    || e.date.to_iso8601().to_lowercase().contains(&q)
                    || e.date.format_human(lang).to_lowercase().contains(&q)
            })
            .collect()
    }

    pub(super) fn resolve_export_entries(&self) -> (Vec<Entry>, String) {
        let lang = self.config.language;
        match &self.export_scope {
            ExportScope::All => (self.journal.entries.clone(), String::new()),
            ExportScope::Selected => {
                let list = self
                    .journal
                    .entries
                    .iter()
                    .filter(|e| self.selected_ids.contains(&e.id))
                    .cloned()
                    .collect();
                (list, "selected".to_string())
            }
            ExportScope::Notebook(nb) => {
                let list = self
                    .journal
                    .entries
                    .iter()
                    .filter(|e| &e.notebook == nb)
                    .cloned()
                    .collect();
                let label = if nb.is_empty() {
                    I18n::OptDefaultNotebook.tr(lang).to_string()
                } else {
                    nb.clone()
                };
                (list, label)
            }
            ExportScope::Tag(tag) => {
                let list = self
                    .journal
                    .entries
                    .iter()
                    .filter(|e| e.tags.iter().any(|t| t == tag))
                    .cloned()
                    .collect();
                (list, tag.clone())
            }
        }
    }

    pub(super) fn reload_after_sync(&mut self) {
        self.sync_peers = self.journal.list_peers().unwrap_or_default();
        self.last_sync_time = latest_peer_sync_hhmm(&self.sync_peers);
        if self.journal.reload().is_ok() {
            self.refresh_metadata_caches();
            self.refresh_fts_cache();
            if let Some(sel) = self.selected_id {
                if self.journal.entries.iter().any(|e| e.id == sel) {
                    if !self.is_dirty {
                        self.sync_draft_from_entry(sel);
                    }
                } else {
                    self.selected_id = self.journal.entries.first().map(|e| e.id);
                    if let Some(next_id) = self.selected_id {
                        self.sync_draft_from_entry(next_id);
                    } else {
                        self.is_editing = false;
                        self.is_dirty = false;
                        self.markdown_items.clear();
                    }
                }
            } else if let Some(first_id) = self.journal.entries.first().map(|e| e.id) {
                self.sync_draft_from_entry(first_id);
            }
        }
    }

    pub(super) fn schedule_auto_sync(&mut self) -> Task<Message> {
        if self.sync_peers.is_empty() {
            return Task::none();
        }
        self.autosync_seq = self.autosync_seq.wrapping_add(1);
        let seq = self.autosync_seq;
        Task::perform(
            async move {
                tokio::time::sleep(Duration::from_millis(3200)).await;
                seq
            },
            Message::AutoSyncTick,
        )
    }

    pub(super) fn stop_sync_server_if_standalone(&mut self) {
        if self.qr_session.is_none() && !self.journal.has_paired_peers() {
            if let Some(srv) = self.sync_server.take() {
                srv.stop();
            }
            if let Some(w) = self.mdns_watcher.take() {
                w.stop();
            }
        }
    }

    pub(super) fn persist_config(&mut self) {
        if let Err(e) = self.config.save() {
            self.show_toast(e, true);
        }
    }

    pub(super) fn schedule_autosave(&mut self) -> Task<Message> {
        self.autosave_seq = self.autosave_seq.wrapping_add(1);
        if !self.config.autosave || !self.is_editing {
            return Task::none();
        }
        let seq = self.autosave_seq;
        let secs = self.config.auto_save_sec.max(1);
        Task::perform(
            async move {
                tokio::time::sleep(Duration::from_secs(secs)).await;
                seq
            },
            Message::AutoSaveTick,
        )
    }

    pub(super) fn save_current_draft(&mut self, show_feedback: bool) -> bool {
        let Some(id) = self.selected_id else {
            return false;
        };
        let fallback_date = self
            .journal
            .entries
            .iter()
            .find(|e| e.id == id)
            .map(|e| e.date)
            .unwrap_or_else(Date::now);
        let parsed_date = Date::from_inputs(
            &self.draft_date,
            &self.draft_time,
            Some(fallback_date.offset()),
            fallback_date.second(),
        )
        .unwrap_or(fallback_date);

        let title = self.draft_title.clone();
        let content = self.editor_content.text();
        let notebook = self.draft_notebook.clone();

        match self.journal.update_entry_with_notebook(
            id,
            title,
            parsed_date,
            content.clone(),
            &notebook,
        ) {
            Ok(()) => {
                self.draft_date = parsed_date.date_input_value();
                self.draft_time = parsed_date.time_input_value();
                if let Some(entry) = self.journal.entries.iter().find(|e| e.id == id) {
                    self.draft_notebook = entry.notebook.clone();
                }
                self.markdown_items = markdown::parse(&content).collect();
                if self.is_preview {
                    self.preview_items = markdown::parse(&content).collect();
                }
                self.is_dirty = false;
                self.refresh_metadata_caches();
                self.refresh_fts_cache();
                if show_feedback {
                    self.show_toast(I18n::MsgSaved.tr(self.config.language), false);
                }
                true
            }
            Err(e) => {
                self.show_toast(e, true);
                false
            }
        }
    }

    pub(super) fn perform_new_entry(&mut self) -> Option<Uuid> {
        let now = Date::now();
        let initial_date = if let Some((y, m, d)) = self.selected_day {
            Date::from_ymd_hms_local(y, m, d, now.hour(), now.minute(), now.second()).unwrap_or(now)
        } else {
            now
        };
        let initial_notebook = self.selected_notebook.clone().unwrap_or_default();

        match self.journal.add_entry_in_notebook(
            String::new(),
            String::new(),
            Some(initial_date),
            &initial_notebook,
        ) {
            Ok(id) => {
                self.refresh_metadata_caches();
                self.sync_draft_from_entry(id);
                self.is_editing = true;
                self.is_preview = false;
                self.date_picker_open = false;
                Some(id)
            }
            Err(e) => {
                self.show_toast(e, true);
                None
            }
        }
    }

    pub(super) fn execute_pending(&mut self, pending: PendingAction) -> Task<Message> {
        match pending {
            PendingAction::SelectEntry(id) => {
                self.is_editing = false;
                self.is_preview = false;
                self.sync_draft_from_entry(id);
                Task::none()
            }
            PendingAction::NewEntry => {
                self.perform_new_entry();
                Task::none()
            }
            PendingAction::CloseApp => window::oldest().and_then(window::close),
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let pal = &self.palette;
        let lang = self.config.language;

        let titlebar = titlebar_island(
            pal,
            I18n::AppTitle.tr(lang),
            FONT_LORA_SEMIBOLD,
            self.menu_open,
            Message::ToggleMenu,
            Message::TitlebarPressed,
            Message::MinimizeWindow,
            Message::ToggleMaximize,
            Message::RequestCloseApp,
        );

        let sidebar = self.view_sidebar(pal, lang);
        let workspace = self.view_workspace(pal, lang);

        let mut main_col = column![titlebar]
            .spacing(10)
            .width(Length::Fill)
            .height(Length::Fill);

        if let Some(ref upd) = self.available_update {
            if !self.update_dismissed || self.update_downloading {
                main_col = main_col.push(update_banner_island(
                    pal,
                    lang,
                    upd,
                    self.update_downloading,
                    self.update_progress,
                    Message::StartUpdateInstall,
                    Message::DismissUpdateBanner,
                ));
            }
        }

        main_col = main_col.push(
            row![sidebar, workspace]
                .spacing(10)
                .width(Length::Fill)
                .height(Length::Fill),
        );

        let shell = container(main_col)
            .padding(10)
            .width(Length::Fill)
            .height(Length::Fill);

        let bg = canvas(AtmosphericBg {
            mode: self.config.theme,
            cache: &self.bg_cache,
        })
        .width(Length::Fill)
        .height(Length::Fill);

        let mut layers: Vec<Element<'_, Message>> = vec![bg.into(), shell.into()];

        if self.date_picker_open && self.is_editing {
            let selected_date = parse_ymd(&self.draft_date).unwrap_or_else(|| {
                let d = Date::now();
                (d.year(), d.month(), d.day())
            });
            layers.push(date_picker_overlay(
                pal,
                lang,
                self.picker_year,
                self.picker_month,
                selected_date,
                Message::PickerPrevMonth,
                Message::PickerNextMonth,
                Message::PickerSelectDay,
                Message::PickerPickToday,
                Message::CloseOverlays,
                Message::Noop,
            ));
        }

        if self.menu_open {
            layers.push(app_menu_overlay(
                pal,
                self.config.theme,
                lang,
                Message::CloseOverlays,
                Message::Noop,
                Message::SelectTheme,
                Message::OpenImportModal,
                Message::OpenExportModal(None),
                Message::OpenSync,
                Message::OpenSettings,
                Message::OpenAbout,
            ));
        }

        if self.export_open {
            let (resolved, _) = self.resolve_export_entries();
            layers.push(export_modal(
                ExportModalProps {
                    pal,
                    lang,
                    total_count: self.journal.entries.len(),
                    selected_count: self.selected_ids.len(),
                    notebooks: &self.cached_notebooks,
                    tags: &self.cached_tags,
                    active_scope: &self.export_scope,
                    active_format: self.export_format,
                    separate_files: self.export_separate,
                    resolved_count: resolved.len(),
                },
                ExportModalActions {
                    on_close: Message::CloseExportModal,
                    on_noop: Message::Noop,
                    on_select_scope: Message::ExportScopeChanged,
                    on_select_format: Message::ExportFormatChanged,
                    on_select_separate: Message::ExportSeparateChanged,
                    on_submit: Message::SubmitExport,
                },
            ));
        }

        if self.import_open {
            layers.push(import_modal(
                ImportModalProps {
                    pal,
                    lang,
                    source_label: self.import_source_label.as_deref(),
                    preview: self.import_preview.as_ref(),
                    target_notebook: &self.import_target_notebook,
                    extra_tag: &self.import_extra_tag,
                    existing_notebooks: &self.cached_notebooks,
                },
                ImportModalActions {
                    on_close: Message::CloseImportModal,
                    on_noop: Message::Noop,
                    on_pick_files: Message::PickImportFiles,
                    on_pick_folder: Message::PickImportFolder,
                    on_target_notebook_change: Message::ImportTargetNotebookChanged,
                    on_extra_tag_change: Message::ImportExtraTagChanged,
                    on_confirm: Message::ConfirmStagedImport,
                },
            ));
        }

        if self.sync_open {
            layers.push(sync_modal(
                SyncModalProps {
                    pal,
                    lang,
                    peers: &self.sync_peers,
                    server_endpoint: self.sync_server.as_ref().map(|s| s.local_endpoint()),
                    qr_svg: self.qr_session.as_ref().map(|s| s.qr_svg.as_str()),
                    qr_uri: self.qr_session.as_ref().map(|s| s.uri.as_str()),
                    qr_secs_left: self.qr_secs_left,
                    manual_uri: &self.manual_pair_uri,
                    busy: self.sync_busy,
                },
                SyncModalActions {
                    on_close: Message::CloseSync,
                    on_noop: Message::Noop,
                    on_show_qr: Message::StartQrPairing,
                    on_close_qr: Message::CloseQrPairing,
                    on_sync_peer: Message::SyncPeerNow,
                    on_unpair_peer: Message::UnpairPeer,
                    on_manual_uri_change: Message::ManualPairUriChanged,
                    on_pair_manual: Message::PairManualSubmit,
                },
            ));
        }

        if self.settings_open {
            layers.push(settings_modal(
                SettingsViewProps {
                    pal,
                    mode: self.config.theme,
                    lang,
                    auto_save: self.config.autosave,
                    auto_save_delay_secs: self.config.auto_save_sec,
                    format_bar_always_visible: self.config.format_bar_always_visible,
                    stt_model: &self.config.whisper_model,
                    stt_language: &self.config.stt_language,
                    downloading_model: self.downloading_model.as_deref(),
                    download_progress: self.download_progress,
                    db_path: &self.journal.db_path,
                    config_path: &self.config.config_path,
                },
                SettingsActions {
                    on_close: Message::CloseSettings,
                    on_noop: Message::Noop,
                    on_select_mode: Message::SelectTheme,
                    on_select_language: Message::SelectLanguage,
                    on_toggle_autosave: Message::ToggleAutoSave,
                    on_toggle_format_bar_always_visible: Message::ToggleFormatBarAlwaysVisible,
                    on_delay_dec: Message::AutoSaveDelayDec,
                    on_delay_inc: Message::AutoSaveDelayInc,
                    on_select_model: Message::SelectWhisperModel,
                    on_download_model: Message::DownloadWhisperModel,
                    on_select_stt_lang: Message::SelectSttLanguage,
                },
            ));
        }

        if self.about_open {
            layers.push(about_modal(
                pal,
                lang,
                AboutUpdateProps {
                    checking: self.checking_updates,
                    available: self.available_update.as_ref(),
                    downloading: self.update_downloading,
                    status_note: self.update_status_note.as_deref(),
                },
                Message::CheckUpdatesManual,
                Message::StartUpdateInstall,
                Message::CloseAbout,
                Message::Noop,
            ));
        }

        if let Some(ref dlg) = self.confirm_dialog {
            layers.push(confirm_modal(
                pal,
                lang,
                dlg,
                Message::ConfirmCancel,
                Message::Noop,
                Message::ConfirmDelete,
                Message::ConfirmBatchDelete,
                Message::SaveAndProceed,
                Message::DiscardAndProceed,
            ));
        }

        if let Some((ref msg, is_err, _)) = self.toast {
            layers.push(toast_banner(pal, msg, is_err));
        }

        layers.push(resize_overlay(Message::DragResize));

        stack(layers)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn view_workspace<'a>(&'a self, pal: &'a ThemePalette, lang: Language) -> Element<'a, Message> {
        let pal_ws = pal.clone();
        let editor_el = view_editor(
            EditorStateView {
                entry: self.active_entry(),
                is_editing: self.is_editing,
                is_preview: self.is_preview,
                is_dirty: self.is_dirty,
                date_picker_open: self.date_picker_open,
                draft_title: &self.draft_title,
                draft_date: &self.draft_date,
                draft_time: &self.draft_time,
                draft_notebook: &self.draft_notebook,
                available_notebooks: &self.cached_notebooks,
                editor_content: &self.editor_content,
                markdown_items: &self.markdown_items,
                preview_items: &self.preview_items,
                lang,
                pal,
                recording_dictation: self.recording_handle.is_some(),
                recording_secs: self.recording_secs,
                dictation_transcribing: self.dictation_transcribing,
                format_bar_reveal: if self.config.format_bar_always_visible {
                    1.0
                } else {
                    self.format_bar_reveal
                },
            },
            EditorActions {
                on_new_entry: Message::NewEntryClicked,
                on_edit: Message::StartEdit,
                on_save: Message::SaveButtonClicked,
                on_cancel_edit: Message::CancelEdit,
                on_toggle_preview: Message::TogglePreview,
                on_toggle_pin: Message::TogglePinActive,
                on_copy_entry: Message::CopyActiveEntry,
                on_delete_entry: Message::DeleteEntryClicked,
                on_toggle_date_picker: Message::ToggleDatePicker,
                on_toggle_dictation: Message::ToggleDictation,
                on_title_change: Message::TitleChanged,
                on_time_change: Message::TimeChanged,
                on_notebook_change: Message::NotebookChanged,
                on_editor_action: Message::EditorAction,
                on_md_format: Message::ApplyMdFormat,
                on_link_click: Message::LinkClicked,
                on_select_tag: Message::SelectTagFromEntry,
                on_select_notebook: Message::SelectNotebookFromEntry,
            },
        );

        container(editor_el)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding::from([14, 18]))
            .style(move |_| pal_ws.island_style())
            .into()
    }
}

pub(super) fn latest_peer_sync_hhmm(peers: &[SyncPeer]) -> Option<String> {
    peers
        .iter()
        .filter_map(|p| p.last_synced_at)
        .max()
        .map(|d| format!("{:02}:{:02}", d.hour(), d.minute()))
}

pub(super) fn parse_ymd(s: &str) -> Option<(i32, u32, u32)> {
    let mut parts = s.split('-');
    let y = parts.next()?.parse::<i32>().ok()?;
    let m = parts.next()?.parse::<u32>().ok()?;
    let d = parts.next()?.parse::<u32>().ok()?;
    Some((y, m, d))
}

pub(super) fn preview_snippet(content: &str, max_chars: usize) -> String {
    let cleaned = content
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
        .replace(['#', '*', '`', '>'], "");
    truncate_chars(&cleaned, max_chars)
}

pub(super) fn truncate_chars(s: &str, max_chars: usize) -> String {
    let trimmed = s.trim();
    if trimmed.chars().count() <= max_chars {
        trimmed.to_string()
    } else {
        let mut out: String = trimmed.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

fn load_window_icon() -> Option<iced::window::Icon> {
    let img = image::load_from_memory(APP_ICON_PNG).ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    iced::window::icon::from_rgba(img.into_raw(), w, h).ok()
}

pub(super) fn open_external_url(url: &str) {
    let trimmed = url.trim();
    if !(trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
        return;
    }
    #[cfg(target_os = "linux")]
    let _ = std::process::Command::new("xdg-open").arg(trimmed).spawn();
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("cmd")
        .args(["/C", "start", "", trimmed])
        .spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(trimmed).spawn();
}

pub fn run() -> iced::Result {
    let mut builder = iced::application(AppState::boot, AppState::update, AppState::view)
        .title(AppState::title)
        .theme(AppState::theme)
        .subscription(AppState::subscription)
        .default_font(FONT_LORA_REGULAR)
        .window(window::Settings {
            size: Size::new(1180.0, 760.0),
            min_size: Some(Size::new(900.0, 600.0)),
            position: window::Position::Centered,
            resizable: true,
            decorations: false,
            transparent: false,
            icon: load_window_icon(),
            ..window::Settings::default()
        })
        .exit_on_close_request(false);

    for bytes in fonts::all_font_bytes() {
        builder = builder.font(bytes);
    }

    builder.run()
}
