use serde::{Deserialize, Serialize};


const LIGHT_ANGLE: &str = "135deg";


/// Єдиний семантичний Enum для всього додатка
pub enum ThemeSlot {
    BackgroundBase,
    BackgroundSurface,
    BackgroundElement,
    ButtonBackgroundBase,
    ButtonBackgroundHover,
    ButtonBackgroundActive,
    BorderSubtle,
    BorderMain,
    BorderBevel,
    TextPrimary,
    TextSecondary,
    TextInverse,
    StatusSuccess,
    StatusWarning,
    StatusError
}


pub enum NightColor {
    // Gray
    DeepGraphite,
    DarkAnthracite,
    WetAsphalt,
    Gunmetal,
    Titanium,

    // Purple
    CosmicBlack,
    DeepPlum,
    DarkAmethyst,
    TwilightPurple,
    AshLilac,

    // Burgundy
    BlackCherry,
    DarkMahogany,
    Marsala,
    Carmine,
    MutedCrimson,

    // Dark Green
    DeepPine,
    DarkMoss,
    ShadowEmerald,
    MutedJade,
    Sage,

    // Brown
    DarkChocolate,
    DarkWalnut,
    Chestnut,
    DarkCopper,
    Terracotta,

    MidnightSlate,
    ShadowSlate,
    CoreSlate,
    LightSlate,
    MutedSteel,
    BrightSteel,
}

impl NightColor {
    pub fn as_hex(&self) -> &'static str {
        match self {
            // Gray
            NightColor::DeepGraphite => "#17171A",
            NightColor::DarkAnthracite => "#222226",
            NightColor::WetAsphalt => "#3A3A40",
            NightColor::Gunmetal => "#4C4C54",
            NightColor::Titanium => "#65656E",

            // Purple
            NightColor::CosmicBlack => "#16131D",
            NightColor::DeepPlum => "#251E33",
            NightColor::DarkAmethyst => "#433560",
            NightColor::TwilightPurple => "#58467E",
            NightColor::AshLilac => "#7A66A6",

            // Burgundy
            NightColor::BlackCherry => "#1C1113",
            NightColor::DarkMahogany => "#30161A",
            NightColor::Marsala => "#59232A",
            NightColor::Carmine => "#772B36",
            NightColor::MutedCrimson => "#9E3B49",

            // Dark Green
            NightColor::DeepPine => "#101A15",
            NightColor::DarkMoss => "#182B21",
            NightColor::ShadowEmerald => "#274A36",
            NightColor::MutedJade => "#346247",
            NightColor::Sage => "#4B8964",

            // Brown
            NightColor::DarkChocolate => "#1C1714",
            NightColor::DarkWalnut => "#2E231D",
            NightColor::Chestnut => "#4F3A2E",
            NightColor::DarkCopper => "#684B3B",
            NightColor::Terracotta => "#8C6752",

            NightColor::MidnightSlate => "#0F172A",
            NightColor::ShadowSlate => "#1E293B",
            NightColor::CoreSlate => "#334155",
            NightColor::LightSlate => "#475569",
            NightColor::MutedSteel => "#94A3B8",
            NightColor::BrightSteel => "#E2E8F0",
        }
    }
}


pub enum DayColor {
    // Green
    ForestShadow,
    DeepFoliage,
    LushLeaf,
    SpringCanopy,
    MintGlint,

    // Gray
    SlateShadow,
    SteelGray,
    AluminumBase,
    SilverMatte,
    PlatinumWhite,

    // Olive
    DarkKhaki,
    MilitaryDrab,
    FieldOlive,
    FadedMoss,
    PaleLichen,

    // Aluminum & UI (Типографіка та межі)
    IronGraphite,   // "#18181B" - Дуже глибокий сіро-чорний для ідеального контрасту тексту
    SteelShadow,    // "#474752" - Другорядний текст (трохи темніший за SlateShadow, щоб не зливався з алюмінієм)
    SubtleAluminum, // "#D4D4D8" - М'яка тіньова лінія
    CoreAluminum,   // "#A1A1AA" - Анодована межа
    PureGlint,      // "#FFFFFF" - Справжній яскравий відблиск на фасці
    CleanPaper,     // "#F4F4F5" - Текст на темних активних елементах

