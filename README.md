# Journal

**Journal** is a fast, privacy-first, cross-platform personal desktop journal built in **Rust** with native GPU rendering (**Iced 0.14**). Everything stays strictly local on your machine — powered by SQLite, clean editorial **Lora** typography, Markdown reading and editing, calendar navigation, and offline speech-to-text dictation via **Whisper**.

> UI Design System & Component Specification: [DESIGN_SPEC.md](DESIGN_SPEC.md)

---

## Highlights (v2.0.0)

- **Native GPU Interface (Iced 0.14)** — zero WebView overhead, instant typing responsiveness, smooth floating-island layout, and a custom frameless window shell with 8-direction edge/corner resizing and double-click maximize.
- **Editorial Reading Typography (`Lora`)** — a single embedded OFL serif typeface (**Lora** — Regular, SemiBold, Bold, Italic, BoldItalic) across the entire app, with a centered ~68ch (`640px`) reading column, `17px` base size, and `1.65` line height for effortless long-form reading and writing.
- **4 Atmospheric Gradient Themes** — *Morning*, *Day*, *Evening*, and *Night* (complete with ocean twilight and moonlit gulls on the GPU canvas). Soft, low-glare contrast across light and dark modes, paired with a crisp 4-corner hover reticle (`Reticle`).
- **Standardized Data Model (`UUIDv7` + `ISO-8601`)** — every entry uses a time-ordered **UUIDv7** primary key and stores `date` / `updated_at` as standard **ISO-8601 / RFC 3339** timestamps with second precision and timezone offset (e.g., `"2026-12-05T19:28:00+01:00"`), preventing same-minute collisions and keeping chronological ordering intact across travel and time zones. Existing v1 SQLite databases migrate automatically on startup.
- **Mode A Markdown Workflow** — entries open in a distraction-free rendered Markdown reading view; clicking **Edit** switches to a native editor with a quick-format toolbar (`H1`, `H2`, `B`, `I`, Quote, Code, Lists, Checkboxes, Divider), live **Preview** toggle, dropdown mini-calendar for dates, and manual `HH:MM:SS` time input.
- **Calendar Navigation & Instant Search** — interactive monthly calendar with entry indicator dots, date filtering, and live search across titles, body text, and dates.
- **Offline Speech-to-Text Dictation (`whisper-rs`)** — dictate directly into any entry completely offline (`cpal` + local GGML Whisper models: `tiny`, `base`, `small`, downloaded on demand from Settings).
- **Integrity-Verified Backup & Export (v2)** — export and import in both **JSON** and **Markdown** (YAML frontmatter) with root-level `exported_at` and `entries_count` integrity metadata. On import, Journal validates that the actual entry count matches the header so truncated or partially copied backups are caught immediately.
- **Multilingual UI** — instant switching between **English**, **Ukrainian**, and **Polish**, plus debounced draft auto-save and unsaved-changes protection.

---

## Installation & Usage Guide

