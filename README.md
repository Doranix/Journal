# Journal

**Journal** is a fast, lightweight, privacy-first personal journal for **Linux**, **Windows**, **macOS**, and **Android**. Built around a shared **Rust** core (`journal-core`) with a native GPU desktop interface (**Iced 0.14**) and a native **Android** app (**Kotlin + Jetpack Compose + UniFFI**). Everything stays strictly local — powered by SQLite v4 with FTS5 full-text search, clean editorial **Lora** typography, `#tags` & pinned entries, Markdown reading and editing, offline/system dictation, encrypted LAN QR sync with conflict copies & mDNS, migration importers, archival Lora PDF export, and SHA-256 verified updates from GitHub Releases.

> UI Design System: [DESIGN_SPEC.md](DESIGN_SPEC.md) · Codebase Map: [ARCHITECTURE.md](ARCHITECTURE.md)

---

## Highlights (v4.0.0)

- **Automatic Background LAN Sync & Live Updates** — once paired, Journal syncs silently on app open, ~3s after saving/editing/importing, and live over local Wi-Fi when both Desktop and Android are open (via mDNS peer discovery + Android foreground listener & periodic Wi-Fi-only WorkManager). Desktop also supports headless `--sync-now` CLI syncing for scripts/cron, and every sync displays a clear `HH:MM` timestamp badge.
- **Smart Markdown Selection Wrapping** — formatting toolbar buttons (`H1`, `H2`, `B`, `I`, `>`, `</>`, `•`, `[ ]`, `—`) wrap and toggle selected text on both Desktop and Android instead of overwriting it, powered by one shared Unicode/UTF-16-safe formatter in `journal-core`.
- **Unified Export & Symmetric Import Preview** — one clean dialog to export **All**, **Selected**, a **Notebook**, or a **`#Tag`** into **PDF (Lora)**, **Markdown (single file or 1-file-per-entry folder)**, or **JSON**, with automatic filename & extension enforcement. Importing (including Desktop Drag & Drop of files/folders) shows a dry-run preview of new vs duplicate entries and lets you assign a target notebook or `#tag` before writing to SQLite.
- **Multi-Select & 1-Click Copy** — select multiple entries (or long-press on Android) for batch export, notebook move, pin, or delete; copy any formatted entry to clipboard in 1 click. Sidebar & list cards wrap long titles across 2 lines so series suffixes stay visible.
- **Lean Footprint & Broad Linux Compatibility** — size-optimized Rust release profile (`opt-level = "z"`, thin LTO, stripped symbols), Android R8 shrinking + custom vector icons replacing `material-icons-extended`, and Linux builds compiled against `glibc 2.35+` (supporting Ubuntu 22.04+, Pop!_OS 22.04, Debian 12+, Fedora, Arch).
- **SQLite v4 Full-Text Search (FTS5), `#Tags`, Pins & Lightweight Notebooks** — instant BM25 search with diacritic-insensitive matching across English, Ukrainian, and Polish (`unicode61 remove_diacritics 2`), automatic Unicode inline `#tag` extraction, pinned entries, and optional lightweight notebooks.
- **Anti-Data-Loss & Rolling Local Backups** — debounced draft auto-save + unsaved-changes protection on both Desktop and Android, plus automatic daily atomic SQLite snapshots (`backups/journal_YYYY-MM-DD.db`, retaining the last 7 snapshots via `VACUUM INTO`).
- **Encrypted Local-Network Sync (QR + `ChaCha20-Poly1305` + mDNS + Conflict Copies)** — 100% standalone with zero open ports until you pair a device. Scan a single-use 120s QR code to establish a 256-bit shared key; concurrent offline edits automatically preserve a `[Conflict]` copy so zero words are ever lost.
- **SHA-256 Verified Auto-Updates (`latest.json`)** — rate-limit-free update checks on stable releases across Linux, Windows, macOS, and Android.
- **Editorial Reading Typography (`Lora`) & 4 Atmospheric Themes** — centered ~68ch (`640px`/`640dp`) reading column, `17px`/`17sp` base size, `1.65` line height, *Morning*, *Day*, *Evening*, and *Night* themes, and instant switching between **English**, **Ukrainian**, and **Polish**.