    // Semantic Alert (Матова цегла для помилок)
    MatteRust,      // "#9B444A" - Спокійний, індустріальний червоний
    FadedBrick,     // "#C25D64" - Світліший червоний для градієнта
}

impl DayColor {
    pub fn as_hex(&self) -> &'static str {
        match self {
            // Green
            DayColor::ForestShadow => "#1C3B2B",
            DayColor::DeepFoliage => "#2D6045",
            DayColor::LushLeaf => "#458B65",
            DayColor::SpringCanopy => "#66B287",
            DayColor::MintGlint => "#98D1B1",

            // Gray
            DayColor::SlateShadow => "#52525B",
            DayColor::SteelGray => "#71717A",
            DayColor::AluminumBase => "#A1A1AA",
            DayColor::SilverMatte => "#D4D4D8",
            DayColor::PlatinumWhite => "#F4F4F5",

            // Olive
            DayColor::DarkKhaki => "#42442E",
            DayColor::MilitaryDrab => "#5E6044",
            DayColor::FieldOlive => "#80835D",
            DayColor::FadedMoss => "#A4A77D",
            DayColor::PaleLichen => "#C9CBA7",

            // Aluminum & UI
            DayColor::IronGraphite => "#18181B",
            DayColor::SteelShadow => "#474752",
            DayColor::SubtleAluminum => "#D4D4D8",
            DayColor::CoreAluminum => "#A1A1AA",
            DayColor::PureGlint => "#FFFFFF",
            DayColor::CleanPaper => "#F4F4F5",

            // Semantic Alert
            DayColor::MatteRust => "#9B444A",
            DayColor::FadedBrick => "#C25D64",
        }
    }
}


pub enum EveningColor {
    // Cyan (Блакитний)
    DeepAzure,
    TwilightCyan,
    DuskCerulean,
    SoftFrost,
    EveningGlint,

    // Blue (Синій)
    MidnightNavy,
    DeepIndigo,
    TwilightBlue,
    SoftSapphire,
    HorizonBlue,

    // Yellow (Жовтий)
    DarkAmber,
    OchreShadow,
    SunsetGold,
    WarmBrass,
    GoldenFlare,

    // Lilac (Бузковий)
    MutedHeather,
    DuskyMauve,
    EveningLilac,
    SoftWisteria,
    PaleThistle,

    // Purple (Фіолетовий)
    NightfallViolet,
    RoyalShadow,
    DeepVelvet,
    SunsetPurple,
    LuminousViolet,

    // Titanium & UI (Типографіка та межі)
    ObsidianNight,  // "#111827" - Майже чорний для тексту на активних кнопках
    TitaniumShadow, // "#374151" - Глибока тінь для тонких меж
    CoreTitanium,   // "#4B5563" - Темний титан для основних меж
    TitaniumGlint,  // "#6B7280" - Відблиск вечірнього металу на фасках
    MutedTitanium,  // "#9CA3AF" - Приглушений металік для підказок та дат
    BrightTitanium, // "#F3F4F6" - Дуже світлий титан для основного тексту
}

