use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use iced::border::Radius;
use iced::keyboard::{self, key::Named, Modifiers};
use iced::widget::{
    Id, Space, button, canvas, column, container, markdown, row, rule, scrollable, stack, text,
    text_editor, text_input,
};
use iced::window;
use iced::{Alignment, Background, Border, Color, Element, Font, Length, Padding, Shadow, Size, Subscription, Task, Theme};

use crate::core::audio::{
    AudioPlayer, PlaybackState, RecordingHandle, compute_waveform_peaks, load_wav_as_16k_f32,
};
use crate::core::configuration::ExConfig;
use crate::core::data::DataManager;
use crate::core::entry::{Date, Entry};
use crate::core::i18n::{I18n, Language};
use crate::core::journal::Journal;
use crate::core::stt::{download_model, is_model_downloaded, model_path, transcribe_samples};
use crate::ui::calendar::{calendar_island, next_month, prev_month};
use crate::ui::design::canvas_bg::AtmosphericBg;
use crate::ui::design::fonts::{self, FontChoice};
use crate::ui::design::icons;
use crate::ui::design::reticle::reticle;
use crate::ui::design::theme::{SystemMode, ThemePalette};
use crate::ui::design::window_frame::{resize_overlay, titlebar_island};
use crate::ui::editor::{
    EditorActions, EditorStateView, MdFormat, apply_md_format, view_editor,
};
use crate::ui::modals::{
    ConfirmDialog, ModelOption, PendingAction, SettingsActions, SettingsViewProps, SttLangOption,
    about_modal, app_menu_overlay, confirm_modal, date_picker_overlay, settings_modal,
    toast_banner,
};

const APP_ICON_PNG: &[u8] = include_bytes!("../data/assets/Journal_Icon.png");
const SEARCH_INPUT_ID: &str = "journal_search_input";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum RecordingKind {
    VoiceMemo,
    Dictation,
}

pub struct AppState {
    journal: Journal,
    config: ExConfig,
    palette: ThemePalette,
    bg_cache: canvas::Cache,

    selected_id: Option<u64>,
    search_query: String,
    search_id: Id,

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
    editor_content: text_editor::Content,
    markdown_items: Vec<markdown::Item>,
    preview_items: Vec<markdown::Item>,

    date_picker_open: bool,
    picker_year: i32,
    picker_month: u32,
    autosave_seq: u64,

    menu_open: bool,
    settings_open: bool,
    about_open: bool,
    confirm_dialog: Option<ConfirmDialog>,
    toast: Option<(String, bool, Instant)>,

    recording_kind: Option<RecordingKind>,
    recording_handle: Option<RecordingHandle>,
    recording_started_at: Option<Instant>,
    recording_secs: u32,
    live_levels: Vec<f32>,
    dictation_transcribing: bool,
    transcribing_voice_id: Option<u64>,

    audio_player: AudioPlayer,
    playback_state: PlaybackState,
    waveform_peaks: HashMap<u64, Vec<f32>>,

    downloading_model: Option<String>,
    download_progress_shared: Option<Arc<Mutex<(u64, u64)>>>,
    download_progress: Option<(u64, u64)>,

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
    SelectEntry(u64),
    SearchChanged(String),
    ClearSearch,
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
    DeleteEntryClicked,
    TitleChanged(String),
    TimeChanged(String),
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

    // Audio & STT
    ToggleVoiceRecord,
    ToggleDictation,
    VoicePlay(u64),
    VoiceSeek(u64, f32),
    VoiceTranscribe(u64),
    VoiceDelete(u64),
    InsertTranscript(String),
    DictationFinished(Result<String, String>),
    VoiceTranscribed(u64, u64, Result<String, String>),

    // Modals & settings
    ToggleMenu,
    OpenSettings,
    CloseSettings,
    OpenAbout,
    CloseAbout,
    ConfirmCancel,
    ConfirmDelete(u64),
    SaveAndProceed(PendingAction),
    DiscardAndProceed(PendingAction),

