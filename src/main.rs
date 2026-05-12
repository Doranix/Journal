pub mod UI;
pub mod Data;
pub mod Core;

use UI::window;
use crate::Core::configuration::Config;

fn main() {
    let window = window::ExWindow::new();
    
    window.run();
}
