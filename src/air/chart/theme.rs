//! Picture styles: 3 moods × 50 templates, each a palette, a scene, the dog (pose, face, gear),
//! a prop, an effect and a meme overlay.


use anyhow::Result;

use super::dog::{Dog, Eyewear, Hat, Neck, Pose};
use super::meme::Meme;
use super::mood::Mood;
use super::props::{Fx, Prop};
use super::scene::Scene;
use crate::air::metric::Level;

pub const LEVELS: [Level; 4] = [Level::Green, Level::Yellow, Level::Red, Level::Black];

/// Neon traffic light, the same in every style so levels always read the same.
pub fn level_color(level: Level) -> &'static str {
    match level {
        Level::Green => "#3dff8b",
        Level::Yellow => "#ffe14d",
        Level::Red => "#ff3864",
        Level::Black => "#c44dff",
    }
}

pub fn level_name(level: Level) -> &'static str {
    match level {
        Level::Green => "норма",
        Level::Yellow => "повышено",
        Level::Red => "высоко",
        Level::Black => "опасно",
    }
}

pub struct Palette {
    pub bg: (&'static str, &'static str),
    pub accent: &'static str,
    pub accent2: &'static str,
    pub text: &'static str,
    pub muted: &'static str,
    pub grid: &'static str,
    pub card: &'static str,
    /// Silhouettes: buildings, mountains, rooftops.
    pub deep: &'static str,
    pub lens: &'static str,
    pub coat: (&'static str, &'static str),
    pub mask: &'static str,
}

macro_rules! palette {
    ($bg0:literal $bg1:literal | $acc:literal $acc2:literal | $text:literal $muted:literal $grid:literal $card:literal | $deep:literal $lens:literal | $c0:literal $c1:literal $mask:literal) => {
        Palette {
            bg: ($bg0, $bg1),
            accent: $acc,
            accent2: $acc2,
            text: $text,
            muted: $muted,
            grid: $grid,
            card: $card,
            deep: $deep,
            lens: $lens,
            coat: ($c0, $c1),
            mask: $mask,
        }
    };
}

const NVG: usize = 0;
const SYNTH: usize = 1;
const AMBER: usize = 2;
const ICE: usize = 3;
const BLOOD: usize = 4;
const TOXIC: usize = 5;
const VAPOR: usize = 6;
const MATRIX: usize = 7;
const GOLD: usize = 8;
const ULTRA: usize = 9;
const SAKURA: usize = 10;
const HAZARD: usize = 11;
const MINT: usize = 12;
const PEACH: usize = 13;
const OCEAN: usize = 14;
const INFERNO: usize = 15;
const ALARM: usize = 16;
const RUST: usize = 17;