    SelectTheme(SystemMode),
    SelectFont(FontChoice),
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
    ImportFinished(Result<Option<Vec<Entry>>, String>),
    ExportData,
    ExportFinished(Result<bool, String>),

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
        let mut state = Self {
            journal,
            config,
            palette,
            bg_cache: canvas::Cache::new(),
            selected_id: first_id,
            search_query: String::new(),
            search_id: Id::new(SEARCH_INPUT_ID),
            show_calendar: false,
            cal_year: now.year as i32,
            cal_month: now.month as u32,
            selected_day: None,
            is_editing: false,
            is_preview: false,
            is_dirty: false,
            draft_title: String::new(),
            draft_date: now.date_input_value(),
            draft_time: now.time_input_value(),
            editor_content: text_editor::Content::new(),
            markdown_items: Vec::new(),
            preview_items: Vec::new(),
            date_picker_open: false,
            picker_year: now.year as i32,
            picker_month: now.month as u32,
            autosave_seq: 0,
            menu_open: false,
            settings_open: false,
            about_open: false,
            confirm_dialog: None,
            toast: None,
            recording_kind: None,
            recording_handle: None,
            recording_started_at: None,
            recording_secs: 0,
            live_levels: vec![0.08; 48],
            dictation_transcribing: false,
            transcribing_voice_id: None,
            audio_player: AudioPlayer::new(),
            playback_state: PlaybackState::default(),
            waveform_peaks: HashMap::new(),
            downloading_model: None,
            download_progress_shared: None,
            download_progress: None,
            last_titlebar_click: None,
        };

        if let Some(id) = first_id {
            state.sync_draft_from_entry(id);
        }

        (state, Task::none())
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

        let needs_fast_tick = self.recording_handle.is_some() || self.playback_state.is_playing;
        let needs_slow_tick = self.downloading_model.is_some() || self.toast.is_some();

        if needs_fast_tick {
            subs.push(iced::time::every(Duration::from_millis(50)).map(Message::Tick));
        } else if needs_slow_tick {
            subs.push(iced::time::every(Duration::from_millis(160)).map(Message::Tick));
        }

