use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use iced::border::Radius;
use iced::keyboard::{self, Modifiers, key::Named};
use iced::widget::{
    Id, Space, button, canvas, column, container, markdown, row, rule, scrollable, stack, text,
    text_editor, text_input,
};
use iced::window;
use iced::{
    Alignment, Background, Border, Color, Element, Length, Padding, Shadow, Size, Subscription,
    Task, Theme,
};
use uuid::Uuid;

use crate::core::audio::RecordingHandle;
use crate::core::configuration::ExConfig;
use crate::core::data::DataManager;
use crate::core::entry::{Date, Entry};
use crate::core::i18n::{I18n, Language};
use crate::core::journal::Journal;
use crate::core::stt::{download_model, is_model_downloaded, model_path, transcribe_samples};
use crate::core::storage::{SyncPeer, updates_dir};
use crate::core::sync::{
    DEFAULT_PAIRING_TTL_SECS, PairingSession, SyncServerEvent, SyncServerHandle,
    SyncSessionReport, default_device_name, pair_with_uri, sync_with_peer,
};
use crate::core::updater::{
    AvailableUpdate, DEFAULT_MANIFEST_URL, UpdateApplyOutcome, UpdateCheckResult,
    apply_desktop_update, check_for_update, detect_desktop_target, download_and_verify_asset,
};
use crate::ui::calendar::{calendar_island, next_month, prev_month};
use crate::ui::design::canvas_bg::AtmosphericBg;
use crate::ui::design::fonts::{self, FONT_LORA_REGULAR, FONT_LORA_SEMIBOLD};
use crate::ui::design::icons;
use crate::ui::design::reticle::reticle;
use crate::ui::design::theme::{SystemMode, ThemePalette};
use crate::ui::design::window_frame::{resize_overlay, titlebar_island};
use crate::ui::editor::{
    EditorActions, EditorStateView, MdFormat, apply_md_format, view_editor,
};
use crate::ui::modals::{
    AboutUpdateProps, ConfirmDialog, ModelOption, PendingAction, SettingsActions,
    SettingsViewProps, SttLangOption, SyncModalActions, SyncModalProps, about_modal,
    app_menu_overlay, confirm_modal, date_picker_overlay, settings_modal, sync_modal,
    toast_banner, update_banner_island,
};

const APP_ICON_PNG: &[u8] = include_bytes!("../data/assets/Journal_Icon.png");
const SEARCH_INPUT_ID: &str = "journal_search_input";

pub struct AppState {
    journal: Journal,
    config: ExConfig,
    palette: ThemePalette,
    bg_cache: canvas::Cache,

    selected_id: Option<Uuid>,
    search_query: String,
    search_id: Id,
    selected_tag: Option<String>,
    selected_notebook: Option<String>,
    cached_notebooks: Vec<String>,
    fts_hit_ids: Option<Vec<Uuid>>,

    show_calendar: bool,
    cal_year: i32,
    cal_month: u32,
    selected_day: Option<(i32, u32, u32)>,

    is_editing: bool,
    is_preview: bool,
    is_dirty: bool,
    draft_title: String,
    draft_date: String,
    draft_time: String,
    draft_notebook: String,
    editor_content: text_editor::Content,
    markdown_items: Vec<markdown::Item>,
    preview_items: Vec<markdown::Item>,

    date_picker_open: bool,
    picker_year: i32,
    picker_month: u32,
    autosave_seq: u64,

    menu_open: bool,
    sync_open: bool,
    settings_open: bool,
    about_open: bool,
    confirm_dialog: Option<ConfirmDialog>,
    toast: Option<(String, bool, Instant)>,

    sync_peers: Vec<SyncPeer>,
    sync_server: Option<Arc<SyncServerHandle>>,
    qr_session: Option<PairingSession>,
    qr_secs_left: u64,
    manual_pair_uri: String,
    sync_busy: bool,

    recording_handle: Option<RecordingHandle>,
    recording_started_at: Option<Instant>,
    recording_secs: u32,
    dictation_transcribing: bool,

    downloading_model: Option<String>,
    download_progress_shared: Option<Arc<Mutex<(u64, u64)>>>,
    download_progress: Option<(u64, u64)>,

    checking_updates: bool,
    available_update: Option<AvailableUpdate>,
    update_dismissed: bool,
    update_downloading: bool,
    update_progress_shared: Option<Arc<Mutex<(u64, u64)>>>,
    update_progress: Option<(u64, u64)>,
    update_status_note: Option<String>,

    last_titlebar_click: Option<Instant>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Noop,
    CloseOverlays,

    // Window shell
    TitlebarPressed,
    MinimizeWindow,
    ToggleMaximize,
    DragResize(window::Direction),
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

    // Editor (Mode A)
    StartEdit,
    CancelEdit,
    SaveButtonClicked,
    SaveInPlace,
    TogglePreview,
    TogglePinActive,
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
    AutoSaveDelayDec,
    AutoSaveDelayInc,
    SelectWhisperModel(ModelOption),
    SelectSttLanguage(SttLangOption),
    DownloadWhisperModel,
    ModelDownloadFinished(Result<PathBuf, String>),

    // Data import/export
    ImportData,
    ImportFolderData,
    ImportFinished(Result<Option<Vec<Entry>>, String>),
    ExportData,
    ExportFolderData,
    ExportFinished(Result<bool, String>),

    // Auto-updates (GitHub latest.json)
    CheckUpdatesManual,
    UpdateCheckFinished {
        manual: bool,
        result: Result<UpdateCheckResult, String>,
    },
    DismissUpdateBanner,
    StartUpdateInstall,
    UpdateInstallFinished(Result<UpdateApplyOutcome, String>),

    // LAN Sync & QR Pairing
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
        let cached_notebooks: Vec<String> = journal
            .all_notebooks()
            .into_iter()
            .map(|(n, _)| n)
            .collect();
        let has_peers = !sync_peers.is_empty();
        let storage_for_sync = journal.storage().clone();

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
            fts_hit_ids: None,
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
            menu_open: false,
            sync_open: false,
            settings_open: false,
            about_open: false,
            confirm_dialog: None,
            toast: None,
            sync_peers,
            sync_server: None,
            qr_session: None,
            qr_secs_left: 0,
            manual_pair_uri: String::new(),
            sync_busy: false,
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

        // Standalone-first: only start background LAN sync listener once at least 1 peer is paired.
        let boot_sync_task = if has_peers {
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
            )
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
        let mut subs = vec![
            keyboard::listen().map(Message::KeyboardEvent),
            window::close_requests().map(Message::CloseRequested),
        ];

