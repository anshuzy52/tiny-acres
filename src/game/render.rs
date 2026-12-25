//! World scene layout and rendering. All colours are derived from the clock's
//! ambient multiplier; warm lights are drawn afterwards so they stay glowing.

use macroquad::prelude::*;

use super::assets::{draw_cell, Assets};
use super::data::{
    CORAL, GOLD, GOLD_LIGHT, GRASS_BASE, PLOT_COLUMNS, PLOT_ROWS, PLOT_SLOTS, SHADOW, SKY,
    STARTING_PLOTS, WATER_DARK, WATER_LIGHT, WHITE,
};
use super::farm::PlotState;
use super::Game;

// Tile atlas cell indices. See scripts/build_assets.py for the atlas layout.
pub const TILE_GRASS: usize = 0;
pub const TILE_GRASS_TUFTS: usize = 1;
pub const TILE_FLOWERS: usize = 2;
pub const TILE_PATH: usize = 3;
pub const TILE_FENCE: usize = 6;
pub const TILE_TREE: usize = 8;
pub const TILE_MUSHROOMS: usize = 9;
pub const TILE_COBBLE: usize = 10;
pub const TILE_PLOT_WILD: usize = 16;
pub const TILE_PLOT_TILLED: usize = 17;
pub const TILE_PLOT_WATERED: usize = 18;

// Icon atlas cell indices.
pub const ICON_COIN: usize = 0;
pub const ICON_SEED_CARROT: usize = 1;
pub const ICON_WATER: usize = 4;
pub const ICON_SPARKLE: usize = 5;
pub const ICON_SPEECH: usize = 7;
pub const ICON_CHECK: usize = 10;
pub const ICON_POUCH: usize = 15;

#[derive(Clone, Debug)]
pub struct WorldLayout {
    pub rect: Rect,
    pub plots: [Rect; PLOT_SLOTS],
    pub visible_plots: usize,
    pub cell: f32,
    pub field: Rect,
    pub cottage: Rect,
    pub pond: Rect,
    pub farmer_pos: Vec2,
    pub maple_pos: Vec2,
    pub char_size: f32,
    pub window_center: Vec2,
    pub door_lamp: Vec2,
}

impl WorldLayout {
    pub fn new(rect: Rect, unlocked_plots: usize) -> Self {
        let visible_plots = unlocked_plots.min(PLOT_SLOTS);
        let pad = (rect.w * 0.035).clamp(8.0, 20.0);
        let band_h = (rect.h * 0.27).clamp(68.0, 148.0).min(rect.h * 0.36);
        let band = Rect::new(
            rect.x + pad,
            rect.y + pad * 0.45,
            (rect.w - 2.0 * pad).max(10.0),
            band_h,
        );

        let rows = if visible_plots > STARTING_PLOTS {
            PLOT_ROWS
        } else {
            PLOT_ROWS - 1
        };
        let grid_top = rect.y + band_h + pad;
        let avail_h = (rect.bottom() - grid_top - pad * 0.55).max(32.0);
        let avail_w = (rect.w - 2.0 * pad).max(32.0);
        let cell = (avail_w / PLOT_COLUMNS as f32)
            .min(avail_h / rows as f32)
            .clamp(0.0, 98.0);
        let grid_w = cell * PLOT_COLUMNS as f32;
        let grid_h = cell * rows as f32;
        let grid_x = rect.x + (rect.w - grid_w) * 0.5;
        let grid_y = grid_top + (avail_h - grid_h) * 0.5;
        let field = Rect::new(grid_x, grid_y, grid_w, grid_h);

        let mut plots = [Rect::new(0.0, 0.0, 0.0, 0.0); PLOT_SLOTS];
        for (index, slot) in plots.iter_mut().enumerate() {
            let col = (index % PLOT_COLUMNS) as f32;
            let row = (index / PLOT_COLUMNS) as f32;
            *slot = Rect::new(
                grid_x + col * cell + cell * 0.04,
                grid_y + row * cell + cell * 0.04,
                cell * 0.92,
                cell * 0.92,
            );
        }

        let cottage_h = (band_h * 0.66).min(108.0);
        let cottage_w = (cottage_h * 1.65).min(band.w * 0.42);
        let cottage = Rect::new(
            band.x + band.w * 0.025,
            band.y + band.h * 0.13,
            cottage_w,
            cottage_h,
        );

        let pond_w = (band.w * 0.25).clamp(64.0, 168.0);
        let pond_h = (band_h * 0.45).clamp(34.0, 72.0);
        let pond = Rect::new(
            band.right() - pond_w - band.w * 0.025,
            band.y + band.h * 0.17,
            pond_w,
            pond_h,
        );

        let char_size = (cell * 0.76).clamp(30.0, 64.0);
        let farmer_pos = vec2(
            field.x + field.w * 0.54 - char_size * 0.5,
            field.y - char_size * 0.66,
        );
        // Maple stands in front of the cottage door.
        let maple_pos = vec2(
            cottage.x + cottage.w * 0.57 - char_size * 0.5,
            cottage.bottom() - char_size * 0.36,
        );
        let window_center = vec2(cottage.x + cottage.w * 0.78, cottage.y + cottage.h * 0.55);
        let door_lamp = vec2(cottage.x + cottage.w * 0.87, cottage.y + cottage.h * 0.67);

        Self {
            rect,
            plots,
            visible_plots,
            cell,
            field,
            cottage,
            pond,
            farmer_pos,
            maple_pos,
            char_size,
            window_center,
            door_lamp,
        }
    }

