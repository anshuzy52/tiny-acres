pub mod assets;
pub mod crops;
pub mod data;
pub mod day_night;
pub mod farm;
pub mod render;
pub mod save;
pub mod ui;
pub mod villagers;

use macroquad::prelude::*;

use crops::CropKind;
use data::{
    AUTOSAVE_SECONDS, HOURS_PER_SECOND, MAX_FRAME_DT, NOTICE_SECONDS, REQUEST_CROP, STARTING_COINS,
};
use day_night::Clock;
use farm::{ExpansionOutcome, Farm, PlotOutcome};
use save::SaveData;
use ui::{Action, Layout, PanelTab};
use villagers::Villager;

pub struct Game {
    pub coins: u32,
    pub clock: Clock,
    pub farm: Farm,
    pub villager: Villager,
    pub selected_seed: CropKind,
    pub active_tab: PanelTab,
    pub notice_text: Option<&'static str>,
    pub notice_timer: f32,
    /// Accumulated real delta time, used only for visual animation.
    pub elapsed: f32,
    pub hover_plot: Option<usize>,
    pub save_timer: f32,
    pub save_failed: bool,
    touch_suppress: f32,
}

impl Game {
    pub fn new() -> Self {
        Self {
            coins: STARTING_COINS,
            clock: Clock::new(),
            farm: Farm::new(),
            villager: Villager::new(),
            selected_seed: REQUEST_CROP,
            active_tab: PanelTab::Request,
            notice_text: Some("Tap a plot to till the soil."),
            notice_timer: NOTICE_SECONDS + 2.5,
            elapsed: 0.0,
            hover_plot: None,
            save_timer: AUTOSAVE_SECONDS,
            save_failed: false,
            touch_suppress: 0.0,
        }
    }

    pub fn load_or_new() -> Self {
        match save::load_game() {
            Some(mut game) => {
                game.suppress_new_game_notice();
                game.notify("Welcome back to Tiny Acres.");
                game.save_timer = AUTOSAVE_SECONDS;
                game
            }
            None => Self::new(),
        }
    }

    /// Used by save restoration so loading a save does not show the new-farm hint.
    pub fn suppress_new_game_notice(&mut self) {
        self.notice_text = None;
        self.notice_timer = 0.0;
    }

    fn notify(&mut self, text: &'static str) {
        self.notice_text = Some(text);
        self.notice_timer = NOTICE_SECONDS;
    }

    fn mark_dirty(&mut self) {
        self.save_timer = 0.0;
    }

    fn save_now(&mut self) {
        let result = save::write_save(&SaveData::capture(self));
        match result {
            Ok(()) => self.save_failed = false,
            Err(_) => {
                if !self.save_failed {
                    self.notify("Saving is unavailable in this browser.");
                }
                self.save_failed = true;
            }
        }
    }

    pub fn update(&mut self, dt: f32, layout: &Layout) {
        let dt = dt.clamp(0.0, MAX_FRAME_DT);
        self.elapsed += dt;
        self.touch_suppress = (self.touch_suppress - dt).max(0.0);

        let rollovers = self.clock.advance(dt);
        let light_factor = self.clock.growth_factor();
        self.farm.grow(dt * HOURS_PER_SECOND, light_factor);

        if self.notice_timer > 0.0 {
            self.notice_timer = (self.notice_timer - dt).max(0.0);
            if self.notice_timer <= 0.0 {
                self.notice_text = None;
            }
        }
        if rollovers > 0 && self.notice_timer <= 0.0 {
            self.notify("A fresh day begins on the farm.");
        }

        self.handle_keyboard();
        self.handle_pointer(layout);

        // Hover feedback is mouse-only; touch users should not get a stuck highlight.
        if self.touch_suppress <= 0.0 {
            let (mx, my) = mouse_position();
            self.hover_plot = layout.world.plot_at(vec2(mx, my));
        } else {
            self.hover_plot = None;
        }

        self.save_timer -= dt;
        if self.save_timer <= 0.0 {
            self.save_now();
            self.save_timer = AUTOSAVE_SECONDS;
        }
    }

