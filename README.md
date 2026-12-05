# Journal

**Journal** is a fast, privacy-first, cross-platform personal journal for **Linux**, **Windows**, and **Android**. Built around a shared **Rust** core (`journal-core`) with a native GPU desktop interface (**Iced 0.14**) and a native **Android** app (**Kotlin + Jetpack Compose + UniFFI**). Everything stays strictly local — powered by SQLite, clean editorial **Lora** typography, Markdown reading and editing, offline dictation, encrypted local-network (LAN) QR sync, and SHA-256 verified updates from GitHub Releases.

> UI Design System & Component Specification: [DESIGN_SPEC.md](DESIGN_SPEC.md)

---

## Highlights (v2.2.0)

- **Shared Rust Core + Native Desktop & Android Apps** — one monorepo (`crates/journal-core`, `crates/journal-ffi`, `desktop/`, `android/`) powers both Desktop (Iced 0.14 GPU) and Android (Jetpack Compose via UniFFI) with identical SQLite v3 storage, UUIDv7/ISO-8601 models, and integrity-checked backups.
- **Encrypted Local-Network Sync (QR Pairing + `ChaCha20-Poly1305`)** — both apps operate 100% standalone with zero open ports until you explicitly pair a device. Scan a single-use 120-second QR code from Desktop in the Android app to establish a 256-bit shared secret and enable 1-tap encrypted bidirectional sync over local Wi-Fi.
- **Zombie-Free Deletions (SQLite v3 Tombstones + LWW)** — once paired, deletions become content-wiped tombstones (`deleted_at`), merged deterministically via Last-Write-Wins so deleted entries never resurrect across devices.
- **SHA-256 Verified Auto-Updates (`latest.json`)** — checks the static GitHub Releases `latest.json` manifest (no 60 req/hr GitHub API rate limits), prompts before updating on stable releases, verifies cryptographic SHA-256 hashes, and applies updates smoothly on Linux (AppImage / local binary), Windows (NSIS/MSI), and Android (APK via `FileProvider`).
- **Editorial Reading Typography (`Lora`)** — a single embedded OFL serif typeface (**Lora** — Regular, SemiBold, Bold, Italic, BoldItalic) across Desktop and Android, with a centered ~68ch (`640px` / `640dp`) reading column, `17px`/`17sp` base size, and `1.65` line height.
- **4 Atmospheric Gradient Themes** — *Morning*, *Day*, *Evening*, and *Night*, shared across Desktop and Android.
- **Standardized Data Model (`UUIDv7` + `ISO-8601`)** — time-ordered UUIDv7 IDs and canonical RFC 3339 timestamps (`"2026-12-05T19:28:00+01:00"`), with automatic `v1 → v2 → v3` SQLite migration.
- **Offline & System Dictation** — offline **Whisper** (`whisper-rs`) dictation on Desktop; native Android system speech recognition (`RecognizerIntent`) on Android.
- **Integrity-Verified Backup & Export (v2)** — JSON and Markdown exports with `exported_at` and `entries_count` validation on import.
- **Multilingual UI** — instant switching between **English**, **Ukrainian**, and **Polish**.

---

## Installation & Usage Guide

