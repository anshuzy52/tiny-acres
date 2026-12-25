//! Versioned save data and the browser localStorage adapter.

use serde::{Deserialize, Serialize};

use super::crops::{Crop, CropKind};
#[cfg(target_arch = "wasm32")]
use super::data::SAVE_KEY;
use super::data::{PLOT_SLOTS, SAVE_VERSION, STARTING_PLOTS};
use super::day_night::Clock;
use super::farm::PlotState;
use super::Game;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum SavedPlot {
    Wild,
    Tilled,
    Planted {
        crop: CropKind,
        growth_hours: f32,
        watered: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SaveData {
    pub version: u32,
    pub coins: u32,
    pub day: u32,
    pub hour: f32,
    pub selected_seed: CropKind,
    pub unlocked_plots: usize,
    pub plots: Vec<SavedPlot>,
    pub inventory: [u32; 3],
    pub request_completed: bool,
}

impl SaveData {
    pub fn capture(game: &Game) -> Self {
        let plots = game
            .farm
            .plots
            .iter()
            .map(|plot| match plot.state {
                PlotState::Wild => SavedPlot::Wild,
                PlotState::Tilled => SavedPlot::Tilled,
                PlotState::Planted(crop) => SavedPlot::Planted {
                    crop: crop.kind,
                    growth_hours: crop.growth_hours,
                    watered: crop.watered,
                },
            })
            .collect();

        Self {
            version: SAVE_VERSION,
            coins: game.coins,
            day: game.clock.day,
            hour: game.clock.hour,
            selected_seed: game.selected_seed,
            unlocked_plots: game.farm.unlocked_plots,
            plots,
            inventory: game.farm.inventory,
            request_completed: game.villager.request.completed,
        }
    }

    /// Validates and clamps untrusted save data before building a playable state.
    pub fn restore(self) -> Result<Game, &'static str> {
        if self.version != SAVE_VERSION {
            return Err("unsupported save version");
        }
        if self.day == 0 {
            return Err("invalid day");
        }
        if !self.hour.is_finite() || !(0.0..24.0).contains(&self.hour) {
            return Err("invalid clock");
        }
        let max_plots = STARTING_PLOTS + super::data::EXPANSION_PLOTS_ADDED;
        if self.unlocked_plots != STARTING_PLOTS && self.unlocked_plots != max_plots {
            return Err("invalid plot count");
        }
        if self.plots.len() != PLOT_SLOTS {
            return Err("invalid plot data");
        }

        let mut game = Game::new();
        game.suppress_new_game_notice();
        game.coins = self.coins;
        game.clock = Clock {
            day: self.day,
            hour: self.hour,
        };
        game.selected_seed = self.selected_seed;
        game.farm.unlocked_plots = self.unlocked_plots;
        game.farm.inventory = self.inventory;

        for (index, saved) in self.plots.into_iter().enumerate() {
            let state = match saved {
                SavedPlot::Wild => PlotState::Wild,
                SavedPlot::Tilled => PlotState::Tilled,
                SavedPlot::Planted {
                    crop,
                    growth_hours,
                    watered,
                } => {
                    let cap = crop.def().grow_hours;
                    let growth = if growth_hours.is_finite() {
                        growth_hours.clamp(0.0, cap)
                    } else {
                        0.0
                    };
                    PlotState::Planted(Crop {
                        kind: crop,
                        growth_hours: growth,
                        watered,
                    })
                }
            };
            // Plots beyond the unlocked land are always reset to wild meadow.
            game.farm.plots[index].state = if index < self.unlocked_plots {
                state
            } else {
                PlotState::Wild
            };
        }

        game.villager.request.completed = self.request_completed;
        game.villager.dialogue_unlocked = self.request_completed;
        game.villager.close_dialogue();
        Ok(game)
    }
}

#[cfg(target_arch = "wasm32")]
fn browser_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

#[cfg(not(target_arch = "wasm32"))]
fn read_raw_save() -> Option<String> {
    // Native builds are useful for development and tests; browser saves live in localStorage.
    None
}

#[cfg(target_arch = "wasm32")]
fn read_raw_save() -> Option<String> {
    browser_storage()?.get_item(SAVE_KEY).ok()?
}

pub fn read_save() -> Option<SaveData> {
    let raw = read_raw_save()?;
    serde_json::from_str::<SaveData>(&raw).ok()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn write_save(_data: &SaveData) -> Result<(), &'static str> {
    Ok(())
}

#[cfg(target_arch = "wasm32")]
pub fn write_save(data: &SaveData) -> Result<(), &'static str> {
    let storage = browser_storage().ok_or("localStorage is unavailable")?;
    let json = serde_json::to_string(data).map_err(|_| "could not encode save data")?;
    storage
        .set_item(SAVE_KEY, &json)
        .map_err(|_| "could not write save data")
}

/// Loads and validates a save. Missing, corrupt, or old saves start a fresh farm.
pub fn load_game() -> Option<Game> {
    read_save().and_then(|data| data.restore().ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::crops::CropKind;
    use crate::game::data::STARTING_COINS;

    #[test]
    fn save_round_trip_keeps_farm_state() {
        let mut game = Game::new();
        game.coins = 41;
        game.clock.day = 4;
        game.clock.hour = 17.25;
        game.selected_seed = CropKind::Pumpkin;
        let mut coins = 100;
        game.farm.unlocked_plots = 18;
        game.farm.interact(16, CropKind::Pumpkin, &mut coins);
        game.farm.interact(16, CropKind::Pumpkin, &mut coins);
        game.farm.interact(16, CropKind::Pumpkin, &mut coins);
        game.farm.inventory[2] = 4;
        game.villager.request.completed = true;
        game.villager.dialogue_unlocked = true;

        let encoded = serde_json::to_string(&SaveData::capture(&game)).unwrap();
        let decoded: SaveData = serde_json::from_str(&encoded).unwrap();
        let restored = decoded.restore().unwrap();

        assert_eq!(restored.coins, 41);
        assert_eq!(restored.clock.day, 4);
        assert!((restored.clock.hour - 17.25).abs() < 0.0001);
        assert_eq!(restored.selected_seed, CropKind::Pumpkin);
        assert_eq!(restored.farm.unlocked_plots, 18);
        assert_eq!(restored.farm.inventory[2], 4);
        assert!(restored.villager.request.completed);
        assert!(restored.villager.dialogue_unlocked);
        assert!(!restored.villager.dialogue_open);
        assert!(matches!(
            restored.farm.plots[16].state,
            PlotState::Planted(_)
        ));
    }

    #[test]
    fn invalid_save_is_rejected() {
        let mut game = Game::new();
        game.coins = STARTING_COINS;
        let mut data = SaveData::capture(&game);
        data.version = 999;
        assert!(data.restore().is_err());

        let mut data = SaveData::capture(&game);
        data.hour = f32::NAN;
        assert!(data.restore().is_err());

        let mut data = SaveData::capture(&game);
        data.plots.pop();
        assert!(data.restore().is_err());
    }

    #[test]
    fn locked_plots_are_sanitized_on_load() {
        let mut game = Game::new();
        game.farm.plots[17].state = PlotState::Tilled;
        let data = SaveData::capture(&game);
        assert_eq!(data.unlocked_plots, STARTING_PLOTS);
        let restored = data.restore().unwrap();
        assert_eq!(restored.farm.plots[17].state, PlotState::Wild);
    }
}