    fn handle_keyboard(&mut self) {
        if !self.villager.dialogue_open {
            return;
        }
        if is_key_pressed(KeyCode::Escape) {
            self.villager.close_dialogue();
        } else if is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter) {
            self.villager.advance_dialogue();
        }
    }

    fn handle_pointer(&mut self, layout: &Layout) {
        let mut pressed: Option<Vec2> = None;

        for touch in touches() {
            if touch.phase == TouchPhase::Started {
                pressed = Some(touch.position);
                // Browsers may synthesize a mouse click a moment later; ignore it.
                self.touch_suppress = 0.30;
                break;
            }
        }

        if pressed.is_none()
            && self.touch_suppress <= 0.0
            && is_mouse_button_pressed(MouseButton::Left)
        {
            let (mx, my) = mouse_position();
            pressed = Some(vec2(mx, my));
        }

        if let Some(point) = pressed {
            if let Some(action) = ui::hit_test(layout, point, self) {
                self.apply_action(action);
            }
        }
    }

    pub fn apply_action(&mut self, action: Action) {
        match action {
            Action::Plot(index) => {
                let outcome = self
                    .farm
                    .interact(index, self.selected_seed, &mut self.coins);
                match outcome {
                    PlotOutcome::Tilled => {
                        self.notify("Tilled the soil. Tap again to plant.");
                        self.mark_dirty();
                    }
                    PlotOutcome::Planted(kind) => {
                        self.notify(planted_message(kind));
                        self.mark_dirty();
                    }
                    PlotOutcome::Watered => {
                        self.notify("Watered! Crops grow a little slower at night.");
                        self.mark_dirty();
                    }
                    PlotOutcome::Harvested(kind) => {
                        self.notify(harvested_message(kind));
                        self.mark_dirty();
                    }
                    PlotOutcome::Growing => {
                        self.notify("Still growing. Give it a little time.");
                    }
                    PlotOutcome::NotEnoughCoins => {
                        self.notify("Not enough coins for those seeds.");
                    }
                    PlotOutcome::Locked => {}
                }
            }
            Action::SelectSeed(kind) => {
                if self.selected_seed != kind {
                    self.selected_seed = kind;
                    self.mark_dirty();
                }
                self.notify(seed_selected_message(kind));
            }
            Action::SellOne(kind) => {
                if self.farm.inventory[kind.index()] > 0 {
                    let earned = self.farm.sell(kind, 1);
                    self.coins = self.coins.saturating_add(earned);
                    self.notify(sold_message(kind));
                    self.mark_dirty();
                }
            }
            Action::SellAll(kind) => {
                let count = self.farm.inventory[kind.index()];
                if count > 0 {
                    let earned = self.farm.sell(kind, count);
                    self.coins = self.coins.saturating_add(earned);
                    self.notify(sold_basket_message(kind));
                    self.mark_dirty();
                }
            }
            Action::FulfillRequest => {
                if self
                    .villager
                    .fulfill_request(&mut self.farm, &mut self.coins)
                {
                    self.notify("Maple's request is complete!");
                    self.mark_dirty();
                } else {
                    self.notify("Maple needs 3 carrots.");
                }
            }
            Action::OpenDialogue => {
                self.villager.open_dialogue();
            }
            Action::AdvanceDialogue => {
                self.villager.advance_dialogue();
            }
            Action::BuyExpansion => match self.farm.buy_expansion(&mut self.coins) {
                ExpansionOutcome::Bought => {
                    self.notify("Two new plots are ready to till!");
                    self.mark_dirty();
                }
                ExpansionOutcome::AlreadyOwned => {
                    self.notify("The meadow is already cleared.");
                }
                ExpansionOutcome::NotEnoughCoins => {
                    self.notify("Not enough coins to clear more land.");
                }
            },
            Action::Tab(tab) => {
                self.active_tab = tab;
            }
        }
    }
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

fn planted_message(kind: CropKind) -> &'static str {
    match kind {
        CropKind::Carrot => "Planted carrot seeds. Tap again to water.",
        CropKind::Tomato => "Planted tomato seeds. Tap again to water.",
        CropKind::Pumpkin => "Planted pumpkin seeds. Tap again to water.",
    }
}

fn harvested_message(kind: CropKind) -> &'static str {
    match kind {
        CropKind::Carrot => "Harvested a carrot!",
        CropKind::Tomato => "Harvested a tomato!",
        CropKind::Pumpkin => "Harvested a pumpkin!",
    }
}

fn seed_selected_message(kind: CropKind) -> &'static str {
    match kind {
        CropKind::Carrot => "Carrot seeds selected.",
        CropKind::Tomato => "Tomato seeds selected.",
        CropKind::Pumpkin => "Pumpkin seeds selected.",
    }
}

fn sold_message(kind: CropKind) -> &'static str {
    match kind {
        CropKind::Carrot => "Sold a carrot at the market.",
        CropKind::Tomato => "Sold a tomato at the market.",
        CropKind::Pumpkin => "Sold a pumpkin at the market.",
    }
}

fn sold_basket_message(kind: CropKind) -> &'static str {
    match kind {
        CropKind::Carrot => "Sold the whole carrot basket.",
        CropKind::Tomato => "Sold the whole tomato basket.",
        CropKind::Pumpkin => "Sold the whole pumpkin basket.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::data::{EXPANSION_COST, REQUEST_AMOUNT, REQUEST_REWARD_COINS};

    #[test]
    fn request_action_awards_coins_and_opens_dialogue() {
        let mut game = Game::new();
        game.farm.inventory[CropKind::Carrot.index()] = REQUEST_AMOUNT;
        let before = game.coins;
        game.apply_action(Action::FulfillRequest);
        assert_eq!(game.coins, before + REQUEST_REWARD_COINS);
        assert_eq!(game.farm.inventory[CropKind::Carrot.index()], 0);
        assert!(game.villager.request.completed);
        assert!(game.villager.dialogue_unlocked);
        assert!(game.villager.dialogue_open);
        assert_eq!(
            game.villager.current_line(),
            villagers::UNLOCKED_DIALOGUE[0]
        );
    }

    #[test]
    fn expansion_action_unlocks_two_plots() {
        let mut game = Game::new();
        game.coins = EXPANSION_COST;
        game.apply_action(Action::BuyExpansion);
        assert_eq!(game.coins, 0);
        assert_eq!(game.farm.unlocked_plots, 18);
    }

    #[test]
    fn selling_through_action_updates_coins() {
        let mut game = Game::new();
        game.farm.inventory[CropKind::Tomato.index()] = 2;
        let before = game.coins;
        game.apply_action(Action::SellAll(CropKind::Tomato));
        assert_eq!(game.coins, before + 2 * CropKind::Tomato.def().sell_price);
        assert_eq!(game.farm.inventory[CropKind::Tomato.index()], 0);
    }
}