Pre-built binaries and native installers are published on the [GitHub Releases](https://github.com/Doranix/Journal/releases) page for every release tag.

### Windows (10 / 11, x86_64)

- **Recommended (`.exe` NSIS Installer):** Download `Journal_2.0.0_x64-setup.exe`, run it, choose your installer language (English / Ukrainian / Polish), and launch **Journal** from the Start Menu.
- **MSI Package (`.msi`):** Download `Journal_2.0.0_x64_en-US.msi` and double-click to install (ideal for enterprise/standard Windows deployment).
- **Portable (`.zip`):** Download `Journal-windows-x86_64-portable.zip`, extract `Journal.exe` anywhere, and run it directly — no installation required.

---

### Ubuntu / Debian / Linux Mint / Pop!_OS / Elementary OS

- **Option 1 — `.deb` Package (Recommended):**
  ```bash
  sudo apt update
  sudo apt install ./Journal_2.0.0_amd64.deb
  ```
  > Dependencies declare `libgtk-3-0t64 | libgtk-3-0` and `libasound2t64 | libasound2`, so the package works out of the box on Ubuntu 22.04 LTS, Ubuntu 24.04 LTS / 24.10+, Debian 12 (Bookworm), Debian 13 (Trixie), Linux Mint 21/22, and Pop!_OS.
- **Option 2 — Portable `.AppImage`:**
  ```bash
  chmod +x Journal_2.0.0_x86_64.AppImage
  ./Journal_2.0.0_x86_64.AppImage
  ```
  *(On Ubuntu 24.04+, install `libfuse2t64` if AppImages report a missing FUSE library: `sudo apt install libfuse2t64`.)*

---

### Arch Linux / CachyOS / Manjaro / EndeavourOS

- **Option 1 — Pacman / `PKGBUILD` (Recommended):**
  Download `PKGBUILD` and `Journal_2.0.0_x86_64.tar.gz` into the same directory, then build and install cleanly via `pacman`:
  ```bash
  makepkg -si
  ```
- **Option 2 — Portable `.AppImage`:**
  ```bash
  chmod +x Journal_2.0.0_x86_64.AppImage
  ./Journal_2.0.0_x86_64.AppImage
  ```
  *(Make sure runtime packages are present: `sudo pacman -S gtk3 alsa-lib libxkbcommon vulkan-icd-loader`.)*

---

### Fedora / RHEL / Rocky Linux / AlmaLinux / CentOS Stream

- **Option 1 — `.rpm` Package (Recommended):**
  ```bash
  sudo dnf install ./Journal-2.0.0-1.x86_64.rpm
  ```
- **Option 2 — Portable `.AppImage`:**
  ```bash
  chmod +x Journal_2.0.0_x86_64.AppImage
  ./Journal_2.0.0_x86_64.AppImage
  ```

---

### openSUSE (Tumbleweed / Leap)

- **Option 1 — `.rpm` Package:**
  ```bash
  sudo zypper install --allow-unsigned-rpm ./Journal-2.0.0-1.x86_64.rpm
  ```
- **Option 2 — Portable `.AppImage`:**
  ```bash
  chmod +x Journal_2.0.0_x86_64.AppImage
  ./Journal_2.0.0_x86_64.AppImage
  ```

---

### NixOS / Void Linux / Gentoo / Other Linux Distributions

- **NixOS:** Run the AppImage directly using `appimage-run`:
  ```bash
  nix-shell -p appimage-run --run "appimage-run ./Journal_2.0.0_x86_64.AppImage"
  ```
- **Void Linux / Alpine / Gentoo / Generic Linux:** Either run `Journal_2.0.0_x86_64.AppImage` or download the standalone `Journal-linux-x86_64` binary (requires `gtk3`, `alsa-lib`, `libxkbcommon`, and Vulkan or OpenGL drivers).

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
# Run unit tests
cargo test

# Run optimized release build
cargo run --release

# Build native installers (.deb, .AppImage, Arch PKGBUILD/.tar.gz, or Windows .msi/.exe)
cargo install cargo-packager --locked
cargo packager --release

# Build RPM package on Linux
cargo install cargo-generate-rpm --locked
cargo generate-rpm
```

> **Note for Linux `.AppImage` builds:** If `appimagetool` reports `AppRun has mode 0744` on first run, fix the cached `AppRun` permissions and clear the temporary AppImage staging directory:
> ```bash
> chmod a+rx ~/.cache/.cargo-packager/AppImage/AppRun-*
> rm -rf target/packager/.cargo-packager/appimage
> cargo packager --release --formats appimage
> ```

---

## Project Architecture

```text
src/
├── main.rs                    # Entry point
├── data/
│   ├── assets/                # Application icon
│   └── fonts/                 # Embedded OFL Lora static TTF family
├── core/
│   ├── entry.rs               # ISO-8601 Date (RFC 3339 + timezone) & UUIDv7 Entry model
│   ├── storage.rs             # JournalStorage trait + SQLite v2 backend & v1→v2 migration
│   ├── journal.rs             # Journal manager & chronological sorting
│   ├── data.rs                # Integrity-checked JSON & Markdown v2 export/import
│   ├── audio.rs               # Microphone capture (cpal) & 16 kHz resampling for dictation
│   ├── stt.rs                 # Offline Whisper speech-to-text & model downloader
│   ├── configuration.rs       # TOML configuration persistence
│   └── i18n.rs                # Localization (En / Uk / Pl)
└── ui/
    ├── design/                # Design system, themes, and custom GPU widgets
    │   ├── theme.rs           # 4 atmospheric gradient themes & widget styles
    │   ├── canvas_bg.rs       # Cached GPU backdrop with glow & night gulls
    │   ├── reticle.rs         # Custom 4-corner hover reticle widget
    │   ├── window_frame.rs    # Frameless titlebar & 8-way perimeter resize overlay
    │   ├── fonts.rs           # Embedded Lora font family registration
    │   └── icons.rs           # Embedded vector SVG icon set
    ├── app.rs                 # Root Iced state, sidebar, subscriptions & overlay stack
    ├── editor.rs              # Editorial reading column (~68ch), Mode A editor & dictation
    ├── calendar.rs            # Sidebar monthly calendar & edit-mode date picker dropdown
    └── modals.rs              # App menu, Settings, About, confirmation dialogs & toasts
```

---

## License

© 2026 Nindor.
