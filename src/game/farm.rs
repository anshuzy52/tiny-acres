//! Farm plots, inventory, market sales, and the land expansion.

use super::crops::{Crop, CropKind};
use super::data::{EXPANSION_COST, EXPANSION_PLOTS_ADDED, PLOT_SLOTS, STARTING_PLOTS};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum PlotState {
    #[default]
    Wild,
    Tilled,
    Planted(Crop),
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Plot {
    pub state: PlotState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlotOutcome {
    Tilled,
    Planted(CropKind),
    Watered,
    Harvested(CropKind),
    Growing,
    NotEnoughCoins,
    Locked,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExpansionOutcome {
    Bought,
    AlreadyOwned,
    NotEnoughCoins,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Farm {
    pub plots: [Plot; PLOT_SLOTS],
    pub unlocked_plots: usize,
    /// Harvested crops waiting to be sold or handed to a villager.
    pub inventory: [u32; 3],
}

impl Farm {
    pub fn new() -> Self {
        Self {
            plots: [Plot::default(); PLOT_SLOTS],
            unlocked_plots: STARTING_PLOTS,
            inventory: [0; 3],
        }
    }

    /// Context-sensitive plot interaction. The returned outcome is render-independent.
    pub fn interact(&mut self, index: usize, seed: CropKind, coins: &mut u32) -> PlotOutcome {
        if index >= self.unlocked_plots || index >= PLOT_SLOTS {
            return PlotOutcome::Locked;
        }

        match &mut self.plots[index].state {
            PlotState::Wild => {
                self.plots[index].state = PlotState::Tilled;
                PlotOutcome::Tilled
            }
            PlotState::Tilled => {
                let cost = seed.def().seed_cost;
                if *coins < cost {
                    return PlotOutcome::NotEnoughCoins;
                }
                *coins -= cost;
                self.plots[index].state = PlotState::Planted(Crop::new(seed));
                PlotOutcome::Planted(seed)
            }
            PlotState::Planted(crop) => {
                if !crop.watered {
                    crop.watered = true;
                    PlotOutcome::Watered
                } else if crop.is_ripe() {
                    let kind = crop.kind;
                    self.inventory[kind.index()] = self.inventory[kind.index()].saturating_add(1);
                    self.plots[index].state = PlotState::Tilled;
                    PlotOutcome::Harvested(kind)
                } else {
                    PlotOutcome::Growing
                }
            }
        }
    }

    /// Grows every watered crop. `in_game_hours` is already scaled by real delta.
    pub fn grow(&mut self, in_game_hours: f32, light_factor: f32) {
        for plot in self.plots.iter_mut().take(self.unlocked_plots) {
            if let PlotState::Planted(crop) = &mut plot.state {
                crop.grow(in_game_hours, light_factor);
            }
        }
    }

    pub fn sell(&mut self, kind: CropKind, amount: u32) -> u32 {
        let slot = &mut self.inventory[kind.index()];
        let sold = amount.min(*slot);
        *slot -= sold;
        sold.saturating_mul(kind.def().sell_price)
    }

    pub fn consume(&mut self, kind: CropKind, amount: u32) -> bool {
        let slot = &mut self.inventory[kind.index()];
        if *slot < amount {
            return false;
        }
        *slot -= amount;
        true
    }

    pub fn buy_expansion(&mut self, coins: &mut u32) -> ExpansionOutcome {
        if self.unlocked_plots >= STARTING_PLOTS + EXPANSION_PLOTS_ADDED {
            return ExpansionOutcome::AlreadyOwned;
        }
        if *coins < EXPANSION_COST {
            return ExpansionOutcome::NotEnoughCoins;
        }
        *coins -= EXPANSION_COST;
        self.unlocked_plots = (self.unlocked_plots + EXPANSION_PLOTS_ADDED).min(PLOT_SLOTS);
        ExpansionOutcome::Bought
    }

    pub fn expansion_bought(&self) -> bool {
        self.unlocked_plots > STARTING_PLOTS
    }
}

impl Default for Farm {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::data::{CROPS, STARTING_COINS};

    #[test]
    fn full_plot_loop_tills_plants_waters_and_harvests() {
        let mut farm = Farm::new();
        let mut coins = STARTING_COINS;

        assert_eq!(
            farm.interact(0, CropKind::Carrot, &mut coins),
            PlotOutcome::Tilled
        );
        assert_eq!(
            farm.interact(0, CropKind::Carrot, &mut coins),
            PlotOutcome::Planted(CropKind::Carrot)
        );
        assert_eq!(coins, STARTING_COINS - CROPS[0].seed_cost);
        assert_eq!(
            farm.interact(0, CropKind::Carrot, &mut coins),
            PlotOutcome::Watered
        );
        assert_eq!(
            farm.interact(0, CropKind::Carrot, &mut coins),
            PlotOutcome::Growing
        );

        farm.grow(100.0, 1.0);
        assert_eq!(
            farm.interact(0, CropKind::Carrot, &mut coins),
            PlotOutcome::Harvested(CropKind::Carrot)
        );
        assert_eq!(farm.inventory[0], 1);
        assert_eq!(farm.plots[0].state, PlotState::Tilled);
    }

    #[test]
    fn planted_seed_does_not_grow_before_watering() {
        let mut farm = Farm::new();
        let mut coins = STARTING_COINS;
        farm.interact(0, CropKind::Carrot, &mut coins);
        farm.interact(0, CropKind::Carrot, &mut coins);
        farm.grow(10.0, 1.0);
        assert_eq!(
            farm.plots[0].state,
            PlotState::Planted(Crop::new(CropKind::Carrot))
        );
    }

    #[test]
    fn planting_without_enough_coins_keeps_plot_tilled() {
        let mut farm = Farm::new();
        let mut coins = 2;
        farm.interact(3, CropKind::Carrot, &mut coins);
        assert_eq!(
            farm.interact(3, CropKind::Carrot, &mut coins),
            PlotOutcome::NotEnoughCoins
        );
        assert_eq!(farm.plots[3].state, PlotState::Tilled);
        assert_eq!(coins, 2);
    }

    #[test]
    fn locked_plots_cannot_be_used() {
        let mut farm = Farm::new();
        let mut coins = 100;
        assert_eq!(
            farm.interact(16, CropKind::Carrot, &mut coins),
            PlotOutcome::Locked
        );
    }

    #[test]
    fn expansion_adds_two_plots_once() {
        let mut farm = Farm::new();
        let mut coins = EXPANSION_COST + 5;
        assert_eq!(farm.buy_expansion(&mut coins), ExpansionOutcome::Bought);
        assert_eq!(farm.unlocked_plots, 18);
        assert_eq!(coins, 5);
        coins = 100;
        assert_eq!(
            farm.buy_expansion(&mut coins),
            ExpansionOutcome::AlreadyOwned
        );
        assert_eq!(coins, 100);
        assert_eq!(farm.plots[16].state, PlotState::Wild);
    }

    #[test]
    fn market_sale_respects_inventory() {
        let mut farm = Farm::new();
        farm.inventory[0] = 2;
        assert_eq!(farm.sell(CropKind::Carrot, 1), CROPS[0].sell_price);
        assert_eq!(farm.inventory[0], 1);
        assert_eq!(farm.sell(CropKind::Carrot, 99), CROPS[0].sell_price);
        assert_eq!(farm.inventory[0], 0);
        assert_eq!(farm.sell(CropKind::Carrot, 1), 0);
    }

    #[test]
    fn consuming_goods_is_atomic() {
        let mut farm = Farm::new();
        farm.inventory[0] = 2;
        assert!(!farm.consume(CropKind::Carrot, 3));
        assert_eq!(farm.inventory[0], 2);
        farm.inventory[0] = 4;
        assert!(farm.consume(CropKind::Carrot, 3));
        assert_eq!(farm.inventory[0], 1);
    }
}