---

## Installation & Usage Guide

Pre-built binaries, native desktop installers, macOS `.dmg`, and Android APKs are published on the [GitHub Releases](https://github.com/Doranix/Journal/releases) page for every release tag, together with `SHA256SUMS.txt` and `latest.json`.

### macOS (Apple Silicon)

- Download the `.dmg` installer from GitHub Releases, drag **Journal** to Applications, and launch.

### Android (8.0+ / ARM64 & ARMv7)

- Download `Journal_4.0.0_android-universal.apk` from GitHub Releases and install it on your phone.
- Add the **Journal Quick Widget** to your Home screen or **Journal Entry** to Quick Settings for 1-tap capture and voice dictation.
- To pair with Desktop Journal on the same Wi-Fi network:
  1. On Desktop, open **Menu → LAN Sync → Show QR code** (if your Linux/Windows firewall is active, allow local TCP port `48721`).
  2. On Android, tap the **Sync** icon in the top bar → **Scan QR code from PC**.
  3. Devices exchange encrypted keys and sync automatically on open, after edits, and on Wi-Fi (with automatic mDNS IP refresh if DHCP changes your PC's IP).

### Windows (10 / 11, x86_64)

- **Recommended (`.exe` NSIS Installer):** Download `Journal_4.0.0_x64-setup.exe`, run it, choose your installer language (English / Ukrainian / Polish), and launch **Journal** from the Start Menu.
- **MSI Package (`.msi`):** Download `Journal_4.0.0_x64_en-US.msi` and double-click to install.
- **Portable (`.zip`):** Download `Journal-windows-x86_64-portable.zip`, extract `Journal.exe` anywhere, and run it directly.

---

### Ubuntu / Debian / Linux Mint / Pop!_OS / Elementary OS

- **Option 1 — `.deb` Package (Recommended):**
  ```bash
  sudo apt update
  sudo apt install ./Journal_4.0.0_amd64.deb
  ```
  > Built against `glibc 2.35+` and declaring `libgtk-3-0t64 | libgtk-3-0` and `libasound2t64 | libasound2`, supporting Ubuntu 22.04/24.04+, Debian 12/13, Linux Mint 21/22, and Pop!_OS 22.04+.
- **Option 2 — Portable `.AppImage`:**
  ```bash
  chmod +x Journal_4.0.0_x86_64.AppImage
  ./Journal_4.0.0_x86_64.AppImage
  ```

---

### Arch Linux / CachyOS / Manjaro / EndeavourOS

- **Option 1 — Pacman / `PKGBUILD` (Recommended):**
  Download `PKGBUILD` and `Journal_4.0.0_x86_64.tar.gz` into the same directory, then build and install cleanly via `pacman`:
  ```bash
  makepkg -si
  ```
- **Option 2 — Portable `.AppImage`:**
  ```bash
  chmod +x Journal_4.0.0_x86_64.AppImage
  ./Journal_4.0.0_x86_64.AppImage
  ```
  *(Make sure runtime packages are present: `sudo pacman -S gtk3 alsa-lib libxkbcommon vulkan-icd-loader`.)*

---

### Fedora / RHEL / Rocky Linux / AlmaLinux / CentOS Stream

- **Option 1 — `.rpm` Package (Recommended):**
  ```bash
  sudo dnf install ./Journal-4.0.0-1.x86_64.rpm
  ```
- **Option 2 — Portable `.AppImage`:**
  ```bash
  chmod +x Journal_4.0.0_x86_64.AppImage
  ./Journal_4.0.0_x86_64.AppImage
  ```

---

### openSUSE (Tumbleweed / Leap)

- **Option 1 — `.rpm` Package:**
  ```bash
  sudo zypper install --allow-unsigned-rpm ./Journal-4.0.0-1.x86_64.rpm
  ```
- **Option 2 — Portable `.AppImage`:**
  ```bash
  chmod +x Journal_4.0.0_x86_64.AppImage
  ./Journal_4.0.0_x86_64.AppImage
  ```

---

### NixOS / Void Linux / Gentoo / Other Linux Distributions

- **NixOS:** Run the AppImage directly using `appimage-run`:
  ```bash
  nix-shell -p appimage-run --run "appimage-run ./Journal_4.0.0_x86_64.AppImage"
  ```
- **Void Linux / Alpine / Gentoo / Generic Linux:** Either run `Journal_4.0.0_x86_64.AppImage` or download the standalone `Journal-linux-x86_64` binary (supports atomic in-place self-updates when installed in a user-writable location such as `~/.local/bin/Journal`, as well as headless `Journal --sync-now` for automated LAN syncing).

---

## Using Offline Dictation (Desktop Whisper / Android System)

Desktop builds include optional offline Whisper speech recognition (Android stays lightweight by using Android's native system speech dictation instead of bundling heavy Whisper weights):

1. Open the top-left **Menu → Settings**.
2. Under **Speech Recognition Model (Whisper)**, choose a model:
   - `Whisper Tiny (~75 MB)` — fastest, low RAM.
   - `Whisper Base (~142 MB)` — balanced accuracy and speed (recommended).
   - `Whisper Small (~466 MB)` — highest multilingual accuracy.
3. Click **Download model** once (stored locally in the `models/` data directory).
4. Select your dictation language (`Auto-detect`, `Ukrainian`, `English`, or `Polish`).
5. Click **Dictate** in the editor toolbar, speak, and click **Stop** — the transcribed text is inserted straight into your entry offline.

---

## Export & Backup Integrity Format (v2)

Every exported file includes root integrity metadata (`exported_at` in ISO-8601 and `entries_count`):

### JSON Backup
```json
{
  "version": 2,
  "exported_at": "2026-12-05T19:28:00+01:00",
  "entries_count": 1,
  "entries": [
    {
      "id": "0193a8b4-7c21-7e10-8a42-9f31d52e81b0",
      "title": "Evening Reflection",
      "date": "2026-12-05T19:28:00+01:00",
      "updated_at": "2026-12-05T19:31:15+01:00",
      "content": "Quiet thoughts in **Markdown**."
    }
  ]
}
```

### Markdown Export
```markdown
---
version: 2
exported_at: 2026-12-05T19:28:00+01:00
entries_count: 1
---

<< 2026-12-05T19:28:00+01:00 >>
<!-- id: 0193a8b4-7c21-7e10-8a42-9f31d52e81b0 -->

# Evening Reflection

Quiet thoughts in **Markdown**.
```

During import, Journal verifies `entries_count` against the parsed entries and rejects truncated or corrupted files before modifying your database. Duplicate entries are automatically skipped by UUIDv7 or `(date, content)`.

---

## Keyboard Shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl + N` | Create a new entry |
| `Ctrl + S` | Save current draft in place |
| `Ctrl + F` | Focus entry search bar |
| `Esc` | Close active modal / menu / date picker, or clear search |

*(Shortcuts automatically map via physical key coordinates, so `Ctrl+N/S/F` work identically across English, Ukrainian, and Polish keyboard layouts.)*

---

## Local Data Storage

All user data stays strictly local:

- **Linux:**
  - SQLite database & Whisper models: `~/.local/share/Journal/` (`journal.db`, `models/`)
  - Configuration file: `~/.config/Journal/config.toml`
- **Windows:**
  - SQLite database & Whisper models: `%APPDATA%\Journal\` (`journal.db`, `models\`)
  - Configuration file: `%APPDATA%\Journal\config.toml`

---

## Building from Source

### System Prerequisites

#### Ubuntu / Debian
```bash
sudo apt-get update
sudo apt-get install -y \
  libasound2-dev libgtk-3-dev libxkbcommon-dev \
  libwayland-dev libx11-dev libxcursor-dev libxrandr-dev \
  libxi-dev libvulkan-dev cmake clang libclang-dev
```

#### Arch Linux / CachyOS / Manjaro
```bash
sudo pacman -S --needed \
  base-devel alsa-lib gtk3 libxkbcommon wayland libx11 \
  libxcursor libxrandr libxi vulkan-icd-loader cmake clang
```

#### Fedora / RHEL / Rocky Linux / AlmaLinux
```bash
sudo dnf install -y \
  alsa-lib-devel gtk3-devel libxkbcommon-devel wayland-devel \
  libX11-devel libXcursor-devel libXrandr-devel libXi-devel \
  vulkan-loader-devel cmake clang clang-devel
```

#### openSUSE (Tumbleweed / Leap)
```bash
sudo zypper install -y \
  alsa-devel gtk3-devel libxkbcommon-devel wayland-devel \
  libX11-devel libXcursor-devel libXrandr-devel libXi-devel \
  vulkan-devel cmake clang llvm-devel
```

#### Windows
- Rust (`x86_64-pc-windows-msvc` toolchain)
- [CMake](https://cmake.org/) and [LLVM/Clang](https://releases.llvm.org/) (set `LIBCLANG_PATH=C:\Program Files\LLVM\bin` for `whisper-rs`)

### Compile, Test & Package

```bash
# Run all workspace unit & encrypted sync tests
cargo test --workspace

# Run optimized Desktop release build
cargo run --release -p Journal

# Build Desktop installers (.deb, .AppImage, Arch PKGBUILD/.tar.gz, or Windows .msi/.exe)
cargo install cargo-packager --locked
(cd desktop && cargo packager --release)

# Build RPM package on Linux
cargo install cargo-generate-rpm --locked
cargo generate-rpm -p desktop
```

> **Note for Linux `.AppImage` builds:** If `appimagetool` reports `AppRun has mode 0744` on first run, fix the cached `AppRun` permissions and clear the temporary AppImage staging directory:
> ```bash
> chmod a+rx ~/.cache/.cargo-packager/AppImage/AppRun-*
> rm -rf target/packager/.cargo-packager/appimage
> (cd desktop && cargo packager --release --formats appimage)
> ```

---

## Project Architecture

See [ARCHITECTURE.md](ARCHITECTURE.md) for the full diagram and module map.

```text
Journal/
├── Cargo.toml                           # Cargo workspace root (v4.0.0)
├── ARCHITECTURE.md                      # Architecture diagram & "Where to find X?" map
├── crates/
│   ├── journal-core/                    # Shared cross-platform Rust core
│   │   └── src/
│   │       ├── entry.rs                 # ISO-8601 Date & UUIDv7 Entry model
│   │       ├── storage/                 # SQLite v4 (mod.rs, migrations.rs, sync_merge.rs)
│   │       ├── journal.rs               # Journal state manager
│   │       ├── markdown.rs              # Shared UTF-8/UTF-16 selection wrap & clipboard formatter
│   │       ├── data.rs / importers.rs   # JSON/MD v2, Day One / Diarium / Journey / Obsidian
│   │       ├── pdf.rs                   # Book-style archival PDF renderer (Lora TTF)
│   │       ├── sync.rs                  # ChaCha20-Poly1305 LAN sync, mDNS watcher & QR SVG
│   │       ├── updater.rs               # Rate-limit-free latest.json updater + SHA-256 verifier
│   │       └── i18n.rs                  # Localization (En / Uk / Pl)
│   └── journal-ffi/                     # UniFFI bindings + bindgen CLI for Android (Kotlin)
├── desktop/                             # Iced 0.14 GPU desktop app + headless --sync-now CLI
│   └── src/
│       ├── core/                        # Desktop Whisper STT, cpal audio, TOML config, dialogs
│       ├── data/                        # Embedded Lora TTF family & app icon
│       └── ui/                          # Atmospheric themes, app/, editor, data_modals, modals
└── android/                             # Kotlin + Jetpack Compose Android app (R8 shrunk)
    └── app/src/main/
        ├── res/                         # Embedded Lora TTFs, launcher icon, FileProvider config
        └── java/io/nindor/journal/      # Themes, ViewModel, Wi-Fi AutoSync, modular Compose UI
```

---

## License

© 2026 Nindor.
