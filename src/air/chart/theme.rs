//! Picture styles: a template is a palette, a scene behind the dog, the dog's pose and a meme overlay.

use std::fmt::Write;

use anyhow::Result;

use super::dog::Dog;
use super::meme::Meme;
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

pub const PALETTES: [Palette; 12] = [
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
];

pub struct Template {
    pub name: &'static str,
    pub palette: usize,
    pub scene: Scene,
    pub dog: Dog,
    pub meme: Meme,
}

const fn t(name: &'static str, palette: usize, scene: Scene, dog: Dog, meme: Meme) -> Template {
    Template {
        name,
        palette,
        scene,
        dog,
        meme,
    }
}

use Dog::{Front, Profile, Sitting};
use Meme::{Bubble, Caption, DealWithIt, Doge, Laser, Plain};
use Scene::{Billboards, Circuit, CodeRain, Glitch, Orbit, Radar, Rooftop, Synthwave, Viewport};

pub const TEMPLATES: [Template; 50] = [
    t("НОЧНОЙ ДОЗОР", NVG, Viewport, Profile, Plain),
    t("НЕОН-ПАТРУЛЬ", SYNTH, Synthwave, Front, Plain),
    t("СИСТЕМА К-9", AMBER, Rooftop, Sitting, Plain),
    t("ГЛАЗА ВО ТЬМЕ", NVG, Viewport, Front, Laser),
    t(
        "ЗАКАТ 2077",
        SYNTH,
        Synthwave,
        Sitting,
        Caption("ВОЗДУХ НОРМ?", "МАЛИНУА РЕШИТ"),
    ),
    t(
        "ДОЖДЬ НАД КРЫШЕЙ",
        ICE,
        Rooftop,
        Sitting,
        Bubble("НЕ СПЛЮ.", "СЛЕЖУ."),
    ),
    t("ЗЕЛЁНЫЙ КОД", MATRIX, CodeRain, Profile, Plain),
    t("НЮХ-РАДАР", NVG, Radar, Profile, Bubble("НЮХАЮ", "PM2.5")),
    t("НЕОНОВЫЙ КВАРТАЛ", SAKURA, Billboards, Front, Plain),
    t("К9-ПРОЦЕССОР", ICE, Circuit, Front, Plain),
    t(
        "СБОЙ НОСА",
        ULTRA,
        Glitch,
        Profile,
        Caption("ВСЁ НОРМАЛЬНО", "(НЕТ)"),
    ),
    t("ОРБИТАЛЬНЫЙ ПЁС", VAPOR, Orbit, Sitting, Plain),
    t(
        "ДОГЕ 2077",
        GOLD,
        Synthwave,
        Front,
        Doge(["such air", "much ppm", "wow", "very K9"]),
    ),
    t("ЛАЗЕРНЫЙ КОНТРОЛЬ", BLOOD, Radar, Front, Laser),
    t("DEAL WITH IT", SYNTH, Billboards, Front, DealWithIt),
    t("ТОКСИЧНЫЙ РАССВЕТ", TOXIC, Synthwave, Profile, Plain),
    t(
        "РОНИН",
        BLOOD,
        Rooftop,
        Sitting,
        Caption("НЕЛЬЗЯ ПРОСТО ТАК", "ВЗЯТЬ И ПРОВЕТРИТЬ"),
    ),
    t(
        "ПОМЕХИ",
        MATRIX,
        Glitch,
        Front,
        Bubble("ГАВ.EXE", "ЗАПУЩЕН"),
    ),
    t("ЗОЛОТОЙ СТРАЖ", GOLD, Viewport, Profile, Plain),
    t("УЛЬТРАФИОЛЕТ", ULTRA, Billboards, Sitting, Plain),
    t(
        "ВЕЙПОРВЕЙВ",
        VAPOR,
        Synthwave,
        Front,
        Bubble("ДЫШИ,", "КОЖАНЫЙ"),
    ),
    t(
        "ОПАСНАЯ ЗОНА",
        HAZARD,
        Radar,
        Sitting,
        Caption("ЭТО НЕ ТУМАН", "ЭТО PM2.5"),
    ),
    t("ЛЕДЯНОЙ НЮХ", ICE, Orbit, Profile, Plain),
    t("ПЁС В МАТРИЦЕ", MATRIX, CodeRain, Front, DealWithIt),
    t(
        "САКУРА-ДОЗОР",
        SAKURA,
        Rooftop,
        Sitting,
        Bubble("ПАТРУЛЬ", "ЛЁГКИХ"),
    ),
    t("КИСЛОТНЫЙ СИГНАЛ", TOXIC, Glitch, Sitting, Laser),
    t(
        "ОЧЕНЬ ВОЗДУХ",
        NVG,
        CodeRain,
        Front,
        Doge(["очень воздух", "такой CO2", "вау", "много нюх"]),
    ),
    t("ОРАНЖЕВЫЙ КОД", HAZARD, Circuit, Profile, Plain),
    t(
        "НОЧНАЯ СМЕНА",
        AMBER,
        Viewport,
        Front,
        Bubble("ФОРТОЧКУ", "МНЕ, ЖИВО"),
    ),
    t(
        "ТЫ НЕ ПРОЙДЁШЬ",
        ULTRA,
        Rooftop,
        Front,
        Caption("ТЫ НЕ ПРОЙДЁШЬ,", "ПЫЛЬ"),
    ),
    t("СПУТНИК К-9", SYNTH, Orbit, Front, Laser),
    t(
        "НЕОНОВЫЙ ЛАЙ",
        TOXIC,
        Billboards,
        Profile,
        Bubble("КУСЬ", "ЗА PM10"),
    ),
    t("КРОВАВАЯ ЛУНА", BLOOD, Orbit, Sitting, Plain),
    t(
        "ЗОЛОТАЯ ЛИХОРАДКА",
        GOLD,
        Billboards,
        Sitting,
        Doge(["so humid", "wow", "very PM10", "much patrol"]),
    ),
    t(
        "СИНИЙ ЭКРАН",
        ICE,
        Glitch,
        Front,
        Caption("ЖДУН", "ПРОВЕТРИВАНИЯ"),
    ),
    t("РАДАР-ВЕЙВ", VAPOR, Radar, Front, Plain),
    t("ПЛАТА СУДЬБЫ", SAKURA, Circuit, Sitting, Laser),
    t(
        "ЗЕЛЁНЫЙ КОРИДОР",
        MATRIX,
        Radar,
        Sitting,
        Bubble("ВСЁ ПОД", "КОНТРОЛЕМ"),
    ),
    t("ОГНИ ГОРОДА", AMBER, Billboards, Front, Plain),
    t("ФИОЛЕТОВЫЙ ДОЖДЬ", ULTRA, CodeRain, Sitting, Plain),
    t("КРУТОЙ ПЁС", HAZARD, Synthwave, Front, DealWithIt),
    t(
        "ТИШИНА В ЭФИРЕ",
        NVG,
        Orbit,
        Front,
        Bubble("КТО ТУТ ХОРОШИЙ", "ДАТЧИК?"),
    ),
    t(
        "ЯДЕРНАЯ ОСЕНЬ",
        TOXIC,
        Rooftop,
        Profile,
        Caption("КОГДА CO2 ЗА 1000", "А ТЫ МАЛИНУА"),
    ),
    t(
        "ЛЕДНИКОВЫЙ ПЕРИОД",
        ICE,
        Synthwave,
        Sitting,
        Doge(["очень свежо", "вау", "такой холод", "много окно"]),
    ),
    t("КИБЕР-САКУРА", SAKURA, Glitch, Profile, Plain),
    t(
        "ПЕРЕГРЕВ",
        BLOOD,
        Circuit,
        Front,
        Caption("НЕ ДЫШИ,", "ПОКА Я СМОТРЮ"),
    ),
    t("ЗОЛОТАЯ ОРБИТА", GOLD, Orbit, Profile, Laser),
    t(
        "ВАЙБ-ЧЕК",
        VAPOR,
        Billboards,
        Profile,
        Bubble("ПРОВЕТРИ —", "ДАМ ЛАПУ"),
    ),
    t("ОХОТНИК ЗА ПЫЛЬЮ", HAZARD, Viewport, Sitting, Plain),
    t(
        "ПОСЛЕДНИЙ ДОЗОР",
        AMBER,
        CodeRain,
        Profile,
        Doge(["such dust", "wow", "much nose", "very night"]),
    ),
];

/// A template resolved for drawing.
pub struct Theme {
    pub index: usize,
    pub template: &'static Template,
    pub p: &'static Palette,
}

impl Theme {
    pub fn new(index: usize) -> Self {
        let template = &TEMPLATES[index % TEMPLATES.len()];
        Self {
            index: index % TEMPLATES.len(),
            template,
            p: &PALETTES[template.palette],
        }
    }

    pub fn tag(&self) -> String {
        format!("{} · {}", self.template.scene.tag(), self.template.name)
    }

    pub fn footer(&self) -> String {
        format!(
            "ШАБЛОН {}/{} · {}",
            self.index + 1,
            TEMPLATES.len(),
            self.template.name
        )
    }

    /// Everything right of the title: scene, then the dog, then the meme on top.
    pub fn backdrop(&self, s: &mut String) -> Result<()> {
        self.template.scene.draw(s, self.p)?;
        self.template.dog.draw(s, self.p)?;
        self.template.meme.draw(s, self.p, self.template.dog)?;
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

/// Writes formatted SVG, for `?`-friendly one-liners.
pub fn put(s: &mut String, args: std::fmt::Arguments) -> Result<()> {
    s.write_fmt(args)?;
    Ok(())
}
