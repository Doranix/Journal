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
    BtnDictate,
    BtnStopDictate,
    BtnDownloadModel,
    BtnCheckUpdates,
    BtnUpdateNow,
    BtnLater,
    BtnOpenRelease,
    BtnSync,
    BtnShowQr,
    BtnCloseQr,
    BtnSyncNow,
    BtnUnpair,
    BtnPairByCode,
    BtnPin,
    BtnUnpin,
    BtnImportFolder,
    BtnExportFolder,

    // 3. Підказки (Placeholders)
    PlaceholderSearch,
    PlaceholderTitle,
    PlaceholderContent,
    PlaceholderPairUri,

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
    MsgUpdateAvailable,
    MsgUpdateChecking,
    MsgUpdateUpToDate,
    MsgUpdateDownloading,
    MsgUpdateRestarting,
    MsgUpdateDownloaded,
    MsgUpdateInstallerLaunched,
    MsgSyncStandalone,
    MsgSyncQrHint,
    MsgSyncPairedSuccess,
    MsgSyncCompleted,
    MsgSyncNoChanges,

    // 5. Альтернативні тексти (Alt Attributes)
    AltMenu,
    AltDiary,
    AltAddEntry,
    AltSearch,
    AltSaveEntry,
    AltCancel,
    AltEditEntry,
    AltDeleteEntry,

    // 6. Теми
    OptThemeDay,
    OptThemeEvening,
    OptThemeNight,
    OptThemeMorning,

    // 7. Налаштування
    LblTheme,
    LblLanguage,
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

    // 10. Локальна синхронізація
    LblSyncTitle,
    LblPairedDevices,
    LblLocalAddress,
    LblManualPair,
    LblNeverSynced,
    LblFirewallHint,

    // 11. Легкі щоденники (нотатники)
    LblNotebook,
    OptAllNotebooks,
    OptDefaultNotebook,
    PlaceholderNotebook,

    // 12. v4: Копіювання, мультивибірка, експорт/імпорт та час синхронізації
    BtnCopy,
    MsgCopied,
    BtnSelectMode,
    BtnSelectAll,
    LblSelectedCount,
    BtnMoveNotebook,
    LblExportTitle,
    LblExportSource,
    LblExportFormat,
    LblExportMode,
    OptSingleFile,
    OptSeparateFiles,
    LblImportTitle,
    BtnPickFiles,
    BtnPickFolder,
    LblImportPreview,
    LblTargetNotebook,
    LblExtraTag,
    PlaceholderOptionalNotebook,
    PlaceholderOptionalTag,
    BtnDoImport,
    BtnDoExport,
    LblLastSynced,
    LblAutoSyncHint,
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
            I18n::BtnDownloadModel => match lang {
                Language::Uk => "Завантажити модель",
                Language::En => "Download model",
                Language::Pl => "Pobierz model",
            },
            I18n::BtnCheckUpdates => match lang {
                Language::Uk => "Перевірити оновлення",
                Language::En => "Check for updates",
                Language::Pl => "Sprawdź aktualizacje",
            },
            I18n::BtnUpdateNow => match lang {
                Language::Uk => "Оновити",
                Language::En => "Update",
                Language::Pl => "Aktualizuj",
            },
            I18n::BtnLater => match lang {
                Language::Uk => "Пізніше",
                Language::En => "Later",
                Language::Pl => "Później",
            },
            I18n::BtnOpenRelease => match lang {
                Language::Uk => "Відкрити реліз",
                Language::En => "Open release",
                Language::Pl => "Otwórz wydanie",
            },
            I18n::BtnSync => match lang {
                Language::Uk => "Синхронізація (LAN)",
                Language::En => "LAN Sync",
                Language::Pl => "Synchronizacja (LAN)",
            },
            I18n::BtnShowQr => match lang {
                Language::Uk => "Показати QR-код",
                Language::En => "Show QR code",
                Language::Pl => "Pokaż kod QR",
            },
            I18n::BtnCloseQr => match lang {
                Language::Uk => "Скасувати QR",
                Language::En => "Close QR",
                Language::Pl => "Zamknij QR",
            },
            I18n::BtnSyncNow => match lang {
                Language::Uk => "Синхронізувати",
                Language::En => "Sync now",
                Language::Pl => "Synchronizuj",
            },
            I18n::BtnUnpair => match lang {
                Language::Uk => "Відв'язати",
                Language::En => "Unpair",
                Language::Pl => "Rozłącz",
            },
            I18n::BtnPairByCode => match lang {
                Language::Uk => "Прив'язати",
                Language::En => "Pair",
                Language::Pl => "Sparuj",
            },
            I18n::BtnPin => match lang {
                Language::Uk => "Закріпити",
                Language::En => "Pin",
                Language::Pl => "Przypnij",
            },
            I18n::BtnUnpin => match lang {
                Language::Uk => "Відкріпити",
                Language::En => "Unpin",
                Language::Pl => "Odepnij",
            },
            I18n::BtnImportFolder => match lang {
                Language::Uk => "Імпорт папки (.md)",
                Language::En => "Import folder (.md)",
                Language::Pl => "Import folderu (.md)",
            },
            I18n::BtnExportFolder => match lang {
                Language::Uk => "Експорт у папку (.md)",
                Language::En => "Export folder (.md)",
                Language::Pl => "Eksport do folderu (.md)",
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
            I18n::PlaceholderPairUri => match lang {
                Language::Uk => "Вставте journal-pair://v1?... з іншого пристрою",
                Language::En => "Paste journal-pair://v1?... from another device",
                Language::Pl => "Wklej journal-pair://v1?... z innego urządzenia",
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
                Language::Uk => "Цю дію неможливо скасувати. Запис буде видалено назавжди.",
                Language::En => "This action cannot be undone. The entry will be permanently deleted.",
                Language::Pl => "Tej operacji nie można cofnąć. Wpis zostanie trwale usunięty.",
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
            I18n::MsgUpdateAvailable => match lang {
                Language::Uk => "Доступне оновлення",
                Language::En => "Update available",
                Language::Pl => "Dostępna aktualizacja",
            },
            I18n::MsgUpdateChecking => match lang {
                Language::Uk => "Перевірка оновлень...",
                Language::En => "Checking for updates...",
                Language::Pl => "Sprawdzanie aktualizacji...",
            },
            I18n::MsgUpdateUpToDate => match lang {
                Language::Uk => "У вас найновіша версія",
                Language::En => "You are on the latest version",
                Language::Pl => "Masz najnowszą wersję",
            },
            I18n::MsgUpdateDownloading => match lang {
                Language::Uk => "Завантаження оновлення...",
                Language::En => "Downloading update...",
                Language::Pl => "Pobieranie aktualizacji...",
            },
            I18n::MsgUpdateRestarting => match lang {
                Language::Uk => "Оновлення встановлено, перезапуск...",
                Language::En => "Update installed, restarting...",
                Language::Pl => "Aktualizacja zainstalowana, ponowne uruchamianie...",
            },
            I18n::MsgUpdateDownloaded => match lang {
                Language::Uk => "Пакет оновлення завантажено та перевірено",
                Language::En => "Update package downloaded and verified",
                Language::Pl => "Pakiet aktualizacji pobrany i zweryfikowany",
            },
            I18n::MsgUpdateInstallerLaunched => match lang {
                Language::Uk => "Інсталятор оновлення запущено",
                Language::En => "Update installer launched",
                Language::Pl => "Uruchomiono instalator aktualizacji",
            },
            I18n::MsgSyncStandalone => match lang {
                Language::Uk => "Автономний режим — прив'яжіть телефон або інший ПК у локальній мережі, щоб увімкнути шифровану синхронізацію.",
                Language::En => "Standalone mode — pair a phone or another PC on your local Wi-Fi to enable encrypted sync.",
                Language::Pl => "Tryb autonomiczny — sparuj telefon lub inny komputer w sieci lokalnej, aby włączyć szyfrowaną synchronizację.",
            },
            I18n::MsgSyncQrHint => match lang {
                Language::Uk => "Відскануйте QR-код у додатку Journal на телефоні (одноразовий ключ ChaCha20-Poly1305).",
                Language::En => "Scan this QR code in Journal on your phone (single-use ChaCha20-Poly1305 key).",
                Language::Pl => "Zeskanuj kod QR w aplikacji Journal na telefonie (jednorazowy klucz ChaCha20-Poly1305).",
            },
            I18n::MsgSyncPairedSuccess => match lang {
                Language::Uk => "Пристрій успішно прив'язано",
                Language::En => "Device paired successfully",
                Language::Pl => "Urządzenie zostało sparowane",
            },
            I18n::MsgSyncCompleted => match lang {
                Language::Uk => "Синхронізацію завершено",
                Language::En => "Sync completed",
                Language::Pl => "Synchronizacja zakończona",
            },
            I18n::MsgSyncNoChanges => match lang {
                Language::Uk => "Усе вже актуально",
                Language::En => "Already up to date",
                Language::Pl => "Wszystko jest już aktualne",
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
                Language::Uk => "Особистий щоденник для думок і нотаток із підтримкою Markdown, календаря та офлайн-диктовки.",
                Language::En => "Personal journal for thoughts and notes with Markdown, calendar navigation, and offline dictation.",
                Language::Pl => "Osobisty dziennik myśli i notatek z obsługą Markdown, kalendarza i dyktowania offline.",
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
            I18n::LblSyncTitle => match lang {
                Language::Uk => "Локальна синхронізація (LAN)",
                Language::En => "Local Network Sync (LAN)",
                Language::Pl => "Synchronizacja lokalna (LAN)",
            },
            I18n::LblPairedDevices => match lang {
                Language::Uk => "Прив'язані пристрої",
                Language::En => "Paired devices",
                Language::Pl => "Sparowane urządzenia",
            },
            I18n::LblLocalAddress => match lang {
                Language::Uk => "Локальна адреса сервера",
                Language::En => "Local server address",
                Language::Pl => "Lokalny adres serwera",
            },
            I18n::LblManualPair => match lang {
                Language::Uk => "Або прив'язати вручну за кодом (ПК ↔ ПК)",
                Language::En => "Or pair manually with a code (PC ↔ PC)",
                Language::Pl => "Lub sparuj ręcznie za pomocą kodu (PC ↔ PC)",
            },
            I18n::LblNeverSynced => match lang {
                Language::Uk => "ще не синхронізувався",
                Language::En => "not synced yet",
                Language::Pl => "jeszcze nie zsynchronizowano",
            },
            I18n::LblFirewallHint => match lang {
                Language::Uk => "Якщо телефон не підключається — перевірте, що обидва пристрої в одному Wi-Fi та відкритий локальний порт 48721/TCP у фаєрволі.",
                Language::En => "If your phone times out, ensure both devices share Wi-Fi and allow local TCP port 48721 in your firewall.",
                Language::Pl => "Jeśli telefon nie może się połączyć, upewnij się, że urządzenia są w jednej sieci Wi-Fi i port 48721/TCP jest otwarty.",
            },
            I18n::LblNotebook => match lang {
                Language::Uk => "Щоденник",
                Language::En => "Notebook",
                Language::Pl => "Notatnik",
            },
            I18n::OptAllNotebooks => match lang {
                Language::Uk => "Усі",
                Language::En => "All",
                Language::Pl => "Wszystkie",
            },
            I18n::OptDefaultNotebook => match lang {
                Language::Uk => "Особистий",
                Language::En => "Personal",
                Language::Pl => "Osobisty",
            },
            I18n::PlaceholderNotebook => match lang {
                Language::Uk => "Особистий (або напр. Робота, Сни)...",
                Language::En => "Personal (or e.g. Work, Dreams)...",
                Language::Pl => "Osobisty (lub np. Praca, Sny)...",
            },
            I18n::BtnCopy => match lang {
                Language::Uk => "Копіювати",
                Language::En => "Copy",
                Language::Pl => "Kopiuj",
            },
            I18n::MsgCopied => match lang {
                Language::Uk => "Скопійовано в буфер обміну",
                Language::En => "Copied to clipboard",
                Language::Pl => "Skopiowano do schowka",
            },
            I18n::BtnSelectMode => match lang {
                Language::Uk => "Вибрати",
                Language::En => "Select",
                Language::Pl => "Zaznacz",
            },
            I18n::BtnSelectAll => match lang {
                Language::Uk => "Усі",
                Language::En => "All",
                Language::Pl => "Wszystkie",
            },
            I18n::LblSelectedCount => match lang {
                Language::Uk => "Обрано",
                Language::En => "Selected",
                Language::Pl => "Zaznaczono",
            },
            I18n::BtnMoveNotebook => match lang {
                Language::Uk => "У щоденник",
                Language::En => "Notebook",
                Language::Pl => "Notatnik",
            },
            I18n::LblExportTitle => match lang {
                Language::Uk => "Експорт записів",
                Language::En => "Export Entries",
                Language::Pl => "Eksport wpisów",
            },
            I18n::LblExportSource => match lang {
                Language::Uk => "Що експортувати",
                Language::En => "Source",
                Language::Pl => "Źródło",
            },
            I18n::LblExportFormat => match lang {
                Language::Uk => "Формат (розширення підставиться автоматично)",
                Language::En => "Format (extension added automatically)",
                Language::Pl => "Format (rozszerzenie dodane automatycznie)",
            },
            I18n::LblExportMode => match lang {
                Language::Uk => "Структура файлів",
                Language::En => "File output",
                Language::Pl => "Struktura plików",
            },
            I18n::OptSingleFile => match lang {
                Language::Uk => "Один файл",
                Language::En => "Single file",
                Language::Pl => "Jeden plik",
            },
            I18n::OptSeparateFiles => match lang {
                Language::Uk => "Окремі файли (папка)",
                Language::En => "Separate files (folder)",
                Language::Pl => "Osobne pliki (folder)",
            },
            I18n::LblImportTitle => match lang {
                Language::Uk => "Імпорт записів",
                Language::En => "Import Entries",
                Language::Pl => "Import wpisów",
            },
            I18n::BtnPickFiles => match lang {
                Language::Uk => "Обрати файл(и)",
                Language::En => "Choose file(s)",
                Language::Pl => "Wybierz plik(i)",
            },
            I18n::BtnPickFolder => match lang {
                Language::Uk => "Обрати папку (.md)",
                Language::En => "Choose folder (.md)",
                Language::Pl => "Wybierz folder (.md)",
            },
            I18n::LblImportPreview => match lang {
                Language::Uk => "Попередній перегляд (або перетягніть файли сюди)",
                Language::En => "Preview (or drag & drop files here)",
                Language::Pl => "Podgląd (lub przeciągnij pliki tutaj)",
            },
            I18n::LblTargetNotebook => match lang {
                Language::Uk => "Призначити щоденник (необов'язково)",
                Language::En => "Target notebook (optional)",
                Language::Pl => "Docelowy notatnik (opcjonalnie)",
            },
            I18n::LblExtraTag => match lang {
                Language::Uk => "Додати #тег усім (необов'язково)",
                Language::En => "Add #tag to all (optional)",
                Language::Pl => "Dodaj #tag do wszystkich (opcjonalnie)",
            },
            I18n::PlaceholderOptionalNotebook => match lang {
                Language::Uk => "Залишити як у файлі, або впишіть назву...",
                Language::En => "Keep original, or type notebook name...",
                Language::Pl => "Zachowaj oryginał lub wpisz nazwę...",
            },
            I18n::PlaceholderOptionalTag => match lang {
                Language::Uk => "напр. архів, dayone...",
                Language::En => "e.g. archive, dayone...",
                Language::Pl => "np. archiwum, dayone...",
            },
            I18n::BtnDoImport => match lang {
                Language::Uk => "Імпортувати",
                Language::En => "Import now",
                Language::Pl => "Importuj",
            },
            I18n::BtnDoExport => match lang {
                Language::Uk => "Експортувати",
                Language::En => "Export now",
                Language::Pl => "Eksportuj",
            },
            I18n::LblLastSynced => match lang {
                Language::Uk => "Синхронізовано",
                Language::En => "Synced",
                Language::Pl => "Zsynchronizowano",
            },
            I18n::LblAutoSyncHint => match lang {
                Language::Uk => "Автоматична синхронізація при відкритті, збереженні та появі пристрою в Wi-Fi активна.",
                Language::En => "Automatic sync on open, save, and Wi-Fi peer discovery is active.",
                Language::Pl => "Automatyczna synchronizacja przy otwarciu, zapisie i wykryciu w Wi-Fi jest aktywna.",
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