    pub fn plot_at(&self, point: Vec2) -> Option<usize> {
        (0..self.visible_plots).find(|&index| self.plots[index].contains(point))
    }
}

pub fn tint(color: Color, ambient: [f32; 3]) -> Color {
    Color::new(
        color.r * ambient[0],
        color.g * ambient[1],
        color.b * ambient[2],
        color.a,
    )
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

/// Rounded rectangle made from four circles and two rectangles.
pub fn fill_round_rect(rect: Rect, radius: f32, color: Color) {
    let radius = radius.min(rect.w * 0.5).min(rect.h * 0.5).max(0.0);
    if radius <= 0.01 {
        draw_rectangle(rect.x, rect.y, rect.w, rect.h, color);
        return;
    }
    draw_rectangle(
        rect.x + radius,
        rect.y,
        rect.w - 2.0 * radius,
        rect.h,
        color,
    );
    draw_rectangle(
        rect.x,
        rect.y + radius,
        rect.w,
        rect.h - 2.0 * radius,
        color,
    );
    draw_circle(rect.x + radius, rect.y + radius, radius, color);
    draw_circle(rect.x + rect.w - radius, rect.y + radius, radius, color);
    draw_circle(rect.x + radius, rect.y + rect.h - radius, radius, color);
    draw_circle(
        rect.x + rect.w - radius,
        rect.y + rect.h - radius,
        radius,
        color,
    );
}

pub fn outline_rect(rect: Rect, thickness: f32, color: Color) {
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, thickness, color);
}

fn draw_glow(center: Vec2, radius: f32, strength: f32, flicker: f32) {
    if strength <= 0.01 {
        return;
    }
    for (fraction, alpha) in [(1.0, 0.055), (0.65, 0.075), (0.36, 0.11)] {
        draw_circle(
            center.x,
            center.y,
            radius * fraction * (0.92 + 0.08 * flicker),
            Color::new(1.0, 0.78, 0.38, alpha * strength * flicker),
        );
    }
}

