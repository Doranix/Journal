#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Journal Desktop entrypoint (Linux, Windows, macOS).
//!
//! Supports headless `--sync-now` CLI mode so users can trigger a silent background LAN sync
//! from a hotkey, systemd timer, or Wi-Fi hook without launching the GUI window.

pub mod core;
pub mod ui;

use std::time::Duration;

fn main() -> iced::Result {
    if std::env::args().any(|a| a == "--sync-now") {
        run_headless_sync();
        return Ok(());
    }
    ui::app::run()
}

fn run_headless_sync() {
    let Ok(storage) = journal_core::storage::SqliteStorage::open_default() else {
        eprintln!("Journal: failed to open SQLite database");
        return;
    };
    let Ok(rt) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        return;
    };
    let reports = rt.block_on(journal_core::sync::sync_all_reachable_peers(
        &storage,
        Duration::from_secs(4),
    ));
    if reports.is_empty() {
        println!("Journal sync: no reachable paired devices on LAN.");
    } else {
        for r in reports {
            println!(
                "Journal synced with {} at {:02}:{:02} (+{}, ~{}, -{})",
                r.peer_name,
                r.synced_at.hour(),
                r.synced_at.minute(),
                r.local_applied.added,
                r.local_applied.updated,
                r.local_applied.deleted,
            );
        }
    }
}