pub const PALETTES: [Palette; 18] = [
    palette!("#010c05" "#03140a" | "#39ff6a" "#00ffd0" | "#d9ffe0" "#5f9a6c" "#1d4a2b" "#041a0c" | "#052a12" "#b8ff3d" | "#1d3b22" "#0b2412" "#06120a"),
    palette!("#0d0221" "#1a0533" | "#ff2fd6" "#00e5ff" | "#f7ecff" "#a084c8" "#3f2468" "#160634" | "#1b0838" "#ff2fd6" | "#3a2252" "#1a0c30" "#0c0418"),
    palette!("#0e0902" "#1b1104" | "#ffb000" "#ff5e1a" | "#ffeccc" "#a88752" "#4a3410" "#1c1205" | "#1d1406" "#ff8a1a" | "#5a3a12" "#2a1a06" "#120b02"),
    palette!("#020b14" "#04162a" | "#3ad7ff" "#7a8cff" | "#e3f6ff" "#6f8fb0" "#1c3550" "#061a2e" | "#0a2238" "#9ff0ff" | "#2a4560" "#0f2236" "#050f1a"),
    palette!("#120204" "#1f0508" | "#ff2a3d" "#ffd23f" | "#ffe3e3" "#a86a70" "#4a1a20" "#1e070b" | "#2a0a10" "#ff2a3d" | "#4a2018" "#24100c" "#120505"),
    palette!("#080c02" "#121a04" | "#c6ff00" "#ff00a8" | "#f4ffd6" "#8fa060" "#34420f" "#141c06" | "#1c2808" "#c6ff00" | "#3c4a18" "#1a220a" "#0a0e04"),
    palette!("#1a1030" "#2b1a4a" | "#ff9de2" "#8ef6e4" | "#fff4fb" "#b49ad0" "#4c3a72" "#241640" | "#32225a" "#8ef6e4" | "#6a4a8a" "#3a2660" "#1a1030"),
    palette!("#000400" "#000a02" | "#00ff41" "#00b32d" | "#ccffd5" "#3d8f4f" "#0d3317" "#001a07" | "#002a0b" "#00ff41" | "#0f2a14" "#051408" "#000800"),
    palette!("#0b0a08" "#16130d" | "#f5c542" "#fff1c1" | "#fff6dc" "#a89a72" "#3d3520" "#17140c" | "#221d10" "#f5c542" | "#5a4520" "#2a2010" "#0e0b05"),
    palette!("#08021a" "#12052e" | "#9d4dff" "#00ffa3" | "#efe6ff" "#8a76b8" "#2e1a5c" "#12062a" | "#1c0a40" "#00ffa3" | "#3a2266" "#1a0c3a" "#0a0418"),
    palette!("#140612" "#220a1c" | "#ff6fae" "#39f0d8" | "#ffe8f2" "#b07a96" "#4a2040" "#220c1e" | "#2e1028" "#39f0d8" | "#5a3040" "#2a1420" "#140810"),
    palette!("#0d0700" "#1a0d00" | "#ff7a00" "#00d9ff" | "#fff0e0" "#a8805a" "#4a2c08" "#1d1004" | "#2a1806" "#00d9ff" | "#6a3a10" "#301a06" "#140a02"),
    palette!("#02110e" "#062019" | "#5effc8" "#b3ff6b" | "#e6fff6" "#6fa898" "#1c4a3e" "#06201a" | "#0b2e26" "#5effc8" | "#7a5a32" "#3a2814" "#14100a"),
    palette!("#1a0b14" "#2c1420" | "#ffa07a" "#ffd56b" | "#fff1e8" "#b48a84" "#4e2a34" "#261018" | "#3a1a28" "#ffd56b" | "#8a5a2a" "#4a2c14" "#1a0e08"),
    palette!("#010a18" "#03172e" | "#2fd2ff" "#5effa8" | "#e2f6ff" "#5f8eb0" "#173a5a" "#04182e" | "#082640" "#2fd2ff" | "#5a4a30" "#2a2214" "#0c0a06"),
    palette!("#140200" "#2a0600" | "#ff5a1f" "#ffd84a" | "#fff0e0" "#b07a5a" "#5a1a0a" "#220804" | "#3a0c04" "#ffd84a" | "#7a3410" "#3a1606" "#140602"),
    palette!("#160006" "#26000c" | "#ff1f3d" "#ffffff" | "#ffe8ec" "#b06a78" "#5a0a1c" "#22040c" | "#3a0614" "#ff1f3d" | "#6a2a20" "#30120c" "#140606"),
    palette!("#0f0804" "#1c0f06" | "#ff8f3a" "#3ad7c0" | "#fff0e4" "#a8826a" "#4a2c16" "#1c1008" | "#2c1a0c" "#3ad7c0" | "#7a4a22" "#3a220e" "#140c06"),
];

/// One picture template: palette, scene, the dog as dressed for the mood, a prop, an effect and a meme.
#[derive(Debug, Clone, Copy)]
pub struct Template {
    pub name: &'static str,
    pub mood: Mood,
    /// Position within the mood's pool.
    pub number: usize,
    pub palette: usize,
    pub scene: Scene,
    pub dog: Dog,
    pub prop: Prop,
    pub fx: Fx,
    pub meme: Meme,
}

/// Templates per mood.
pub const PER_MOOD: usize = 50;
pub const COUNT: usize = PER_MOOD * Mood::ALL.len();

use Meme::{Banner, Bubble, Caption, DealWithIt, Doge, Laser, Plain, Stamp, Sticker, Thought};

