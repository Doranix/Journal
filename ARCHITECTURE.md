# Journal Architecture (`v4.0.0`)

One Rust core (`journal-core`) powers two native clients — GPU Desktop (**Iced 0.14**) and Android (**Kotlin + Jetpack Compose** via **UniFFI**) — backed by the same local **SQLite v4** database and encrypted LAN sync protocol.

```mermaid
flowchart LR
    DB[("SQLite v4\nentries + FTS5 + notebooks\ntombstones + sync_peers")]
    CORE["crates/journal-core\nstorage / markdown / importers / pdf / sync / updater"]
    FFI["crates/journal-ffi\nUniFFI C-ABI + Kotlin bindgen"]
    DESK["desktop/\nIced 0.14 GPU + Whisper STT\n+ headless --sync-now CLI"]
    AND["android/\nKotlin + Jetpack Compose\n+ WorkManager Wi-Fi Sync"]

    DB <--> CORE
    CORE <--> DESK
    CORE <--> FFI
    FFI <--> AND
    DESK <-. "ChaCha20-Poly1305\nTCP + mDNS" .-> AND
```

## Module Map ("Where to find X?")

| Area | Location | Responsibility |
| --- | --- | --- |
| **Entry & Date model** | `crates/journal-core/src/entry.rs` | UUIDv7 entries, ISO-8601 timezone-aware dates, Unicode `#tag` extraction |
| **SQLite storage & FTS5** | `crates/journal-core/src/storage/mod.rs` | CRUD, BM25 FTS5 search, batch ops, import dry-run preview, daily `VACUUM INTO` backups |
| **Schema migrations** | `crates/journal-core/src/storage/migrations.rs` | Safe additive schema upgrades (`v1 → v4`: FTS5, tags, pins, notebooks, sync peers) |
| **Conflict-safe sync merge** | `crates/journal-core/src/storage/sync_merge.rs` | LWW merge with automatic `[Conflict]` copy creation on concurrent edits |
| **Markdown wrapping & copy** | `crates/journal-core/src/markdown.rs` | Shared UTF-8 / UTF-16 selection wrapper & toggle + clean clipboard formatter |
| **Export & migration import** | `crates/journal-core/src/data.rs`, `importers.rs`, `pdf.rs` | JSON/MD v2 integrity format, Day One / Diarium / Journey / Obsidian import, Lora PDF |
| **Encrypted LAN sync** | `crates/journal-core/src/sync.rs` | QR pairing (`ChaCha20-Poly1305`), mDNS peer discovery/watcher, auto-sync & foreground server |
| **Auto-updater** | `crates/journal-core/src/updater.rs` | Rate-limit-free `latest.json` check + SHA-256 verified binary/APK download |
| **Android FFI bridge** | `crates/journal-ffi/src/lib.rs` | UniFFI `JournalCore` object exposing all core operations to Kotlin |
| **Desktop app shell** | `desktop/src/main.rs`, `desktop/src/ui/app/` | Iced state (`mod.rs`), sidebar & selection (`sidebar.rs`), updates & auto-sync (`update.rs`) |
| **Desktop editor & modals** | `desktop/src/ui/editor.rs`, `data_modals.rs`, `modals.rs` | Markdown selection toolbar, reading view, unified Export/Import Preview & Sync modals |
| **Android state & sync** | `android/.../JournalViewModel.kt`, `QuickCapture.kt` | Compose state, foreground live LAN listener, debounced save sync, Wi-Fi `AutoSyncWorker` |
| **Android screens & icons** | `android/.../ui/` | `EntriesListScreen.kt`, `EntryDetailScreen.kt`, `DataSheets.kt`, `Sheets.kt`, `JournalIcons.kt` |

## Key Invariants

1. **Zero Data Loss**: Edits auto-save with debounce; concurrent offline edits on two paired devices create a preserved `[Conflict]` copy instead of overwriting either version.
2. **Offline-First & Standalone**: No cloud accounts, no telemetry, no open ports until you pair a device.
3. **Single Source of Truth**: Markdown wrapping (`journal-core::markdown`), filename/extension rules (`ensure_extension`), FTS5 search, PDF rendering, and encrypted sync live in Rust so Desktop and Android stay behaviorally identical.
4. **Thin Release Artifacts**: Rust release profile uses `opt-level = "z"`, thin LTO, and symbol stripping (keeping `panic = "unwind"` for UniFFI safety); Android uses R8 shrinking and hand-crafted vector icons (`JournalIcons.kt`) instead of `material-icons-extended`.
