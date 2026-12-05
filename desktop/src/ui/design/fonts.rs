use iced::Font;
use iced::font::{Style, Weight};

pub const LORA_REGULAR_BYTES: &[u8] = include_bytes!("../../data/fonts/Lora-Regular.ttf");
pub const LORA_SEMIBOLD_BYTES: &[u8] = include_bytes!("../../data/fonts/Lora-SemiBold.ttf");
pub const LORA_BOLD_BYTES: &[u8] = include_bytes!("../../data/fonts/Lora-Bold.ttf");
pub const LORA_ITALIC_BYTES: &[u8] = include_bytes!("../../data/fonts/Lora-Italic.ttf");
pub const LORA_BOLD_ITALIC_BYTES: &[u8] = include_bytes!("../../data/fonts/Lora-BoldItalic.ttf");

pub const FONT_LORA_REGULAR: Font = Font::with_name("Lora");

pub const FONT_LORA_SEMIBOLD: Font = Font {
    weight: Weight::Semibold,
    ..Font::with_name("Lora")
};

pub const FONT_LORA_BOLD: Font = Font {
    weight: Weight::Bold,
    ..Font::with_name("Lora")
};

pub const FONT_LORA_ITALIC: Font = Font {
    style: Style::Italic,
    ..Font::with_name("Lora")
};

pub fn all_font_bytes() -> [&'static [u8]; 5] {
    [
        LORA_REGULAR_BYTES,
        LORA_SEMIBOLD_BYTES,
        LORA_BOLD_BYTES,
        LORA_ITALIC_BYTES,
        LORA_BOLD_ITALIC_BYTES,
    ]
}