/// Name and meme of each template; everything else is mixed in by `template`.
const CALM: [(&str, Meme); PER_MOOD] = [
    ("ДЫШИМ РОВНО", Plain),
    ("ТИХИЙ ВЕЧЕР", Bubble("ВСЁ ЧИСТО,", "КОЖАНЫЙ")),
    ("ХОРОШИЙ МАЛЬЧИК", Sticker("ХОРОШИЙ МАЛЬЧИК")),
    ("СВЕЖИЙ БРИЗ", Thought("А НЕ ПОГУЛЯТЬ", "ЛИ НАМ?")),
    ("ЧИЛЛ-ПРОТОКОЛ", DealWithIt),
    (
        "ЛАЙТ-МОД",
        Doge(["such fresh", "wow", "very O₂", "much chill"]),
    ),
    ("ВОЗДУХ ОДОБРЕН", Stamp("ОДОБРЕНО")),
    ("СЛУЖБА СПОКОЙНА", Caption("ВОЗДУХ ЧИСТЫЙ", "МОЖНО ГЛАДИТЬ")),
    ("НЕОНОВЫЙ ПОКОЙ", Plain),
    ("ПАТРУЛЬ ОТДЫХАЕТ", Bubble("ДЕЖУРСТВО", "НА ДИВАНЕ")),
    ("ЗЕЛЁНЫЙ СВЕТ", Sticker("ВСЁ ЗЕЛЁНОЕ")),
    ("МЯТНЫЙ ВЕТЕР", Thought("ПАХНЕТ", "СВОБОДОЙ")),
    (
        "ДОБРЫЙ НОС",
        Doge(["очень свежо", "вау", "такой нюх", "много O₂"]),
    ),
    ("СИСТЕМА В НОРМЕ", Stamp("НОРМА")),
    ("ВЕЧЕРНИЙ ОБХОД", Caption("ДАТЧИКИ СПЯТ", "Я НЕТ")),
    ("ДЗЕН-К9", Plain),
    ("КОФЕ-БРЕЙК", Bubble("ЕЩЁ КОФЕ —", "И НА ПОСТ")),
    ("ХВОСТ ПИСТОЛЕТОМ", Sticker("ХВОСТ ВВЕРХ")),
    ("МЕЧТЫ О МЯЧИКЕ", Thought("МЯЧИК...", "МЯЧИК!")),
    ("ЛУЧШИЙ ДЕНЬ", DealWithIt),
    (
        "САД НА БАЛКОНЕ",
        Doge(["such leaf", "wow", "very green", "much air"]),
    ),
    ("ТЕСТ ПРОЙДЕН", Stamp("ЧИСТО")),
    ("СВЕЖАЯ ГОЛОВА", Caption("КОГДА ПРОВЕТРИЛИ", "И ВСЁ ПОНЯЛ")),
    ("НОЧНОЙ ЭМБИЕНТ", Plain),
    ("ДОБРЫЙ ДОЗОР", Bubble("ГАВ.", "(ЭТО ХОРОШО)")),
    ("СЕВЕРНОЕ СИЯНИЕ", Sticker("ЛЁГКИЕ РАДЫ")),
    ("МЯГКАЯ ЛАПА", Thought("ПОЧЕСАТЬ БЫ", "ЗА УХОМ")),
    ("ДЕРЖИ ВОЛНУ", DealWithIt),
    (
        "ПОРТОВЫЙ ВЕТЕР",
        Doge(["so breeze", "wow", "very sea", "much sniff"]),
    ),
    ("СЕРТИФИЦИРОВАНО", Stamp("К9 ОК")),
    ("КАЙФ-РЕЖИМ", Caption("ВОЗДУХ НОРМ", "НАСТРОЕНИЕ НОРМ")),
    ("ОРБИТАЛЬНЫЙ ЧИЛЛ", Plain),
    ("ПЛЮШЕВЫЙ СПЕЦНАЗ", Bubble("ОБНИМАШКИ", "РАЗРЕШЕНЫ")),
    ("ИДЕАЛЬНЫЙ ФОН", Sticker("100% ВОЗДУХ")),
    ("ЛАВОВАЯ ЛАМПА", Thought("ДЫШУ...", "НАСЛАЖДАЮСЬ")),
    ("СОЛНЕЧНЫЕ ОЧКИ", DealWithIt),
    (
        "ПОЛНЫЙ ШТИЛЬ",
        Doge(["so calm", "wow", "very zen", "much tail"]),
    ),
    ("ПРОВЕРЕНО НОСОМ", Stamp("ПРОНЮХАНО")),
    ("ВСЁ ПО ПЛАНУ", Caption("ПЛАН НА ВЕЧЕР:", "ДЫШАТЬ")),
    ("ТЁПЛЫЙ ЛАМПОВЫЙ", Plain),
    ("СИНТВЕЙВ-ДОЗОР", Bubble("ЧИСТЫЙ ВОЗДУХ —", "ЧИСТЫЙ ВАЙБ")),
    ("ВЕСНА 2077", Sticker("ВЕСНА 2077")),
    ("СОН НА ПОСТУ", Thought("ZZZ...", "ВСЁ ЧИСТО")),
    ("КРУТОЙ ПЁС", DealWithIt),
    (
        "ВИТАМИН O₂",
        Doge(["очень кислород", "вау", "такой бриз", "много лап"]),
    ),
    ("КАЧЕСТВО К9", Stamp("ГОСТ К9")),
    (
        "ПОРЯДОК В ДОМЕ",
        Caption("ФОРТОЧКА ОТКРЫТА", "ДУША СПОКОЙНА"),
    ),
    ("НОЧЬ БЕЗ ПЫЛИ", Plain),
    ("ЛАПКИ ВВЕРХ", Bubble("ДАЙ ПЯТЬ", "ЗА ВОЗДУХ")),
    ("ЭТАЛОН ДЫХАНИЯ", Sticker("ЭТАЛОН")),
];

