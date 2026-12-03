use std::fmt;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    Uk,
    En,
    Pl,
}

impl Language {
    pub const ALL: &'static [Language] = &[Language::Uk, Language::En, Language::Pl];
}

impl fmt::Display for Language {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Language::Uk => write!(f, "Українська"),
            Language::En => write!(f, "English"),
            Language::Pl => write!(f, "Polski"),
        }
    }
}

impl Default for Language {
    fn default() -> Self {
        Language::Uk
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum I18n {
    // 1. Заголовки
    AppTitle,
    SidebarTitle,

    // 2. Елементи управління (Кнопки та меню)
    BtnAddEntry,
    BtnSettings,
    BtnImport,
    BtnExport,
    BtnAbout,
    BtnConfirmDelete,
    BtnCancel,
    BtnSave,
    BtnDiscard,
    BtnShowAll,
    BtnToday,
    BtnPreview,
    BtnEdit,
    BtnRecordVoice,
    BtnStopRecording,
    BtnDictate,
    BtnStopDictate,
    BtnTranscribe,
    BtnDownloadModel,
    BtnDeleteVoice,
    BtnPlay,
    BtnPause,

    // 3. Підказки (Placeholders)
    PlaceholderSearch,
    PlaceholderTitle,
    PlaceholderContent,

    // 4. Повідомлення та порожні стани
    MsgNoEntries,
    MsgNotFound,
    MsgSelectOrCreate,
    MsgEntryEmpty,
    MsgUntitled,
    MsgDeleteConfirmTitle,
    MsgDeleteConfirmBody,
    MsgUnsavedTitle,
    MsgUnsavedBody,
    MsgSaved,
    MsgUnsavedChanges,
    MsgAutoSaved,
    MsgImportSuccess,
    MsgImportNone,
    MsgExportSuccess,
    MsgRecording,
    MsgTranscribing,
    MsgModelMissing,
    MsgModelReady,
    MsgModelDownloading,
    MsgVoiceNotes,
    MsgTranscript,

    // 5. Альтернативні тексти (Alt Attributes)
    AltMenu,
    AltDiary,
    AltAddEntry,
    AltSearch,
    AltSaveEntry,
    AltCancel,
    AltEditEntry,
    AltDeleteEntry,

    // 6. Випадаючий список зміни теми
    OptThemeDay,
    OptThemeEvening,
    OptThemeNight,
    OptThemeMorning,

    // 7. Налаштування
    LblTheme,
    LblLanguage,
    LblFont,
    OptFontJura,
    OptFontFiraCode,
    LblAutoSave,
    LblInterval,
    LblSeconds,
    LblConfigPath,
    LblDatabasePath,
    LblWhisperModel,
    LblSttLanguage,
    OptSttAuto,
    MsgRestartRequired,

    // 8. Про програму
    LblVersion,
    LblDeveloperRole,
    MsgAboutDescription,
    MsgCopyright,

    // 9. Дата й календар
    LblDate,
    LblTime,
    LblCalendarFilter,
}

impl I18n {
    pub fn tr(&self, lang: Language) -> &'static str {
        match self {
            I18n::AppTitle => match lang {
                Language::Uk => "Щоденник",
                Language::En => "Journal",
                Language::Pl => "Dziennik",
            },
            I18n::SidebarTitle => match lang {
                Language::Uk => "Записи",
                Language::En => "Entries",
                Language::Pl => "Wpisy",
            },
            I18n::BtnAddEntry => match lang {
                Language::Uk => "Новий запис",
                Language::En => "New entry",
                Language::Pl => "Nowy wpis",
            },
            I18n::BtnSettings => match lang {
                Language::Uk => "Налаштування",
                Language::En => "Settings",
                Language::Pl => "Ustawienia",
            },
            I18n::BtnImport => match lang {
                Language::Uk => "Імпорт",
                Language::En => "Import",
                Language::Pl => "Import",
            },
            I18n::BtnExport => match lang {
                Language::Uk => "Експорт",
                Language::En => "Export",
                Language::Pl => "Eksport",
            },
            I18n::BtnAbout => match lang {
                Language::Uk => "Про програму",
                Language::En => "About",
                Language::Pl => "O programie",
            },
            I18n::BtnConfirmDelete => match lang {
                Language::Uk => "Видалити",
                Language::En => "Delete",
                Language::Pl => "Usuń",
            },
            I18n::BtnCancel => match lang {
                Language::Uk => "Скасувати",
                Language::En => "Cancel",
                Language::Pl => "Anuluj",
            },
            I18n::BtnSave => match lang {
                Language::Uk => "Зберегти",
                Language::En => "Save",
                Language::Pl => "Zapisz",
            },
            I18n::BtnDiscard => match lang {
                Language::Uk => "Не зберігати",
                Language::En => "Discard",
                Language::Pl => "Odrzuć",
            },
            I18n::BtnShowAll => match lang {
                Language::Uk => "Усі записи",
                Language::En => "All entries",
                Language::Pl => "Wszystkie",
            },
            I18n::BtnToday => match lang {
                Language::Uk => "Сьогодні",
                Language::En => "Today",
                Language::Pl => "Dzisiaj",
            },
            I18n::BtnPreview => match lang {
                Language::Uk => "Перегляд",
                Language::En => "Preview",
                Language::Pl => "Podgląd",
            },
            I18n::BtnEdit => match lang {
                Language::Uk => "Редагувати",
                Language::En => "Edit",
                Language::Pl => "Edytuj",
            },
            I18n::BtnRecordVoice => match lang {
                Language::Uk => "Голосова",
                Language::En => "Voice memo",
                Language::Pl => "Notatka głosowa",
            },
            I18n::BtnStopRecording => match lang {
                Language::Uk => "Стоп запис",
                Language::En => "Stop",
                Language::Pl => "Stop",
            },
            I18n::BtnDictate => match lang {
                Language::Uk => "Диктувати",
                Language::En => "Dictate",
                Language::Pl => "Dyktuj",
            },
            I18n::BtnStopDictate => match lang {
                Language::Uk => "Розпізнати",
                Language::En => "Transcribe",
                Language::Pl => "Rozpoznaj",
            },
            I18n::BtnTranscribe => match lang {
                Language::Uk => "У текст",
                Language::En => "To text",
                Language::Pl => "Na tekst",
            },
            I18n::BtnDownloadModel => match lang {
                Language::Uk => "Завантажити модель",
                Language::En => "Download model",
                Language::Pl => "Pobierz model",
            },
            I18n::BtnDeleteVoice => match lang {
                Language::Uk => "Видалити аудіо",
                Language::En => "Delete audio",
                Language::Pl => "Usuń audio",
            },
            I18n::BtnPlay => match lang {
                Language::Uk => "Відтворити",
                Language::En => "Play",
                Language::Pl => "Odtwórz",
            },
            I18n::BtnPause => match lang {
                Language::Uk => "Пауза",
                Language::En => "Pause",
                Language::Pl => "Pauza",
            },

            I18n::PlaceholderSearch => match lang {
                Language::Uk => "Пошук за текстом чи датою...",
                Language::En => "Search text or date...",
                Language::Pl => "Szukaj tekstu lub daty...",
            },
            I18n::PlaceholderTitle => match lang {
                Language::Uk => "Заголовок (необов'язково)...",
                Language::En => "Title (optional)...",
                Language::Pl => "Tytuł (opcjonalnie)...",
            },
            I18n::PlaceholderContent => match lang {
                Language::Uk => "Запишіть свої думки... (підтримується Markdown)",
                Language::En => "Write your thoughts... (Markdown supported)",
                Language::Pl => "Zapisz swoje myśli... (obsługuje Markdown)",
            },

            I18n::MsgNoEntries => match lang {
                Language::Uk => "Немає записів",
                Language::En => "No entries yet",
                Language::Pl => "Brak wpisów",
            },
            I18n::MsgNotFound => match lang {
                Language::Uk => "Нічого не знайдено",
                Language::En => "Nothing found",
                Language::Pl => "Nic nie znaleziono",
            },
            I18n::MsgSelectOrCreate => match lang {
                Language::Uk => "Оберіть запис або створіть новий (Ctrl+N)",
                Language::En => "Select an entry or create a new one (Ctrl+N)",
                Language::Pl => "Wybierz wpis lub utwórz nowy (Ctrl+N)",
            },
            I18n::MsgEntryEmpty => match lang {
                Language::Uk => "Цей запис порожній. Натисніть «Редагувати», щоб додати текст.",
                Language::En => "This entry is empty. Click \"Edit\" to add text.",
                Language::Pl => "Ten wpis jest pusty. Kliknij \"Edytuj\", aby dodać tekst.",
            },
            I18n::MsgUntitled => match lang {
                Language::Uk => "Без заголовка",
                Language::En => "Untitled",
                Language::Pl => "Bez tytułu",
            },
            I18n::MsgDeleteConfirmTitle => match lang {
                Language::Uk => "Видалити запис?",
                Language::En => "Delete entry?",
                Language::Pl => "Usunąć wpis?",
            },
            I18n::MsgDeleteConfirmBody => match lang {
                Language::Uk => "Цю дію неможливо скасувати. Запис та його голосові нотатки будуть видалені назавжди.",
                Language::En => "This action cannot be undone. The entry and its voice notes will be permanently deleted.",
                Language::Pl => "Tej operacji nie można cofnąć. Wpis i jego notatki głosowe zostaną trwale usunięte.",
            },
            I18n::MsgUnsavedTitle => match lang {
                Language::Uk => "Незбережені зміни",
                Language::En => "Unsaved changes",
                Language::Pl => "Niezapisane zmiany",
            },
            I18n::MsgUnsavedBody => match lang {
                Language::Uk => "У поточному записі є незбережені правки. Зберегти їх перед переходом?",
                Language::En => "You have unsaved changes in the current entry. Save before leaving?",
                Language::Pl => "Masz niezapisane zmiany w bieżącym wpisie. Zapisać przed wyjściem?",
            },
            I18n::MsgSaved => match lang {
                Language::Uk => "Збережено",
                Language::En => "Saved",
                Language::Pl => "Zapisano",
            },
            I18n::MsgUnsavedChanges => match lang {
                Language::Uk => "Незбережені зміни",
                Language::En => "Unsaved changes",
                Language::Pl => "Niezapisane zmiany",
            },
            I18n::MsgAutoSaved => match lang {
                Language::Uk => "Автозбережено",
                Language::En => "Auto-saved",
                Language::Pl => "Autozapisano",
            },
            I18n::MsgImportSuccess => match lang {
                Language::Uk => "Імпорт завершено",
                Language::En => "Import completed",
                Language::Pl => "Import zakończony",
            },
            I18n::MsgImportNone => match lang {
                Language::Uk => "Нових записів для імпорту не знайдено",
                Language::En => "No new entries found to import",
                Language::Pl => "Nie znaleziono nowych wpisów do importu",
            },
            I18n::MsgExportSuccess => match lang {
                Language::Uk => "Експорт успішно збережено",
                Language::En => "Export saved successfully",
                Language::Pl => "Eksport zapisany pomyślnie",
            },
            I18n::MsgRecording => match lang {
                Language::Uk => "Запис аудіо...",
                Language::En => "Recording...",
                Language::Pl => "Nagrywanie...",
            },
            I18n::MsgTranscribing => match lang {
                Language::Uk => "Розпізнавання мовлення (Whisper)...",
                Language::En => "Transcribing speech (Whisper)...",
                Language::Pl => "Rozpoznawanie mowy (Whisper)...",
            },
            I18n::MsgModelMissing => match lang {
                Language::Uk => "Модель Whisper не завантажена. Завантажте її в Налаштуваннях (~142 МБ).",
                Language::En => "Whisper model not downloaded. Download it in Settings (~142 MB).",
                Language::Pl => "Model Whisper nie został pobrany. Pobierz go w Ustawieniach (~142 MB).",
            },
            I18n::MsgModelReady => match lang {
                Language::Uk => "Готова до роботи офлайн",
                Language::En => "Ready offline",
                Language::Pl => "Gotowy offline",
            },
            I18n::MsgModelDownloading => match lang {
                Language::Uk => "Завантаження моделі...",
                Language::En => "Downloading model...",
                Language::Pl => "Pobieranie modelu...",
            },
            I18n::MsgVoiceNotes => match lang {
                Language::Uk => "Голосові нотатки",
                Language::En => "Voice notes",
                Language::Pl => "Notatki głosowe",
            },
            I18n::MsgTranscript => match lang {
                Language::Uk => "Розшифровка",
                Language::En => "Transcript",
                Language::Pl => "Transkrypcja",
            },

            I18n::AltMenu => match lang {
                Language::Uk => "Меню",
                Language::En => "Menu",
                Language::Pl => "Menu",
            },
            I18n::AltDiary => match lang {
                Language::Uk => "Щоденник",
                Language::En => "Journal",
                Language::Pl => "Dziennik",
            },
            I18n::AltAddEntry => match lang {
                Language::Uk => "Додати запис",
                Language::En => "Add Entry",
                Language::Pl => "Dodaj wpis",
            },
            I18n::AltSearch => match lang {
                Language::Uk => "Пошук",
                Language::En => "Search",
                Language::Pl => "Szukaj",
            },
            I18n::AltSaveEntry => match lang {
                Language::Uk => "Зберегти запис",
                Language::En => "Save Entry",
                Language::Pl => "Zapisz wpis",
            },
            I18n::AltCancel => match lang {
                Language::Uk => "Скасувати",
                Language::En => "Cancel",
                Language::Pl => "Anuluj",
            },
            I18n::AltEditEntry => match lang {
                Language::Uk => "Редагувати запис",
                Language::En => "Edit this entry",
                Language::Pl => "Edytuj ten wpis",
            },
            I18n::AltDeleteEntry => match lang {
                Language::Uk => "Видалити запис",
                Language::En => "Delete Entry",
                Language::Pl => "Usuń wpis",
            },

            I18n::OptThemeDay => match lang {
                Language::Uk => "День",
                Language::En => "Day",
                Language::Pl => "Dzień",
            },
            I18n::OptThemeNight => match lang {
                Language::Uk => "Ніч",
                Language::En => "Night",
                Language::Pl => "Noc",
            },
            I18n::OptThemeMorning => match lang {
                Language::Uk => "Ранок",
                Language::En => "Morning",
                Language::Pl => "Ranek",
            },
            I18n::OptThemeEvening => match lang {
                Language::Uk => "Вечір",
                Language::En => "Evening",
                Language::Pl => "Wieczór",
            },

            I18n::LblTheme => match lang {
                Language::Uk => "Тема оформлення",
                Language::En => "Theme",
                Language::Pl => "Motyw",
            },
            I18n::LblLanguage => match lang {
                Language::Uk => "Мова інтерфейсу",
                Language::En => "Interface Language",
                Language::Pl => "Język interfejsu",
            },
            I18n::LblFont => match lang {
                Language::Uk => "Шрифт інтерфейсу",
                Language::En => "Interface Font",
                Language::Pl => "Czcionka interfejsu",
            },
            I18n::OptFontJura => match lang {
                Language::Uk => "Jura (геометричний)",
                Language::En => "Jura (Geometric)",
                Language::Pl => "Jura (geometryczna)",
            },
            I18n::OptFontFiraCode => match lang {
                Language::Uk => "Fira Code (гравірований моно)",
                Language::En => "Fira Code (Engraved Mono)",
                Language::Pl => "Fira Code (grawerowana)",
            },
            I18n::LblAutoSave => match lang {
                Language::Uk => "Автозбереження чернетки",
                Language::En => "Draft Auto-save",
                Language::Pl => "Autozapis szkicu",
            },
            I18n::LblInterval => match lang {
                Language::Uk => "Затримка збереження",
                Language::En => "Save Delay",
                Language::Pl => "Opóźnienie zapisu",
            },
            I18n::LblSeconds => match lang {
                Language::Uk => "У секундах після паузи",
                Language::En => "Seconds after typing pauses",
                Language::Pl => "Sekundy po pauzie w pisaniu",
            },
            I18n::LblConfigPath => match lang {
                Language::Uk => "Файл конфігурації",
                Language::En => "Configuration file",
                Language::Pl => "Plik konfiguracyjny",
            },
            I18n::LblDatabasePath => match lang {
                Language::Uk => "База даних (SQLite)",
                Language::En => "Database (SQLite)",
                Language::Pl => "Baza danych (SQLite)",
            },
            I18n::LblWhisperModel => match lang {
                Language::Uk => "Модель розпізнавання мовлення (Whisper)",
                Language::En => "Speech Recognition Model (Whisper)",
                Language::Pl => "Model rozpoznawania mowy (Whisper)",
            },
            I18n::LblSttLanguage => match lang {
                Language::Uk => "Мова диктовки",
                Language::En => "Dictation Language",
                Language::Pl => "Język dyktowania",
            },
            I18n::OptSttAuto => match lang {
                Language::Uk => "Автовизначення",
                Language::En => "Auto-detect",
                Language::Pl => "Automatycznie",
            },
            I18n::MsgRestartRequired => match lang {
                Language::Uk => "Зміни застосовано",
                Language::En => "Changes applied",
                Language::Pl => "Zmiany zastosowane",
            },
            I18n::LblVersion => match lang {
                Language::Uk => "Версія",
                Language::En => "Version",
                Language::Pl => "Wersja",
            },
            I18n::LblDeveloperRole => match lang {
                Language::Uk => "Розробник:",
                Language::En => "Developer:",
                Language::Pl => "Programista:",
            },
            I18n::MsgAboutDescription => match lang {
                Language::Uk => "Особистий щоденник для думок і нотаток із підтримкою Markdown, календаря, голосових записів та офлайн-диктовки.",
                Language::En => "Personal journal for thoughts and notes with Markdown, calendar navigation, voice memos, and offline dictation.",
                Language::Pl => "Osobisty dziennik myśli i notatek z obsługą Markdown, kalendarza, notatek głosowych i dyktowania offline.",
            },
            I18n::MsgCopyright => match lang {
                Language::Uk => "© 2026 Nindor. Усі права захищено.",
                Language::En => "© 2026 Nindor. All rights reserved.",
                Language::Pl => "© 2026 Nindor. Wszelkie prawa zastrzeżone.",
            },
            I18n::LblDate => match lang {
                Language::Uk => "Дата",
                Language::En => "Date",
                Language::Pl => "Data",
            },
            I18n::LblTime => match lang {
                Language::Uk => "Час",
                Language::En => "Time",
                Language::Pl => "Czas",
            },
            I18n::LblCalendarFilter => match lang {
                Language::Uk => "Фільтр за датою",
                Language::En => "Filtered by date",
                Language::Pl => "Filtr daty",
            },
        }
    }

    pub fn month_name(month: u16, lang: Language) -> &'static str {
        match (lang, month) {
            (Language::Uk, 1) => "Січень",
            (Language::Uk, 2) => "Лютий",
            (Language::Uk, 3) => "Березень",
            (Language::Uk, 4) => "Квітень",
            (Language::Uk, 5) => "Травень",
            (Language::Uk, 6) => "Червень",
            (Language::Uk, 7) => "Липень",
            (Language::Uk, 8) => "Серпень",
            (Language::Uk, 9) => "Вересень",
            (Language::Uk, 10) => "Жовтень",
            (Language::Uk, 11) => "Листопад",
            (Language::Uk, 12) => "Грудень",

            (Language::Pl, 1) => "Styczeń",
            (Language::Pl, 2) => "Luty",
            (Language::Pl, 3) => "Marzec",
            (Language::Pl, 4) => "Kwiecień",
            (Language::Pl, 5) => "Maj",
            (Language::Pl, 6) => "Czerwiec",
            (Language::Pl, 7) => "Lipiec",
            (Language::Pl, 8) => "Sierpień",
            (Language::Pl, 9) => "Wrzesień",
            (Language::Pl, 10) => "Październik",
            (Language::Pl, 11) => "Listopad",
            (Language::Pl, 12) => "Grudzień",

            (Language::En, 1) => "January",
            (Language::En, 2) => "February",
            (Language::En, 3) => "March",
            (Language::En, 4) => "April",
            (Language::En, 5) => "May",
            (Language::En, 6) => "June",
            (Language::En, 7) => "July",
            (Language::En, 8) => "August",
            (Language::En, 9) => "September",
            (Language::En, 10) => "October",
            (Language::En, 11) => "November",
            (Language::En, 12) => "December",
            _ => "",
        }
    }

    pub fn weekdays_short(lang: Language) -> [&'static str; 7] {
        match lang {
            Language::Uk => ["Пн", "Вт", "Ср", "Чт", "Пт", "Сб", "Нд"],
            Language::Pl => ["Pn", "Wt", "Śr", "Cz", "Pt", "So", "Nd"],
            Language::En => ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"],
        }
    }
}