        if self.recording_handle.is_some()
            || self.downloading_model.is_some()
            || self.update_downloading
            || self.sync_server.is_some()
            || self.toast.is_some()
        {
            subs.push(iced::time::every(Duration::from_millis(250)).map(Message::Tick));
        }

        Subscription::batch(subs)
    }

    fn active_entry(&self) -> Option<&Entry> {
        let id = self.selected_id?;
        self.journal.entries.iter().find(|e| e.id == id)
    }

    fn sync_draft_from_entry(&mut self, entry_id: Uuid) {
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

    fn show_toast(&mut self, msg: impl Into<String>, is_error: bool) {
        self.toast = Some((msg.into(), is_error, Instant::now()));
    }

    fn reload_after_sync(&mut self) {
        self.sync_peers = self.journal.list_peers().unwrap_or_default();
        if self.journal.reload().is_ok() {
            self.refresh_notebook_cache();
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

    fn stop_sync_server_if_standalone(&mut self) {
        if self.qr_session.is_none() && !self.journal.has_paired_peers() {
            if let Some(srv) = self.sync_server.take() {
                srv.stop();
            }
        }
    }

    fn persist_config(&mut self) {
        if let Err(e) = self.config.save() {
            self.show_toast(e, true);
        }
    }

    fn schedule_autosave(&mut self) -> Task<Message> {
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

    fn save_current_draft(&mut self, show_feedback: bool) -> bool {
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
                self.refresh_notebook_cache();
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

    fn perform_new_entry(&mut self) -> Option<Uuid> {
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
                self.refresh_notebook_cache();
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

    fn execute_pending(&mut self, pending: PendingAction) -> Task<Message> {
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

    fn refresh_notebook_cache(&mut self) {
        self.cached_notebooks = self
            .journal
            .all_notebooks()
            .into_iter()
            .map(|(n, _)| n)
            .collect();
        if let Some(ref sel) = self.selected_notebook {
            if !sel.is_empty() && !self.cached_notebooks.iter().any(|n| n == sel) {
                self.selected_notebook = None;
            }
        }
    }

    fn refresh_fts_cache(&mut self) {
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

    fn filtered_entries(&self) -> Vec<&Entry> {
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

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Noop => Task::none(),
            Message::CloseOverlays => {
                self.menu_open = false;
                self.date_picker_open = false;
                Task::none()
            }

            // --- Window shell ---
            Message::TitlebarPressed => {
                let now = Instant::now();
                let is_double = self
                    .last_titlebar_click
                    .is_some_and(|prev| now.duration_since(prev) < Duration::from_millis(360));
                if is_double {
                    self.last_titlebar_click = None;
                    window::oldest().and_then(window::toggle_maximize)
                } else {
                    self.last_titlebar_click = Some(now);
                    window::oldest().and_then(window::drag)
                }
            }
            Message::MinimizeWindow => {
                window::oldest().and_then(|id| window::minimize(id, true))
            }
            Message::ToggleMaximize => window::oldest().and_then(window::toggle_maximize),
            Message::DragResize(dir) => {
                window::oldest().and_then(move |id| window::drag_resize(id, dir))
            }
            Message::RequestCloseApp => {
                if self.is_dirty {
                    self.confirm_dialog =
                        Some(ConfirmDialog::UnsavedChanges(PendingAction::CloseApp));
                    Task::none()
                } else {
                    window::oldest().and_then(window::close)
                }
            }
            Message::CloseRequested(id) => {
                if self.is_dirty {
                    self.confirm_dialog =
                        Some(ConfirmDialog::UnsavedChanges(PendingAction::CloseApp));
                    Task::none()
                } else {
                    window::close(id)
                }
            }

            // --- Sidebar & Navigation ---
            Message::NewEntryClicked => {
                self.menu_open = false;
                if self.is_dirty {
                    self.confirm_dialog =
                        Some(ConfirmDialog::UnsavedChanges(PendingAction::NewEntry));
                    Task::none()
                } else {
                    self.execute_pending(PendingAction::NewEntry)
                }
            }
            Message::SelectEntry(id) => {
                self.menu_open = false;
                if self.selected_id == Some(id) {
                    return Task::none();
                }
                if self.is_dirty {
                    self.confirm_dialog =
                        Some(ConfirmDialog::UnsavedChanges(PendingAction::SelectEntry(id)));
                    Task::none()
                } else {
                    self.execute_pending(PendingAction::SelectEntry(id))
                }
            }
            Message::SearchChanged(q) => {
                self.search_query = q;
                self.refresh_fts_cache();
                Task::none()
            }
            Message::ClearSearch => {
                self.search_query.clear();
                self.refresh_fts_cache();
                Task::none()
            }
            Message::SelectTagFilter(tag) => {
                self.selected_tag = tag;
                self.refresh_fts_cache();
                Task::none()
            }
            Message::SelectTagFromEntry(tag) => {
                if self.selected_tag.as_deref() == Some(tag.as_str()) {
                    self.selected_tag = None;
                } else {
                    self.selected_tag = Some(tag);
                }
                self.refresh_fts_cache();
                Task::none()
            }
            Message::SelectNotebookFilter(nb) => {
                self.selected_notebook = nb;
                self.refresh_fts_cache();
                Task::none()
            }
            Message::SelectNotebookFromEntry(nb) => {
                if self.selected_notebook.as_deref() == Some(nb.as_str()) {
                    self.selected_notebook = None;
                } else {
                    self.selected_notebook = Some(nb);
                }
                self.refresh_fts_cache();
                Task::none()
            }
            Message::ToggleCalendar => {
                self.show_calendar = !self.show_calendar;
                Task::none()
            }
            Message::CalPrevMonth => {
                let (y, m) = prev_month(self.cal_year, self.cal_month);
                self.cal_year = y;
                self.cal_month = m;
                Task::none()
            }
            Message::CalNextMonth => {
                let (y, m) = next_month(self.cal_year, self.cal_month);
                self.cal_year = y;
                self.cal_month = m;
                Task::none()
            }
            Message::CalToday => {
                let now = Date::now();
                let tuple = (now.year(), now.month(), now.day());
                self.cal_year = tuple.0;
                self.cal_month = tuple.1;
                self.selected_day = Some(tuple);
                Task::none()
            }
            Message::CalShowAll => {
                self.selected_day = None;
                Task::none()
            }
            Message::CalSelectDay(y, m, d) => {
                let target = (y, m, d);
                if self.selected_day == Some(target) {
                    self.selected_day = None;
                } else {
                    self.selected_day = Some(target);
                }
                Task::none()
            }

            // --- Editor (Mode A) ---
            Message::StartEdit => {
                if let Some(id) = self.selected_id {
                    self.sync_draft_from_entry(id);
                    self.is_editing = true;
                    self.is_preview = false;
                }
                Task::none()
            }
            Message::CancelEdit => {
                if let Some(id) = self.selected_id {
                    self.sync_draft_from_entry(id);
                }
                self.is_editing = false;
                self.is_preview = false;
                self.date_picker_open = false;
                Task::none()
            }
            Message::SaveButtonClicked => {
                if self.save_current_draft(true) {
                    self.is_editing = false;
                    self.is_preview = false;
                    self.date_picker_open = false;
                }
                Task::none()
            }
            Message::SaveInPlace => {
                self.save_current_draft(true);
                Task::none()
            }
            Message::TogglePreview => {
                self.is_preview = !self.is_preview;
                if self.is_preview {
                    self.preview_items = markdown::parse(&self.editor_content.text()).collect();
                }
                Task::none()
            }
            Message::TogglePinActive => {
                if let Some(entry) = self.active_entry().cloned() {
                    let next_pin = !entry.is_pinned;
                    if let Err(e) = self.journal.set_entry_pinned(entry.id, next_pin) {
                        self.show_toast(e, true);
                    } else {
                        self.refresh_fts_cache();
                    }
                }
                Task::none()
            }
            Message::DeleteEntryClicked => {
                if let Some(entry) = self.active_entry() {
                    let title = if entry.title.trim().is_empty() {
                        entry.date.format_human(self.config.language)
                    } else {
                        entry.title.clone()
                    };
                    self.confirm_dialog = Some(ConfirmDialog::DeleteEntry {
                        id: entry.id,
                        title,
                    });
                }
                Task::none()
            }
            Message::TitleChanged(t) => {
                self.draft_title = t;
                self.is_dirty = true;
                self.schedule_autosave()
            }
            Message::TimeChanged(t) => {
                self.draft_time = t;
                self.is_dirty = true;
                self.schedule_autosave()
            }
            Message::NotebookChanged(nb) => {
                self.draft_notebook = nb;
                self.is_dirty = true;
                self.schedule_autosave()
            }
            Message::EditorAction(action) => {
                let is_edit = action.is_edit();
                self.editor_content.perform(action);
                if is_edit {
                    self.is_dirty = true;
                    if self.is_preview {
                        self.preview_items = markdown::parse(&self.editor_content.text()).collect();
                    }
                    return self.schedule_autosave();
                }
                Task::none()
            }
            Message::ApplyMdFormat(fmt) => {
                apply_md_format(&mut self.editor_content, fmt);
                self.is_dirty = true;
                if self.is_preview {
                    self.preview_items = markdown::parse(&self.editor_content.text()).collect();
                }
                self.schedule_autosave()
            }
            Message::LinkClicked(uri) => {
                open_external_url(&uri);
                Task::none()
            }
            Message::AutoSaveTick(seq) => {
                if seq == self.autosave_seq
                    && self.is_dirty
                    && self.is_editing
                    && self.config.autosave
                {
                    if self.save_current_draft(false) {
                        self.show_toast(I18n::MsgAutoSaved.tr(self.config.language), false);
                    }
                }
                Task::none()
            }

            // --- Date Picker Dropdown ---
            Message::ToggleDatePicker => {
                self.date_picker_open = !self.date_picker_open;
                if self.date_picker_open {
                    if let Some((y, m, _)) = parse_ymd(&self.draft_date) {
                        self.picker_year = y;
                        self.picker_month = m;
                    }
                }
                Task::none()
            }
            Message::PickerPrevMonth => {
                let (y, m) = prev_month(self.picker_year, self.picker_month);
                self.picker_year = y;
                self.picker_month = m;
                Task::none()
            }
            Message::PickerNextMonth => {
                let (y, m) = next_month(self.picker_year, self.picker_month);
                self.picker_year = y;
                self.picker_month = m;
                Task::none()
            }
            Message::PickerPickToday => {
                let now = Date::now();
                self.draft_date = now.date_input_value();
                self.picker_year = now.year();
                self.picker_month = now.month();
                self.date_picker_open = false;
                self.is_dirty = true;
                self.schedule_autosave()
            }
            Message::PickerSelectDay(y, m, d) => {
                self.draft_date = format!("{y:04}-{m:02}-{d:02}");
                self.picker_year = y;
                self.picker_month = m;
                self.date_picker_open = false;
                self.is_dirty = true;
                self.schedule_autosave()
            }

            // --- Offline Whisper Dictation ---
            Message::ToggleDictation => {
                if let Some(handle) = self.recording_handle.take() {
                    self.recording_started_at = None;
                    self.recording_secs = 0;

                    if !is_model_downloaded(&self.config.whisper_model) {
                        let _ = handle.stop();
                        self.show_toast(I18n::MsgModelMissing.tr(self.config.language), true);
                        self.settings_open = true;
                        return Task::none();
                    }

                    match handle.stop() {
                        Ok(rec) => {
                            self.dictation_transcribing = true;
                            let mpath = model_path(&self.config.whisper_model);
                            let stt_lang = self.config.stt_language.clone();
                            let samples = rec.samples_16k;
                            return Task::perform(
                                async move {
                                    tokio::task::spawn_blocking(move || {
                                        transcribe_samples(&mpath, &samples, &stt_lang)
                                    })
                                    .await
                                    .unwrap_or_else(|e| Err(format!("Task error: {e}")))
                                },
                                Message::DictationFinished,
                            );
                        }
                        Err(e) => self.show_toast(e, true),
                    }
                    Task::none()
                } else {
                    if !is_model_downloaded(&self.config.whisper_model) {
                        self.show_toast(I18n::MsgModelMissing.tr(self.config.language), true);
                        self.settings_open = true;
                        return Task::none();
                    }
                    if self.selected_id.is_none() {
                        self.perform_new_entry();
                    }
                    match RecordingHandle::start() {
                        Ok(handle) => {
                            self.recording_handle = Some(handle);
                            self.recording_started_at = Some(Instant::now());
                            self.recording_secs = 0;
                        }
                        Err(e) => self.show_toast(e, true),
                    }
                    Task::none()
                }
            }
            Message::DictationFinished(res) => {
                self.dictation_transcribing = false;
                match res {
                    Ok(txt) => {
                        let clean = txt.trim().to_string();
                        if !clean.is_empty() {
                            return self.update(Message::InsertTranscript(clean));
                        }
                    }
                    Err(e) => self.show_toast(e, true),
                }
                Task::none()
            }
            Message::InsertTranscript(snippet) => {
                if self.selected_id.is_none() {
                    self.perform_new_entry();
                }
                if !self.is_editing {
                    if let Some(id) = self.selected_id {
                        self.sync_draft_from_entry(id);
                    }
                    self.is_editing = true;
                    self.is_preview = false;
                }
                let existing = self.editor_content.text();
                let new_text = if existing.trim().is_empty() {
                    snippet
                } else if existing.ends_with('\n') {
                    format!("{existing}{snippet}")
                } else {
                    format!("{existing}\n\n{snippet}")
                };
                self.editor_content = text_editor::Content::with_text(&new_text);
                self.is_dirty = true;
                if self.is_preview {
                    self.preview_items = markdown::parse(&new_text).collect();
                }
                self.schedule_autosave()
            }

            // --- Overlays & Modals ---
            Message::ToggleMenu => {
                self.menu_open = !self.menu_open;
                self.date_picker_open = false;
                Task::none()
            }
            Message::OpenSettings => {
                self.menu_open = false;
                self.settings_open = true;
                Task::none()
            }
            Message::CloseSettings => {
                self.settings_open = false;
                Task::none()
            }
            Message::OpenAbout => {
                self.menu_open = false;
                self.about_open = true;
                Task::none()
            }
            Message::CloseAbout => {
                self.about_open = false;
                Task::none()
            }
            Message::ConfirmCancel => {
                self.confirm_dialog = None;
                Task::none()
            }
            Message::ConfirmDelete(id) => {
                self.confirm_dialog = None;
                if let Err(e) = self.journal.remove_entry(id) {
                    self.show_toast(e, true);
                } else {
                    let next_id = self.journal.entries.first().map(|e| e.id);
                    self.selected_id = next_id;
                    self.is_editing = false;
                    self.is_preview = false;
                    self.is_dirty = false;
                    self.refresh_notebook_cache();
                    self.refresh_fts_cache();
                    if let Some(nid) = next_id {
                        self.sync_draft_from_entry(nid);
                    } else {
                        self.draft_title.clear();
                        self.draft_notebook.clear();
                        self.editor_content = text_editor::Content::new();
                        self.markdown_items.clear();
                    }
                }
                Task::none()
            }
            Message::SaveAndProceed(pending) => {
                if self.save_current_draft(true) {
                    self.confirm_dialog = None;
                    return self.execute_pending(pending);
                }
                Task::none()
            }
            Message::DiscardAndProceed(pending) => {
                self.confirm_dialog = None;
                self.is_dirty = false;
                self.execute_pending(pending)
            }

            // --- Settings Actions ---
            Message::SelectTheme(mode) => {
                self.config.theme = mode;
                self.palette = mode.palette();
                self.bg_cache.clear();
                self.persist_config();
                Task::none()
            }
            Message::SelectLanguage(lang) => {
                self.config.language = lang;
                self.persist_config();
                Task::none()
            }
            Message::ToggleAutoSave(v) => {
                self.config.autosave = v;
                self.persist_config();
                Task::none()
            }
            Message::AutoSaveDelayDec => {
                if self.config.auto_save_sec > 1 {
                    self.config.auto_save_sec -= 1;
                    self.persist_config();
                }
                Task::none()
            }
            Message::AutoSaveDelayInc => {
                if self.config.auto_save_sec < 60 {
                    self.config.auto_save_sec += 1;
                    self.persist_config();
                }
                Task::none()
            }
            Message::SelectWhisperModel(opt) => {
                self.config.whisper_model = opt.filename.to_string();
                self.persist_config();
                Task::none()
            }
            Message::SelectSttLanguage(opt) => {
                self.config.stt_language = opt.code.to_string();
                self.persist_config();
                Task::none()
            }
            Message::DownloadWhisperModel => {
                if self.downloading_model.is_some() {
                    return Task::none();
                }
                let filename = self.config.whisper_model.clone();
                let progress_shared = Arc::new(Mutex::new((0_u64, 0_u64)));
                let prog_bg = Arc::clone(&progress_shared);
                self.downloading_model = Some(filename.clone());
                self.download_progress_shared = Some(progress_shared);
                self.download_progress = Some((0, 0));

                Task::perform(
                    async move {
                        download_model(&filename, move |done, total| {
                            if let Ok(mut g) = prog_bg.lock() {
                                *g = (done, total);
                            }
                        })
                        .await
                    },
                    Message::ModelDownloadFinished,
                )
            }
            Message::ModelDownloadFinished(res) => {
                self.downloading_model = None;
                self.download_progress_shared = None;
                self.download_progress = None;
                match res {
                    Ok(_) => self.show_toast(I18n::MsgModelReady.tr(self.config.language), false),
                    Err(e) => self.show_toast(e, true),
                }
                Task::none()
            }

            // --- Import & Export ---
            Message::ImportData => {
                self.menu_open = false;
                let lang = self.config.language;
                Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || DataManager::import_entries(lang))
                            .await
                            .unwrap_or_else(|e| Err(format!("Task error: {e}")))
                    },
                    Message::ImportFinished,
                )
            }
            Message::ImportFolderData => {
                self.menu_open = false;
                let lang = self.config.language;
                Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || DataManager::import_folder(lang))
                            .await
                            .unwrap_or_else(|e| Err(format!("Task error: {e}")))
                    },
                    Message::ImportFinished,
                )
            }
            Message::ImportFinished(res) => {
                match res {
                    Ok(Some(incoming)) => match self.journal.import_entries(incoming) {
                        Ok(stats) => {
                            self.refresh_notebook_cache();
                            self.refresh_fts_cache();
                            let msg = format!(
                                "{} (+{})",
                                I18n::MsgImportSuccess.tr(self.config.language),
                                stats.added
                            );
                            self.show_toast(msg, false);
                            if self.selected_id.is_none() {
                                if let Some(first) = self.journal.entries.first() {
                                    let id = first.id;
                                    self.sync_draft_from_entry(id);
                                }
                            }
                        }
                        Err(e) => self.show_toast(e, true),
                    },
                    Ok(None) => {}
                    Err(e) => self.show_toast(e, true),
                }
                Task::none()
            }
            Message::ExportData => {
                self.menu_open = false;
                let entries = self.journal.entries.clone();
                let lang = self.config.language;
                Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || {
                            DataManager::export_entries(&entries, lang)
                        })
                        .await
                        .unwrap_or_else(|e| Err(format!("Task error: {e}")))
                    },
                    Message::ExportFinished,
                )
            }
            Message::ExportFolderData => {
                self.menu_open = false;
                let entries = self.journal.entries.clone();
                let lang = self.config.language;
                Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || {
                            DataManager::export_folder(&entries, lang)
                        })
                        .await
                        .unwrap_or_else(|e| Err(format!("Task error: {e}")))
                    },
                    Message::ExportFinished,
                )
            }
            Message::ExportFinished(res) => {
                match res {
                    Ok(true) => {
                        self.show_toast(I18n::MsgExportSuccess.tr(self.config.language), false)
                    }
                    Ok(false) => {}
                    Err(e) => self.show_toast(e, true),
                }
                Task::none()
            }

            // --- Auto-Updates (GitHub latest.json) ---
            Message::CheckUpdatesManual => {
                if self.checking_updates || self.update_downloading {
                    return Task::none();
                }
                self.checking_updates = true;
                self.update_status_note = None;
                Task::perform(
                    async move {
                        let target = detect_desktop_target();
                        check_for_update(env!("CARGO_PKG_VERSION"), DEFAULT_MANIFEST_URL, &target)
                            .await
                    },
                    |result| Message::UpdateCheckFinished {
                        manual: true,
                        result,
                    },
                )
            }
            Message::UpdateCheckFinished { manual, result } => {
                self.checking_updates = false;
                let lang = self.config.language;
                match result {
                    Ok(UpdateCheckResult::UpdateAvailable(upd)) => {
                        self.update_dismissed = false;
                        self.update_status_note = Some(format!(
                            "{}: v{}",
                            I18n::MsgUpdateAvailable.tr(lang),
                            upd.latest_version
                        ));
                        self.available_update = Some(upd);
                    }
                    Ok(UpdateCheckResult::UpToDate { .. }) => {
                        self.available_update = None;
                        if manual {
                            let msg = format!(
                                "{} (v{})",
                                I18n::MsgUpdateUpToDate.tr(lang),
                                env!("CARGO_PKG_VERSION")
                            );
                            self.update_status_note = Some(msg.clone());
                            self.show_toast(msg, false);
                        }
                    }
                    Err(e) => {
                        if manual {
                            self.update_status_note = Some(e.clone());
                            self.show_toast(e, true);
                        }
                    }
                }
                Task::none()
            }
            Message::DismissUpdateBanner => {
                self.update_dismissed = true;
                Task::none()
            }
            Message::StartUpdateInstall => {
                if self.update_downloading {
                    return Task::none();
                }
                let Some(upd) = self.available_update.clone() else {
                    return Task::none();
                };
                let Some(asset) = upd.asset.clone() else {
                    open_external_url(&upd.release_url);
                    return Task::none();
                };

                let progress_shared = Arc::new(Mutex::new((0_u64, asset.size)));
                let prog_bg = Arc::clone(&progress_shared);
                self.update_downloading = true;
                self.update_dismissed = false;
                self.update_progress_shared = Some(progress_shared);
                self.update_progress = Some((0, asset.size));
                let install_kind = upd.install_kind.clone();
                let release_url = upd.release_url.clone();

                Task::perform(
                    async move {
                        let dest = updates_dir();
                        let downloaded = download_and_verify_asset(
                            env!("CARGO_PKG_VERSION"),
                            &asset,
                            &dest,
                            move |done, total| {
                                if let Ok(mut g) = prog_bg.lock() {
                                    *g = (done, total);
                                }
                            },
                        )
                        .await?;
                        apply_desktop_update(&downloaded, &install_kind, &release_url)
                    },
                    Message::UpdateInstallFinished,
                )
            }
            Message::UpdateInstallFinished(res) => {
                self.update_downloading = false;
                self.update_progress_shared = None;
                self.update_progress = None;
                let lang = self.config.language;
                match res {
                    Ok(UpdateApplyOutcome::Restarting) => {
                        self.show_toast(I18n::MsgUpdateRestarting.tr(lang), false);
                        return iced::exit();
                    }
                    Ok(UpdateApplyOutcome::InstallerLaunched(_)) => {
                        self.show_toast(I18n::MsgUpdateInstallerLaunched.tr(lang), false);
                        return iced::exit();
                    }
                    Ok(UpdateApplyOutcome::DownloadedTo(path)) => {
                        self.show_toast(
                            format!(
                                "{}: {}",
                                I18n::MsgUpdateDownloaded.tr(lang),
                                path.display()
                            ),
                            false,
                        );
                    }
                    Ok(UpdateApplyOutcome::OpenReleaseUrl(url)) => {
                        open_external_url(&url);
                    }
                    Err(e) => {
                        self.show_toast(e, true);
                    }
                }
                Task::none()
            }

            // --- LAN Sync & QR Pairing ---
            Message::OpenSync => {
                self.menu_open = false;
                self.settings_open = false;
                self.about_open = false;
                self.sync_peers = self.journal.list_peers().unwrap_or_default();
                self.sync_open = true;
                Task::none()
            }
            Message::CloseSync => {
                self.sync_open = false;
                self.qr_session = None;
                self.qr_secs_left = 0;
                if let Some(ref srv) = self.sync_server {
                    srv.close_pairing_window();
                }
                self.stop_sync_server_if_standalone();
                Task::none()
            }
            Message::StartQrPairing => {
                if let Some(ref srv) = self.sync_server {
                    match srv.open_pairing_window(DEFAULT_PAIRING_TTL_SECS) {
                        Ok(session) => {
                            self.qr_secs_left = DEFAULT_PAIRING_TTL_SECS;
                            self.qr_session = Some(session);
                        }
                        Err(e) => self.show_toast(e, true),
                    }
                    return Task::none();
                }
                self.sync_busy = true;
                let storage = self.journal.storage().clone();
                Task::perform(
                    async move {
                        SyncServerHandle::start(storage, default_device_name(), None)
                            .await
                            .map(Arc::new)
                    },
                    |result| Message::SyncServerStarted {
                        open_qr: true,
                        result,
                    },
                )
            }
            Message::CloseQrPairing => {
                self.qr_session = None;
                self.qr_secs_left = 0;
                if let Some(ref srv) = self.sync_server {
                    srv.close_pairing_window();
                }
                self.stop_sync_server_if_standalone();
                Task::none()
            }
            Message::SyncServerStarted { open_qr, result } => {
                self.sync_busy = false;
                match result {
                    Ok(srv) => {
                        if open_qr {
                            match srv.open_pairing_window(DEFAULT_PAIRING_TTL_SECS) {
                                Ok(session) => {
                                    self.qr_secs_left = DEFAULT_PAIRING_TTL_SECS;
                                    self.qr_session = Some(session);
                                }
                                Err(e) => self.show_toast(e, true),
                            }
                        }
                        self.sync_server = Some(srv);
                    }
                    Err(e) => {
                        if open_qr {
                            self.show_toast(e, true);
                        }
                    }
                }
                Task::none()
            }
            Message::ManualPairUriChanged(val) => {
                self.manual_pair_uri = val;
                Task::none()
            }
            Message::PairManualSubmit => {
                let uri = self.manual_pair_uri.trim().to_string();
                if uri.is_empty() || self.sync_busy {
                    return Task::none();
                }
                self.sync_busy = true;
                let storage = self.journal.storage().clone();
                Task::perform(
                    async move { pair_with_uri(&storage, &default_device_name(), &uri).await },
                    Message::PairManualFinished,
                )
            }
            Message::PairManualFinished(res) => {
                self.sync_busy = false;
                let lang = self.config.language;
                match res {
                    Ok(peer) => {
                        self.manual_pair_uri.clear();
                        self.sync_peers = self.journal.list_peers().unwrap_or_default();
                        self.show_toast(
                            format!(
                                "{}: {}",
                                I18n::MsgSyncPairedSuccess.tr(lang),
                                peer.device_name
                            ),
                            false,
                        );
                        // Ensure local sync listener is running now that a peer is paired
                        if self.sync_server.is_none() {
                            let storage = self.journal.storage().clone();
                            return Task::perform(
                                async move {
                                    SyncServerHandle::start(storage, default_device_name(), None)
                                        .await
                                        .map(Arc::new)
                                },
                                |result| Message::SyncServerStarted {
                                    open_qr: false,
                                    result,
                                },
                            );
                        }
                    }
                    Err(e) => self.show_toast(e, true),
                }
                Task::none()
            }
            Message::SyncPeerNow(peer_id) => {
                if self.sync_busy {
                    return Task::none();
                }
                let Some(peer) = self
                    .sync_peers
                    .iter()
                    .find(|p| p.peer_id == peer_id)
                    .cloned()
                else {
                    return Task::none();
                };
                self.sync_busy = true;
                let storage = self.journal.storage().clone();
                Task::perform(
                    async move { sync_with_peer(&storage, &peer).await },
                    Message::SyncPeerFinished,
                )
            }
            Message::SyncPeerFinished(res) => {
                self.sync_busy = false;
                let lang = self.config.language;
                match res {
                    Ok(report) => {
                        self.reload_after_sync();
                        let total = report.local_applied.total_changes()
                            + report.remote_applied.total_changes();
                        if total == 0 {
                            self.show_toast(
                                format!(
                                    "{} ({})",
                                    I18n::MsgSyncNoChanges.tr(lang),
                                    report.peer_name
                                ),
                                false,
                            );
                        } else {
                            self.show_toast(
                                format!(
                                    "{}: {} (+{}, ~{}, -{})",
                                    I18n::MsgSyncCompleted.tr(lang),
                                    report.peer_name,
                                    report.local_applied.added,
                                    report.local_applied.updated,
                                    report.local_applied.deleted
                                ),
                                false,
                            );
                        }
                    }
                    Err(e) => self.show_toast(e, true),
                }
                Task::none()
            }
            Message::UnpairPeer(peer_id) => {
                if let Err(e) = self.journal.storage().remove_peer(peer_id) {
                    self.show_toast(e, true);
                } else {
                    self.sync_peers = self.journal.list_peers().unwrap_or_default();
                    self.stop_sync_server_if_standalone();
                }
                Task::none()
            }

            // --- Subscriptions ---
            Message::Tick(now) => {
                if let Some(started) = self.recording_started_at {
                    self.recording_secs = now.duration_since(started).as_secs() as u32;
                }

                if let Some(ref shared) = self.download_progress_shared {
                    if let Ok(g) = shared.lock() {
                        self.download_progress = Some(*g);
                    }
                }

                if let Some(ref shared) = self.update_progress_shared {
                    if let Ok(g) = shared.lock() {
                        self.update_progress = Some(*g);
                    }
                }

                if let Some(ref session) = self.qr_session {
                    if now >= session.expires_at {
                        self.qr_session = None;
                        self.qr_secs_left = 0;
                        if let Some(ref srv) = self.sync_server {
                            srv.close_pairing_window();
                        }
                        self.stop_sync_server_if_standalone();
                    } else {
                        self.qr_secs_left = session.expires_at.duration_since(now).as_secs();
                    }
                }

                let incoming_events = self
                    .sync_server
                    .as_ref()
                    .map(|s| s.drain_events())
                    .unwrap_or_default();
                let lang = self.config.language;
                for ev in incoming_events {
                    match ev {
                        SyncServerEvent::Paired(peer) => {
                            self.qr_session = None;
                            self.qr_secs_left = 0;
                            self.sync_peers = self.journal.list_peers().unwrap_or_default();
                            self.show_toast(
                                format!(
                                    "{}: {}",
                                    I18n::MsgSyncPairedSuccess.tr(lang),
                                    peer.device_name
                                ),
                                false,
                            );
                        }
                        SyncServerEvent::Synced { peer_name, stats } => {
                            self.reload_after_sync();
                            if stats.total_changes() > 0 {
                                self.show_toast(
                                    format!(
                                        "{}: {} (+{}, ~{}, -{})",
                                        I18n::MsgSyncCompleted.tr(lang),
                                        peer_name,
                                        stats.added,
                                        stats.updated,
                                        stats.deleted
                                    ),
                                    false,
                                );
                            }
                        }
                    }
                }

                if let Some((_, _, created)) = &self.toast {
                    if now.duration_since(*created) > Duration::from_secs(4) {
                        self.toast = None;
                    }
                }

                Task::none()
            }
            Message::KeyboardEvent(ev) => {
                if let keyboard::Event::KeyPressed {
                    key,
                    physical_key,
                    modifiers,
                    ..
                } = ev
                {
                    if modifiers.contains(Modifiers::COMMAND) {
                        if let Some(ch) = key.to_latin(physical_key) {
                            match ch {
                                's' | 'S' => {
                                    if self.is_editing {
                                        return self.update(Message::SaveInPlace);
                                    }
                                }
                                'n' | 'N' => {
                                    return self.update(Message::NewEntryClicked);
                                }
                                'f' | 'F' => {
                                    return iced::widget::operation::focus(self.search_id.clone());
                                }
                                _ => {}
                            }
                        }
                    } else if matches!(key, keyboard::Key::Named(Named::Escape)) {
                        if self.confirm_dialog.is_some() {
                            self.confirm_dialog = None;
                        } else if self.sync_open {
                            return self.update(Message::CloseSync);
                        } else if self.about_open {
                            self.about_open = false;
                        } else if self.settings_open {
                            self.settings_open = false;
                        } else if self.menu_open {
                            self.menu_open = false;
                        } else if self.date_picker_open {
                            self.date_picker_open = false;
                        } else if !self.search_query.is_empty() {
                            self.search_query.clear();
                        }
                    }
                }
                Task::none()
            }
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
                Message::ImportData,
                Message::ImportFolderData,
                Message::ExportData,
                Message::ExportFolderData,
                Message::OpenSync,
                Message::OpenSettings,
                Message::OpenAbout,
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

    fn view_sidebar<'a>(&'a self, pal: &ThemePalette, lang: Language) -> Element<'a, Message> {
        let pal_new = pal.clone();
        let pal_cal = pal.clone();
        let pal_search = pal.clone();
        let pal_clr = pal.clone();
        let pal_side = pal.clone();
        let pal_scroll = pal.clone();
        let show_cal = self.show_calendar;

        let top_actions = row![
            reticle(
                button(
                    row![
                        icons::icon(icons::PLUS, 14.0, pal.txt_inverse),
                        text(I18n::BtnAddEntry.tr(lang))
                            .size(13)
                            .font(FONT_LORA_SEMIBOLD),
                    ]
                    .spacing(7)
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([8, 12])
                .style(move |_t, s| pal_new.primary_btn_style(s))
                .on_press(Message::NewEntryClicked),
                pal.accent_solid,
            ),
            reticle(
                button(icons::icon(
                    icons::CALENDAR,
                    16.0,
                    if show_cal || self.selected_day.is_some() {
                        pal.accent_solid
                    } else {
                        pal.txt_primary
                    },
                ))
                .padding([8, 10])
                .style(move |_t, s| {
                    if show_cal {
                        pal_cal.active_pill_btn_style(s)
                    } else {
                        pal_cal.secondary_btn_style(s)
                    }
                })
                .on_press(Message::ToggleCalendar),
                pal.accent_solid,
            ),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let mut search_bar = row![
            icons::icon(icons::SEARCH, 14.0, pal.txt_secondary),
            text_input(I18n::PlaceholderSearch.tr(lang), &self.search_query)
                .id(self.search_id.clone())
                .on_input(Message::SearchChanged)
                .font(FONT_LORA_REGULAR)
                .size(13)
                .padding([7, 8])
                .width(Length::Fill)
                .style(move |_t, s| pal_search.input_style(s)),
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        if !self.search_query.is_empty() {
            search_bar = search_bar.push(
                button(icons::icon(icons::CLOSE, 12.0, pal.txt_secondary))
                    .padding([6, 7])
                    .style(move |_t, s| pal_clr.ghost_btn_style(s))
                    .on_press(Message::ClearSearch),
            );
        }

        let filtered = self.filtered_entries();
        let mut header_row = row![
            text(I18n::SidebarTitle.tr(lang))
                .size(12)
                .font(FONT_LORA_SEMIBOLD)
                .color(pal.txt_secondary),
            Space::new().width(Length::Fill),
        ]
        .align_y(Alignment::Center);

        if let Some((y, m, d)) = self.selected_day {
            let pal_chip = pal.clone();
            header_row = header_row.push(
                button(
                    text(format!("{y:04}-{m:02}-{d:02} ×"))
                        .size(11)
                        .font(FONT_LORA_REGULAR),
                )
                .padding([3, 8])
                .style(move |_t, s| pal_chip.active_pill_btn_style(s))
                .on_press(Message::CalShowAll),
            );
        }

        if let Some(ref tag) = self.selected_tag {
            let pal_tag = pal.clone();
            header_row = header_row.push(
                button(
                    text(format!("#{tag} ×"))
                        .size(11)
                        .font(FONT_LORA_SEMIBOLD),
                )
                .padding([3, 8])
                .style(move |_t, s| pal_tag.active_pill_btn_style(s))
                .on_press(Message::SelectTagFilter(None)),
            );
        }

        header_row = header_row.push(
            container(
                text(format!("{}", filtered.len()))
                    .size(11)
                    .font(FONT_LORA_SEMIBOLD)
                    .color(pal.accent_solid),
            )
            .padding([2, 8])
            .style({
                let p = pal.clone();
                move |_| container::Style {
                    background: Some(Background::Color(p.accent_soft)),
                    border: Border {
                        color: Color {
                            a: 0.4,
                            ..p.accent_solid
                        },
                        width: 1.0,
                        radius: Radius::new(99.0),
                    },
                    ..container::Style::default()
                }
            }),
        );

        let mut list_col = column![].spacing(7).width(Length::Fill);

        if filtered.is_empty() {
            let empty_msg = if self.journal.entries.is_empty() {
                I18n::MsgNoEntries.tr(lang)
            } else {
                I18n::MsgNotFound.tr(lang)
            };
            list_col = list_col.push(
                container(
                    text(empty_msg)
                        .size(13)
                        .font(FONT_LORA_REGULAR)
                        .color(pal.txt_secondary),
                )
                .width(Length::Fill)
                .center_x(Length::Fill)
                .padding([24, 8]),
            );
        } else {
            for entry in filtered {
                let is_sel = self.selected_id == Some(entry.id);
                let pal_card = pal.clone();
                let has_title = !entry.title.trim().is_empty();
                let snippet = preview_snippet(&entry.content, 52);

                let mut card_body = if has_title {
                    let mut date_line = row![
                        text(entry.date.date_input_value())
                            .size(11)
                            .font(FONT_LORA_REGULAR)
                            .color(if is_sel {
                                pal.accent_solid
                            } else {
                                pal.txt_secondary
                            }),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center);
                    if self.selected_notebook.is_none() && !entry.notebook.is_empty() {
                        date_line = date_line.push(
                            text(format!("· {}", truncate_chars(&entry.notebook, 16)))
                                .size(11)
                                .font(FONT_LORA_SEMIBOLD)
                                .color(pal.accent_solid),
                        );
                    }
                    date_line = date_line.push(Space::new().width(Length::Fill));
                    if entry.is_pinned {
                        date_line = date_line.push(icons::icon(icons::PIN, 11.0, pal.accent_solid));
                    }
                    column![
                        date_line,
                        text(truncate_chars(&entry.title, 34))
                            .size(14)
                            .font(FONT_LORA_SEMIBOLD)
                            .color(pal.txt_primary),
                    ]
                    .spacing(3)
                    .width(Length::Fill)
                } else {
                    let mut date_line = row![
                        text(entry.date.format_human(lang))
                            .size(14)
                            .font(FONT_LORA_SEMIBOLD)
                            .color(if is_sel {
                                pal.accent_solid
                            } else {
                                pal.txt_primary
                            }),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center);
                    if self.selected_notebook.is_none() && !entry.notebook.is_empty() {
                        date_line = date_line.push(
                            text(format!("· {}", truncate_chars(&entry.notebook, 14)))
                                .size(11)
                                .font(FONT_LORA_SEMIBOLD)
                                .color(pal.accent_solid),
                        );
                    }
                    date_line = date_line.push(Space::new().width(Length::Fill));
                    if entry.is_pinned {
                        date_line = date_line.push(icons::icon(icons::PIN, 12.0, pal.accent_solid));
                    }
                    column![date_line]
                        .spacing(3)
                        .width(Length::Fill)
                };

                if !snippet.is_empty() {
                    card_body = card_body.push(
                        text(snippet)
                            .size(12)
                            .font(FONT_LORA_REGULAR)
                            .color(pal.txt_secondary),
                    );
                }

                let card = container(card_body)
                    .width(Length::Fill)
                    .padding([9, 11])
                    .style(move |_| pal_card.card_style(is_sel));

                let item_btn = reticle(
                    button(card)
                        .width(Length::Fill)
                        .padding(0)
                        .style(|_, _| button::Style {
                            background: None,
                            border: Border::default(),
                            shadow: Shadow::default(),
                            text_color: Color::WHITE,
                            snap: true,
                        })
                        .on_press(Message::SelectEntry(entry.id)),
                    pal.accent_solid,
                );

                list_col = list_col.push(item_btn);
            }
        }

        let mut side_col = column![top_actions, search_bar]
            .spacing(10)
            .height(Length::Fill);

        if !self.cached_notebooks.is_empty() || self.selected_notebook.is_some() {
            let mut nb_row = row![].spacing(5).align_y(Alignment::Center);

            let all_sel = self.selected_notebook.is_none();
            let p_all = pal.clone();
            nb_row = nb_row.push(
                button(
                    text(I18n::OptAllNotebooks.tr(lang))
                        .size(11)
                        .font(FONT_LORA_SEMIBOLD),
                )
                .padding([3, 9])
                .style(move |_t, s| {
                    if all_sel {
                        p_all.active_pill_btn_style(s)
                    } else {
                        p_all.secondary_btn_style(s)
                    }
                })
                .on_press(Message::SelectNotebookFilter(None)),
            );

            let def_sel = self.selected_notebook.as_deref() == Some("");
            let p_def = pal.clone();
            nb_row = nb_row.push(
                button(
                    text(I18n::OptDefaultNotebook.tr(lang))
                        .size(11)
                        .font(FONT_LORA_REGULAR),
                )
                .padding([3, 9])
                .style(move |_t, s| {
                    if def_sel {
                        p_def.active_pill_btn_style(s)
                    } else {
                        p_def.secondary_btn_style(s)
                    }
                })
                .on_press(Message::SelectNotebookFilter(Some(String::new()))),
            );

            for nb in &self.cached_notebooks {
                let is_nb = self.selected_notebook.as_deref() == Some(nb.as_str());
                let p_nb = pal.clone();
                let nb_owned = nb.clone();
                nb_row = nb_row.push(
                    button(text(nb.as_str()).size(11).font(FONT_LORA_REGULAR))
                        .padding([3, 9])
                        .style(move |_t, s| {
                            if is_nb {
                                p_nb.active_pill_btn_style(s)
                            } else {
                                p_nb.secondary_btn_style(s)
                            }
                        })
                        .on_press(Message::SelectNotebookFilter(Some(nb_owned))),
                );
            }

            side_col = side_col.push(
                scrollable(nb_row)
                    .direction(scrollable::Direction::Horizontal(
                        scrollable::Scrollbar::new().width(3).scroller_width(3),
                    ))
                    .width(Length::Fill),
            );
        }

        if show_cal {
            side_col = side_col.push(calendar_island(
                pal,
                lang,
                self.cal_year,
                self.cal_month,
                self.selected_day,
                &self.journal.entries,
                Message::CalPrevMonth,
                Message::CalNextMonth,
                Message::CalSelectDay,
                Message::CalToday,
                Message::CalShowAll,
            ));
        }

        side_col = side_col
            .push(rule::horizontal(1).style({
                let p = pal.clone();
                move |_| p.rule_style()
            }))
            .push(header_row)
            .push(
                scrollable(list_col)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .direction(scrollable::Direction::Vertical(
                        scrollable::Scrollbar::new().width(6).scroller_width(5),
                    ))
                    .spacing(6)
                    .style(move |_t, s| pal_scroll.scrollable_style(s)),
            );

        container(side_col)
            .width(Length::Fixed(304.0))
            .height(Length::Fill)
            .padding(12)
            .style(move |_| pal_side.island_style())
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
            },
            EditorActions {
                on_new_entry: Message::NewEntryClicked,
                on_edit: Message::StartEdit,
                on_save: Message::SaveButtonClicked,
                on_cancel_edit: Message::CancelEdit,
                on_toggle_preview: Message::TogglePreview,
                on_toggle_pin: Message::TogglePinActive,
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

fn parse_ymd(s: &str) -> Option<(i32, u32, u32)> {
    let mut parts = s.split('-');
    let y = parts.next()?.parse::<i32>().ok()?;
    let m = parts.next()?.parse::<u32>().ok()?;
    let d = parts.next()?.parse::<u32>().ok()?;
    Some((y, m, d))
}

fn preview_snippet(content: &str, max_chars: usize) -> String {
    let cleaned = content
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
        .replace(['#', '*', '`', '>'], "");
    truncate_chars(&cleaned, max_chars)
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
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

fn open_external_url(url: &str) {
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