const ALERT: [(&str, Meme); PER_MOOD] = [
    ("ПОДОЗРЕНИЕ", Plain),
    ("НЮХ НАСТОРОЖЕ", Bubble("ЧТО-ТО", "НЕ ТАК...")),
    ("ДУШНОВАТО", Thought("ФОРТОЧКУ БЫ", "ОТКРЫТЬ")),
    ("СКАНИРУЮ", Laser),
    ("ДЕЖУРНЫЙ РЕЖИМ", Caption("Я ВСЁ ВИЖУ", "И ВСЁ НЮХАЮ")),
    (
        "ХМ-ПРОТОКОЛ",
        Doge(["such hmm", "wow", "very ppm", "much sus"]),
    ),
    ("НА ПРОВЕРКЕ", Stamp("ПРОВЕРКА")),
    ("ЖЁЛТЫЙ КОД", Sticker("ЖЁЛТЫЙ КОД")),
    ("СЛЕД ПЫЛИ", Plain),
    ("ДОПРОС ДАТЧИКА", Bubble("ОТКУДА", "ЭТА ПЫЛЬ?")),
    ("ПОДЪЁМ CO₂", Thought("ЧЕЛОВЕКИ", "ДЫШАТ ГРОМКО")),
    ("ЛАЗЕРНЫЙ НЮХ", Laser),
    ("ПОДОЗРИТЕЛЬНО", Caption("НЕ ПОНЯЛ", "А ЧТО ЗА PPM")),
    (
        "ОЧЕНЬ ХМ",
        Doge(["очень хм", "вау", "такой PM", "много подозрений"]),
    ),
    ("ВЗЯТО НА КОНТРОЛЬ", Stamp("КОНТРОЛЬ")),
    ("БОЕВАЯ СТОЙКА", Sticker("ГОТОВ!")),
    ("ТИХАЯ ТРЕВОГА", Plain),
    ("СЛУШАЙ МЕНЯ", Bubble("ОТКРОЙ ОКНО,", "ПОЖАЛУЙСТА")),
    ("ДЫХАНИЕ СПЁРТО", Thought("ЭТО ВОЗДУХ", "ИЛИ ПЛОВ?")),
    ("ЛАЗЕРНЫЙ ДОЗОР", Laser),
    (
        "НЕ ДЫШИ НА МЕНЯ",
        Caption("КОГДА ВСЕ ДЫШАТ", "А ОКНО ЗАКРЫТО"),
    ),
    (
        "СТРОГИЙ ВЗГЛЯД",
        Doge(["such stare", "wow", "very yellow", "much nope"]),
    ),
    ("НАРУШЕНИЕ", Stamp("НАРУШЕНИЕ")),
    ("ОРАНЖЕВЫЙ УРОВЕНЬ", Sticker("ПОВЫШЕНО")),
    ("ПЕРЕХВАТ", Plain),
    ("КТО ЗДЕСЬ?", Bubble("КТО ЗДЕСЬ", "НАДЫШАЛ?")),
    ("ПОЛУЗАКРЫТЫЕ ГЛАЗА", Thought("ЕЩЁ ЧУТЬ-ЧУТЬ", "И ГАВКНУ")),
    ("ИК-ПРИЦЕЛ", Laser),
    ("РАЗБОР ПОЛЁТОВ", Caption("CO₂ РАСТЁТ", "НАСТРОЕНИЕ ПАДАЕТ")),
    (
        "ПЫЛЕВАЯ БУРЯ?",
        Doge(["so dust", "wow", "very PM10", "much achoo"]),
    ),
    ("ОСОБЫЙ КОНТРОЛЬ", Stamp("ВНИМАНИЕ")),
    ("ДЕЖУРНЫЙ К9", Sticker("НА ПОСТУ")),
    ("СЕРВЕРНЫЙ ЖАР", Plain),
    ("РАЦИЯ ТРЕЩИТ", Bubble("ПРИЁМ, БАЗА.", "ДУШНО. ПРИЁМ")),
    ("ГДЕ ВЕНТИЛЯЦИЯ", Thought("ВЕНТИЛЯЦИЯ,", "ТЫ ГДЕ?")),
    ("ГЛАЗ-ЛАЗЕР", Laser),
    ("ВЫ ИЗДЕВАЕТЕСЬ?", Caption("ОПЯТЬ ЗАКРЫЛИ", "ФОРТОЧКУ?")),
    (
        "НАПРЯГ",
        Doge(["such tense", "wow", "very sniff", "much ears"]),
    ),
    ("ПОД НАБЛЮДЕНИЕМ", Stamp("НАБЛЮДАЮ")),
    ("ЖЁЛТАЯ КАРТОЧКА", Sticker("ЖЁЛТАЯ КАРТОЧКА")),
    ("ЛАБОРАТОРНЫЙ ТЕСТ", Plain),
    (
        "ПЕРЕУЛОК ПОДОЗРЕНИЙ",
        Bubble("ТУТ ЧТО-ТО", "ВИСИТ В ВОЗДУХЕ"),
    ),
    ("ДУМАЮ О ВЕТРЕ", Thought("СКВОЗНЯК", "РЕШИТ ВСЁ")),
    ("ЛУЧ ИСТИНЫ", Laser),
    ("ДРОН-РАЗВЕДКА", Caption("ДРОН ДОКЛАДЫВАЕТ:", "ДУШНИЛОВО")),
    (
        "НЮХ-ДИАГНОСТИКА",
        Doge(["очень душно", "вау", "такой CO₂", "много хм"]),
    ),
    ("К ПРОВЕТРИВАНИЮ", Stamp("ПРОВЕТРИТЬ")),
    ("РЕЖИМ ОХОТЫ", Sticker("ОХОТА НА PPM")),
    ("ДОЖДЛИВЫЙ ДОЗОР", Plain),
    ("ПОСЛЕДНЕЕ СЛОВО", Bubble("ЭТО ПОСЛЕДНЕЕ", "ПРЕДУПРЕЖДЕНИЕ")),
];

