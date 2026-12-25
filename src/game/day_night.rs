//! Continuous in-game clock and smooth ambient lighting.

use super::data::{HOURS_PER_SECOND, LIGHT_KEYS, NIGHT_GROWTH_MULTIPLIER, START_HOUR};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clock {
    pub day: u32,
    /// Hours since midnight in the range 0.0..24.0.
    pub hour: f32,
}

impl Clock {
    pub fn new() -> Self {
        Self {
            day: 1,
            hour: START_HOUR,
        }
    }

    /// Advances the clock by real-time delta. Returns the number of day rollovers.
    pub fn advance(&mut self, dt: f32) -> u32 {
        let mut rollovers = 0;
        self.hour += dt * HOURS_PER_SECOND;
        while self.hour >= 24.0 {
            self.hour -= 24.0;
            self.day = self.day.saturating_add(1);
            rollovers += 1;
        }
        rollovers
    }

    /// Interpolated ambient RGB multiplier with gentle ease-in/out at each key.
    pub fn ambient(&self) -> [f32; 3] {
        let hour = self.hour.clamp(0.0, 24.0);
        for pair in LIGHT_KEYS.windows(2) {
            let a = pair[0];
            let b = pair[1];
            if hour >= a.hour && hour <= b.hour {
                let span = (b.hour - a.hour).max(f32::EPSILON);
                let t = ((hour - a.hour) / span).clamp(0.0, 1.0);
                let eased = t * t * (3.0 - 2.0 * t);
                return [
                    a.rgb[0] + (b.rgb[0] - a.rgb[0]) * eased,
                    a.rgb[1] + (b.rgb[1] - a.rgb[1]) * eased,
                    a.rgb[2] + (b.rgb[2] - a.rgb[2]) * eased,
                ];
            }
        }
        LIGHT_KEYS[LIGHT_KEYS.len() - 1].rgb
    }

    /// 0.0 in full daylight, 1.0 at deep night. Used for lamps and growth.
    pub fn night_strength(&self) -> f32 {
        let ambient = self.ambient();
        let luminance = 0.299 * ambient[0] + 0.587 * ambient[1] + 0.114 * ambient[2];
        let day_luminance = 0.299 * 1.0 + 0.587 * 0.98 + 0.114 * 0.92;
        let night_luminance = 0.299 * 0.36 + 0.587 * 0.44 + 0.114 * 0.66;
        ((day_luminance - luminance) / (day_luminance - night_luminance)).clamp(0.0, 1.0)
    }

    /// Crops grow a little slower at night, easing in and out with the light.
    pub fn growth_factor(&self) -> f32 {
        1.0 - (1.0 - NIGHT_GROWTH_MULTIPLIER) * self.night_strength()
    }

    pub fn phase_name(&self) -> &'static str {
        match self.hour {
            h if !(5.0..8.0).contains(&h)
                && !(8.0..17.5).contains(&h)
                && !(17.5..21.0).contains(&h) =>
            {
                "Night"
            }
            h if h < 8.0 => "Dawn",
            h if h < 17.5 => "Day",
            _ => "Dusk",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_rolls_over_days() {
        let mut clock = Clock { day: 1, hour: 23.9 };
        let rollovers = clock.advance(3.0); // 0.6 in-game hours
        assert_eq!(rollovers, 1);
        assert_eq!(clock.day, 2);
        assert!((clock.hour - 0.5).abs() < 0.001);
    }

    #[test]
    fn ambient_is_continuous_across_the_day() {
        let mut previous = Clock { day: 1, hour: 0.0 }.ambient();
        for step in 1..=2400 {
            let hour = step as f32 / 100.0;
            let current = Clock { day: 1, hour }.ambient();
            for channel in 0..3 {
                assert!((current[channel] - previous[channel]).abs() < 0.02);
            }
            previous = current;
        }
    }

    #[test]
    fn night_slows_growth() {
        let day = Clock { day: 1, hour: 12.0 };
        let night = Clock { day: 1, hour: 23.0 };
        assert!((day.growth_factor() - 1.0).abs() < 0.001);
        assert!((night.growth_factor() - NIGHT_GROWTH_MULTIPLIER).abs() < 0.001);
        assert!(night.night_strength() > 0.95);
    }
}
