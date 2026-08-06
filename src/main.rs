pub mod core;
pub mod data;
pub mod ui;

use ui::window;

fn main() { window::ExWindow::new().run() }
