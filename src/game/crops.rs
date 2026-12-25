use serde::{Deserialize, Serialize};

use super::data::{CropDef, CROPS};

#[repr(usize)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CropKind {
    Carrot = 0,
    Tomato = 1,
    Pumpkin = 2,
}

impl CropKind {
    pub const ALL: [CropKind; 3] = [CropKind::Carrot, CropKind::Tomato, CropKind::Pumpkin];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn def(self) -> &'static CropDef {
        &CROPS[self.index()]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GrowthStage {
    Seedling = 0,
    Sprout = 1,
    Budding = 2,
    Ripe = 3,
}

impl GrowthStage {
    pub fn for_crop(ratio: f32) -> Self {
        if ratio >= 1.0 {
            Self::Ripe
        } else if ratio >= 0.65 {
            Self::Budding
        } else if ratio >= 0.3 {
            Self::Sprout
        } else {
            Self::Seedling
        }
    }

    pub fn frame(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crop {
    pub kind: CropKind,
    /// In-game hours accumulated while watered.
    pub growth_hours: f32,
    pub watered: bool,
}

impl Crop {
    pub fn new(kind: CropKind) -> Self {
        Self {
            kind,
            growth_hours: 0.0,
            watered: false,
        }
    }

    /// Advances growth. The caller supplies in-game hours and the ambient rate.
    pub fn grow(&mut self, in_game_hours: f32, light_factor: f32) {
        if self.watered {
            let cap = self.kind.def().grow_hours;
            self.growth_hours = (self.growth_hours + in_game_hours * light_factor).min(cap);
        }
    }

    pub fn ratio(&self) -> f32 {
        (self.growth_hours / self.kind.def().grow_hours).clamp(0.0, 1.0)
    }

    pub fn stage(&self) -> GrowthStage {
        GrowthStage::for_crop(self.ratio())
    }

    pub fn is_ripe(&self) -> bool {
        self.ratio() >= 1.0
    }
}