fn draw_cottage(rect: Rect, ambient: [f32; 3], night: f32, window_center: Vec2) {
    let shadow = Rect::new(rect.x + 4.0, rect.bottom() - 4.0, rect.w, 10.0);
    fill_round_rect(shadow, 5.0, SHADOW);

    let roof_h = rect.h * 0.42;
    let eave = rect.w * 0.07;
    let walls = Rect::new(
        rect.x + rect.w * 0.07,
        rect.y + roof_h * 0.86,
        rect.w * 0.86,
        rect.h - roof_h * 0.86,
    );

    // Chimney pokes out behind the roof.
    let chimney = Rect::new(
        rect.x + rect.w * 0.68,
        rect.y + roof_h * 0.06,
        (rect.w * 0.075).max(5.0),
        roof_h * 0.48,
    );
    draw_rectangle(
        chimney.x,
        chimney.y,
        chimney.w,
        chimney.h,
        tint(Color::new(0.55, 0.33, 0.25, 1.0), ambient),
    );
    draw_rectangle(
        chimney.x - 1.0,
        chimney.y,
        chimney.w + 2.0,
        3.0,
        tint(Color::new(0.38, 0.22, 0.18, 1.0), ambient),
    );

    fill_round_rect(
        walls,
        rect.w * 0.025,
        tint(Color::new(0.95, 0.85, 0.69, 1.0), ambient),
    );
    // Soft wall highlight.
    draw_rectangle(
        walls.x + 4.0,
        walls.y + 3.0,
        walls.w - 8.0,
        2.0,
        tint(Color::new(1.0, 0.94, 0.82, 1.0), ambient),
    );

    let roof_tint = tint(Color::new(0.74, 0.34, 0.26, 1.0), ambient);
    draw_triangle(
        vec2(rect.x - eave, rect.y + roof_h),
        vec2(rect.x + rect.w * 0.5, rect.y),
        vec2(rect.x + rect.w + eave, rect.y + roof_h),
        roof_tint,
    );
    draw_triangle(
        vec2(rect.x - eave, rect.y + roof_h),
        vec2(rect.x + rect.w * 0.5, rect.y),
        vec2(rect.x + rect.w * 0.5, rect.y + roof_h),
        tint(Color::new(0.84, 0.42, 0.30, 1.0), ambient),
    );
    draw_line(
        rect.x - eave,
        rect.y + roof_h,
        rect.x + rect.w + eave,
        rect.y + roof_h,
        (rect.h * 0.045).max(2.0),
        tint(Color::new(0.39, 0.22, 0.17, 1.0), ambient),
    );

    // Door.
    let door_w = (rect.w * 0.19).max(10.0);
    let door_h = (walls.h * 0.64).max(16.0);
    let door = Rect::new(
        rect.x + rect.w * 0.57 - door_w * 0.5,
        walls.bottom() - door_h,
        door_w,
        door_h,
    );
    fill_round_rect(
        Rect::new(door.x - 2.0, door.y - 2.0, door.w + 4.0, door.h + 2.0),
        door_w * 0.5,
        tint(Color::new(0.37, 0.22, 0.17, 1.0), ambient),
    );
    fill_round_rect(
        door,
        door_w * 0.45,
        tint(Color::new(0.53, 0.32, 0.21, 1.0), ambient),
    );
    draw_circle(
        door.right() - door_w * 0.26,
        door.y + door.h * 0.58,
        (door_w * 0.08).max(1.4),
        tint(GOLD_LIGHT, ambient),
    );

    // Window; its glass becomes warmly lit at dusk and night.
    let window_size = (rect.w * 0.15).clamp(9.0, 25.0);
    let window = Rect::new(
        rect.x + rect.w * 0.78 - window_size * 0.5,
        walls.y + walls.h * 0.22,
        window_size,
        window_size,
    );
    let frame = Rect::new(
        window.x - 3.0,
        window.y - 3.0,
        window.w + 6.0,
        window.h + 6.0,
    );
    fill_round_rect(frame, 3.0, tint(Color::new(0.39, 0.23, 0.17, 1.0), ambient));
    let day_glass = tint(SKY, ambient);
    let lit_glass = mix(day_glass, Color::new(1.0, 0.86, 0.48, 1.0), night);
    fill_round_rect(window, 2.0, lit_glass);
    let bar = tint(Color::new(0.39, 0.23, 0.17, 1.0), ambient);
    draw_line(
        window.center().x,
        window.y,
        window.center().x,
        window.bottom(),
        2.0,
        bar,
    );
    draw_line(
        window.x,
        window.center().y,
        window.right(),
        window.center().y,
        2.0,
        bar,
    );

    // A tiny flower box under the window adds some warmth during the day.
    let box_rect = Rect::new(window.x - 3.0, window.bottom() + 3.0, window.w + 6.0, 5.0);
    fill_round_rect(
        box_rect,
        2.0,
        tint(Color::new(0.50, 0.31, 0.20, 1.0), ambient),
    );
    for i in 0..3 {
        draw_circle(
            box_rect.x + box_rect.w * (0.2 + 0.3 * i as f32),
            box_rect.y - 1.0,
            2.2,
            tint(if i == 1 { GOLD } else { CORAL }, ambient),
        );
    }

    // Keep the centre used for the night glow aligned with the drawn glass.
    let _ = window_center;
}

