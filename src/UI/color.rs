use serde::{Deserialize, Serialize};

/// Єдиний семантичний Enum для всього додатка
pub enum ThemeSlot {
    /// Задній фон
    Background,

    /// Фон бічної панелі
    SidebarSurface,

    /// Шапка і картки
    Surface,

    /// Наведення на звичайні пункти меню / іконки в шапці
    SurfaceHover,

    /// Рамка
    Border,

    /// Головний текст
    TextMain,

    /// Допоміжний текст
    TextMuted,

    /// Текст на акцентних кнопках (щоб не зливався)
    TextOnAccent,

    /// Головні кнопки, активні пункти меню
    Accent,

    /// Наведення на головну кнопку
    AccentHover,

    /// Попередження
    CriticalAlert,
}


/// Глобальні стани системи
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum SystemMode {
    Day,
    Night,
    Morning,
    Evening,
}

impl ThemeSlot {
    pub fn hex(&self, mode: &SystemMode) -> &'static str {
        match (mode, self) {
            // --- DAY ---
            (SystemMode::Day, ThemeSlot::Background)     => "#FDFBF7",
            (SystemMode::Day, ThemeSlot::SidebarSurface) => "#F4F1EA",
            (SystemMode::Day, ThemeSlot::Surface)        => "#FAFAF5",
            (SystemMode::Day, ThemeSlot::Border)         => "#CFC8BC",
            (SystemMode::Day, ThemeSlot::TextMain)       => "#4A443E",
            (SystemMode::Day, ThemeSlot::TextMuted)      => "#8C847C",
            (SystemMode::Day, ThemeSlot::Accent)         => "#6B8E7B",
            (SystemMode::Day, ThemeSlot::AccentHover)    => "#597A68",
            (SystemMode::Day, ThemeSlot::TextOnAccent)   => "#F2F5F3",
            (SystemMode::Day, ThemeSlot::SurfaceHover)   => "#EBE5DB",
            (SystemMode::Day, ThemeSlot::CriticalAlert)  => "#C27C76",

            // --- NIGHT ---
            (SystemMode::Night, ThemeSlot::Background)     => "#1E1F22",
            (SystemMode::Night, ThemeSlot::Surface)        => "#24262A",
            (SystemMode::Night, ThemeSlot::SidebarSurface) => "#27292D",
            (SystemMode::Night, ThemeSlot::Border)         => "#4D515A",
            (SystemMode::Night, ThemeSlot::TextMain)       => "#D8D6D3",
            (SystemMode::Night, ThemeSlot::TextMuted)      => "#8B8E94",
            (SystemMode::Night, ThemeSlot::Accent)         => "#7E99A3",
            (SystemMode::Night, ThemeSlot::TextOnAccent)   => "#E6ECEF",
            (SystemMode::Night, ThemeSlot::AccentHover)    => "#6A8690",
            (SystemMode::Night, ThemeSlot::SurfaceHover)   => "#32353A",
            (SystemMode::Night, ThemeSlot::CriticalAlert)  => "#A35C58",

            // --- MORNING ---
            (SystemMode::Morning, ThemeSlot::Background)     => "#FCF6F0",
            (SystemMode::Morning, ThemeSlot::Surface)        => "#FBF5EF",
            (SystemMode::Morning, ThemeSlot::SidebarSurface) => "#F5EBE1",
            (SystemMode::Morning, ThemeSlot::Border)         => "#D4BFA9",
            (SystemMode::Morning, ThemeSlot::TextMain)       => "#5A4D45",
            (SystemMode::Morning, ThemeSlot::TextMuted)      => "#A68A79",
            (SystemMode::Morning, ThemeSlot::Accent)         => "#DDA77B",
            (SystemMode::Morning, ThemeSlot::TextOnAccent)   => "#453831",
            (SystemMode::Morning, ThemeSlot::AccentHover)    => "#C69062",
            (SystemMode::Morning, ThemeSlot::SurfaceHover)   => "#ECDCCE",
            (SystemMode::Morning, ThemeSlot::CriticalAlert)  => "#D48A84",

            // --- EVENING ---
            (SystemMode::Evening, ThemeSlot::Background)     => "#2C2627",
            (SystemMode::Evening, ThemeSlot::Surface)        => "#332C2E",
            (SystemMode::Evening, ThemeSlot::SidebarSurface) => "#3A3133",
            (SystemMode::Evening, ThemeSlot::Border)         => "#6B5B5F",
            (SystemMode::Evening, ThemeSlot::TextMain)       => "#E8DCD8",
            (SystemMode::Evening, ThemeSlot::TextMuted)      => "#9E8B8E",
            (SystemMode::Evening, ThemeSlot::Accent)         => "#B86F52",
            (SystemMode::Evening, ThemeSlot::TextOnAccent)   => "#F5EBE8",
            (SystemMode::Evening, ThemeSlot::AccentHover)    => "#9C5B42",
            (SystemMode::Evening, ThemeSlot::SurfaceHover)   => "#463B3E",
            (SystemMode::Evening, ThemeSlot::CriticalAlert)  => "#8E4A4E",
        }
    }
}
