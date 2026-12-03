use std::fmt;
use iced::Font;
use iced::font::Weight;
use serde::{Deserialize, Serialize};

pub const JURA_REGULAR_BYTES: &[u8] = include_bytes!("../../data/fonts/Jura-Regular.ttf");
pub const JURA_SEMIBOLD_BYTES: &[u8] = include_bytes!("../../data/fonts/Jura-SemiBold.ttf");
pub const FIRA_CODE_REGULAR_BYTES: &[u8] = include_bytes!("../../data/fonts/FiraCode-Regular.ttf");
pub const FIRA_CODE_SEMIBOLD_BYTES: &[u8] = include_bytes!("../../data/fonts/FiraCode-SemiBold.ttf");

pub const FONT_JURA_REGULAR: Font = Font::with_name("Jura");
pub const FONT_JURA_SEMIBOLD: Font = Font {
    weight: Weight::Semibold,
    ..Font::with_name("Jura")
};

pub const FONT_FIRA_REGULAR: Font = Font::with_name("Fira Code");
pub const FONT_FIRA_SEMIBOLD: Font = Font {
    weight: Weight::Semibold,
    ..Font::with_name("Fira Code")
};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum FontChoice {
    #[default]
    Jura,
    FiraCode,
}

impl FontChoice {
    pub const ALL: &'static [FontChoice] = &[FontChoice::Jura, FontChoice::FiraCode];

    pub fn regular(self) -> Font {
        match self {
            FontChoice::Jura => FONT_JURA_REGULAR,
            FontChoice::FiraCode => FONT_FIRA_REGULAR,
        }
    }

    pub fn semibold(self) -> Font {
        match self {
            FontChoice::Jura => FONT_JURA_SEMIBOLD,
            FontChoice::FiraCode => FONT_FIRA_SEMIBOLD,
        }
    }

    pub fn mono(self) -> Font {
        FONT_FIRA_REGULAR
    }

    pub fn mono_semibold(self) -> Font {
        FONT_FIRA_SEMIBOLD
    }
}

impl fmt::Display for FontChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FontChoice::Jura => write!(f, "Jura"),
            FontChoice::FiraCode => write!(f, "Fira Code"),
        }
    }
}

pub fn all_font_bytes() -> [&'static [u8]; 4] {
    [
        JURA_REGULAR_BYTES,
        JURA_SEMIBOLD_BYTES,
        FIRA_CODE_REGULAR_BYTES,
        FIRA_CODE_SEMIBOLD_BYTES,
    ]
}
