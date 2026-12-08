use crate::player::FULL_HEALTH;
use serde::{Deserialize, Serialize};

pub const FULL_FOOD: u8 = 20;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Difficulty {
    Easy,
    #[default]
    Normal,
    Hard,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hunger {
    pub food: u8,
    pub saturation: f32,
    pub exhaustion: f32,
    pub timer: u8,
}

impl Default for Hunger {
    fn default() -> Self {
        Self {
            food: FULL_FOOD,
            saturation: 5.,
            exhaustion: 0.,
            timer: 0,
        }
    }
}

impl Hunger {
    pub fn valid(self) -> bool {
        self.food <= FULL_FOOD
            && (0. ..=f32::from(self.food)).contains(&self.saturation)
            && (0. ..=40.).contains(&self.exhaustion)
            && self.timer < 80
    }

    pub(crate) fn eat(&mut self, nutrition: u8, saturation: f32) {
        self.food = (self.food + nutrition).min(FULL_FOOD);
        self.saturation = (self.saturation + saturation).min(f32::from(self.food));
    }

    pub(crate) fn exhaust(&mut self, amount: f32) {
        self.exhaustion = (self.exhaustion + amount).min(40.);
    }

    pub fn tick(&mut self, health: &mut f32, natural_regeneration: bool, difficulty: Difficulty) {
        if self.exhaustion > 4. {
            self.exhaustion -= 4.;
            if self.saturation > 0. {
                self.saturation = (self.saturation - 1.).max(0.);
            } else {
                self.food = self.food.saturating_sub(1);
            }
        }
        if natural_regeneration && *health < FULL_HEALTH && self.food >= 18 {
            self.timer += 1;
            let fast = self.food == FULL_FOOD && self.saturation > 0.;
            if self.timer >= if fast { 10 } else { 80 } {
                let cost = if fast { self.saturation.min(6.) } else { 6. };
                *health = (*health + cost / 6.).min(FULL_HEALTH);
                self.exhaust(cost);
                self.timer = 0;
            }
        } else if self.food == 0 {
            self.timer += 1;
            if self.timer >= 80 {
                let limit = match difficulty {
                    Difficulty::Easy => 10.,
                    Difficulty::Normal => 1.,
                    Difficulty::Hard => 0.,
                };
                if *health > limit {
                    *health = (*health - 1.).max(0.);
                }
                self.timer = 0;
            }
        } else {
            self.timer = 0;
        }
    }
}