Pre-built binaries, native desktop installers, and Android APKs are published on the [GitHub Releases](https://github.com/Doranix/Journal/releases) page for every release tag, together with `SHA256SUMS.txt` and `latest.json`.

### Android (8.0+ / ARM64 & ARMv7)

- Download `Journal_2.2.0_android-universal.apk` from GitHub Releases and install it on your phone.
- To pair with Desktop Journal on the same Wi-Fi network:
  1. On Desktop, open **Menu → LAN Sync → Show QR code**.
  2. On Android, tap the **Sync** icon in the top bar → **Scan QR code from PC**.
  3. Devices exchange encrypted keys and sync immediately; future syncs work in one tap.

### Windows (10 / 11, x86_64)

- **Recommended (`.exe` NSIS Installer):** Download `Journal_2.2.0_x64-setup.exe`, run it, choose your installer language (English / Ukrainian / Polish), and launch **Journal** from the Start Menu.
- **MSI Package (`.msi`):** Download `Journal_2.2.0_x64_en-US.msi` and double-click to install.
- **Portable (`.zip`):** Download `Journal-windows-x86_64-portable.zip`, extract `Journal.exe` anywhere, and run it directly.

---

### Ubuntu / Debian / Linux Mint / Pop!_OS / Elementary OS

- **Option 1 — `.deb` Package (Recommended):**
  ```bash
  sudo apt update
  sudo apt install ./Journal_2.2.0_amd64.deb
  ```
  > Dependencies declare `libgtk-3-0t64 | libgtk-3-0` and `libasound2t64 | libasound2`, supporting Ubuntu 22.04/24.04+, Debian 12/13, Linux Mint 21/22, and Pop!_OS.
- **Option 2 — Portable `.AppImage`:**
  ```bash
  chmod +x Journal_2.2.0_x86_64.AppImage
  ./Journal_2.2.0_x86_64.AppImage
  ```

---

### Arch Linux / CachyOS / Manjaro / EndeavourOS

- **Option 1 — Pacman / `PKGBUILD` (Recommended):**
  Download `PKGBUILD` and `Journal_2.2.0_x86_64.tar.gz` into the same directory, then build and install cleanly via `pacman`:
  ```bash
  makepkg -si
  ```
- **Option 2 — Portable `.AppImage`:**
  ```bash
  chmod +x Journal_2.2.0_x86_64.AppImage
  ./Journal_2.2.0_x86_64.AppImage
  ```
  *(Make sure runtime packages are present: `sudo pacman -S gtk3 alsa-lib libxkbcommon vulkan-icd-loader`.)*

---

### Fedora / RHEL / Rocky Linux / AlmaLinux / CentOS Stream

- **Option 1 — `.rpm` Package (Recommended):**
  ```bash
  sudo dnf install ./Journal-2.2.0-1.x86_64.rpm
  ```
- **Option 2 — Portable `.AppImage`:**
  ```bash
  chmod +x Journal_2.2.0_x86_64.AppImage
  ./Journal_2.2.0_x86_64.AppImage
  ```

---

### openSUSE (Tumbleweed / Leap)

- **Option 1 — `.rpm` Package:**
  ```bash
  sudo zypper install --allow-unsigned-rpm ./Journal-2.2.0-1.x86_64.rpm
  ```
- **Option 2 — Portable `.AppImage`:**
  ```bash
  chmod +x Journal_2.2.0_x86_64.AppImage
  ./Journal_2.2.0_x86_64.AppImage
  ```

---

### NixOS / Void Linux / Gentoo / Other Linux Distributions

- **NixOS:** Run the AppImage directly using `appimage-run`:
  ```bash
  nix-shell -p appimage-run --run "appimage-run ./Journal_2.2.0_x86_64.AppImage"
  ```
- **Void Linux / Alpine / Gentoo / Generic Linux:** Either run `Journal_2.2.0_x86_64.AppImage` or download the standalone `Journal-linux-x86_64` binary (supports atomic in-place self-updates when installed in a user-writable location such as `~/.local/bin/Journal`).

---

## Using Offline Dictation (Whisper)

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

```text
Journal/
├── Cargo.toml                           # Cargo workspace root (v2.2.0)
├── crates/
│   ├── journal-core/                    # Shared cross-platform Rust core
│   │   └── src/
│   │       ├── entry.rs                 # ISO-8601 Date & UUIDv7 Entry model
│   │       ├── storage.rs               # SQLite v3, migrations (v1→v3), tombstones & LWW sync merge
│   │       ├── journal.rs               # Journal state manager
│   │       ├── data.rs                  # Integrity-checked JSON & Markdown v2 export/import
│   │       ├── sync.rs                  # ChaCha20-Poly1305 LAN sync protocol & QR SVG pairing
│   │       ├── updater.rs               # Rate-limit-free latest.json updater + SHA-256 verifier
│   │       └── i18n.rs                  # Localization (En / Uk / Pl)
│   └── journal-ffi/                     # UniFFI bindings + bindgen CLI for Android (Kotlin)
├── desktop/                             # Iced 0.14 GPU desktop application
│   └── src/
│       ├── core/                        # Desktop Whisper STT, cpal audio, TOML config, file dialogs
│       ├── data/                        # Embedded Lora TTF family & app icon
│       └── ui/                          # Atmospheric themes, editor, calendar, sync & update modals
└── android/                             # Kotlin + Jetpack Compose Android app
    └── app/src/main/
        ├── res/                         # Embedded Lora TTFs, launcher icon, FileProvider config
        └── java/io/nindor/journal/      # 4 themes, ViewModel, Compose UI, dictation & QR scanner
```

---

## License

© 2026 Nindor.