fn draw_pond(rect: Rect, ambient: [f32; 3], elapsed: f32) {
    let border = Rect::new(rect.x - 4.0, rect.y - 4.0, rect.w + 8.0, rect.h + 8.0);
    fill_round_rect(
        border,
        rect.h * 0.5,
        tint(Color::new(0.48, 0.38, 0.29, 1.0), ambient),
    );
    fill_round_rect(rect, rect.h * 0.44, tint(WATER_DARK, ambient));
    let inner = Rect::new(rect.x + 4.0, rect.y + 4.0, rect.w - 8.0, rect.h - 8.0);
    fill_round_rect(inner, inner.h * 0.42, tint(WATER_LIGHT, ambient));

    // Animated ripples drift left and right inside the pond.
    for i in 0..3 {
        let phase = elapsed * 0.6 + i as f32 * 1.9;
        let drift = phase.sin() * inner.w * 0.08;
        let y = inner.y + inner.h * (0.32 + 0.2 * i as f32);
        let half = inner.w * (0.13 + 0.03 * i as f32);
        let x = inner.center().x + drift;
        draw_line(
            x - half,
            y,
            x + half,
            y,
            (inner.h * 0.055).max(1.5),
            Color::new(0.86, 0.95, 0.98, 0.55 * ambient[2]),
        );
    }

    // Lily pads.
    let pad = (rect.h * 0.10).clamp(3.0, 7.0);
    for (fx, fy, c) in [
        (0.26, 0.34, Color::new(0.30, 0.55, 0.34, 1.0)),
        (0.68, 0.66, Color::new(0.34, 0.60, 0.37, 1.0)),
    ] {
        draw_circle(
            rect.x + rect.w * fx,
            rect.y + rect.h * fy,
            pad,
            tint(c, ambient),
        );
    }
    draw_circle(
        rect.x + rect.w * 0.28,
        rect.y + rect.h * 0.30,
        pad * 0.38,
        tint(Color::new(1.0, 0.80, 0.86, 1.0), ambient),
    );
}

fn draw_grass(assets: &Assets, world: &Rect, ambient: [f32; 3]) {
    draw_rectangle(
        world.x,
        world.y,
        world.w,
        world.h,
        tint(GRASS_BASE, ambient),
    );
    let tile = (world.w / 17.0).clamp(30.0, 46.0);
    let cols = (world.w / tile).floor() as usize;
    let rows = (world.h / tile).floor() as usize;
    for row in 0..rows {
        for col in 0..cols {
            let hash = (col.wrapping_mul(7) + row.wrapping_mul(13) + col * row) % 31;
            let cell = match hash {
                0 => TILE_FLOWERS,
                1..=3 => TILE_GRASS_TUFTS,
                _ => TILE_GRASS,
            };
            draw_cell(
                &assets.tiles,
                8,
                cell,
                world.x + col as f32 * tile,
                world.y + row as f32 * tile,
                tile,
                tint(WHITE, ambient),
            );
        }
    }
}

fn draw_plot(assets: &Assets, game: &Game, world: &WorldLayout, index: usize, ambient: [f32; 3]) {
    let rect = world.plots[index];
    let state = game.farm.plots[index].state;
    let tile = match state {
        PlotState::Wild => TILE_PLOT_WILD,
        PlotState::Tilled => TILE_PLOT_TILLED,
        PlotState::Planted(crop) if crop.watered => TILE_PLOT_WATERED,
        PlotState::Planted(_) => TILE_PLOT_TILLED,
    };
    // A soft contact shadow lifts the plot from the grass.
    draw_rectangle(
        rect.x + 1.5,
        rect.y + 2.5,
        rect.w,
        rect.h,
        Color::new(0.12, 0.10, 0.08, 0.16),
    );
    draw_cell(
        &assets.tiles,
        8,
        tile,
        rect.x,
        rect.y,
        rect.w,
        tint(WHITE, ambient),
    );

    if let PlotState::Planted(crop) = state {
        let frame = crop.stage().frame();
        let atlas_index = crop.kind.index() * 4 + frame;
        let sprite = rect.w * 0.78;
        draw_cell(
            &assets.crops,
            4,
            atlas_index,
            rect.center().x - sprite * 0.5,
            rect.center().y - sprite * 0.54,
            sprite,
            tint(WHITE, ambient),
        );
    }
}

fn draw_character(
    assets: &Assets,
    chars: &Texture2D,
    cell_index: usize,
    pos: Vec2,
    size: f32,
    ambient: [f32; 3],
) {
    let feet = vec2(pos.x + size * 0.5, pos.y + size * 0.9);
    draw_circle(
        feet.x,
        feet.y,
        size * 0.26,
        Color::new(0.10, 0.08, 0.06, 0.22),
    );
    draw_cell(
        chars,
        8,
        cell_index,
        pos.x,
        pos.y,
        size,
        tint(WHITE, ambient),
    );
    let _ = assets;
}