        Subscription::batch(subs)
    }

    fn active_entry(&self) -> Option<&Entry> {
        let id = self.selected_id?;
        self.journal.entries.iter().find(|e| e.id == id)
    }

    fn sync_draft_from_entry(&mut self, entry_id: u64) {
        if let Some(entry) = self.journal.entries.iter().find(|e| e.id == entry_id).cloned() {
            self.selected_id = Some(entry.id);
            self.draft_title = entry.title.clone();
            self.draft_date = entry.date.date_input_value();
            self.draft_time = entry.date.time_input_value();
            self.picker_year = entry.date.year as i32;
            self.picker_month = entry.date.month as u32;
            self.editor_content = text_editor::Content::with_text(&entry.content);
            self.markdown_items = markdown::parse(&entry.content).collect();
            self.preview_items.clear();
            self.is_dirty = false;
            self.date_picker_open = false;

            for vn in &entry.voice_notes {
                if !self.waveform_peaks.contains_key(&vn.id) {
                    let peaks = compute_waveform_peaks(&vn.filename, 56)
                        .unwrap_or_else(|_| vec![0.22; 48]);
                    self.waveform_peaks.insert(vn.id, peaks);
                }
            }
        }
    }

    fn show_toast(&mut self, msg: impl Into<String>, is_error: bool) {
        self.toast = Some((msg.into(), is_error, Instant::now()));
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
        let parsed_date =
            Date::from_inputs(&self.draft_date, &self.draft_time).unwrap_or(fallback_date);
        let title = self.draft_title.clone();
        let content = self.editor_content.text();

        match self.journal.update_entry(id, title, parsed_date, content.clone()) {
            Ok(()) => {
                self.draft_date = parsed_date.date_input_value();
                self.draft_time = parsed_date.time_input_value();
                self.markdown_items = markdown::parse(&content).collect();
                if self.is_preview {
                    self.preview_items = markdown::parse(&content).collect();
                }
                self.is_dirty = false;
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

    fn perform_new_entry(&mut self) -> u64 {
        let now = Date::now();
        let initial_date = if let Some((y, m, d)) = self.selected_day {
            Date::new(y as u16, m as u16, d as u16, now.hour, now.minute)
        } else {
            now
        };

        match self
            .journal
            .add_entry(String::new(), String::new(), Some(initial_date))
        {
            Ok(id) => {
                self.sync_draft_from_entry(id);
                self.is_editing = true;
                self.is_preview = false;
                self.date_picker_open = false;
                id
            }
            Err(e) => {
                self.show_toast(e, true);
                0
            }
        }
    }

    fn execute_pending(&mut self, pending: PendingAction) -> Task<Message> {
        match pending {
            PendingAction::SelectEntry(id) => {
                self.audio_player.stop();
                self.playback_state = PlaybackState::default();
                self.is_editing = false;
                self.is_preview = false;
                self.sync_draft_from_entry(id);
                Task::none()
            }
            PendingAction::NewEntry => {
                self.audio_player.stop();
                self.playback_state = PlaybackState::default();
                self.perform_new_entry();
                Task::none()
            }
            PendingAction::CloseApp => {
                self.audio_player.stop();
                window::oldest().and_then(window::close)
            }
        }
    }

    fn filtered_entries(&self) -> Vec<&Entry> {
        let q = self.search_query.trim().to_lowercase();
        let lang = self.config.language;
        self.journal
            .entries
            .iter()
            .filter(|e| {
                if let Some((y, m, d)) = self.selected_day {
                    if !e.date.same_calendar_day(y as u16, m as u16, d as u16) {
                        return false;
                    }
                }
                if q.is_empty() {
                    return true;
                }
                e.title.to_lowercase().contains(&q)
                    || e.content.to_lowercase().contains(&q)
                    || e.date.get_date().to_lowercase().contains(&q)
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
                    self.audio_player.stop();
                    window::oldest().and_then(window::close)
                }
            }
            Message::CloseRequested(id) => {
                if self.is_dirty {
                    self.confirm_dialog =
                        Some(ConfirmDialog::UnsavedChanges(PendingAction::CloseApp));
                    Task::none()
                } else {
                    self.audio_player.stop();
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
                Task::none()
            }
            Message::ClearSearch => {
                self.search_query.clear();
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
                let tuple = (now.year as i32, now.month as u32, now.day as u32);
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
                self.picker_year = now.year as i32;
                self.picker_month = now.month as u32;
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

            // --- Audio & STT ---
            Message::ToggleVoiceRecord => {
                if self.recording_kind == Some(RecordingKind::VoiceMemo) {
                    if let Some(handle) = self.recording_handle.take() {
                        self.recording_kind = None;
                        self.recording_started_at = None;
                        self.recording_secs = 0;

                        match handle.stop_and_save(true) {
                            Ok(rec) => {
                                let target_id = match self.selected_id {
                                    Some(id) => id,
                                    None => self.perform_new_entry(),
                                };
                                if target_id != 0 {
                                    match self.journal.add_voice_note(
                                        target_id,
                                        rec.filename.clone(),
                                        rec.duration_secs,
                                        None,
                                    ) {
                                        Ok(vn) => {
                                            let peaks = compute_waveform_peaks(&vn.filename, 56)
                                                .unwrap_or_else(|_| vec![0.25; 48]);
                                            self.waveform_peaks.insert(vn.id, peaks);
                                            self.show_toast(
                                                I18n::MsgSaved.tr(self.config.language),
                                                false,
                                            );
                                        }
                                        Err(e) => self.show_toast(e, true),
                                    }
                                }
                            }
                            Err(e) => self.show_toast(e, true),
                        }
                    }
                    Task::none()
                } else if self.recording_handle.is_none() {
                    if self.selected_id.is_none() {
                        self.perform_new_entry();
                    }
                    match RecordingHandle::start() {
                        Ok(handle) => {
                            self.recording_kind = Some(RecordingKind::VoiceMemo);
                            self.recording_handle = Some(handle);
                            self.recording_started_at = Some(Instant::now());
                            self.recording_secs = 0;
                        }
                        Err(e) => self.show_toast(e, true),
                    }
                    Task::none()
                } else {
                    Task::none()
                }
            }
            Message::ToggleDictation => {
                if self.recording_kind == Some(RecordingKind::Dictation) {
                    if let Some(handle) = self.recording_handle.take() {
                        self.recording_kind = None;
                        self.recording_started_at = None;
                        self.recording_secs = 0;

                        if !is_model_downloaded(&self.config.whisper_model) {
                            let _ = handle.stop_and_save(false);
                            self.show_toast(I18n::MsgModelMissing.tr(self.config.language), true);
                            self.settings_open = true;
                            return Task::none();
                        }

                        match handle.stop_and_save(false) {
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
                    }
                    Task::none()
                } else if self.recording_handle.is_none() {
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
                            self.recording_kind = Some(RecordingKind::Dictation);
                            self.recording_handle = Some(handle);
                            self.recording_started_at = Some(Instant::now());
                            self.recording_secs = 0;
                        }
                        Err(e) => self.show_toast(e, true),
                    }
                    Task::none()
                } else {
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
            Message::VoicePlay(voice_id) => {
                if self.playback_state.active_voice_id == Some(voice_id) {
                    self.audio_player.toggle_pause();
                    self.playback_state = self.audio_player.snapshot();
                } else if let Some(entry) = self.active_entry().cloned() {
                    if let Some(vn) = entry.voice_notes.into_iter().find(|v| v.id == voice_id) {
                        if !self.waveform_peaks.contains_key(&voice_id) {
                            let peaks = compute_waveform_peaks(&vn.filename, 56)
                                .unwrap_or_else(|_| vec![0.25; 48]);
                            self.waveform_peaks.insert(voice_id, peaks);
                        }
                        self.audio_player
                            .play(voice_id, vn.filename, vn.duration_secs);
                        self.playback_state = self.audio_player.snapshot();
                    }
                }
                Task::none()
            }
            Message::VoiceSeek(voice_id, ratio) => {
                if self.playback_state.active_voice_id != Some(voice_id) {
                    let _ = self.update(Message::VoicePlay(voice_id));
                }
                self.audio_player.seek(ratio);
                self.playback_state = self.audio_player.snapshot();
                Task::none()
            }
            Message::VoiceTranscribe(voice_id) => {
                if !is_model_downloaded(&self.config.whisper_model) {
                    self.show_toast(I18n::MsgModelMissing.tr(self.config.language), true);
                    self.settings_open = true;
                    return Task::none();
                }
                let Some(entry) = self.active_entry().cloned() else {
                    return Task::none();
                };
                let Some(vn) = entry.voice_notes.into_iter().find(|v| v.id == voice_id) else {
                    return Task::none();
                };
                self.transcribing_voice_id = Some(voice_id);
                let mpath = model_path(&self.config.whisper_model);
                let stt_lang = self.config.stt_language.clone();
                let entry_id = entry.id;
                let fname = vn.filename;

                Task::perform(
                    async move {
                        let res = tokio::task::spawn_blocking(move || {
                            let samples = load_wav_as_16k_f32(&fname)?;
                            transcribe_samples(&mpath, &samples, &stt_lang)
                        })
                        .await
                        .unwrap_or_else(|e| Err(format!("Task error: {e}")));
                        (entry_id, voice_id, res)
                    },
                    |(eid, vid, r)| Message::VoiceTranscribed(eid, vid, r),
                )
            }
            Message::VoiceTranscribed(entry_id, voice_id, res) => {
                self.transcribing_voice_id = None;
                match res {
                    Ok(txt) => {
                        let clean = txt.trim().to_string();
                        if let Err(e) = self
                            .journal
                            .update_voice_transcript(entry_id, voice_id, clean)
                        {
                            self.show_toast(e, true);
                        }
                    }
                    Err(e) => self.show_toast(e, true),
                }
                Task::none()
            }
            Message::VoiceDelete(voice_id) => {
                if let Some(entry_id) = self.selected_id {
                    if self.playback_state.active_voice_id == Some(voice_id) {
                        self.audio_player.stop();
                        self.playback_state = PlaybackState::default();
                    }
                    if let Err(e) = self.journal.remove_voice_note(entry_id, voice_id) {
                        self.show_toast(e, true);
                    } else {
                        self.waveform_peaks.remove(&voice_id);
                    }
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
                if let Some(entry) = self.journal.entries.iter().find(|e| e.id == id) {
                    for vn in &entry.voice_notes {
                        if self.playback_state.active_voice_id == Some(vn.id) {
                            self.audio_player.stop();
                            self.playback_state = PlaybackState::default();
                        }
                        self.waveform_peaks.remove(&vn.id);
                    }
                }
                if let Err(e) = self.journal.remove_entry(id) {
                    self.show_toast(e, true);
                } else {
                    let next_id = self.journal.entries.first().map(|e| e.id);
                    self.selected_id = next_id;
                    self.is_editing = false;
                    self.is_preview = false;
                    self.is_dirty = false;
                    if let Some(nid) = next_id {
                        self.sync_draft_from_entry(nid);
                    } else {
                        self.draft_title.clear();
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
            Message::SelectFont(fc) => {
                self.config.font_choice = fc;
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
            Message::ImportFinished(res) => {
                match res {
                    Ok(Some(incoming)) => match self.journal.import_entries(incoming) {
                        Ok(stats) => {
                            let msg = I18n::MsgImportSuccess
                                .tr(self.config.language)
                                .replace("{}", &stats.added.to_string());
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
                    Ok(None) => self.show_toast(I18n::MsgImportNone.tr(self.config.language), false),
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

            // --- Subscriptions ---
            Message::Tick(now) => {
                if let Some(handle) = &self.recording_handle {
                    if let Some(started) = self.recording_started_at {
                        self.recording_secs = now.duration_since(started).as_secs() as u32;
                    }
                    if let Ok(lv) = handle.levels().lock() {
                        self.live_levels.clone_from(&lv);
                    }
                }

                let snap = self.audio_player.snapshot();
                if snap.last_error.is_some() && snap.last_error != self.playback_state.last_error {
                    if let Some(ref err) = snap.last_error {
                        self.show_toast(err.clone(), true);
                    }
                }
                self.playback_state = snap;

                if let Some(ref shared) = self.download_progress_shared {
                    if let Ok(g) = shared.lock() {
                        self.download_progress = Some(*g);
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
                                    return iced::widget::operation::focus(
                                        self.search_id.clone(),
                                    );
                                }
                                _ => {}
                            }
                        }
                    } else if matches!(key, keyboard::Key::Named(Named::Escape)) {
                        if self.confirm_dialog.is_some() {
                            self.confirm_dialog = None;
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
        let ui_font = self.config.font_choice.regular();
        let ui_semibold = self.config.font_choice.semibold();
        let mono_font = self.config.font_choice.mono();

        let titlebar = titlebar_island(
            pal,
            I18n::AppTitle.tr(lang),
            ui_semibold,
            self.menu_open,
            Message::ToggleMenu,
            Message::TitlebarPressed,
            Message::MinimizeWindow,
            Message::ToggleMaximize,
            Message::RequestCloseApp,
        );

        let sidebar = self.view_sidebar(pal, lang, ui_font, ui_semibold, mono_font);
        let workspace = self.view_workspace(pal, lang, ui_font, ui_semibold, mono_font);

        let shell = container(
            column![
                titlebar,
                row![sidebar, workspace]
                    .spacing(10)
                    .width(Length::Fill)
                    .height(Length::Fill),
            ]
            .spacing(10)
            .width(Length::Fill)
            .height(Length::Fill),
        )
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
                (d.year as i32, d.month as u32, d.day as u32)
            });
            layers.push(date_picker_overlay(
                pal,
                lang,
                ui_font,
                ui_semibold,
                mono_font,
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
                ui_font,
                ui_semibold,
                mono_font,
                Message::CloseOverlays,
                Message::Noop,
                Message::SelectTheme,
                Message::ImportData,
                Message::ExportData,
                Message::OpenSettings,
                Message::OpenAbout,
            ));
        }

        if self.settings_open {
            layers.push(settings_modal(
                SettingsViewProps {
                    pal,
                    mode: self.config.theme,
                    lang,
                    font_choice: self.config.font_choice,
                    ui_font,
                    ui_semibold,
                    mono_font,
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
                    on_select_font: Message::SelectFont,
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
                ui_font,
                ui_semibold,
                mono_font,
                Message::CloseAbout,
                Message::Noop,
            ));
        }

        if let Some(ref dlg) = self.confirm_dialog {
            layers.push(confirm_modal(
                pal,
                lang,
                ui_font,
                ui_semibold,
                dlg,
                Message::ConfirmCancel,
                Message::Noop,
                Message::ConfirmDelete,
                Message::SaveAndProceed,
                Message::DiscardAndProceed,
            ));
        }

        if let Some((ref msg, is_err, _)) = self.toast {
            layers.push(toast_banner(pal, msg, is_err, ui_semibold));
        }

        layers.push(resize_overlay(Message::DragResize));

        stack(layers)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn view_sidebar<'a>(
        &'a self,
        pal: &ThemePalette,
        lang: Language,
        ui_font: Font,
        ui_semibold: Font,
        mono_font: Font,
    ) -> Element<'a, Message> {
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
                            .font(ui_semibold),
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
                .font(ui_font)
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
                .font(ui_semibold)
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
                        .font(mono_font),
                )
                .padding([3, 8])
                .style(move |_t, s| pal_chip.active_pill_btn_style(s))
                .on_press(Message::CalShowAll),
            );
        }

        header_row = header_row.push(
            container(
                text(format!("{}", filtered.len()))
                    .size(11)
                    .font(mono_font)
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
                        .font(ui_font)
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

                let voice_badge: Option<Element<'_, Message>> = if !entry.voice_notes.is_empty() {
                    Some(
                        row![
                            icons::icon(icons::WAVEFORM, 11.0, pal.accent_solid),
                            text(format!("{}", entry.voice_notes.len()))
                                .size(10)
                                .font(mono_font)
                                .color(pal.accent_solid),
                        ]
                        .spacing(3)
                        .align_y(Alignment::Center)
                        .into(),
                    )
                } else {
                    None
                };

                let mut card_body = if has_title {
                    let mut top_meta = row![
                        text(entry.date.date_input_value())
                            .size(11)
                            .font(mono_font)
                            .color(if is_sel {
                                pal.accent_solid
                            } else {
                                pal.txt_secondary
                            }),
                        Space::new().width(Length::Fill),
                    ]
                    .align_y(Alignment::Center);
                    if let Some(badge) = voice_badge {
                        top_meta = top_meta.push(badge);
                    }
                    column![
                        top_meta,
                        text(truncate_chars(&entry.title, 34))
                            .size(13)
                            .font(ui_semibold)
                            .color(pal.txt_primary),
                    ]
                    .spacing(4)
                    .width(Length::Fill)
                } else {
                    let mut heading_row = row![
                        text(entry.date.format_human(lang))
                            .size(13)
                            .font(ui_semibold)
                            .color(if is_sel {
                                pal.accent_solid
                            } else {
                                pal.txt_primary
                            }),
                        Space::new().width(Length::Fill),
                    ]
                    .align_y(Alignment::Center);
                    if let Some(badge) = voice_badge {
                        heading_row = heading_row.push(badge);
                    }
                    column![heading_row].spacing(4).width(Length::Fill)
                };

                if !snippet.is_empty() {
                    card_body = card_body.push(
                        text(snippet)
                            .size(11)
                            .font(ui_font)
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

        let mut side_col = column![top_actions, search_bar].spacing(10).height(Length::Fill);

        if show_cal {
            side_col = side_col.push(calendar_island(
                pal,
                lang,
                ui_font,
                ui_semibold,
                mono_font,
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

    fn view_workspace<'a>(
        &'a self,
        pal: &'a ThemePalette,
        lang: Language,
        ui_font: Font,
        ui_semibold: Font,
        mono_font: Font,
    ) -> Element<'a, Message> {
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
                editor_content: &self.editor_content,
                markdown_items: &self.markdown_items,
                preview_items: &self.preview_items,
                lang,
                pal,
                ui_font,
                ui_semibold,
                mono_font,
                recording_voice: self.recording_kind == Some(RecordingKind::VoiceMemo),
                recording_dictation: self.recording_kind == Some(RecordingKind::Dictation),
                recording_secs: self.recording_secs,
                live_levels: &self.live_levels,
                dictation_transcribing: self.dictation_transcribing,
                transcribing_voice_id: self.transcribing_voice_id,
                playback: &self.playback_state,
                waveform_peaks: &self.waveform_peaks,
            },
            EditorActions {
                on_new_entry: Message::NewEntryClicked,
                on_edit: Message::StartEdit,
                on_save: Message::SaveButtonClicked,
                on_cancel_edit: Message::CancelEdit,
                on_toggle_preview: Message::TogglePreview,
                on_delete_entry: Message::DeleteEntryClicked,
                on_toggle_date_picker: Message::ToggleDatePicker,
                on_toggle_voice_record: Message::ToggleVoiceRecord,
                on_toggle_dictation: Message::ToggleDictation,
                on_title_change: Message::TitleChanged,
                on_time_change: Message::TimeChanged,
                on_editor_action: Message::EditorAction,
                on_md_format: Message::ApplyMdFormat,
                on_link_click: Message::LinkClicked,
                on_voice_play: Message::VoicePlay,
                on_voice_seek: Message::VoiceSeek,
                on_voice_transcribe: Message::VoiceTranscribe,
                on_voice_delete: Message::VoiceDelete,
                on_insert_transcript: Message::InsertTranscript,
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
    let initial_cfg = ExConfig::load();
    let mut builder = iced::application(AppState::boot, AppState::update, AppState::view)
        .title(AppState::title)
        .theme(AppState::theme)
        .subscription(AppState::subscription)
        .default_font(initial_cfg.font_choice.regular())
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
