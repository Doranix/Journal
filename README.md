# Journal

**Journal** — нативний кросплатформний десктопний додаток на **Rust + Iced 0.14** (GPU rendering) для ведення особистого щоденника, нотаток і думок. Працює повністю локально, має авторську безрамкову острівкову архітектуру, підтримку Markdown, календарну навігацію, голосові нотатки зі звуковою хвилею та офлайн-диктовку через Whisper.

*(Native GPU-rendered desktop personal journal built with Rust & Iced 0.14 — local SQLite storage, Markdown reading/editing, calendar navigation, waveform voice player, and offline Whisper dictation.)*

> Документація дизайн-системи та UI-компонентів: [DESIGN_SPEC.md](DESIGN_SPEC.md)

---

## Можливості / Features

- **Нативний GPU-рендеринг (Iced 0.14)** — миттєвий набір тексту, плавні градієнтні острівці, 0 IPC/WebView-лагів.
- **Авторська безрамкова оболонка** — власний заголовок вікна з меню, перетягуванням, подвійним кліком для розгортання та 8-напрямковим ресайзом країв.
- **Локальна база даних SQLite** — надійне зберігання записів із міграціями схеми та ізольованим трейтом `JournalStorage`. Автоматична міграція зі старого `journal.bin`.
- **Mode A редагування + Markdown** — чистий режим читання (`iced::widget::markdown`), швидкий перехід до редагування, вбудована панель форматування (`H1`, `H2`, `B`, `I`, цитата, код, списки, чекбокси), перемикач Preview.
- **Гнучкі дата й час** — дата підставляється автоматично при створенні, а при редагуванні доступна через випадаючий міні-календар + ручне поле `HH:MM`.
- **Календарна навігація і пошук** — календар із крапками днів із записами, фільтрація за днем та миттєвий пошук по заголовках, тексту й датах.
- **Голосові нотатки та звукова хвиля (`rodio` + `cpal`)** — запис із мікрофона з живою 48-смужковою звуковою хвилею, збереження в 16 kHz WAV та інтерактивна звукова хвиля з перемоткою кліком/перетягуванням.
- **Офлайн-диктовка (Speech-to-Text via Whisper)** — надиктовуйте текст прямо у запис або розшифровуйте прикріплені голосові нотатки повністю офлайн (`whisper-rs`). Модель (`tiny` / `base` / `small`) завантажується прямо з **Налаштувань**.
- **4 авторські градієнтні теми та вбудовані шрифти (`Jura` & `Fira Code`)** — *Ранок*, *День*, *Вечір*, *Ніч* (з океаном та чайками), плюс миттєвий перемикач між вбудованими шрифтами.
- **Імпорт / експорт та автозбереження** — JSON і Markdown (з авто-дедуплікацією), дебаунс-автозбереження й діалог підтвердження при закритті з незбереженими змінами.

---

## Гарячі клавіші / Keyboard Shortcuts

| Комбінація | Дія |
| --- | --- |
| `Ctrl + N` | Створити новий запис |
| `Ctrl + S` | Зберегти активний запис без виходу з редактора |
| `Ctrl + F` | Фокус на пошук записів |
| `Esc` | Закрити модальні вікна / календар / меню або очистити пошук |

*(Гарячі клавіші `Ctrl+N/S/F` працюють незалежно від активної розкладки клавіатури: укр/англ/пол.)*

---

## Архітектура проєкту

```text
src/
├── main.rs                    # Точка входу
├── data/
│   ├── assets/                # Іконка програми
│   └── fonts/                 # Вбудовані OFL TTF: Jura & Fira Code
├── core/
│   ├── entry.rs               # Моделі Date, Entry, VoiceNote
│   ├── storage.rs             # Трейт JournalStorage + SQLite бекенд та міграції
│   ├── journal.rs             # Менеджер журналу
│   ├── data.rs                # Імпорт / експорт JSON та Markdown-щоденників
│   ├── audio.rs               # Запис cpal, плеєр rodio 0.19, RMS та піки хвилі
│   ├── stt.rs                 # Офлайн розпізнавання мовлення (whisper-rs)
│   ├── configuration.rs       # Конфігурація TOML (тема, мова, шрифт, Whisper)
│   └── i18n.rs                # Локалізація (Uk / En / Pl)
└── ui/
    ├── design/                # Дизайн-система, теми та кастомні UI-компоненти
    │   ├── theme.rs           # 4 атмосферні градієнтні теми й стилі віджетів
    │   ├── canvas_bg.rs       # GPU-фон із сяйвом і чайками на Нічній темі
    │   ├── reticle.rs         # Авторський 4-кутовий hover-візир
    │   ├── window_frame.rs    # Безрамкова шапка + ресайз периметра
    │   ├── fonts.rs           # Реєстрація Jura та Fira Code
    │   └── icons.rs           # Вбудовані векторні SVG-іконки
    ├── app.rs                 # Кореневий стан Iced, сайдбар, підписки та оверлеї
    ├── editor.rs              # Редактор Mode A, панель Markdown, док голосових
    ├── calendar.rs            # Календар сайдбару та випадаючий вибір дати
    ├── waveform.rs            # Віджет звукової хвилі (Live та Playback)
    └── modals.rs              # Меню, Налаштування, Про програму, Діалоги
```

---

## Встановлення / Installation

Готові інсталятори та бінарники для **Linux** (`.deb`, `.AppImage`) і **Windows** (`.msi`, `.exe`, portable `.zip`) автоматично збираються в GitHub Actions (`cargo-packager`) на сторінці **Releases**.

### Де зберігаються дані

- **Linux**:
  - База даних, аудіо й моделі Whisper: `~/.local/share/Journal/`
  - Конфігурація: `~/.config/Journal/config.toml`
- **Windows**:
  - База даних, аудіо й моделі Whisper: `%APPDATA%\Journal\`
  - Конфігурація: `%APPDATA%\Journal\config.toml`

---

## Збірка з вихідників / Building from Source

### Необхідні залежності

#### Linux (Ubuntu / Debian)
```bash
sudo apt-get update
sudo apt-get install -y \
  libasound2-dev libgtk-3-dev libxkbcommon-dev \
  libwayland-dev libx11-dev libxcursor-dev libxrandr-dev \
  libxi-dev libvulkan-dev cmake clang libclang-dev
```

#### Windows
- Rust (MSVC toolchain)
- [CMake](https://cmake.org/) та [LLVM/Clang](https://releases.llvm.org/) (для збірки `whisper-rs`)

### Запуск та тести

```bash
# Запуск тестів
cargo test

# Запуск додатку
cargo run --release

# Збірка інсталяторів (cargo-packager)
cargo install cargo-packager --locked
cargo packager --release
```

> **Примітка для Linux (`.AppImage`):** якщо під час першого запуску `appimagetool` видасть помилку `AppRun has mode 0744`, виправте права кешованого `AppRun` та очистьте тимчасову теку:
> ```bash
> chmod a+rx ~/.cache/.cargo-packager/AppImage/AppRun-*
> rm -rf target/packager/.cargo-packager/appimage
> cargo packager --release
> ```

---

## Ліцензія

© 2026 Nindor.
