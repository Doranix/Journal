pub mod Core;
pub mod Data;
pub mod UI;

use UI::window;

fn main() {
    let window = window::ExWindow::new();

    window.run();
}