impl EveningColor {
    pub fn as_hex(&self) -> &'static str {
        match self {
            // Cyan
            EveningColor::DeepAzure => "#183B52",
            EveningColor::TwilightCyan => "#26597A",
            EveningColor::DuskCerulean => "#3A7CA5",
            EveningColor::SoftFrost => "#68A3C5",
            EveningColor::EveningGlint => "#A3CDE4",

            // Blue
            EveningColor::MidnightNavy => "#0C162D",
            EveningColor::DeepIndigo => "#15254A",
            EveningColor::TwilightBlue => "#26407B",
            EveningColor::SoftSapphire => "#4162A7",
            EveningColor::HorizonBlue => "#7492D4",

            // Yellow
            EveningColor::DarkAmber => "#3D2908",
            EveningColor::OchreShadow => "#664610",
            EveningColor::SunsetGold => "#996E1D",
            EveningColor::WarmBrass => "#C79532",
            EveningColor::GoldenFlare => "#F2C766",

            // Lilac
            EveningColor::MutedHeather => "#2D2338",
            EveningColor::DuskyMauve => "#443654",
            EveningColor::EveningLilac => "#66537A",
            EveningColor::SoftWisteria => "#8D76A5",
            EveningColor::PaleThistle => "#BAA8CC",

            // Purple
            EveningColor::NightfallViolet => "#1D1029",
            EveningColor::RoyalShadow => "#321D47",
            EveningColor::DeepVelvet => "#513173",
            EveningColor::SunsetPurple => "#764EA3",
            EveningColor::LuminousViolet => "#A27DCD",

            // Titanium & UI
            EveningColor::ObsidianNight => "#111827",
            EveningColor::TitaniumShadow => "#374151",
            EveningColor::CoreTitanium => "#4B5563",
            EveningColor::TitaniumGlint => "#6B7280",
            EveningColor::MutedTitanium => "#9CA3AF",
            EveningColor::BrightTitanium => "#F3F4F6",
        }
    }
}


pub enum MorningColor {
    // Beige (Бежевий)
    ShadowSand,
    DarkAlmond,
    WarmTaupe,
    MutedParchment,
    MorningIvory,

    // Brown (Коричневий)
    DeepEarth,
    RoastedCoffee,
    WarmClay,
    CinnamonBark,
    MorningBronze,

    // Burgundy (Бордовий)
    DeepGarnet,
    BrickRed,
    WarmCrimson,
    MorningRose,
    SoftCoral,

    // Orange (Оранжевий)
    BurntUmber,
    RustyClay,
    AutumnLeaf,
    DawnOrange,
    Sunflare,

    // Brass & UI (Кольори для меж та типографіки)
    DarkCoffee,    // "#292524" - Основний текст
    AgedBrass,     // "#544C46" - Другорядний текст (покращений контраст)
    SoftBronze,    // "#D6D3D1" - Межі
    PaleAlabaster, // "#E7E5E4" - Межі
    WarmIvory,     // "#FAFAF9" - Текст на активних кнопках
    PureSunlight,  // "#FFFFFF" - Відблиски на фасках
}

impl MorningColor {
    pub fn as_hex(&self) -> &'static str {
        match self {
            // Beige
            MorningColor::ShadowSand => "#3D3730",
            MorningColor::DarkAlmond => "#5C544B",
            MorningColor::WarmTaupe => "#8C8174",
            MorningColor::MutedParchment => "#C2B6A7",
            MorningColor::MorningIvory => "#E8DECF",

            // Brown
            MorningColor::DeepEarth => "#261A14",
            MorningColor::RoastedCoffee => "#452E23",
            MorningColor::WarmClay => "#6E4B39",
            MorningColor::CinnamonBark => "#9E7057",
            MorningColor::MorningBronze => "#C79577",

            // Burgundy
            MorningColor::DeepGarnet => "#2E1215",
            MorningColor::BrickRed => "#521E24",
            MorningColor::WarmCrimson => "#7D313A",
            MorningColor::MorningRose => "#AD4A56",
            MorningColor::SoftCoral => "#D66F7C",

            // Orange
            MorningColor::BurntUmber => "#331A0B",
            MorningColor::RustyClay => "#613012",
            MorningColor::AutumnLeaf => "#964F1D",
            MorningColor::DawnOrange => "#CF732F",
            MorningColor::Sunflare => "#F5A056",

            // Brass & UI
            MorningColor::DarkCoffee => "#292524",
            MorningColor::AgedBrass => "#544C46",
            MorningColor::SoftBronze => "#D6D3D1",
            MorningColor::PaleAlabaster => "#E7E5E4",
            MorningColor::WarmIvory => "#FAFAF9",
            MorningColor::PureSunlight => "#FFFFFF",
        }
    }
}


/// Глобальні стани системи
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum SystemMode {
    Day,
    Night,
    Morning,
    Evening,
}