const PANIC: [(&str, Meme); PER_MOOD] = [
    ("ПАНИКА", Banner("ТРЕВОГА")),
    ("ЭТО НОРМАЛЬНО?", Caption("ЭТО НОРМАЛЬНО", "ВСЁ НОРМАЛЬНО")),
    ("ВСЕ НА ВЫХОД", Bubble("ВСЕ НА ВЫХОД!", "ЛАПЫ В РУКИ!")),
    ("ЧЁРНЫЙ КОД", Stamp("ЭВАКУАЦИЯ")),
    ("ГАЗОВАЯ АТАКА", Laser),
    (
        "КРИК ДУШИ",
        Doge(["such panic", "АААА", "very black", "much run"]),
    ),
    ("НЕЧЕМ ДЫШАТЬ", Thought("Я ВИЖУ СВЕТ", "В КОНЦЕ ОКНА")),
    ("ОКНА НАСТЕЖЬ", Sticker("ОТКРОЙ ОКНО!!!")),
    ("КРАСНАЯ ЗОНА", Banner("ОПАСНО")),
    ("ПРОТИВОГАЗ ВКЛ", Caption("ПРОТИВОГАЗ:", "НЕ АКСЕССУАР")),
    ("МЫ ВСЕ ЗАДОХНЁМСЯ", Bubble("МЫ ВСЕ", "ЗАДОХНЁМСЯ!!!")),
    ("КРИТИЧЕСКИЙ CO₂", Stamp("КРИТИЧНО")),
    ("ЛАЗЕРНАЯ ПАНИКА", Laser),
    (
        "АААААА",
        Doge(["АААА", "вау (нет)", "очень плохо", "много чёрного"]),
    ),
    ("ПОСЛЕДНИЙ ВДОХ", Thought("ЗАВЕЩАЮ", "МЯЧИК ДРУГУ")),
    ("ЭВАКУАЦИЯ", Sticker("ЭВАКУАЦИЯ")),
    ("ПОЖАРНЫЙ РЕЖИМ", Banner("ПРОВЕТРИТЬ СЕЙЧАС")),
    (
        "ОГОНЬ В ЛЁГКИХ",
        Caption("КОГДА CO₂ ЗА 2000", "А ТЫ ВСЁ ЕЩЁ ТУТ"),
    ),
    ("SOS", Bubble("SOS! SOS!", "ГАВ-ГАВ-ГАВ!")),
    ("ЗОНА ОТЧУЖДЕНИЯ", Stamp("ЗАПРЕЩЕНО")),
    ("ГЛАЗА КРОВЬЮ", Laser),
    (
        "ДЫМ КОРОМЫСЛОМ",
        Doge(["such smoke", "wow", "very cough", "much run"]),
    ),
    ("БЕГИ, ПЁС, БЕГИ", Thought("БЕЖАТЬ...", "К ФОРТОЧКЕ")),
    ("ХАОС-К9", Sticker("ХАОС")),
    ("СИРЕНА", Banner("СИРЕНА")),
    ("ВСЁ ПРОПАЛО", Caption("ВСЁ ПРОПАЛО", "ОТКРЫВАЙ ОКНО")),
    ("КРИК В ЭФИР", Bubble("БАЗА! БАЗА!", "ЗДЕСЬ ЧЁРНЫЙ!")),
    ("ЧЁРНАЯ МЕТКА", Stamp("ЧЁРНЫЙ")),
    ("ПЕРЕГРУЗКА", Laser),
    (
        "ОЧЕНЬ СТРАШНО",
        Doge(["очень страшно", "вау", "такой дым", "много паники"]),
    ),
    ("СИЛЫ НА ИСХОДЕ", Thought("ПЕРЕДАЙТЕ,", "ЧТО Я ГАВКАЛ")),
    ("КРАСНАЯ КНОПКА", Sticker("ЖМИ ОКНО")),
    ("ТОКСИЧНЫЙ ШТОРМ", Banner("ТОКСИЧНО")),
    ("НЕ ДЫШАТЬ", Caption("ВДОХ", "НЕ РЕКОМЕНДУЕТСЯ")),
    ("ГОРИТ!", Bubble("ГОРИТ!", "ВСЁ ГОРИТ!")),
    ("ПРОТОКОЛ ОМЕГА", Stamp("ОМЕГА")),
    ("КРАСНЫЙ ГЛАЗ", Laser),
    (
        "ПАНИКА.EXE",
        Doge(["panic.exe", "wow", "error 2000", "much fail"]),
    ),
    ("НА ГРАНИ", Thought("ЕЩЁ ЧУТЬ-ЧУТЬ", "И Я ВСЁ")),
    ("ЖЁСТКИЙ ЧЁРНЫЙ", Sticker("ЧЁРНЫЙ УРОВЕНЬ")),
    ("ТРЕВОЖНЫЙ ЧЕМОДАН", Banner("ЭВАКУАЦИЯ")),
    ("ДЫШИ В ПАКЕТ", Caption("ДЫШИ В ПАКЕТ", "ТОЛЬКО НЕ ЗДЕСЬ")),
    ("ГРОЗА", Bubble("ГРОМ, МОЛНИИ", "И 2000 PPM")),
    ("КОНЕЦ СВЕТА", Stamp("КОНЕЦ")),
    ("ЛАЗЕР ОТЧАЯНИЯ", Laser),
    (
        "ДЫМОВАЯ ЗАВЕСА",
        Doge(["such haze", "wow", "very black", "much cough"]),
    ),
    ("ЗАЧЕМ Я ЗДЕСЬ", Thought("Я ПРОСТО", "ХОТЕЛ МЯЧИК")),
    ("ПОЛУНДРА", Sticker("ПОЛУНДРА!")),
    ("ЧЁРНЫЙ ЛЕБЕДЬ", Banner("ЧЁРНЫЙ УРОВЕНЬ")),
    ("ФИНАЛЬНЫЙ БОСС", Caption("ФИНАЛЬНЫЙ БОСС:", "CO₂")),
];

