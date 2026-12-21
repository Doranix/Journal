//! Event and message handlers for Journal Desktop v4.
//!
//! Organizes state transitions into clear sections: window shell & Drag-and-Drop,
//! navigation & multi-select batch actions, editor & clipboard, Whisper dictation,
//! unified export & import preview, auto-updates, and automatic LAN sync.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use iced::keyboard::{self, Modifiers, key::Named};
use iced::widget::{markdown, text_editor};
use iced::{Task, window};

use journal_core::markdown::format_entry_for_clipboard;
use journal_core::sync::{
    DEFAULT_PAIRING_TTL_SECS, MdnsPeerWatcher, SyncServerEvent, SyncServerHandle,
    default_device_name, pair_with_uri, sync_all_reachable_peers, sync_with_peer,
};

use crate::core::audio::RecordingHandle;
use crate::core::data::DataManager;
use crate::core::entry::Date;
use crate::core::i18n::I18n;
use crate::core::storage::updates_dir;
use crate::core::stt::{download_model, is_model_downloaded, model_path, transcribe_samples};
use crate::core::updater::{
    DEFAULT_MANIFEST_URL, UpdateApplyOutcome, UpdateCheckResult, apply_desktop_update,
    check_for_update, detect_desktop_target, download_and_verify_asset,
};
use crate::ui::app::{AppState, Message, latest_peer_sync_hhmm, open_external_url, parse_ymd};
use crate::ui::calendar::{next_month, prev_month};
use crate::ui::data_modals::ExportScope;
use crate::ui::editor::apply_md_format;
use crate::ui::modals::{ConfirmDialog, PendingAction};

impl AppState {
    pub(super) fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Noop => Task::none(),
            Message::CloseOverlays => {
                self.menu_open = false;
                self.date_picker_open = false;
                Task::none()
            }

