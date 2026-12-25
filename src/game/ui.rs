//! Responsive layout, input hit-testing, and UI rendering.

use std::fmt::Write as _;

use macroquad::prelude::*;

use super::assets::{draw_cell, draw_nine_slice, Assets};
use super::crops::CropKind;
use super::data::{
    CREAM_LIGHT, CROPS, EXPANSION_COST, GOLD, GOLD_LIGHT, INK, INK_SOFT, REQUEST_AMOUNT,
    REQUEST_REWARD_COINS, REQUEST_TEXT, VILLAGER_NAME, WHITE,
};
use super::render::{
    draw_world, fill_round_rect, outline_rect, WorldLayout, ICON_CHECK, ICON_COIN, ICON_POUCH,
};
use super::Game;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScreenMode {
    Wide,
    CompactLandscape,
    CompactPortrait,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelTab {
    Request = 0,
    Market = 1,
    Upgrade = 2,
}

impl PanelTab {
    pub const ALL: [PanelTab; 3] = [PanelTab::Request, PanelTab::Market, PanelTab::Upgrade];

    pub fn label(self) -> &'static str {
        match self {
            PanelTab::Request => "Request",
            PanelTab::Market => "Market",
            PanelTab::Upgrade => "More Land",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Plot(usize),
    SelectSeed(CropKind),
    SellOne(CropKind),
    SellAll(CropKind),
    FulfillRequest,
    OpenDialogue,
    AdvanceDialogue,
    BuyExpansion,
    Tab(PanelTab),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ButtonState {
    Normal,
    Highlight,
    Disabled,
}

#[derive(Clone, Debug)]
pub struct Layout {
    pub width: f32,
    pub height: f32,
    pub mode: ScreenMode,
    pub hud: Rect,
    pub title_rect: Option<Rect>,
    pub clock_pill: Rect,
    pub coin_pill: Rect,
    pub hud_seed_pill: Option<Rect>,
    pub world_rect: Rect,
    pub world: WorldLayout,
    pub seed_bar: Rect,
    pub seed_buttons: [Rect; 3],
    pub tab_buttons: [Rect; 3],
    pub request_card: Rect,
    pub market_card: Rect,
    pub upgrade_card: Rect,
    pub request_button: Rect,
    pub request_portrait: Rect,
    pub sell_one: [Rect; 3],
    pub sell_all: [Rect; 3],
    pub market_list_top: f32,
    pub market_row_h: f32,
    pub upgrade_button: Rect,
    pub dialogue_panel: Rect,
    pub dialogue_button: Rect,
    pub dialogue_portrait: Rect,
    pub dialogue_name_pos: Vec2,
    pub dialogue_text_pos: Vec2,
    pub dialogue_wide: bool,
}

fn zero_rect() -> Rect {
    Rect::new(0.0, 0.0, 0.0, 0.0)
}

fn compute_hud(
    width: f32,
    margin_x: f32,
    margin_y: f32,
    hud_h: f32,
    wide: bool,
) -> (Rect, Option<Rect>, Rect, Rect, Option<Rect>) {
    let hud = Rect::new(margin_x, margin_y, width - margin_x * 2.0, hud_h);
    let pill_h = hud.h - 14.0;
    let pill_y = hud.y + 7.0;
    let coin_w = if hud.w < 330.0 { 64.0 } else { 82.0 };
    let coin_pill = Rect::new(hud.right() - 8.0 - coin_w, pill_y, coin_w, pill_h);

    let title_w = if wide {
        136.0
    } else {
        (hud.w * 0.27).clamp(78.0, 112.0)
    };
    let title_rect = if hud.w >= 290.0 {
        Some(Rect::new(hud.x + 10.0, hud.y + 5.0, title_w, hud.h - 10.0))
    } else {
        None
    };

    let available_for_clock = (coin_pill.x - 8.0 - (hud.x + title_w + 18.0)).max(80.0);
    let clock_w = if wide {
        226.0
    } else {
        available_for_clock.min(206.0)
    };
    let clock_x = (coin_pill.x - 8.0 - clock_w).max(hud.x + title_w + 18.0);
    let clock_pill = Rect::new(
        clock_x,
        pill_y,
        (coin_pill.x - 8.0 - clock_x).max(80.0),
        pill_h,
    );

    let hud_seed_pill = if wide {
        let seed_w = 182.0;
        let seed_x = (hud.x + title_w + 28.0).min(clock_pill.x - seed_w - 16.0);
        Some(Rect::new(seed_x, pill_y, seed_w, pill_h))
    } else {
        None
    };

    (hud, title_rect, clock_pill, coin_pill, hud_seed_pill)
}

impl Layout {
    pub fn compute(width: f32, height: f32, unlocked_plots: usize) -> Self {
        let mode = if width >= 980.0 && height >= 640.0 {
            ScreenMode::Wide
        } else if width >= 640.0 && width > height * 1.22 {
            ScreenMode::CompactLandscape
        } else {
            ScreenMode::CompactPortrait
        };
        let wide = mode == ScreenMode::Wide;

        let mut seed_buttons = [zero_rect(); 3];
        let mut tab_buttons = [zero_rect(); 3];
        let mut tabs: Option<Rect> = None;
        let mut sell_one = [zero_rect(); 3];
        let mut sell_all = [zero_rect(); 3];

        let (
            hud,
            title_rect,
            clock_pill,
            coin_pill,
            hud_seed_pill,
            world_rect,
            seed_bar,
            sidebar,
            sheet,
            seed_bar_wide,
        ) = match mode {
            ScreenMode::Wide => {
                let mx = 16.0;
                let my = 12.0;
                let hud_h = 56.0;
                let content_top = my + hud_h + 12.0;
                let bottom = height - 16.0;
                let (hud, title_rect, clock_pill, coin_pill, hud_seed_pill) =
                    compute_hud(width, mx, my, hud_h, true);
                let gap = 12.0;
                let sidebar_w = (width * 0.27).clamp(310.0, 372.0);
                let col_w = width - mx * 2.0 - sidebar_w - gap;
                let seed_h = 72.0;
                let seed_bar = Rect::new(mx, bottom - seed_h, col_w, seed_h);
                let world_rect = Rect::new(
                    mx,
                    content_top,
                    col_w,
                    (seed_bar.y - 10.0 - content_top).max(120.0),
                );
                let sidebar = Some(Rect::new(
                    mx + col_w + gap,
                    content_top,
                    sidebar_w,
                    (bottom - content_top).max(120.0),
                ));
                let sheet = Rect::new(0.0, 0.0, 0.0, 0.0);
                (
                    hud,
                    title_rect,
                    clock_pill,
                    coin_pill,
                    hud_seed_pill,
                    world_rect,
                    seed_bar,
                    sidebar,
                    sheet,
                    true,
                )
            }
            ScreenMode::CompactLandscape => {
                let mx = 8.0;
                let my = 8.0;
                let hud_h = 44.0;
                let content_top = my + hud_h + 8.0;
                let bottom = height - my;
                let (hud, title_rect, clock_pill, coin_pill, hud_seed_pill) =
                    compute_hud(width, mx, my, hud_h, false);
                let panel_w = (width * 0.38).clamp(270.0, 340.0);
                let panel_x = width - mx - panel_w;
                let sidebar = Some(Rect::new(
                    panel_x,
                    content_top,
                    panel_w,
                    (bottom - content_top).max(120.0),
                ));
                let tab_rect = Rect::new(panel_x, content_top, panel_w, 36.0);
                let sheet = Rect::new(
                    panel_x,
                    content_top + 42.0,
                    panel_w,
                    (bottom - content_top - 42.0).max(120.0),
                );
                let left_w = (panel_x - mx - 10.0).max(160.0);
                let seed_h = 48.0;
                let seed_bar = Rect::new(mx, bottom - seed_h, left_w, seed_h);
                let world_rect = Rect::new(
                    mx,
                    content_top,
                    left_w,
                    (seed_bar.y - 8.0 - content_top).max(80.0),
                );
                tabs = Some(tab_rect);
                (
                    hud,
                    title_rect,
                    clock_pill,
                    coin_pill,
                    hud_seed_pill,
                    world_rect,
                    seed_bar,
                    sidebar,
                    sheet,
                    false,
                )
            }
            ScreenMode::CompactPortrait => {
                let mx = 8.0;
                let my = 8.0;
                let hud_h = 48.0;
                let content_top = my + hud_h + 8.0;
                let bottom = height - my;
                let (hud, title_rect, clock_pill, coin_pill, hud_seed_pill) =
                    compute_hud(width, mx, my, hud_h, false);
                let min_world = 180.0;
                let fixed = 6.0 + 38.0 + 6.0 + 58.0 + 6.0;
                let max_sheet = (height - content_top - min_world - fixed).max(132.0);
                let sheet_h = (height * 0.21).clamp(160.0, 196.0).min(max_sheet);
                let sheet = Rect::new(mx, bottom - sheet_h, width - mx * 2.0, sheet_h);
                let tab_rect = Rect::new(mx, sheet.y - 6.0 - 38.0, width - mx * 2.0, 38.0);
                tabs = Some(tab_rect);
                let seed_bar = Rect::new(mx, tab_rect.y - 6.0 - 58.0, width - mx * 2.0, 58.0);
                let world_rect = Rect::new(
                    mx,
                    content_top,
                    width - mx * 2.0,
                    (seed_bar.y - 6.0 - content_top).max(80.0),
                );
                (
                    hud,
                    title_rect,
                    clock_pill,
                    coin_pill,
                    hud_seed_pill,
                    world_rect,
                    seed_bar,
                    None,
                    sheet,
                    false,
                )
            }
        };

        // Seed buttons.
        if seed_bar_wide {
            let inner_x = seed_bar.x + 82.0;
            let inner_w = (seed_bar.w - 82.0 - 12.0).max(120.0);
            let gap = 8.0;
            let btn_w = (inner_w - gap * 2.0) / 3.0;
            for (i, slot) in seed_buttons.iter_mut().enumerate() {
                *slot = Rect::new(
                    inner_x + i as f32 * (btn_w + gap),
                    seed_bar.y + 9.0,
                    btn_w,
                    seed_bar.h - 18.0,
                );
            }
        } else {
            let gap = 6.0;
            let btn_w = ((seed_bar.w - gap * 2.0) / 3.0).max(20.0);
            for (i, slot) in seed_buttons.iter_mut().enumerate() {
                *slot = Rect::new(
                    seed_bar.x + i as f32 * (btn_w + gap),
                    seed_bar.y,
                    btn_w,
                    seed_bar.h,
                );
            }
        }

        // Tab buttons.
        if let Some(tab_rect) = tabs {
            let gap = 6.0;
            let btn_w = ((tab_rect.w - gap * 2.0) / 3.0).max(20.0);
            for (i, slot) in tab_buttons.iter_mut().enumerate() {
                *slot = Rect::new(
                    tab_rect.x + i as f32 * (btn_w + gap),
                    tab_rect.y,
                    btn_w,
                    tab_rect.h,
                );
            }
        }

        // Cards: three stacked cards on wide screens, or one shared sheet on compact.
        let (request_card, market_card, upgrade_card) = if wide {
            let side = sidebar.unwrap_or(zero_rect());
            let gap = 12.0;
            let request_h = (side.h * 0.27).clamp(158.0, 176.0);
            let upgrade_h = 118.0;
            let market_h = (side.h - request_h - upgrade_h - gap * 2.0).max(150.0);
            (
                Rect::new(side.x, side.y, side.w, request_h),
                Rect::new(side.x, side.y + request_h + gap, side.w, market_h),
                Rect::new(
                    side.x,
                    side.y + request_h + gap + market_h + gap,
                    side.w,
                    upgrade_h,
                ),
            )
        } else {
            (sheet, sheet, sheet)
        };

        // Request card internals.
        let portrait_size = (request_card.w * 0.25)
            .clamp(42.0, 68.0)
            .min((request_card.h - 74.0).max(40.0));
        let request_portrait = Rect::new(
            request_card.right() - portrait_size - 14.0,
            request_card.y + 14.0,
            portrait_size,
            portrait_size,
        );
        let request_button = Rect::new(
            request_card.x + 14.0,
            request_card.bottom() - 49.0,
            request_card.w - 28.0,
            36.0,
        );

        // Market card internals. Rows stay comfortable on tall sidebars and
        // spread evenly across the compact sheet.
        let list_area = (market_card.h - 46.0).max(90.0);
        let market_row_h = (list_area / 3.0)
            .min(if wide { 64.0 } else { 96.0 })
            .max(30.0);
        let market_list_top =
            market_card.y + 40.0 + (list_area - market_row_h * 3.0).max(0.0) * 0.5;
        let row_h = market_row_h;
        let list_top = market_list_top;
        let btn_h = (row_h - 8.0).clamp(28.0, 36.0);
        let btn_w_all = (market_card.w * 0.19).clamp(58.0, 80.0);
        let btn_w_one = (market_card.w * 0.16).clamp(48.0, 64.0);
        let btn_gap = 6.0;
        for i in 0..3 {
            let row_y = list_top + i as f32 * row_h;
            let by = row_y + (row_h - btn_h) * 0.5;
            let all_x = market_card.right() - 12.0 - btn_w_all;
            let one_x = all_x - btn_gap - btn_w_one;
            sell_all[i] = Rect::new(all_x, by, btn_w_all, btn_h);
            sell_one[i] = Rect::new(one_x, by, btn_w_one, btn_h);
        }

        // Upgrade card internals.
        let upgrade_button = Rect::new(
            upgrade_card.x + 14.0,
            upgrade_card.bottom() - 49.0,
            upgrade_card.w - 28.0,
            36.0,
        );

        // Dialogue modal internals.
        let panel_w = (width - 24.0).clamp(280.0, 620.0).min(width - 16.0);
        let dialogue_wide = panel_w >= 480.0;
        let panel_h: f32 = if dialogue_wide { 248.0 } else { 286.0 };
        let panel_h = panel_h.min(height - 24.0).max(190.0);
        let dialogue_panel = Rect::new(
            (width - panel_w) * 0.5,
            (height - panel_h) * 0.5,
            panel_w,
            panel_h,
        );
        let dialogue_button = Rect::new(
            dialogue_panel.right() - 174.0,
            dialogue_panel.bottom() - 56.0,
            152.0,
            40.0,
        );
        let (dialogue_portrait, dialogue_name_pos, dialogue_text_pos) = if dialogue_wide {
            (
                Rect::new(
                    dialogue_panel.x + 26.0,
                    dialogue_panel.y + 56.0,
                    112.0,
                    112.0,
                ),
                vec2(dialogue_panel.x + 164.0, dialogue_panel.y + 30.0),
                vec2(dialogue_panel.x + 164.0, dialogue_panel.y + 78.0),
            )
        } else {
            (
                Rect::new(dialogue_panel.x + 22.0, dialogue_panel.y + 20.0, 72.0, 72.0),
                vec2(dialogue_panel.x + 108.0, dialogue_panel.y + 38.0),
                vec2(dialogue_panel.x + 24.0, dialogue_panel.y + 112.0),
            )
        };

        Self {
            width,
            height,
            mode,
            hud,
            title_rect,
            clock_pill,
            coin_pill,
            hud_seed_pill,
            world_rect,
            world: WorldLayout::new(world_rect, unlocked_plots),
            seed_bar,
            seed_buttons,
            tab_buttons,
            request_card,
            market_card,
            upgrade_card,
            request_button,
            request_portrait,
            market_list_top,
            market_row_h,
            sell_one,
            sell_all,
            upgrade_button,
            dialogue_panel,
            dialogue_button,
            dialogue_portrait,
            dialogue_name_pos,
            dialogue_text_pos,
            dialogue_wide,
        }
    }
}

/// Returns the action under a pointer, respecting the active panel and disabled buttons.
pub fn hit_test(layout: &Layout, point: Vec2, game: &Game) -> Option<Action> {
    if game.villager.dialogue_open {
        return if layout.dialogue_button.contains(point) {
            Some(Action::AdvanceDialogue)
        } else {
            None
        };
    }

    if let Some(index) = layout.world.plot_at(point) {
        return Some(Action::Plot(index));
    }

    for (i, rect) in layout.seed_buttons.iter().enumerate() {
        if rect.contains(point) {
            return Some(Action::SelectSeed(CropKind::ALL[i]));
        }
    }

    if layout.mode != ScreenMode::Wide {
        for (i, rect) in layout.tab_buttons.iter().enumerate() {
            if rect.contains(point) {
                return Some(Action::Tab(PanelTab::ALL[i]));
            }
        }
    }

    let request_active = layout.mode == ScreenMode::Wide || game.active_tab == PanelTab::Request;
    let market_active = layout.mode == ScreenMode::Wide || game.active_tab == PanelTab::Market;
    let upgrade_active = layout.mode == ScreenMode::Wide || game.active_tab == PanelTab::Upgrade;

    if request_active {
        if layout.request_portrait.contains(point) {
            return Some(Action::OpenDialogue);
        }
        if layout.request_button.contains(point) {
            if game.villager.request.completed {
                return Some(Action::OpenDialogue);
            }
            if game.villager.request.ready(&game.farm.inventory) {
                return Some(Action::FulfillRequest);
            }
        }
    }

    if market_active {
        for kind in CropKind::ALL {
            let i = kind.index();
            if game.farm.inventory[i] == 0 {
                continue;
            }
            if layout.sell_one[i].contains(point) {
                return Some(Action::SellOne(kind));
            }
            if layout.sell_all[i].contains(point) {
                return Some(Action::SellAll(kind));
            }
        }
    }

    if upgrade_active {
        let can_buy = !game.farm.expansion_bought() && game.coins >= EXPANSION_COST;
        if can_buy && layout.upgrade_button.contains(point) {
            return Some(Action::BuyExpansion);
        }
    }

    None
}

/// Preallocated display strings, rebuilt only when their underlying value changes.
pub struct UiCache {
    pub day: String,
    pub clock: String,
    pub coins: String,
    pub selected_seed: String,
    pub request_progress: String,
    pub reward_line: String,
    pub inventory_line: [String; 3],
    pub seed_cost: [String; 3],
    pub expansion_line: String,
    last_day: u32,
    last_minute: u32,
    last_coins: u32,
    last_seed: Option<CropKind>,
    last_inventory: [u32; 3],
    last_request: (bool, u32),
    last_hour_phase: &'static str,
    initialized: bool,
}

impl UiCache {
    pub fn new() -> Self {
        let mut seed_cost: [String; 3] = std::array::from_fn(|_| String::with_capacity(8));
        for (i, slot) in seed_cost.iter_mut().enumerate() {
            let _ = write!(slot, "{}", CROPS[i].seed_cost);
        }
        let mut reward_line = String::with_capacity(32);
        let _ = write!(reward_line, "Reward: {} coins", REQUEST_REWARD_COINS);
        let mut expansion_line = String::with_capacity(40);
        let _ = write!(expansion_line, "Two new plots for {} coins", EXPANSION_COST);
        Self {
            day: String::with_capacity(16),
            clock: String::with_capacity(16),
            coins: String::with_capacity(16),
            selected_seed: String::with_capacity(32),
            request_progress: String::with_capacity(32),
            reward_line,
            inventory_line: std::array::from_fn(|_| String::with_capacity(48)),
            seed_cost,
            expansion_line,
            last_day: u32::MAX,
            last_minute: u32::MAX,
            last_coins: u32::MAX,
            last_seed: None,
            last_inventory: [u32::MAX; 3],
            last_request: (false, u32::MAX),
            last_hour_phase: "",
            initialized: false,
        }
    }

    pub fn sync(&mut self, game: &Game) {
        let day = game.clock.day;
        let total_minutes = ((game.clock.hour.clamp(0.0, 23.999) * 60.0).floor()) as u32;
        let hour = total_minutes / 60;
        let minute = total_minutes % 60;
        let phase = game.clock.phase_name();

        if !self.initialized || day != self.last_day || total_minutes != self.last_minute {
            self.day.clear();
            let _ = write!(self.day, "Day {}", day);
            self.clock.clear();
            let _ = write!(self.clock, "{:02}:{:02}", hour, minute);
            self.last_day = day;
            self.last_minute = total_minutes;
        }
        let _ = phase;

        if !self.initialized || game.coins != self.last_coins {
            self.coins.clear();
            let _ = write!(self.coins, "{}", game.coins);
            self.last_coins = game.coins;
        }

        if !self.initialized || self.last_seed != Some(game.selected_seed) {
            self.selected_seed.clear();
            let _ = write!(
                self.selected_seed,
                "Selected: {}",
                game.selected_seed.def().name
            );
            self.last_seed = Some(game.selected_seed);
        }

        for (i, kind) in CropKind::ALL.into_iter().enumerate() {
            if !self.initialized || self.last_inventory[i] != game.farm.inventory[i] {
                self.inventory_line[i].clear();
                let _ = write!(
                    self.inventory_line[i],
                    "In basket: {}  |  Sells for {}",
                    game.farm.inventory[i],
                    kind.def().sell_price
                );
                self.last_inventory[i] = game.farm.inventory[i];
            }
        }

        let progress = game.villager.request.progress(&game.farm.inventory);
        let request_state = (game.villager.request.completed, progress);
        if !self.initialized || request_state != self.last_request {
            self.request_progress.clear();
            if game.villager.request.completed {
                self.request_progress.push_str("Delivered with love");
            } else {
                let _ = write!(
                    self.request_progress,
                    "In basket: {} / {} carrots",
                    progress, REQUEST_AMOUNT
                );
            }
            self.last_request = request_state;
        }
        self.initialized = true;
        self.last_hour_phase = phase;
    }
}

impl Default for UiCache {
    fn default() -> Self {
        Self::new()
    }
}

// --- Text helpers -------------------------------------------------------------

fn font_for(assets: &Assets, size: u16) -> Option<&Font> {
    if size >= 19 {
        assets.display_font.as_ref().or(assets.ui_font.as_ref())
    } else {
        assets.ui_font.as_ref().or(assets.display_font.as_ref())
    }
}

/// Draws text at its visual top-left corner and returns its measured size.
fn text_top(
    assets: &Assets,
    text: &str,
    x: f32,
    top: f32,
    size: u16,
    color: Color,
) -> TextDimensions {
    let font = font_for(assets, size);
    let dims = measure_text(text, font, size, 1.0);
    draw_text_ex(
        text,
        x,
        top + dims.offset_y,
        TextParams {
            font,
            font_size: size,
            font_scale: 1.0,
            color,
            ..Default::default()
        },
    );
    dims
}

fn text_left_vcenter(
    assets: &Assets,
    text: &str,
    x: f32,
    center_y: f32,
    size: u16,
    color: Color,
) -> TextDimensions {
    let font = font_for(assets, size);
    let dims = measure_text(text, font, size, 1.0);
    let top = center_y - dims.height * 0.5;
    draw_text_ex(
        text,
        x,
        top + dims.offset_y,
        TextParams {
            font,
            font_size: size,
            font_scale: 1.0,
            color,
            ..Default::default()
        },
    );
    dims
}

fn text_center(
    assets: &Assets,
    text: &str,
    center_x: f32,
    center_y: f32,
    size: u16,
    color: Color,
) -> TextDimensions {
    let font = font_for(assets, size);
    let dims = measure_text(text, font, size, 1.0);
    let x = center_x - dims.width * 0.5;
    let y = center_y - dims.height * 0.5 + dims.offset_y;
    draw_text_ex(
        text,
        x,
        y,
        TextParams {
            font,
            font_size: size,
            font_scale: 1.0,
            color,
            ..Default::default()
        },
    );
    dims
}

fn with_alpha(mut color: Color, alpha: f32) -> Color {
    color.a = alpha.clamp(0.0, 1.0);
    color
}

fn draw_card(assets: &Assets, rect: Rect) {
    let shadow = Rect::new(rect.x + 2.0, rect.y + 4.0, rect.w, rect.h);
    fill_round_rect(shadow, 16.0, Color::new(0.05, 0.04, 0.03, 0.24));
    draw_nine_slice(&assets.panel, rect, 16.0, WHITE);
}

fn draw_button(assets: &Assets, rect: Rect, label: &str, state: ButtonState, size: u16) {
    let texture = match state {
        ButtonState::Normal => &assets.button,
        ButtonState::Highlight => &assets.button_hover,
        ButtonState::Disabled => &assets.button_disabled,
    };
    let tint = if state == ButtonState::Disabled {
        Color::new(0.94, 0.92, 0.88, 1.0)
    } else {
        WHITE
    };
    draw_nine_slice(texture, rect, 13.0, tint);
    let color = if state == ButtonState::Disabled {
        with_alpha(INK_SOFT, 0.82)
    } else {
        INK
    };
    text_center(assets, label, rect.center().x, rect.center().y, size, color);
}

fn draw_pill(assets: &Assets, rect: Rect, fill: Color) {
    let _ = assets;
    fill_round_rect(rect, rect.h * 0.5, fill);
    outline_rect(rect, 1.0, Color::new(0.50, 0.36, 0.24, 0.38));
}

// --- Frame drawing ------------------------------------------------------------

pub fn draw_frame(game: &Game, assets: &Assets, layout: &Layout, cache: &UiCache, elapsed: f32) {
    draw_rectangle(
        0.0,
        0.0,
        layout.width,
        layout.height,
        Color::new(0.20, 0.27, 0.22, 1.0),
    );

    draw_world(game, assets, &layout.world, elapsed, game.hover_plot);
    draw_hud(game, assets, layout, cache);

    if layout.mode == ScreenMode::Wide {
        draw_seed_bar(game, assets, layout, cache);
        draw_request_card(game, assets, layout, cache, layout.request_card, elapsed);
        draw_market_card(game, assets, layout, cache, layout.market_card);
        draw_upgrade_card(game, assets, layout, cache, layout.upgrade_card);
    } else {
        draw_seed_bar(game, assets, layout, cache);
        draw_tabs(game, assets, layout);
        match game.active_tab {
            PanelTab::Request => {
                draw_request_card(game, assets, layout, cache, layout.request_card, elapsed)
            }
            PanelTab::Market => draw_market_card(game, assets, layout, cache, layout.market_card),
            PanelTab::Upgrade => {
                draw_upgrade_card(game, assets, layout, cache, layout.upgrade_card)
            }
        }
    }

    draw_notice(game, assets, layout);

    if game.villager.dialogue_open {
        draw_dialogue(game, assets, layout, elapsed);
    }
}

fn draw_hud(game: &Game, assets: &Assets, layout: &Layout, cache: &UiCache) {
    draw_card(assets, layout.hud);

    if let Some(title_rect) = layout.title_rect {
        let size = if layout.mode == ScreenMode::Wide {
            25
        } else {
            21
        };
        text_top(
            assets,
            "Tiny Acres",
            title_rect.x + 4.0,
            title_rect.y + (title_rect.h - size as f32 * 1.05).max(0.0) * 0.5,
            size,
            INK,
        );
    }

    if let Some(seed_pill) = layout.hud_seed_pill {
        draw_pill(assets, seed_pill, CREAM_LIGHT);
        let icon_size = (seed_pill.h * 0.56).clamp(16.0, 24.0);
        draw_cell(
            &assets.icons,
            8,
            ICON_POUCH,
            seed_pill.x + 8.0,
            seed_pill.center().y - icon_size * 0.5,
            icon_size,
            WHITE,
        );
        text_left_vcenter(
            assets,
            &cache.selected_seed,
            seed_pill.x + 12.0 + icon_size,
            seed_pill.center().y,
            15,
            INK,
        );
    }

    // Clock pill: day, time and (when there is room) the phase name.
    draw_pill(assets, layout.clock_pill, CREAM_LIGHT);
    let pill = layout.clock_pill;
    let cy = pill.center().y;
    let compact = layout.mode != ScreenMode::Wide;
    let day_size = if compact { 14 } else { 16 };
    let time_size = if compact { 15 } else { 17 };
    if pill.w >= 150.0 {
        text_left_vcenter(assets, &cache.day, pill.x + 14.0, cy, day_size, INK);
        text_center(
            assets,
            &cache.clock,
            pill.x + pill.w * 0.56,
            cy,
            time_size,
            INK,
        );
        if pill.w >= 170.0 {
            let phase = game.clock.phase_name();
            text_center(assets, phase, pill.x + pill.w - 18.0, cy, 11, INK_SOFT);
        }
    } else {
        text_center(assets, &cache.day, pill.x + pill.w * 0.27, cy, 13, INK);
        text_center(assets, &cache.clock, pill.x + pill.w * 0.70, cy, 14, INK);
    }

    // Coin pill.
    draw_pill(assets, layout.coin_pill, GOLD_LIGHT);
    let coin_icon = (layout.coin_pill.h * 0.55).clamp(17.0, 25.0);
    draw_cell(
        &assets.icons,
        8,
        ICON_COIN,
        layout.coin_pill.x + 8.0,
        layout.coin_pill.center().y - coin_icon * 0.5,
        coin_icon,
        WHITE,
    );
    let number_center =
        layout.coin_pill.x + 8.0 + coin_icon + (layout.coin_pill.w - coin_icon - 18.0) * 0.5;
    text_center(
        assets,
        &cache.coins,
        number_center,
        layout.coin_pill.center().y,
        19,
        INK,
    );
}

fn draw_seed_bar(game: &Game, assets: &Assets, layout: &Layout, cache: &UiCache) {
    if layout.mode == ScreenMode::Wide {
        draw_card(assets, layout.seed_bar);
        let bar = layout.seed_bar;
        text_center(assets, "Seeds", bar.x + 42.0, bar.center().y - 7.0, 19, INK);
        text_center(
            assets,
            "tap to pick",
            bar.x + 42.0,
            bar.center().y + 13.0,
            11,
            INK_SOFT,
        );
    }

    for (i, kind) in CropKind::ALL.into_iter().enumerate() {
        let rect = layout.seed_buttons[i];
        let selected = game.selected_seed == kind;
        draw_button(
            assets,
            rect,
            "",
            if selected {
                ButtonState::Highlight
            } else {
                ButtonState::Normal
            },
            14,
        );

        let icon_size = (rect.h * 0.44).clamp(20.0, 32.0);
        let icon_x = rect.x + 12.0;
        draw_cell(
            &assets.icons,
            8,
            super::render::ICON_SEED_CARROT + i,
            icon_x,
            rect.center().y - icon_size * 0.5,
            icon_size,
            WHITE,
        );

        let text_x = icon_x + icon_size + 9.0;
        let name_top = rect.center().y - 19.0;
        text_top(assets, kind.def().name, text_x, name_top, 15, INK);

        let cost_icon = 14.0;
        let cost_y = rect.center().y + 5.0;
        draw_cell(
            &assets.icons,
            8,
            ICON_COIN,
            text_x,
            cost_y,
            cost_icon,
            WHITE,
        );
        text_left_vcenter(
            assets,
            &cache.seed_cost[i],
            text_x + 17.0,
            cost_y + cost_icon * 0.5,
            13,
            INK,
        );

        if selected && rect.w >= 168.0 {
            let check_size = 20.0;
            draw_cell(
                &assets.icons,
                8,
                ICON_CHECK,
                rect.right() - check_size - 12.0,
                rect.center().y - check_size * 0.5,
                check_size,
                WHITE,
            );
        }
    }
}

fn draw_request_card(
    game: &Game,
    assets: &Assets,
    layout: &Layout,
    cache: &UiCache,
    card: Rect,
    elapsed: f32,
) {
    draw_card(assets, card);
    let x = card.x + 16.0;
    text_top(assets, "Maple's Request", x, card.y + 11.0, 21, INK);
    text_top(assets, REQUEST_TEXT, x, card.y + 38.0, 15, INK_SOFT);
    let progress_color = if game.villager.request.ready(&game.farm.inventory) {
        INK
    } else {
        INK_SOFT
    };
    text_top(
        assets,
        &cache.request_progress,
        x,
        card.y + 59.0,
        15,
        progress_color,
    );

    let reward_top = card.y + 84.0;
    let coin_size = 18.0;
    draw_cell(&assets.icons, 8, ICON_COIN, x, reward_top, coin_size, WHITE);
    text_left_vcenter(
        assets,
        &cache.reward_line,
        x + 23.0,
        reward_top + coin_size * 0.5,
        14,
        INK,
    );

    // Portrait in a soft circular frame.
    let portrait = layout.request_portrait;
    fill_round_rect(
        Rect::new(
            portrait.x - 3.0,
            portrait.y - 3.0,
            portrait.w + 6.0,
            portrait.h + 6.0,
        ),
        portrait.w * 0.5,
        Color::new(0.86, 0.78, 0.64, 1.0),
    );
    fill_round_rect(portrait, portrait.w * 0.5, CREAM_LIGHT);
    let frame = 4 + (((elapsed * 3.4) + 1.7) as usize) % 4;
    let sprite = portrait.w * 0.82;
    draw_cell(
        &assets.characters,
        8,
        frame,
        portrait.center().x - sprite * 0.5,
        portrait.center().y - sprite * 0.48,
        sprite,
        WHITE,
    );
    if game.villager.request.completed {
        let badge = (portrait.w * 0.34).clamp(18.0, 25.0);
        let bx = portrait.right() - badge * 0.68;
        let by = portrait.y - badge * 0.15;
        draw_circle(bx + badge * 0.5, by + badge * 0.5, badge * 0.62, INK);
        draw_circle(bx + badge * 0.5, by + badge * 0.5, badge * 0.50, GOLD_LIGHT);
        draw_cell(
            &assets.icons,
            8,
            ICON_CHECK,
            bx + badge * 0.12,
            by + badge * 0.12,
            badge * 0.76,
            WHITE,
        );
    }

    let (label, state) = if game.villager.request.completed {
        ("Talk to Maple", ButtonState::Normal)
    } else if game.villager.request.ready(&game.farm.inventory) {
        ("Give 3 carrots", ButtonState::Highlight)
    } else {
        ("Give 3 carrots", ButtonState::Disabled)
    };
    draw_button(assets, layout.request_button, label, state, 15);
}

fn draw_market_card(game: &Game, assets: &Assets, layout: &Layout, cache: &UiCache, card: Rect) {
    draw_card(assets, card);
    text_top(
        assets,
        "Village Market",
        card.x + 16.0,
        card.y + 10.0,
        21,
        INK,
    );
    let list_top = layout.market_list_top;
    let row_h = layout.market_row_h;
    let compact = layout.mode != ScreenMode::Wide;

    for (i, kind) in CropKind::ALL.into_iter().enumerate() {
        let row_y = list_top + i as f32 * row_h;
        fill_round_rect(
            Rect::new(
                card.x + 10.0,
                row_y + 1.0,
                card.w - 20.0,
                (row_h - 4.0).max(20.0),
            ),
            7.0,
            Color::new(0.86, 0.78, 0.64, 0.24),
        );

        let icon_size = (row_h * 0.58).clamp(20.0, 28.0);
        draw_cell(
            &assets.icons,
            8,
            super::render::ICON_SEED_CARROT + i,
            card.x + 14.0,
            row_y + (row_h - icon_size) * 0.5,
            icon_size,
            WHITE,
        );

        let text_x = card.x + 14.0 + icon_size + 8.0;
        let block_h = 33.0;
        let block_top = row_y + (row_h - block_h) * 0.5 - 0.5;
        text_top(assets, kind.def().name, text_x, block_top, 16, INK);
        text_top(
            assets,
            &cache.inventory_line[i],
            text_x,
            block_top + 19.0,
            12,
            INK_SOFT,
        );

        let state = if game.farm.inventory[i] > 0 {
            ButtonState::Normal
        } else {
            ButtonState::Disabled
        };
        let label_size = if compact { 12 } else { 13 };
        draw_button(assets, layout.sell_one[i], "Sell 1", state, label_size);
        draw_button(assets, layout.sell_all[i], "Sell all", state, label_size);
    }
}

fn draw_upgrade_card(game: &Game, assets: &Assets, layout: &Layout, cache: &UiCache, card: Rect) {
    draw_card(assets, card);
    let x = card.x + 16.0;
    text_top(assets, "More Land", x, card.y + 10.0, 21, INK);

    let (body, detail, button_label, state) = if game.farm.expansion_bought() {
        (
            "The meadow is cleared.",
            "Two new plots are ready to till.",
            "Extra plots bought",
            ButtonState::Disabled,
        )
    } else {
        let _ = &cache.expansion_line;
        let affordable = game.coins >= EXPANSION_COST;
        (
            cache.expansion_line.as_str(),
            "A little more room to grow.",
            "Buy extra plots",
            if affordable {
                ButtonState::Highlight
            } else {
                ButtonState::Disabled
            },
        )
    };
    text_top(assets, body, x, card.y + 35.0, 14, INK_SOFT);
    text_top(assets, detail, x, card.y + 54.0, 13, INK_SOFT);
    draw_button(assets, layout.upgrade_button, button_label, state, 15);
}

fn draw_tabs(game: &Game, assets: &Assets, layout: &Layout) {
    for (i, tab) in PanelTab::ALL.into_iter().enumerate() {
        let rect = layout.tab_buttons[i];
        let selected = game.active_tab == tab;
        draw_button(
            assets,
            rect,
            tab.label(),
            if selected {
                ButtonState::Highlight
            } else {
                ButtonState::Normal
            },
            13,
        );
        if tab == PanelTab::Request
            && !selected
            && (game.villager.request.ready(&game.farm.inventory)
                || (game.villager.request.completed && !game.villager.dialogue_unlocked))
        {
            draw_circle(rect.right() - 11.0, rect.y + 10.0, 5.0, GOLD_LIGHT);
        }
    }
}

fn draw_notice(game: &Game, assets: &Assets, layout: &Layout) {
    let Some(text) = game.notice_text else {
        return;
    };
    if game.notice_timer <= 0.0 {
        return;
    }
    let alpha = (game.notice_timer / 0.35).clamp(0.0, 1.0);
    let size = if layout.width < 520.0 { 15 } else { 17 };
    let font = font_for(assets, size);
    let dims = measure_text(text, font, size, 1.0);
    let rect = Rect::new(
        layout.world_rect.center().x - dims.width * 0.5 - 18.0,
        layout.world_rect.y + 12.0,
        dims.width + 36.0,
        (size as f32 + 20.0).max(36.0),
    );
    fill_round_rect(
        rect,
        rect.h * 0.5,
        Color::new(0.17, 0.12, 0.09, 0.88 * alpha),
    );
    text_center(
        assets,
        text,
        rect.center().x,
        rect.center().y,
        size,
        with_alpha(CREAM_LIGHT, alpha),
    );
}

fn draw_dialogue(game: &Game, assets: &Assets, layout: &Layout, elapsed: f32) {
    draw_rectangle(
        0.0,
        0.0,
        layout.width,
        layout.height,
        Color::new(0.08, 0.07, 0.06, 0.62),
    );
    let panel = layout.dialogue_panel;
    draw_card(assets, panel);

    let portrait = layout.dialogue_portrait;
    fill_round_rect(
        Rect::new(
            portrait.x - 4.0,
            portrait.y - 4.0,
            portrait.w + 8.0,
            portrait.h + 8.0,
        ),
        portrait.w * 0.5,
        Color::new(0.86, 0.78, 0.64, 1.0),
    );
    fill_round_rect(portrait, portrait.w * 0.5, CREAM_LIGHT);
    let frame = 4 + (((elapsed * 3.4) + 1.7) as usize) % 4;
    let sprite = portrait.w * 0.84;
    draw_cell(
        &assets.characters,
        8,
        frame,
        portrait.center().x - sprite * 0.5,
        portrait.center().y - sprite * 0.48,
        sprite,
        WHITE,
    );

    let name_pos = layout.dialogue_name_pos;
    text_top(
        assets,
        VILLAGER_NAME,
        name_pos.x,
        name_pos.y,
        if layout.dialogue_wide { 27 } else { 24 },
        INK,
    );
    if !game.villager.dialogue_unlocked {
        let tag = "Keeper of the soup pot";
        text_top(
            assets,
            tag,
            name_pos.x,
            name_pos.y + (if layout.dialogue_wide { 35.0 } else { 31.0 }),
            13,
            INK_SOFT,
        );
    } else {
        let tag = "Carrot soup enthusiast";
        text_top(
            assets,
            tag,
            name_pos.x,
            name_pos.y + (if layout.dialogue_wide { 35.0 } else { 31.0 }),
            13,
            INK_SOFT,
        );
    }

    let text_pos = layout.dialogue_text_pos;
    let font = assets.ui_font.as_ref();
    let text_size: u16 = if layout.dialogue_wide { 20 } else { 18 };
    let line_factor = if layout.dialogue_wide { 1.34 } else { 1.32 };
    let probe = measure_text("Ag", font, text_size, 1.0);
    draw_multiline_text_ex(
        game.villager.current_line(),
        text_pos.x,
        text_pos.y + probe.offset_y,
        Some(line_factor),
        TextParams {
            font,
            font_size: text_size,
            font_scale: 1.0,
            color: INK,
            ..Default::default()
        },
    );

    // Little progress pips at the bottom-left.
    let lines = game.villager.lines().len();
    for i in 0..lines {
        let cx = panel.x + 28.0 + i as f32 * 17.0;
        let cy = panel.bottom() - 34.0;
        let color = if i == game.villager.dialogue_line {
            GOLD
        } else {
            Color::new(0.72, 0.62, 0.49, 0.8)
        };
        draw_circle(cx, cy, 4.5, color);
    }

    let label = if game.villager.is_last_line() {
        "Finish"
    } else {
        "Next"
    };
    draw_button(
        assets,
        layout.dialogue_button,
        label,
        ButtonState::Highlight,
        16,
    );
}
