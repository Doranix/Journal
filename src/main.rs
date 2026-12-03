#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

pub mod core;
pub mod ui;

fn main() -> iced::Result {
    ui::app::run()
}
