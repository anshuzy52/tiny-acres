//! Tuning values and static game content. Keep balance changes here.

use macroquad::prelude::Color;

use super::crops::CropKind;

// --- Economy and progression -------------------------------------------------
pub const STARTING_COINS: u32 = 20;
pub const STARTING_PLOTS: usize = 16;
pub const EXPANSION_PLOTS_ADDED: usize = 2;
pub const EXPANSION_COST: u32 = 30;
pub const PLOT_COLUMNS: usize = 4;
pub const PLOT_ROWS: usize = 5;
pub const PLOT_SLOTS: usize = PLOT_COLUMNS * PLOT_ROWS;

// --- Clock --------------------------------------------------------------------
pub const DAY_SECONDS: f32 = 120.0;
pub const HOURS_PER_SECOND: f32 = 24.0 / DAY_SECONDS;
pub const START_HOUR: f32 = 6.0;
pub const NIGHT_GROWTH_MULTIPLIER: f32 = 0.65;
pub const MAX_FRAME_DT: f32 = 0.1;

// --- Request ------------------------------------------------------------------
pub const VILLAGER_NAME: &str = "Maple";
pub const REQUEST_CROP: CropKind = CropKind::Carrot;
pub const REQUEST_AMOUNT: u32 = 3;
pub const REQUEST_REWARD_COINS: u32 = 25;
pub const REQUEST_TEXT: &str = "Bring me 3 carrots.";

// --- Saving -------------------------------------------------------------------
#[cfg(target_arch = "wasm32")]
pub const SAVE_KEY: &str = "tiny_acres_save_v1";
pub const SAVE_VERSION: u32 = 1;
pub const AUTOSAVE_SECONDS: f32 = 1.5;
pub const NOTICE_SECONDS: f32 = 2.6;

// --- Crop balance -------------------------------------------------------------
#[derive(Clone, Copy, Debug)]
pub struct CropDef {
    pub name: &'static str,
    pub seed_cost: u32,
    pub sell_price: u32,
    pub grow_hours: f32,
}

pub const CROPS: [CropDef; 3] = [
    CropDef {
        name: "Carrot",
        seed_cost: 3,
        sell_price: 6,
        grow_hours: 8.0,
    },
    CropDef {
        name: "Tomato",
        seed_cost: 6,
        sell_price: 13,
        grow_hours: 14.0,
    },
    CropDef {
        name: "Pumpkin",
        seed_cost: 10,
        sell_price: 28,
        grow_hours: 24.0,
    },
];

// --- Ambient light keyframes (hour, linear RGB multiplier) --------------------
pub const AMBIENT_NIGHT: [f32; 3] = [0.36, 0.44, 0.66];
pub const AMBIENT_DAWN: [f32; 3] = [1.0, 0.82, 0.70];
pub const AMBIENT_DAY: [f32; 3] = [1.0, 0.98, 0.92];
pub const AMBIENT_GOLDEN: [f32; 3] = [1.0, 0.86, 0.68];
pub const AMBIENT_DUSK: [f32; 3] = [0.88, 0.64, 0.62];

#[derive(Clone, Copy, Debug)]
pub struct LightKey {
    pub hour: f32,
    pub rgb: [f32; 3],
}

/// Starts and ends at midnight so interpolation wraps cleanly across a new day.
pub const LIGHT_KEYS: [LightKey; 9] = [
    LightKey {
        hour: 0.0,
        rgb: AMBIENT_NIGHT,
    },
    LightKey {
        hour: 4.5,
        rgb: AMBIENT_NIGHT,
    },
    LightKey {
        hour: 6.0,
        rgb: AMBIENT_DAWN,
    },
    LightKey {
        hour: 7.5,
        rgb: AMBIENT_DAY,
    },
    LightKey {
        hour: 16.5,
        rgb: AMBIENT_DAY,
    },
    LightKey {
        hour: 18.0,
        rgb: AMBIENT_GOLDEN,
    },
    LightKey {
        hour: 19.5,
        rgb: AMBIENT_DUSK,
    },
    LightKey {
        hour: 21.0,
        rgb: AMBIENT_NIGHT,
    },
    LightKey {
        hour: 24.0,
        rgb: AMBIENT_NIGHT,
    },
];

// --- Palette ------------------------------------------------------------------
pub const CREAM_LIGHT: Color = Color {
    r: 1.0,
    g: 0.97,
    b: 0.89,
    a: 1.0,
};
pub const INK: Color = Color {
    r: 0.24,
    g: 0.16,
    b: 0.12,
    a: 1.0,
};
pub const INK_SOFT: Color = Color {
    r: 0.42,
    g: 0.32,
    b: 0.25,
    a: 1.0,
};
pub const GOLD: Color = Color {
    r: 0.95,
    g: 0.72,
    b: 0.28,
    a: 1.0,
};
pub const GOLD_LIGHT: Color = Color {
    r: 1.0,
    g: 0.88,
    b: 0.52,
    a: 1.0,
};
pub const CORAL: Color = Color {
    r: 0.80,
    g: 0.38,
    b: 0.28,
    a: 1.0,
};
pub const SKY: Color = Color {
    r: 0.47,
    g: 0.68,
    b: 0.80,
    a: 1.0,
};
pub const GRASS_BASE: Color = Color {
    r: 132.0 / 255.0,
    g: 198.0 / 255.0,
    b: 105.0 / 255.0,
    a: 1.0,
};
pub const WATER_DARK: Color = Color {
    r: 0.24,
    g: 0.47,
    b: 0.62,
    a: 1.0,
};
pub const WATER_LIGHT: Color = Color {
    r: 0.48,
    g: 0.73,
    b: 0.83,
    a: 1.0,
};
pub const WHITE: Color = Color {
    r: 1.0,
    g: 1.0,
    b: 1.0,
    a: 1.0,
};
pub const SHADOW: Color = Color {
    r: 0.12,
    g: 0.10,
    b: 0.08,
    a: 0.22,
};
