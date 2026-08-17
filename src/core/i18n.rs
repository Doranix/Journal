use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    Uk,
    En,
    Pl,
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

    // 3. Підказки (Placeholders)
    PlaceholderSearch,
    PlaceholderTitle,
    PlaceholderContent,

    // 4. Повідомлення та порожні стани
    MsgNoEntries,
    MsgNotFound,
    MsgSelectOrCreate,
    MsgEntryEmpty,

    // 5. Альтернативні тексти (Alt Attributes)
    AltProfile,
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
    LblAutoSave,
    LblInterval,
    LblSeconds,
    LblConfigPath,
    MsgRestartRequired,

    LblVersion,
    LblDeveloperRole,
    MsgAboutDescription,
    MsgCopyright,
}

impl I18n {
    /// Отримує переклад для заданої мови
    pub fn tr(&self, lang: Language) -> &'static str {
        match self {
            // --- ЗАГОЛОВКИ ---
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

            // --- КНОПКИ ---
            I18n::BtnAddEntry => match lang {
                Language::Uk => "Додати новий запис",
                Language::En => "Add new entry",
                Language::Pl => "Dodaj nowy wpis",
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

            // --- ПІДКАЗКИ ---
            I18n::PlaceholderSearch => match lang {
                Language::Uk => "Пошук. . . ",
                Language::En => "Search. . . ",
                Language::Pl => "Szukaj. . . ",
            },
            I18n::PlaceholderTitle => match lang {
                Language::Uk => "Заголовок... ",
                Language::En => "Title... ",
                Language::Pl => "Tytuł... ",
            },
            I18n::PlaceholderContent => match lang {
                Language::Uk => "Почніть писати. . . ",
                Language::En => "Start writing. . . ",
                Language::Pl => "Zacznij pisać. . . ",
            },

            // --- ПОВІДОМЛЕННЯ ---
            I18n::MsgNoEntries => match lang {
                Language::Uk => "Немає записів",
                Language::En => "No entries",
                Language::Pl => "Brak wpisów",
            },
            I18n::MsgNotFound => match lang {
                Language::Uk => "Нічого не знайдено",
                Language::En => "Nothing found",
                Language::Pl => "Nic nie znaleziono",
            },
            I18n::MsgSelectOrCreate => match lang {
                Language::Uk => "Оберіть запис або створіть новий",
                Language::En => "Select an entry or create a new one",
                Language::Pl => "Wybierz wpis lub utwórz nowy",
            },
            I18n::MsgEntryEmpty => match lang {
                Language::Uk => "Цей запис порожній. Натисніть \"Редагувати\", щоб додати текст.",
                Language::En => "This entry is empty. Click \"Edit\" to add text.",
                Language::Pl => "Ten wpis jest pusty. Kliknij \"Edytuj\", aby dodać tekst.",
            },

            // --- ALT ТЕКСТИ ---
            I18n::AltProfile => match lang {
                Language::Uk => "Профіль",
                Language::En => "Profile",
                Language::Pl => "Profil",
            },
            I18n::AltDiary => match lang {
                Language::Uk => "Щоденник",
                Language::En => "Diary",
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
                Language::En => "System Theme",
                Language::Pl => "Motyw systemowy",
            },
            I18n::LblLanguage => match lang {
                Language::Uk => "Мова інтерфейсу",
                Language::En => "Interface Language",
                Language::Pl => "Język interfejsu",
            },
            I18n::LblAutoSave => match lang {
                Language::Uk => "Автозбереження",
                Language::En => "Auto-save",
                Language::Pl => "Autozapis",
            },
            I18n::LblInterval => match lang {
                Language::Uk => "Інтервал збереження",
                Language::En => "Save Interval",
                Language::Pl => "Interwał zapisu",
            },
            I18n::LblSeconds => match lang {
                Language::Uk => "У секундах",
                Language::En => "In seconds",
                Language::Pl => "W sekundach",
            },
            I18n::LblConfigPath => match lang {
                Language::Uk => "Файл конфігурації",
                Language::En => "Configuration file",
                Language::Pl => "Plik konfiguracyjny",
            },
            I18n::MsgRestartRequired => match lang {
                Language::Uk => "⚠ Перезавантажте додаток, щоб застосувати зміни",
                Language::En => "⚠ Please restart the application to apply changes",
                Language::Pl => "⚠ Uruchom ponownie aplikację, aby zastosować zmiany",
            },
            I18n::LblVersion => match lang {
                Language::Uk => "Версія",
                Language::En => "Version",
                Language::Pl => "Wersja",
            },
            I18n::LblDeveloperRole => match lang {
                Language::Uk => "Роль розробника:",
                Language::En => "Developer Role:",
                Language::Pl => "Rola programisty:",
            },
            I18n::MsgAboutDescription => match lang {
                Language::Uk => "Створений для структуризації думок та ведення особистого літопису.",
                Language::En => "Created for structuring thoughts and keeping a personal chronicle.",
                Language::Pl => "Stworzona do strukturyzacji myśli i prowadzenia osobistej kroniki.",
            },
            I18n::MsgCopyright => match lang {
                Language::Uk => "© 2026. Усі права захищено.",
                Language::En => "© 2026. All rights reserved.",
                Language::Pl => "© 2026. Wszelkie prawa zastrzeżone.",
            },
        }
    }
}