/// What each mood draws from.
struct Kit {
    table: &'static [(&'static str, Meme); PER_MOOD],
    palettes: &'static [usize],
    scenes: &'static [Scene],
    eyewear: &'static [Eyewear],
    props: &'static [Prop],
    fx: &'static [Fx],
    patches: &'static [&'static str],
}

const HATS: [Hat; 6] = [
    Hat::None,
    Hat::Helmet,
    Hat::Beanie,
    Hat::Headset,
    Hat::Headband,
    Hat::None,
];
const NECKS: [Neck; 5] = [
    Neck::Collar,
    Neck::Harness,
    Neck::Bandana,
    Neck::Vest,
    Neck::Scarf,
];
const FRONT_TILTS: [f64; 5] = [0.0, -9.0, 7.0, 13.0, -13.0];
const SIDE_TILTS: [f64; 3] = [0.0, -5.0, 5.0];

fn kit(mood: Mood) -> Kit {
    use Eyewear as E;
    use Scene as S;
    match mood {
        Mood::Calm => Kit {
            table: &CALM,
            palettes: &[
                NVG, SYNTH, ICE, VAPOR, MATRIX, GOLD, SAKURA, MINT, PEACH, OCEAN, ULTRA,
            ],
            scenes: &[
                S::Synthwave,
                S::Orbit,
                S::Billboards,
                S::Interior,
                S::Aurora,
                S::Harbor,
                S::Rooftop,
                S::Circuit,
                S::CodeRain,
            ],
            eyewear: &[E::Up, E::Binocular, E::Visor, E::Up, E::Quad, E::Mono],
            props: &[
                Prop::Mug,
                Prop::Plant,
                Prop::Ball,
                Prop::Bone,
                Prop::Lamp,
                Prop::None,
            ],
            fx: &[
                Fx::Fireflies,
                Fx::Sparkles,
                Fx::Hearts,
                Fx::Petals,
                Fx::Bubbles,
                Fx::None,
            ],
            patches: &["K9", "O₂", "ДЫШИ", "AIR", "ОК", "ЧИЛЛ"],
        },
        Mood::Alert => Kit {
            table: &ALERT,
            palettes: &[AMBER, HAZARD, TOXIC, ICE, NVG, ULTRA, RUST, GOLD, SYNTH],
            scenes: &[
                S::Viewport,
                S::Radar,
                S::CodeRain,
                S::Rooftop,
                S::Alley,
                S::Servers,
                S::Lab,
                S::Circuit,
                S::Billboards,
            ],
            eyewear: &[
                E::Binocular,
                E::Mono,
                E::Quad,
                E::Visor,
                E::Up,
                E::Binocular,
            ],
            props: &[
                Prop::Meter,
                Prop::Radio,
                Prop::Magnifier,
                Prop::Drone,
                Prop::Clipboard,
                Prop::None,
            ],
            fx: &[
                Fx::Scan,
                Fx::Ping,
                Fx::Marks,
                Fx::Reticle,
                Fx::Static,
                Fx::None,
            ],
            patches: &["K9", "PPM", "НЮХ", "ДОЗОР", "CO₂", "PM"],
        },
        Mood::Panic => Kit {
            table: &PANIC,
            palettes: &[BLOOD, HAZARD, INFERNO, ALARM, TOXIC, AMBER, SYNTH],
            scenes: &[
                S::Glitch,
                S::Inferno,
                S::Storm,
                S::Radar,
                S::Lab,
                S::Servers,
                S::Alley,
                S::Viewport,
            ],
            eyewear: &[
                E::GasMask,
                E::Binocular,
                E::Visor,
                E::Up,
                E::Quad,
                E::GasMask,
                E::Mono,
            ],
            props: &[
                Prop::Extinguisher,
                Prop::Beacon,
                Prop::Fan,
                Prop::Window,
                Prop::Sign,
                Prop::None,
            ],
            fx: &[
                Fx::Smoke,
                Fx::Alarm,
                Fx::Molecules,
                Fx::Sparks,
                Fx::Tape,
                Fx::Alarm,
            ],
            patches: &["SOS", "K9", "!!!", "CO₂", "ОМЕГА", "911"],
        },
    }
}

