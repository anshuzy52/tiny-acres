//! Villager request and dialogue state.

use super::data::{REQUEST_AMOUNT, REQUEST_CROP, REQUEST_REWARD_COINS};
use super::farm::Farm;

pub const PENDING_DIALOGUE: [&str; 2] = [
    "Oh, hello! I'm Maple.\nI keep the village soup pot\nbubbling.",
    "Bring me 3 carrots and I'll\ntrade you a little pouch of\ncoins.",
];

pub const UNLOCKED_DIALOGUE: [&str; 3] = [
    "You did it! These carrots\nare the brightest I've seen\nall year.",
    "The soup will be legendary.\nMostly carrot, with a pinch\nof gossip.",
    "Thank you, friend. Keep\ngrowing, and I'll keep the\npot warm.",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub completed: bool,
}

impl Request {
    pub fn new() -> Self {
        Self { completed: false }
    }

    /// Number of requested crops currently in the basket, capped at the goal.
    pub fn progress(&self, inventory: &[u32; 3]) -> u32 {
        if self.completed {
            REQUEST_AMOUNT
        } else {
            inventory[REQUEST_CROP.index()].min(REQUEST_AMOUNT)
        }
    }

    pub fn ready(&self, inventory: &[u32; 3]) -> bool {
        !self.completed && inventory[REQUEST_CROP.index()] >= REQUEST_AMOUNT
    }

    /// Takes the crops and awards coins. Returns false when not enough crops exist.
    pub fn fulfill(&mut self, farm: &mut Farm, coins: &mut u32) -> bool {
        if self.completed || !farm.consume(REQUEST_CROP, REQUEST_AMOUNT) {
            return false;
        }
        self.completed = true;
        *coins = coins.saturating_add(REQUEST_REWARD_COINS);
        true
    }
}

impl Default for Request {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Debug)]
pub struct Villager {
    pub request: Request,
    /// Becomes true after the request is fulfilled and unlocks Maple's story lines.
    pub dialogue_unlocked: bool,
    pub dialogue_open: bool,
    pub dialogue_line: usize,
}

impl Villager {
    pub fn new() -> Self {
        Self {
            request: Request::new(),
            dialogue_unlocked: false,
            dialogue_open: false,
            dialogue_line: 0,
        }
    }

    pub fn lines(&self) -> &'static [&'static str] {
        if self.dialogue_unlocked {
            &UNLOCKED_DIALOGUE
        } else {
            &PENDING_DIALOGUE
        }
    }

    pub fn current_line(&self) -> &'static str {
        let lines = self.lines();
        lines[self.dialogue_line.min(lines.len().saturating_sub(1))]
    }

    pub fn is_last_line(&self) -> bool {
        self.dialogue_line + 1 >= self.lines().len()
    }

    pub fn open_dialogue(&mut self) {
        self.dialogue_line = 0;
        self.dialogue_open = true;
    }

    pub fn close_dialogue(&mut self) {
        self.dialogue_open = false;
    }

    /// Advances to the next line, or closes the dialogue after the last line.
    pub fn advance_dialogue(&mut self) {
        if self.is_last_line() {
            self.close_dialogue();
        } else {
            self.dialogue_line += 1;
        }
    }

    /// Completes the request if possible, then opens the newly unlocked dialogue.
    pub fn fulfill_request(&mut self, farm: &mut Farm, coins: &mut u32) -> bool {
        if !self.request.fulfill(farm, coins) {
            return false;
        }
        self.dialogue_unlocked = true;
        self.open_dialogue();
        true
    }
}

impl Default for Villager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::crops::CropKind;
    use crate::game::data::STARTING_COINS;

    #[test]
    fn request_needs_three_carrots() {
        let mut villager = Villager::new();
        let mut farm = Farm::new();
        let mut coins = STARTING_COINS;

        farm.inventory[CropKind::Carrot.index()] = 2;
        assert!(!villager.request.ready(&farm.inventory));
        assert!(!villager.fulfill_request(&mut farm, &mut coins));
        assert!(!villager.dialogue_unlocked);

        farm.inventory[CropKind::Carrot.index()] = 5;
        assert!(villager.request.ready(&farm.inventory));
        assert!(villager.fulfill_request(&mut farm, &mut coins));
        assert_eq!(farm.inventory[CropKind::Carrot.index()], 2);
        assert_eq!(coins, STARTING_COINS + REQUEST_REWARD_COINS);
        assert!(villager.request.completed);
        assert!(villager.dialogue_unlocked);
        assert!(villager.dialogue_open);
    }

    #[test]
    fn dialogue_unlocks_only_after_request_completion() {
        let mut villager = Villager::new();
        assert_eq!(villager.current_line(), PENDING_DIALOGUE[0]);
        villager.open_dialogue();
        assert!(villager.dialogue_open);
        villager.advance_dialogue();
        assert_eq!(villager.current_line(), PENDING_DIALOGUE[1]);
        villager.advance_dialogue();
        assert!(!villager.dialogue_open);
        assert!(!villager.dialogue_unlocked);

        villager.dialogue_unlocked = true;
        villager.open_dialogue();
        assert_eq!(villager.current_line(), UNLOCKED_DIALOGUE[0]);
        villager.advance_dialogue();
        villager.advance_dialogue();
        assert!(villager.is_last_line());
        villager.advance_dialogue();
        assert!(!villager.dialogue_open);
    }
}