fn plot_status_icon(game: &Game, index: usize) -> Option<usize> {
    match game.farm.plots[index].state {
        PlotState::Planted(crop) if !crop.watered => Some(ICON_WATER),
        PlotState::Planted(crop) if crop.is_ripe() => Some(ICON_SPARKLE),
        _ => None,
    }
}

pub fn draw_world(
    game: &Game,
    assets: &Assets,
    world: &WorldLayout,
    elapsed: f32,
    hover_plot: Option<usize>,
) {
    let ambient = game.clock.ambient();
    let night = game.clock.night_strength();
    let flicker = 0.92 + 0.08 * (elapsed * 3.1).sin();

    draw_grass(assets, &world.rect, ambient);

    // Path from the cottage door towards the field.
    let path_size = (world.cell * 0.30).clamp(16.0, 27.0);
    let path_x = world.cottage.x + world.cottage.w * 0.57;
    let mut path_y = world.cottage.bottom() - path_size * 0.6;
    let path_limit = (world.field.y + path_size).min(world.rect.bottom() - path_size);
    while path_y < path_limit {
        draw_cell(
            &assets.tiles,
            8,
            TILE_PATH,
            path_x,
            path_y,
            path_size,
            tint(WHITE, ambient),
        );
        path_y += path_size;
    }

    // A few trees and flowers frame the meadow without crowding small screens.
    let tree_size = (world.cell * 0.90).clamp(40.0, 76.0);
    draw_cell(
        &assets.tiles,
        8,
        TILE_TREE,
        world.rect.right() - tree_size * 0.92,
        world.rect.bottom() - tree_size * 0.95,
        tree_size,
        tint(WHITE, ambient),
    );
    if world.rect.w > 520.0 {
        draw_cell(
            &assets.tiles,
            8,
            TILE_MUSHROOMS,
            world.rect.x + 4.0,
            world.rect.bottom() - tree_size * 0.55,
            tree_size * 0.55,
            tint(WHITE, ambient),
        );
        draw_cell(
            &assets.tiles,
            8,
            TILE_COBBLE,
            world.rect.x + world.rect.w * 0.06,
            world.field.bottom() - world.cell * 0.72,
            world.cell * 0.46,
            tint(WHITE, ambient),
        );
    }

    draw_cottage(world.cottage, ambient, night, world.window_center);
    draw_pond(world.pond, ambient, elapsed);

    // Fence line just behind the top of the field.
    let fence = (world.cell * 0.34).clamp(15.0, 28.0);
    let fence_step = fence * 0.94;
    let fence_y = world.field.y - fence * 0.64;
    let mut fx = world.field.x - world.cell * 0.08;
    while fx + fence <= world.rect.right() + 0.5 {
        draw_cell(
            &assets.tiles,
            8,
            TILE_FENCE,
            fx,
            fence_y,
            fence,
            tint(WHITE, ambient),
        );
        fx += fence_step;
    }

    for index in 0..world.visible_plots {
        draw_plot(assets, game, world, index, ambient);
    }

    // Idle frames advance from accumulated delta time, never wall-clock time.
    let farmer_frame = ((elapsed * 4.2) as usize) % 4;
    draw_character(
        assets,
        &assets.characters,
        farmer_frame,
        world.farmer_pos,
        world.char_size,
        ambient,
    );

    let maple_frame = 4 + (((elapsed * 3.4) + 1.7) as usize) % 4;
    draw_character(
        assets,
        &assets.characters,
        maple_frame,
        world.maple_pos,
        world.char_size,
        ambient,
    );

    // --- Unlit warm lights at night -----------------------------------------
    let window_radius = (world.cell * 1.25).clamp(44.0, 110.0);
    draw_glow(world.window_center, window_radius, night, flicker);
    draw_glow(
        world.door_lamp,
        window_radius * 0.62,
        night,
        0.9 + 0.1 * (elapsed * 3.6 + 1.0).sin(),
    );

    // Door lantern.
    draw_line(
        world.door_lamp.x,
        world.door_lamp.y,
        world.door_lamp.x,
        world.door_lamp.y + world.char_size * 0.25,
        2.0,
        tint(Color::new(0.25, 0.17, 0.12, 1.0), ambient),
    );
    draw_circle(
        world.door_lamp.x,
        world.door_lamp.y,
        (world.char_size * 0.075).max(3.0),
        mix(
            tint(Color::new(0.55, 0.39, 0.24, 1.0), ambient),
            Color::new(1.0, 0.86, 0.48, 1.0),
            night,
        ),
    );

    // Field lamps sit at the two top corners of the grid.
    let lamp_radius = (world.cell * 1.1).clamp(36.0, 92.0);
    for (index, (lx, phase)) in [
        (world.field.x + world.cell * 0.06, 0.0_f32),
        (world.field.right() - world.cell * 0.06, 1.8_f32),
    ]
    .into_iter()
    .enumerate()
    {
        let ly = world.field.y + world.cell * 0.10;
        let local_flicker = 0.9 + 0.1 * (elapsed * 3.4 + phase).sin();
        draw_glow(vec2(lx, ly), lamp_radius, night * 0.9, local_flicker);
        draw_rectangle(
            lx - 1.5,
            ly,
            3.0,
            (world.cell * 0.28).max(10.0),
            tint(Color::new(0.26, 0.18, 0.13, 1.0), ambient),
        );
        draw_circle(
            lx,
            ly,
            (world.cell * 0.065).max(3.0),
            mix(
                tint(Color::new(0.57, 0.42, 0.27, 1.0), ambient),
                Color::new(1.0, 0.86, 0.50, 1.0),
                night,
            ),
        );
        let _ = index;
    }

    // Fireflies drift around the band and field edge after dusk.
    if night > 0.15 {
        for i in 0..7 {
            let fi = i as f32;
            let base_x = world.rect.x + world.rect.w * (0.16 + 0.11 * fi);
            let base_y = world.field.y - world.char_size * (0.3 + 0.2 * ((i * 37) % 5) as f32);
            let drift_x = (elapsed * 0.55 + fi * 1.7).sin() * world.cell * 0.32;
            let drift_y = (elapsed * 0.8 + fi * 2.3).cos() * world.cell * 0.18;
            let alpha = (0.35 + 0.35 * (elapsed * 2.2 + fi * 1.3).sin().abs()) * night;
            draw_circle(
                base_x + drift_x,
                base_y + drift_y,
                (world.cell * 0.035).clamp(1.6, 3.0),
                Color::new(1.0, 0.92, 0.55, alpha),
            );
        }
    }

    // Ready / needs-water markers stay readable regardless of ambient light.
    for index in 0..world.visible_plots {
        if let (Some(icon), PlotState::Planted(crop)) =
            (plot_status_icon(game, index), game.farm.plots[index].state)
        {
            let rect = world.plots[index];
            let size = (rect.w * 0.30).clamp(15.0, 26.0);
            let bob = (elapsed * 3.0 + index as f32).sin() * 1.5;
            let x = rect.right() - size - 2.0;
            let y = rect.y + 1.0 + bob;
            draw_circle(
                x + size * 0.5,
                y + size * 0.5,
                size * 0.62,
                Color::new(1.0, 0.96, 0.85, 0.88),
            );
            draw_cell(&assets.icons, 8, icon, x, y, size, WHITE);
            let _ = crop;
        }
    }

    // Speech bubble above Maple; it bobs gently and turns gold when ready.
    let bubble_size = (world.char_size * 0.42).clamp(17.0, 27.0);
    let bob = (elapsed * 2.6).sin() * 2.0;
    let bubble_pos = vec2(
        world.maple_pos.x + world.char_size * 0.62,
        world.maple_pos.y - bubble_size * 0.55 + bob,
    );
    if game.villager.request.ready(&game.farm.inventory) {
        draw_circle(
            bubble_pos.x + bubble_size * 0.5,
            bubble_pos.y + bubble_size * 0.5,
            bubble_size * 0.68,
            GOLD,
        );
    }
    draw_cell(
        &assets.icons,
        8,
        ICON_SPEECH,
        bubble_pos.x,
        bubble_pos.y,
        bubble_size,
        WHITE,
    );

    // Hover ring for mouse users (touch users get the same feedback via toasts).
    if let Some(index) = hover_plot.filter(|&i| i < world.visible_plots) {
        let rect = world.plots[index];
        outline_rect(rect, 3.0, GOLD_LIGHT);
        outline_rect(
            Rect::new(rect.x - 2.5, rect.y - 2.5, rect.w + 5.0, rect.h + 5.0),
            1.5,
            Color::new(0.24, 0.16, 0.12, 0.65),
        );
    }

    // A quiet inner border frames the scene against the page background.
    outline_rect(world.rect, 3.0, Color::new(0.24, 0.16, 0.12, 0.28));
}
