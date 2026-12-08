use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimedEffect {
    pub ticks: u32,
    pub amplifier: u8,
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden: bool,
}

fn is_false(value: &bool) -> bool { !*value }

impl TimedEffect {
    pub const INFINITE: u32 = u32::MAX;

    pub fn new(ticks: u32, amplifier: u8, hidden: bool) -> Self {
        Self { ticks, amplifier, hidden }
    }

    fn valid(self) -> bool {
        self.ticks == Self::INFINITE || self.ticks <= i32::MAX as u32
    }

    fn tick(&mut self) {
        if self.ticks != Self::INFINITE {
            self.ticks = self.ticks.saturating_sub(1);
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EffectStack {
    #[serde(flatten)]
    pub active: TimedEffect,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    covered: Vec<TimedEffect>,
}

impl EffectStack {
    pub fn apply(slot: &mut Option<Self>, incoming: TimedEffect) -> bool {
        let Some(stack) = slot else {
            *slot = Some(Self { active: incoming, covered: Vec::new() });
            return true;
        };
        let previous = stack.active;
        for index in 0..=stack.covered.len() {
            let current = if index == 0 { &mut stack.active } else { &mut stack.covered[index - 1] };
            if incoming.amplifier > current.amplifier {
                let lower = std::mem::replace(current, incoming);
                if lower.ticks > incoming.ticks {
                    stack.covered.insert(index, lower);
                }
                break;
            }
            // Java updates visibility even when the incoming effect only changes a covered layer.
            current.hidden = incoming.hidden;
            if incoming.ticks <= current.ticks {
                break;
            }
            if incoming.amplifier == current.amplifier {
                current.ticks = incoming.ticks;
                break;
            }
            if index == stack.covered.len() {
                stack.covered.push(incoming);
                break;
            }
        }
        previous != stack.active
    }

    fn valid(&self) -> bool {
        let mut previous = self.active.amplifier;
        self.active.ticks != 0 && self.active.valid() && self.covered.len() <= u8::MAX as usize
            && self.covered.iter().all(|effect| {
                let ordered = effect.amplifier < previous;
                previous = effect.amplifier;
                ordered && effect.valid()
            })
    }

    fn tick(&mut self) -> bool {
        self.active.tick();
        self.covered.iter_mut().for_each(TimedEffect::tick);
        if self.active.ticks == 0 && !self.covered.is_empty() {
            self.active = self.covered.remove(0);
        }
        self.active.ticks != 0
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatusEffects {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<EffectStack>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slowness: Option<EffectStack>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strength: Option<EffectStack>,
}

impl StatusEffects {
    fn stacks(&self) -> [Option<&EffectStack>; 3] {
        [self.speed.as_ref(), self.slowness.as_ref(), self.strength.as_ref()]
    }

    pub fn is_empty(&self) -> bool {
        self.stacks().into_iter().all(|effect| effect.is_none())
    }

    pub fn valid(&self) -> bool {
        self.stacks().into_iter().flatten().all(EffectStack::valid)
    }

    pub fn has_extended_flags(&self) -> bool {
        self.stacks().into_iter().flatten()
            .any(|effect| effect.active.hidden || effect.active.ticks == TimedEffect::INFINITE)
    }

    pub fn has_covered_effects(&self) -> bool {
        self.stacks().into_iter().flatten()
            .any(|effect| !effect.covered.is_empty())
    }

    pub(crate) fn movement_factor(&self) -> f32 {
        let levels = |effect: Option<&EffectStack>| effect.map_or(0., |effect| f32::from(effect.active.amplifier) + 1.);
        (1. + 0.2 * levels(self.speed.as_ref())) * (1. - 0.15 * levels(self.slowness.as_ref())).max(0.)
    }

    pub(crate) fn melee_bonus(&self) -> u8 {
        self.strength.as_ref().map_or(0, |effect| effect.active.amplifier.saturating_add(1).saturating_mul(3))
    }

    pub(crate) fn tick(&mut self) {
        for effect in [&mut self.speed, &mut self.slowness, &mut self.strength] {
            if effect.as_mut().is_some_and(|stack| !stack.tick()) {
                *effect = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covered_effects_count_down_and_restore_visibility() {
        let mut effects = StatusEffects::default();
        EffectStack::apply(&mut effects.speed, TimedEffect::new(100, 0, false));
        EffectStack::apply(&mut effects.speed, TimedEffect::new(20, 1, true));
        for _ in 0..19 {
            effects.tick();
        }
        assert_eq!(effects.speed.as_ref().unwrap().active, TimedEffect::new(1, 1, true));
        effects.tick();
        assert_eq!(effects.speed.unwrap().active, TimedEffect::new(80, 0, false));
    }

    #[test]
    fn queued_effects_restore_in_order_and_only_for_their_remaining_time() {
        let mut effects = StatusEffects::default();
        assert!(EffectStack::apply(&mut effects.speed, TimedEffect::new(20, 2, false)));
        assert!(EffectStack::apply(&mut effects.speed, TimedEffect::new(60, 1, true)));
        assert!(EffectStack::apply(&mut effects.speed, TimedEffect::new(100, 0, false)));
        for _ in 0..20 {
            effects.tick();
        }
        assert_eq!(effects.speed.as_ref().unwrap().active, TimedEffect::new(40, 1, false));
        for _ in 0..40 {
            effects.tick();
        }
        assert_eq!(effects.speed.unwrap().active, TimedEffect::new(40, 0, false));

        let mut effects = StatusEffects::default();
        EffectStack::apply(&mut effects.speed, TimedEffect::new(40, 0, false));
        EffectStack::apply(&mut effects.speed, TimedEffect::new(20, 1, false));
        EffectStack::apply(&mut effects.speed, TimedEffect::new(60, 1, true));
        for _ in 0..60 {
            effects.tick();
        }
        assert!(effects.is_empty());
    }
}