/// splitmix64: a stable pick for each template and component.
fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

fn pick<T: Copy>(list: &[T], mood: Mood, i: usize, salt: u64) -> T {
    let h = mix((mood.index() as u64) << 40 | (i as u64) << 8 | salt);
    list[(h % list.len() as u64) as usize]
}

/// Template `style` (wraps around): the first 50 are calm, then alert, then panic.
pub fn template(style: usize) -> Template {
    let style = style % COUNT;
    let mood = Mood::ALL[style / PER_MOOD];
    let i = style % PER_MOOD;
    let k = kit(mood);
    let (name, meme) = k.table[i];
    let pose = Pose::ALL[i % Pose::ALL.len()];
    let frontal = matches!(pose, Pose::Bust | Pose::Peek | Pose::Sphinx);
    let tilt = if frontal {
        pick(&FRONT_TILTS, mood, i, 7)
    } else {
        pick(&SIDE_TILTS, mood, i, 7)
    };
    Template {
        name,
        mood,
        number: i,
        // Cycle palettes and scenes so neighbours differ; strides are coprime with the lengths.
        palette: k.palettes[(i * 5 + 1) % k.palettes.len()],
        scene: k.scenes[(i * 7 + 2) % k.scenes.len()],
        dog: Dog {
            pose,
            eyewear: pick(k.eyewear, mood, i, 1),
            hat: pick(&HATS, mood, i, 2),
            neck: pick(&NECKS, mood, i, 3),
            mood,
            tilt,
            patch: pick(k.patches, mood, i, 4),
        },
        prop: pick(k.props, mood, i, 5),
        fx: pick(k.fx, mood, i, 6),
        meme,
    }
}