            // --- Window shell & Drag-and-Drop ---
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
            Message::FileDropped(path) => {
                self.menu_open = false;
                self.import_open = true;
                Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || {
                            DataManager::parse_import_paths(&[path]).map(Some)
                        })
                        .await
                        .unwrap_or_else(|e| Err(format!("Task error: {e}")))
                    },
                    Message::ImportStagedResult,
                )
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

            // --- Multi-select & Batch Operations (v4 #9) ---
            Message::ToggleSelectionMode => {
                self.selection_mode = !self.selection_mode;
                if !self.selection_mode {
                    self.selected_ids.clear();
                    self.batch_notebook_draft.clear();
                }
                Task::none()
            }
            Message::ToggleSelectEntry(id) => {
                if !self.selected_ids.remove(&id) {
                    self.selected_ids.insert(id);
                }
                Task::none()
            }
            Message::SelectAllFiltered => {
                let ids: Vec<_> = self.filtered_entries().iter().map(|e| e.id).collect();
                for id in ids {
                    self.selected_ids.insert(id);
                }
                Task::none()
            }
            Message::ClearSelection => {
                self.selection_mode = false;
                self.selected_ids.clear();
                self.batch_notebook_draft.clear();
                Task::none()
            }
            Message::BatchNotebookDraftChanged(nb) => {
                self.batch_notebook_draft = nb;
                Task::none()
            }
            Message::BatchApplyNotebook => {
                let ids: Vec<_> = self.selected_ids.iter().copied().collect();
                let target = self.batch_notebook_draft.clone();
                if let Err(e) = self.journal.batch_set_notebook(&ids, &target) {
                    self.show_toast(e, true);
                    return Task::none();
                }
                self.refresh_metadata_caches();
                self.refresh_fts_cache();
                if let Some(sel) = self.selected_id {
                    if !self.is_dirty {
                        self.sync_draft_from_entry(sel);
                    }
                }
                self.batch_notebook_draft.clear();
                self.selection_mode = false;
                self.selected_ids.clear();
                self.show_toast(I18n::MsgSaved.tr(self.config.language), false);
                self.schedule_auto_sync()
            }
            Message::BatchPinSelected => {
                let ids: Vec<_> = self.selected_ids.iter().copied().collect();
                let all_pinned = ids.iter().all(|id| {
                    self.journal
                        .entries
                        .iter()
                        .find(|e| e.id == *id)
                        .map(|e| e.is_pinned)
                        .unwrap_or(false)
                });
                if let Err(e) = self.journal.batch_set_pinned(&ids, !all_pinned) {
                    self.show_toast(e, true);
                    return Task::none();
                }
                self.refresh_fts_cache();
                self.selection_mode = false;
                self.selected_ids.clear();
                self.schedule_auto_sync()
            }
            Message::BatchDeleteClicked => {
                let ids: Vec<_> = self.selected_ids.iter().copied().collect();
                if !ids.is_empty() {
                    self.confirm_dialog = Some(ConfirmDialog::BatchDeleteEntries { ids });
                }
                Task::none()
            }
            Message::ConfirmBatchDelete(ids) => {
                self.confirm_dialog = None;
                if let Err(e) = self.journal.batch_remove_entries(&ids) {
                    self.show_toast(e, true);
                    return Task::none();
                }
                self.selection_mode = false;
                self.selected_ids.clear();
                self.refresh_metadata_caches();
                self.refresh_fts_cache();
                if self
                    .selected_id
                    .is_some_and(|sel| !self.journal.entries.iter().any(|e| e.id == sel))
                {
                    self.selected_id = self.journal.entries.first().map(|e| e.id);
                    self.is_editing = false;
                    self.is_preview = false;
                    self.is_dirty = false;
                    if let Some(nid) = self.selected_id {
                        self.sync_draft_from_entry(nid);
                    } else {
                        self.draft_title.clear();
                        self.draft_notebook.clear();
                        self.editor_content = text_editor::Content::new();
                        self.markdown_items.clear();
                    }
                }
                self.schedule_auto_sync()
            }

            // --- Editor ---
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
                    return self.schedule_auto_sync();
                }
                Task::none()
            }
            Message::SaveInPlace => {
                if self.save_current_draft(true) {
                    return self.schedule_auto_sync();
                }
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
                        return self.schedule_auto_sync();
                    }
                }
                Task::none()
            }
            Message::CopyActiveEntry => {
                if let Some(entry) = self.active_entry() {
                    let formatted = format_entry_for_clipboard(entry, self.config.language);
                    self.show_toast(I18n::MsgCopied.tr(self.config.language), false);
                    return iced::clipboard::write(formatted);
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
                        return self.schedule_auto_sync();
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
                    Task::none()
                } else {
                    let next_id = self.journal.entries.first().map(|e| e.id);
                    self.selected_id = next_id;
                    self.is_editing = false;
                    self.is_preview = false;
                    self.is_dirty = false;
                    self.refresh_metadata_caches();
                    self.refresh_fts_cache();
                    if let Some(nid) = next_id {
                        self.sync_draft_from_entry(nid);
                    } else {
                        self.draft_title.clear();
                        self.draft_notebook.clear();
                        self.editor_content = text_editor::Content::new();
                        self.markdown_items.clear();
                    }
                    self.schedule_auto_sync()
                }
            }
            Message::SaveAndProceed(pending) => {
                if self.save_current_draft(true) {
                    self.confirm_dialog = None;
                    let sync_task = self.schedule_auto_sync();
                    let next_task = self.execute_pending(pending);
                    return Task::batch([sync_task, next_task]);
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
            Message::ToggleFormatBarAlwaysVisible(v) => {
                self.config.format_bar_always_visible = v;
                let target = if v { 1.0 } else { 0.0 };
                self.format_bar_target = target;
                self.format_bar_reveal = target;
                self.persist_config();
                Task::none()
            }
            Message::WindowResized(size) => {
                self.window_size = size;
                Task::none()
            }
            Message::CursorMoved(pos) => {
                if self.is_editing && !self.is_preview && !self.config.format_bar_always_visible {
                    let dx = (self.window_size.width - pos.x).max(0.0);
                    let center_y = self.window_size.height * 0.56;
                    let dy = ((pos.y - center_y).abs() - 150.0).max(0.0);
                    let dist = (dx * dx + dy * dy).sqrt();
                    let raw = if dist <= 64.0 {
                        1.0
                    } else {
                        (1.0 - (dist - 64.0) / 145.0).clamp(0.0, 1.0)
                    };
                    // Smoothstep easing for tactile proximity response
                    self.format_bar_target = raw * raw * (3.0 - 2.0 * raw);
                }
                Task::none()
            }
            Message::CursorLeft => {
                if !self.config.format_bar_always_visible {
                    self.format_bar_target = 0.0;
                }
                Task::none()
            }
            Message::FormatBarFrame => {
                let diff = self.format_bar_target - self.format_bar_reveal;
                if diff.abs() <= 0.005 {
                    self.format_bar_reveal = self.format_bar_target;
                } else {
                    self.format_bar_reveal += diff * 0.24;
                }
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

            // --- Unified Export Modal (v4 #7, #10, #11) ---
            Message::OpenExportModal(override_scope) => {
                self.menu_open = false;
                self.refresh_metadata_caches();
                self.export_scope = override_scope.unwrap_or_else(|| {
                    if !self.selected_ids.is_empty() {
                        ExportScope::Selected
                    } else if let Some(ref tag) = self.selected_tag {
                        ExportScope::Tag(tag.clone())
                    } else if let Some(ref nb) = self.selected_notebook {
                        ExportScope::Notebook(nb.clone())
                    } else {
                        ExportScope::All
                    }
                });
                self.export_open = true;
                Task::none()
            }
            Message::CloseExportModal => {
                self.export_open = false;
                Task::none()
            }
            Message::ExportScopeChanged(scope) => {
                self.export_scope = scope;
                Task::none()
            }
            Message::ExportFormatChanged(fmt) => {
                self.export_format = fmt;
                Task::none()
            }
            Message::ExportSeparateChanged(sep) => {
                self.export_separate = sep;
                Task::none()
            }
            Message::SubmitExport => {
                let (entries, scope_label) = self.resolve_export_entries();
                let format = self.export_format;
                let separate = self.export_separate;
                let lang = self.config.language;
                self.export_open = false;
                Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || {
                            DataManager::export_entries_with_options(
                                &entries,
                                &scope_label,
                                format,
                                separate,
                                lang,
                            )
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

            // --- Symmetric Import Preview Modal (v4 #12) ---
            Message::OpenImportModal => {
                self.menu_open = false;
                self.refresh_metadata_caches();
                self.import_open = true;
                Task::none()
            }
            Message::CloseImportModal => {
                self.import_open = false;
                self.import_source_label = None;
                self.import_staged_entries.clear();
                self.import_preview = None;
                self.import_target_notebook.clear();
                self.import_extra_tag.clear();
                Task::none()
            }
            Message::PickImportFiles => {
                let lang = self.config.language;
                Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || DataManager::pick_import_files(lang))
                            .await
                            .unwrap_or_else(|e| Err(format!("Task error: {e}")))
                    },
                    Message::ImportStagedResult,
                )
            }
            Message::PickImportFolder => {
                let lang = self.config.language;
                Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || DataManager::pick_import_folder(lang))
                            .await
                            .unwrap_or_else(|e| Err(format!("Task error: {e}")))
                    },
                    Message::ImportStagedResult,
                )
            }
            Message::ImportStagedResult(res) => {
                match res {
                    Ok(Some((label, entries))) => match self.journal.preview_import(&entries) {
                        Ok(prev) => {
                            self.import_source_label = Some(label);
                            self.import_staged_entries = entries;
                            self.import_preview = Some(prev);
                        }
                        Err(e) => self.show_toast(e, true),
                    },
                    Ok(None) => {}
                    Err(e) => self.show_toast(e, true),
                }
                Task::none()
            }
            Message::ImportTargetNotebookChanged(nb) => {
                self.import_target_notebook = nb;
                Task::none()
            }
            Message::ImportExtraTagChanged(tag) => {
                self.import_extra_tag = tag;
                Task::none()
            }
            Message::ConfirmStagedImport => {
                let staged = std::mem::take(&mut self.import_staged_entries);
                let target_nb = if self.import_target_notebook.trim().is_empty() {
                    None
                } else {
                    Some(self.import_target_notebook.clone())
                };
                let extra_tag = if self.import_extra_tag.trim().is_empty() {
                    None
                } else {
                    Some(self.import_extra_tag.clone())
                };
                self.import_open = false;
                self.import_source_label = None;
                self.import_preview = None;
                self.import_target_notebook.clear();
                self.import_extra_tag.clear();

                match self.journal.import_entries_with_options(
                    staged,
                    target_nb.as_deref(),
                    extra_tag.as_deref(),
                ) {
                    Ok(stats) => {
                        self.refresh_metadata_caches();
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
                        return self.schedule_auto_sync();
                    }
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

            // --- LAN Sync, QR Pairing & Automatic Sync (v4 #1, #2) ---
            Message::OpenSync => {
                self.menu_open = false;
                self.settings_open = false;
                self.about_open = false;
                self.sync_peers = self.journal.list_peers().unwrap_or_default();
                self.last_sync_time = latest_peer_sync_hhmm(&self.sync_peers);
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
                        if self.mdns_watcher.is_none() {
                            self.mdns_watcher = self
                                .journal
                                .storage()
                                .device_id()
                                .ok()
                                .and_then(MdnsPeerWatcher::start);
                        }
                        self.show_toast(
                            format!(
                                "{}: {}",
                                I18n::MsgSyncPairedSuccess.tr(lang),
                                peer.device_name
                            ),
                            false,
                        );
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
                        let hhmm = format!(
                            "{:02}:{:02}",
                            report.synced_at.hour(),
                            report.synced_at.minute()
                        );
                        self.last_sync_time = Some(hhmm.clone());
                        let total = report.local_applied.total_changes()
                            + report.remote_applied.total_changes();
                        if total == 0 {
                            self.show_toast(
                                format!(
                                    "{} · {hhmm} ({})",
                                    I18n::MsgSyncNoChanges.tr(lang),
                                    report.peer_name
                                ),
                                false,
                            );
                        } else {
                            self.show_toast(
                                format!(
                                    "{} · {hhmm}: {} (+{}, ~{}, -{})",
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
            Message::AutoSyncTick(seq) => {
                if seq != self.autosync_seq || self.sync_busy || self.sync_peers.is_empty() {
                    return Task::none();
                }
                let storage = self.journal.storage().clone();
                Task::perform(
                    async move {
                        sync_all_reachable_peers(&storage, Duration::from_millis(2500)).await
                    },
                    Message::AutoSyncFinished,
                )
            }
            Message::AutoSyncFinished(reports) => {
                if reports.is_empty() {
                    return Task::none();
                }
                self.reload_after_sync();
                let lang = self.config.language;
                let mut total_local_added = 0usize;
                let mut total_local_updated = 0usize;
                let mut total_local_deleted = 0usize;
                let mut total_remote = 0usize;
                let mut last_hhmm = String::new();
                let mut peer_label = String::new();
                for r in reports {
                    total_local_added += r.local_applied.added;
                    total_local_updated += r.local_applied.updated;
                    total_local_deleted += r.local_applied.deleted;
                    total_remote += r.remote_applied.total_changes();
                    last_hhmm = format!("{:02}:{:02}", r.synced_at.hour(), r.synced_at.minute());
                    peer_label = r.peer_name;
                }
                if !last_hhmm.is_empty() {
                    self.last_sync_time = Some(last_hhmm.clone());
                }
                if total_local_added + total_local_updated + total_local_deleted + total_remote > 0
                {
                    self.show_toast(
                        format!(
                            "{} · {last_hhmm}: {peer_label} (+{total_local_added}, ~{total_local_updated}, -{total_local_deleted})",
                            I18n::LblLastSynced.tr(lang)
                        ),
                        false,
                    );
                }
                Task::none()
            }
            Message::UnpairPeer(peer_id) => {
                if let Err(e) = self.journal.storage().remove_peer(peer_id) {
                    self.show_toast(e, true);
                } else {
                    self.sync_peers = self.journal.list_peers().unwrap_or_default();
                    self.last_sync_time = latest_peer_sync_hhmm(&self.sync_peers);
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

                // Incoming sync events from paired peers connecting to our listener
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
                            if self.mdns_watcher.is_none() {
                                self.mdns_watcher = self
                                    .journal
                                    .storage()
                                    .device_id()
                                    .ok()
                                    .and_then(MdnsPeerWatcher::start);
                            }
                            self.show_toast(
                                format!(
                                    "{}: {}",
                                    I18n::MsgSyncPairedSuccess.tr(lang),
                                    peer.device_name
                                ),
                                false,
                            );
                        }
                        SyncServerEvent::Synced {
                            peer_name,
                            stats,
                            synced_at,
                        } => {
                            self.reload_after_sync();
                            let hhmm = format!("{:02}:{:02}", synced_at.hour(), synced_at.minute());
                            self.last_sync_time = Some(hhmm.clone());
                            if stats.total_changes() > 0 {
                                self.show_toast(
                                    format!(
                                        "{} · {hhmm}: {} (+{}, ~{}, -{})",
                                        I18n::LblLastSynced.tr(lang),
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

                // mDNS peer appearance trigger: when a paired device opens on Wi-Fi, auto-sync!
                let mut discovered_paired = false;
                if let Some(ref watcher) = self.mdns_watcher {
                    for (peer_id, ep) in watcher.drain_discovered() {
                        if let Some(peer) = self
                            .sync_peers
                            .iter_mut()
                            .find(|p| p.peer_id == peer_id)
                        {
                            peer.last_endpoint = Some(ep.clone());
                            let _ = self.journal.storage().upsert_peer(peer);
                            discovered_paired = true;
                        }
                    }
                }

                if let Some((_, _, created)) = &self.toast {
                    if now.duration_since(*created) > Duration::from_secs(4) {
                        self.toast = None;
                    }
                }

                if discovered_paired && !self.sync_busy {
                    let storage = self.journal.storage().clone();
                    return Task::perform(
                        async move {
                            sync_all_reachable_peers(&storage, Duration::from_millis(2500)).await
                        },
                        Message::AutoSyncFinished,
                    );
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
                        } else if self.export_open {
                            self.export_open = false;
                        } else if self.import_open {
                            return self.update(Message::CloseImportModal);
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
                        } else if self.selection_mode {
                            return self.update(Message::ClearSelection);
                        } else if !self.search_query.is_empty() {
                            self.search_query.clear();
                            self.refresh_fts_cache();
                        }
                    }
                }
                Task::none()
            }
        }
    }
}