impl ThemeSlot {
    pub fn as_css_style(&self, mode: &SystemMode) -> String {
        match (mode, self) {
            // ==============================================================
            // --- NIGHT MODE: "Холодна сталь із теплим неоновим рефлексом" ---
            // ==============================================================

            // 1. Базові поверхні (Глибокі, з ледь помітним градієнтом для уникнення площинності)
            (SystemMode::Night, ThemeSlot::BackgroundBase) => format!(
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 50%, {} 100%)",
                NightColor::CosmicBlack.as_hex(),
                NightColor::DeepGraphite.as_hex(),
                NightColor::CosmicBlack.as_hex() // Затемнення по краях (віньєтка)
            ),
            (SystemMode::Night, ThemeSlot::BackgroundSurface) => format!(
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 100%)",
                NightColor::DeepPlum.as_hex(), // Додаємо ледь помітну теплоту сливового зверху
                NightColor::DarkAnthracite.as_hex()
            ),
            (SystemMode::Night, ThemeSlot::BackgroundElement) => format!(
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 100%)",
                NightColor::DarkAnthracite.as_hex(),
                NightColor::WetAsphalt.as_hex()
            ),

            // 2. Інтерактивні елементи (Той самий дорогий фрезерований метал)
            (SystemMode::Night, ThemeSlot::ButtonBackgroundBase) => format!(
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 12%, {} 88%, {} 100%)",
                NightColor::Titanium.as_hex(),      // 0%: Різкий світлий відблиск на верхній грані
                NightColor::WetAsphalt.as_hex(),    // 12%: Швидкий перехід у базовий колір сталі
                NightColor::DeepGraphite.as_hex(),  // 88%: Плабинне затінення донизу
                NightColor::Gunmetal.as_hex()       // 100%: Легкий рефлекс від поверхні знизу
            ),
            (SystemMode::Night, ThemeSlot::ButtonBackgroundHover) => format!(
                // При наведенні метал ніби "теплішає", відбиваючи фіолетове світло
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 15%, {} 85%, {} 100%)",
                NightColor::AshLilac.as_hex(),      // 0%: Теплий бузковий відблиск
                NightColor::Gunmetal.as_hex(),      // 15%: Світліша сталь
                NightColor::WetAsphalt.as_hex(),    // 85%: Основа
                NightColor::TwilightPurple.as_hex() // 100%: Фіолетовий рефлекс
            ),
            (SystemMode::Night, ThemeSlot::ButtonBackgroundActive) => format!(
                // Кнопка натиснута (вдавлена): тінь падає зверху, світло знизу
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 20%, {} 100%)",
                NightColor::CosmicBlack.as_hex(),   // 0%: Глибока тінь від верхньої межі
                NightColor::DeepGraphite.as_hex(),  // 20%: Основний темний фон
                NightColor::WetAsphalt.as_hex()     // 100%: Світло на нижній внутрішній грані
            ),

            // 3. Межі та роздільники (Фаски) - Суцільні кольори
            // 3. Межі та роздільники (Фаски) - Суцільні кольори
            (SystemMode::Night, ThemeSlot::BorderSubtle) => NightColor::ShadowSlate.as_hex().to_string(), // Дуже м'яка тіньова лінія
            (SystemMode::Night, ThemeSlot::BorderMain) => NightColor::CoreSlate.as_hex().to_string(),     // Чіткий контур темного металу
            (SystemMode::Night, ThemeSlot::BorderBevel) => NightColor::LightSlate.as_hex().to_string(),   // Світлий відблиск на фасці

            // 4. Типографіка - Суцільні кольори
            (SystemMode::Night, ThemeSlot::TextPrimary) => NightColor::BrightSteel.as_hex().to_string(),  // Яскрава холодна сталь, чудова читабельність
            (SystemMode::Night, ThemeSlot::TextSecondary) => NightColor::MutedSteel.as_hex().to_string(), // Приглушений сіро-синій, для дат і підказок
            (SystemMode::Night, ThemeSlot::TextInverse) => NightColor::MidnightSlate.as_hex().to_string(),// Глибокий темний, для тексту всередині світлих кнопок

            // 5. Семантичні статуси (Ефект скляних трубок зі світлодіодами всередині)
            (SystemMode::Night, ThemeSlot::StatusSuccess) => format!(
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 25%, {} 75%, {} 100%)",
                NightColor::Sage.as_hex(),          // Світлий зелений відблиск
                NightColor::MutedJade.as_hex(),     // Яскраве ядро
                NightColor::DeepPine.as_hex(),      // Темні краї трубки
                NightColor::ShadowEmerald.as_hex()  // Рефлекс
            ),
            (SystemMode::Night, ThemeSlot::StatusWarning) => format!(
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 25%, {} 75%, {} 100%)",
                NightColor::Terracotta.as_hex(),
                NightColor::DarkCopper.as_hex(),
                NightColor::DarkChocolate.as_hex(),
                NightColor::Chestnut.as_hex()
            ),
            (SystemMode::Night, ThemeSlot::StatusError) => format!(
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 25%, {} 75%, {} 100%)",
                NightColor::MutedCrimson.as_hex(),
                NightColor::Carmine.as_hex(),
                NightColor::BlackCherry.as_hex(),
                NightColor::Marsala.as_hex()
            ),

            // ==============================================================
            // --- DAY MODE: "Матовий алюміній та свіже сонячне світло" ---
            // ==============================================================

            // 1. Базові поверхні (Світлі, чисті, дихаючі)
            (SystemMode::Day, ThemeSlot::BackgroundBase) => format!(
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 100%)",
                DayColor::PlatinumWhite.as_hex(), // Абсолютно чистий верх
                DayColor::SilverMatte.as_hex()    // Легке матове ущільнення донизу
            ),
            (SystemMode::Day, ThemeSlot::BackgroundSurface) => format!(
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 100%)",
                DayColor::SilverMatte.as_hex(),
                DayColor::AluminumBase.as_hex()
            ),
            (SystemMode::Day, ThemeSlot::BackgroundElement) => format!(
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 100%)",
                DayColor::AluminumBase.as_hex(),
                DayColor::SteelGray.as_hex()
            ),

            // 2. Інтерактивні елементи (Світлий фрезерований метал)
            (SystemMode::Day, ThemeSlot::ButtonBackgroundBase) => format!(
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 12%, {} 88%, {} 100%)",
                DayColor::PlatinumWhite.as_hex(), // 0%: Жорсткий сліпучий відблиск сонця
                DayColor::SilverMatte.as_hex(),   // 12%: Базовий колір алюмінію
                DayColor::AluminumBase.as_hex(),  // 88%: Плавна матова тінь
                DayColor::SteelGray.as_hex()      // 100%: Нижня темна фаска (об'єм)
            ),
            (SystemMode::Day, ThemeSlot::ButtonBackgroundHover) => format!(
                // При наведенні метал відбиває свіжу зелень навколишнього середовища
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 15%, {} 85%, {} 100%)",
                DayColor::MintGlint.as_hex(),     // 0%: Свіжий м'ятний відблиск (ніби від скла)
                DayColor::PlatinumWhite.as_hex(), // 15%: Світліша база
                DayColor::SilverMatte.as_hex(),   // 85%: Основний об'єм
                DayColor::PaleLichen.as_hex()     // 100%: Легкий оливковий рефлекс знизу
            ),
            (SystemMode::Day, ThemeSlot::ButtonBackgroundActive) => format!(
                // Кнопка втиснута (тінь падає від верхньої рамки)
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 20%, {} 100%)",
                DayColor::SlateShadow.as_hex(),   // 0%: Глибока жорстка тінь зверху
                DayColor::SteelGray.as_hex(),     // 20%: Основний фон натиснутої кнопки
                DayColor::SilverMatte.as_hex()    // 100%: Світло відбивається на нижній внутрішній грані
            ),

            // 3. Межі та роздільники (Тонкі грані металу) - Суцільні кольори
            (SystemMode::Day, ThemeSlot::BorderSubtle) => DayColor::SubtleAluminum.as_hex().to_string(), // Ледь помітна лінія
            (SystemMode::Day, ThemeSlot::BorderMain) => DayColor::CoreAluminum.as_hex().to_string(),     // Світлий анодований алюміній
            (SystemMode::Day, ThemeSlot::BorderBevel) => DayColor::PureGlint.as_hex().to_string(),       // ТЕПЕР ЦЕ ПРАЦЮЄ: Яскравий відблиск світла виділяється на PlatinumWhite

            // 4. Типографіка - Суцільні кольори
            (SystemMode::Day, ThemeSlot::TextPrimary) => DayColor::IronGraphite.as_hex().to_string(),    // Темно-сірий "графіт", ідеальна читабельність
            (SystemMode::Day, ThemeSlot::TextSecondary) => DayColor::SteelShadow.as_hex().to_string(),   // Щільний сірий для дат/підказок
            (SystemMode::Day, ThemeSlot::TextInverse) => DayColor::CleanPaper.as_hex().to_string(),      // Білий, для тексту на активних темних кнопках

            // 5. Семантичні статуси
            (SystemMode::Day, ThemeSlot::StatusSuccess) => format!(
                // Яскравий соковитий зелений
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 25%, {} 75%, {} 100%)",
                DayColor::MintGlint.as_hex(),    // Відблиск
                DayColor::SpringCanopy.as_hex(), // Ядро
                DayColor::LushLeaf.as_hex(),     // Тінь
                DayColor::DeepFoliage.as_hex()   // Контур
            ),
            (SystemMode::Day, ThemeSlot::StatusWarning) => format!(
                // Використовуємо оливковий (хакі) для попереджень (Warn)
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 25%, {} 75%, {} 100%)",
                DayColor::PaleLichen.as_hex(),
                DayColor::FadedMoss.as_hex(),
                DayColor::FieldOlive.as_hex(),
                DayColor::MilitaryDrab.as_hex()
            ),
            (SystemMode::Day, ThemeSlot::StatusError) => format!(
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 50%, {} 100%)",
                DayColor::FadedBrick.as_hex(),
                DayColor::MatteRust.as_hex(),
                DayColor::SlateShadow.as_hex() // В кінці залишаємо твій фірмовий графіт для жорсткості
            ),

            // =================================================================
            // --- MORNING MODE: "Полірована бронза та м'яке ранкове світло" ---
            // =================================================================

            // 1. Базові поверхні (Теплий пергамент та м'які тіні)
            (SystemMode::Morning, ThemeSlot::BackgroundBase) => format!(
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 100%)",
                MorningColor::MorningIvory.as_hex(), // Дуже м'який світло-бежевий
                MorningColor::MutedParchment.as_hex() // Плавно перетікає в теплий пергамент
            ),
            (SystemMode::Morning, ThemeSlot::BackgroundSurface) => format!(
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 100%)",
                MorningColor::MutedParchment.as_hex(),
                MorningColor::WarmTaupe.as_hex()
            ),
            (SystemMode::Morning, ThemeSlot::BackgroundElement) => format!(
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 100%)",
                MorningColor::WarmTaupe.as_hex(),
                MorningColor::DarkAlmond.as_hex()
            ),

            // 2. Інтерактивні елементи (Ефект важкої бронзи та латуні)
            (SystemMode::Morning, ThemeSlot::ButtonBackgroundBase) => format!(
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 12%, {} 88%, {} 100%)",
                MorningColor::MorningIvory.as_hex(),  // 0%: Світлий, різкий відблиск ранкового сонця
                MorningColor::MorningBronze.as_hex(), // 12%: Базовий колір бронзи
                MorningColor::WarmClay.as_hex(),      // 88%: Насичена глиняна тінь
                MorningColor::RoastedCoffee.as_hex()  // 100%: Глибокий кавовий рефлекс знизу
            ),
            (SystemMode::Morning, ThemeSlot::ButtonBackgroundHover) => format!(
                // При наведенні бронза "спалахує" теплим оранжевим ранковим світлом
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 15%, {} 85%, {} 100%)",
                MorningColor::Sunflare.as_hex(),      // 0%: Яскравий сонячний спалах
                MorningColor::DawnOrange.as_hex(),    // 15%: Тепла оранжева база
                MorningColor::MorningBronze.as_hex(), // 85%: Бронзовий об'єм
                MorningColor::CinnamonBark.as_hex()   // 100%: Рефлекс кориці
            ),
            (SystemMode::Morning, ThemeSlot::ButtonBackgroundActive) => format!(
                // Кнопка втиснута (глибока тінь, схожа на темне дерево або каву)
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 20%, {} 100%)",
                MorningColor::DeepEarth.as_hex(),     // 0%: Максимально жорстка тінь
                MorningColor::RoastedCoffee.as_hex(), // 20%: Основний фон вдавленої кнопки
                MorningColor::MorningBronze.as_hex()  // 100%: Нижній світловий рефлекс
            ),

            // 3. Межі та роздільники (Фаски з мідним відливом) - Суцільні кольори
            (SystemMode::Morning, ThemeSlot::BorderSubtle) => MorningColor::PaleAlabaster.as_hex().to_string(), // Дуже ніжна тепла лінія
            (SystemMode::Morning, ThemeSlot::BorderMain) => MorningColor::SoftBronze.as_hex().to_string(),      // М'яка світла бронза
            (SystemMode::Morning, ThemeSlot::BorderBevel) => MorningColor::PureSunlight.as_hex().to_string(),   // Чистий відблиск сонця

            // 4. Типографіка - Суцільні кольори
            (SystemMode::Morning, ThemeSlot::TextPrimary) => MorningColor::DarkCoffee.as_hex().to_string(),     // Темний теплий колір, майже кавовий
            (SystemMode::Morning, ThemeSlot::TextSecondary) => MorningColor::AgedBrass.as_hex().to_string(),    // Приглушена темна латунь, надійна читабельність
            (SystemMode::Morning, ThemeSlot::TextInverse) => MorningColor::WarmIvory.as_hex().to_string(),      // Колір слонової кістки / теплий білий

            // 5. Семантичні статуси
            (SystemMode::Morning, ThemeSlot::StatusSuccess) => format!(
                // Success: Використовуємо життєрадісний яскравий сонячний спалах (золото/оранж)
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 25%, {} 75%, {} 100%)",
                MorningColor::Sunflare.as_hex(),
                MorningColor::DawnOrange.as_hex(),
                MorningColor::AutumnLeaf.as_hex(),
                MorningColor::RustyClay.as_hex()
            ),
            (SystemMode::Morning, ThemeSlot::StatusWarning) => format!(
                // Warning: Тепла кориця та запечена глина (глибокий мідний)
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 25%, {} 75%, {} 100%)",
                MorningColor::MorningBronze.as_hex(),
                MorningColor::CinnamonBark.as_hex(),
                MorningColor::WarmClay.as_hex(),
                MorningColor::RoastedCoffee.as_hex()
            ),
            (SystemMode::Morning, ThemeSlot::StatusError) => format!(
                // Error: Чудовий дорогий бордовий (рубіновий/гранатовий) колір
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 25%, {} 75%, {} 100%)",
                MorningColor::SoftCoral.as_hex(),    // Світлий рожево-кораловий відблиск
                MorningColor::MorningRose.as_hex(),
                MorningColor::WarmCrimson.as_hex(),
                MorningColor::DeepGarnet.as_hex()    // Насичена темно-бордова тінь
            ),

            // =========================================================================
            // --- EVENING MODE: "Анодований синій титан у променях заходу сонця" ---
            // =========================================================================

            // 1. Базові поверхні (Глибокі сутінки, перехід від темно-синього до фіолетового)
            (SystemMode::Evening, ThemeSlot::BackgroundBase) => format!(
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 100%)",
                EveningColor::MidnightNavy.as_hex(),   // Найтемніший синій
                EveningColor::NightfallViolet.as_hex() // Плавно стікає у фіолетову безодню
            ),
            (SystemMode::Evening, ThemeSlot::BackgroundSurface) => format!(
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 100%)",
                EveningColor::NightfallViolet.as_hex(),
                EveningColor::DeepIndigo.as_hex()
            ),
            (SystemMode::Evening, ThemeSlot::BackgroundElement) => format!(
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 100%)",
                EveningColor::DeepIndigo.as_hex(),
                EveningColor::TwilightBlue.as_hex()
            ),

            // 2. Інтерактивні елементи (Темний метал із драматичними світловими зламами)
            (SystemMode::Evening, ThemeSlot::ButtonBackgroundBase) => format!(
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 12%, {} 88%, {} 100%)",
                EveningColor::EveningGlint.as_hex(), // 0%: Холодний блакитний відблиск (залишок світла неба)
                EveningColor::TwilightBlue.as_hex(), // 12%: Базовий вечірній синій
                EveningColor::DeepIndigo.as_hex(),   // 88%: Глибока тінь
                EveningColor::RoyalShadow.as_hex()   // 100%: Густий фіолетовий рефлекс знизу
            ),
            (SystemMode::Evening, ThemeSlot::ButtonBackgroundHover) => format!(
                // При наведенні метал "ловить" промінь призахідного сонця (золото/латунь)
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 15%, {} 85%, {} 100%)",
                EveningColor::GoldenFlare.as_hex(),  // 0%: Сліпучий золотий спалах
                EveningColor::SunsetGold.as_hex(),   // 15%: Тепла бронза змішується з металом
                EveningColor::TwilightBlue.as_hex(), // 85%: Повернення до синьої бази
                EveningColor::DeepVelvet.as_hex()    // 100%: Глибока фіолетова тінь для контрасту
            ),
            (SystemMode::Evening, ThemeSlot::ButtonBackgroundActive) => format!(
                // Кнопка втиснута (сонячне світло перекривається, залишається лише холодна тінь)
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 20%, {} 100%)",
                EveningColor::MidnightNavy.as_hex(), // 0%: Жорстка темна тінь
                EveningColor::DeepIndigo.as_hex(),   // 20%: База втиснутої кнопки
                EveningColor::TwilightCyan.as_hex()  // 100%: Блакитне світло пробивається знизу
            ),

            // 3. Межі та роздільники (Фаски з неоновим відливом) - Суцільні кольори
            (SystemMode::Evening, ThemeSlot::BorderSubtle) => EveningColor::TitaniumShadow.as_hex().to_string(), // Глибока тінь
            (SystemMode::Evening, ThemeSlot::BorderMain) => EveningColor::CoreTitanium.as_hex().to_string(),     // Темний титан
            (SystemMode::Evening, ThemeSlot::BorderBevel) => EveningColor::TitaniumGlint.as_hex().to_string(),   // Відблиск вечірнього металу

            // 4. Типографіка - Суцільні кольори
            (SystemMode::Evening, ThemeSlot::TextPrimary) => EveningColor::BrightTitanium.as_hex().to_string(),  // Дуже світлий титан
            (SystemMode::Evening, ThemeSlot::TextSecondary) => EveningColor::MutedTitanium.as_hex().to_string(), // Приглушений металік
            (SystemMode::Evening, ThemeSlot::TextInverse) => EveningColor::ObsidianNight.as_hex().to_string(),   // Майже чорний з фіолетовим відтінком

            // 5. Семантичні статуси
            (SystemMode::Evening, ThemeSlot::StatusSuccess) => format!(
                // Success: Електричний блакитний/ціан (світлодіодне світіння)
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 25%, {} 75%, {} 100%)",
                EveningColor::EveningGlint.as_hex(),
                EveningColor::SoftFrost.as_hex(),
                EveningColor::DuskCerulean.as_hex(),
                EveningColor::DeepAzure.as_hex()
            ),
            (SystemMode::Evening, ThemeSlot::StatusWarning) => format!(
                // Warning: Чистий ефект заходу сонця (від золота до темного бурштину)
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 25%, {} 75%, {} 100%)",
                EveningColor::GoldenFlare.as_hex(),
                EveningColor::WarmBrass.as_hex(),
                EveningColor::SunsetGold.as_hex(),
                EveningColor::DarkAmber.as_hex()
            ),
            (SystemMode::Evening, ThemeSlot::StatusError) => format!(
                // Error: Драматичний, містичний фіолетовий (люмінесцентний пурпур)
                "linear-gradient({LIGHT_ANGLE}, {} 0%, {} 25%, {} 75%, {} 100%)",
                EveningColor::LuminousViolet.as_hex(),
                EveningColor::SunsetPurple.as_hex(),
                EveningColor::DeepVelvet.as_hex(),
                EveningColor::RoyalShadow.as_hex()
            )
        }
    }
}