/// A template resolved for drawing.
pub struct Theme {
    pub template: Template,
    pub p: &'static Palette,
    seed: u64,
}

impl Theme {
    pub fn new(style: usize) -> Self {
        let template = template(style);
        Self {
            p: &PALETTES[template.palette],
            seed: mix(style as u64 + 1),
            template,
        }
    }

    pub fn tag(&self) -> String {
        format!("{} · {}", self.template.scene.tag(), self.template.name)
    }

    pub fn footer(&self) -> String {
        format!(
            "{} {}/{} · {}",
            self.template.mood.label(),
            self.template.number + 1,
            PER_MOOD,
            self.template.name
        )
    }

    /// Everything right of the title: scene, effects, the dog, its prop, the meme on top.
    pub fn backdrop(&self, s: &mut String) -> Result<()> {
        let t = &self.template;
        t.scene.draw(s, self.p)?;
        t.fx.back(s, self.p, self.seed)?;
        t.dog.draw(s, self.p)?;
        t.prop.draw(s, self.p, &t.dog)?;
        t.fx.front(s, self.p, self.seed, &t.dog)?;
        t.meme.draw(s, self.p, &t.dog)?;
        Ok(())
    }
}

/// Tiny deterministic generator so every picture of a style looks the same.
pub struct Lcg(pub u64);

impl Lcg {
    pub fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}
