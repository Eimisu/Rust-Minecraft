mod mining;

use crate::effects::{EffectStack, TimedEffect};
use crate::hunger::{Difficulty, FULL_FOOD};
use crate::particles::{BreakParticle, BreakParticles};
use crate::player::{
    Movement, Player, TICK as STEP, allows_block_use, pick, pick_blaze, pick_spider, pick_with_bucket_sources, pick_with_water_sources, use_or_place_block,
};
use crate::world::{Block, ItemStack, World};
use macroquad::math::{IVec3, Vec2, Vec3};
use std::collections::VecDeque;
use std::time::Duration;

const MAX_FRAME: Duration = Duration::from_millis(250);
const MAX_PENDING_ACTIONS: usize = 8;
const SPRINT_FOV_BOOST: f32 = 0.15;
const ATTACK_SWING_TICKS: u8 = 6;
const EATING_TICKS: u8 = 32;
pub const REACH: f32 = 5.0;
pub const SURVIVAL_REACH: f32 = 4.5;
pub use crate::particles::MAX_BREAK_PARTICLES;

#[derive(Clone, Copy)]
pub struct SurvivalDamage {
    pub fall: bool,
    pub drowning: bool,
    pub natural_regeneration: bool,
    pub difficulty: Difficulty,
}

pub struct BlockAction {
    pub direction: Vec3,
    pub block: Block,
    pub remove: bool,
}

pub struct SurvivalInput<'a> {
    pub direction: Vec3,
    pub mine: bool,
    pub mine_pressed: bool,
    pub use_pressed: bool,
    pub use_held: bool,
    pub selected: usize,
    pub hand: &'a mut Option<ItemStack>,
}

#[derive(Clone, Copy)]
struct PendingUse {
    selected: usize,
    item: Block,
    direction: Vec3,
    sneak: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockBreak {
    pub point: IVec3,
    pub block: Block,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockPlacement {
    pub point: IVec3,
    pub block: Block,
}

#[derive(Default)]
pub struct Simulation {
    pub survival_damage: Option<SurvivalDamage>,
    pub animal_hand: Option<Block>,
    accumulated: Duration,
    previous_eye: Option<Vec3>,
    previous_posture: Option<Vec2>,
    previous_feet: Option<Vec3>,
    previous_stride: f32,
    stride: f32,
    previous_gait: f32,
    gait: f32,
    previous_sprint_fov: f32,
    sprint_fov: f32,
    jump_pressed: bool,
    toggle_flight: bool,
    actions: VecDeque<(BlockAction, bool)>,
    attack_swing_age: Option<u8>,
    attack_swing_previous: u8,
    attack_swing_current: u8,
    break_particles: BreakParticles,
    block_breaks: Vec<BlockBreak>,
    block_placements: Vec<BlockPlacement>,
    drink_sounds: Vec<u8>,
    creative_container_results: Vec<Block>,
    container_output: Option<ItemStack>,
    mining: Option<mining::Mining>,
    pending_mine: bool,
    pending_use: Option<PendingUse>,
    portal_entry: Option<IVec3>,
    break_delay: u8,
    eating: Option<(usize, Block, u8)>,
}

impl Simulation {
    pub fn advance(
        &mut self,
        world: &mut World,
        player: &mut Player,
        elapsed: Duration,
        movement: Movement,
        action: Option<BlockAction>,
        on_edit: impl FnMut([i32; 3], Block),
    ) -> usize {
        self.advance_frame(world, player, elapsed, movement, action, None, false, on_edit)
    }

    pub fn advance_survival(
        &mut self,
        world: &mut World,
        player: &mut Player,
        elapsed: Duration,
        movement: Movement,
        input: SurvivalInput<'_>,
        on_edit: impl FnMut([i32; 3], Block),
    ) -> usize {
        self.advance_frame(world, player, elapsed, movement, None, Some(input), false, on_edit)
    }

    pub fn advance_creative_drink(
        &mut self,
        world: &mut World,
        player: &mut Player,
        elapsed: Duration,
        movement: Movement,
        action: Option<BlockAction>,
        input: SurvivalInput<'_>,
        on_edit: impl FnMut([i32; 3], Block),
    ) -> usize {
        self.advance_frame(world, player, elapsed, movement, action, Some(input), true, on_edit)
    }

    #[allow(clippy::too_many_arguments)]
    fn advance_frame(
        &mut self,
        world: &mut World,
        player: &mut Player,
        elapsed: Duration,
        mut movement: Movement,
        action: Option<BlockAction>,
        mut survival: Option<SurvivalInput<'_>>,
        creative_drink: bool,
        mut on_edit: impl FnMut([i32; 3], Block),
    ) -> usize {
        self.accumulated += elapsed.min(MAX_FRAME);
        self.jump_pressed |= movement.jump_pressed;
        self.toggle_flight ^= movement.toggle_flight;
        if let Some(action) = action
            && self.actions.len() < MAX_PENDING_ACTIONS
        {
            self.actions.push_back((action, movement.descend_held));
        }

        if let Some(input) = &survival {
            if !input.use_held
                || input.mine
                || input.mine_pressed
                || self.eating.is_some_and(|(slot, item, _)| {
                    slot != input.selected || input.hand.is_none_or(|stack| stack.item != item)
                })
            {
                self.eating = None;
            }
            if !input.use_held && self.pending_use.is_some_and(|queued| queued.item.is_drink()) {
                self.pending_use = None;
            }
            self.pending_mine |= input.mine_pressed;
            if self.pending_mine || input.mine {
                self.pending_use = None;
            } else if input.use_pressed {
                self.pending_use = Some(PendingUse {
                    selected: input.selected,
                    item: input.hand.map_or(Block::Air, |stack| stack.item),
                    direction: input.direction,
                    sneak: movement.descend_held,
                });
            }
            if !input.mine {
                self.mining = None;
            }
        } else {
            self.mining = None;
            self.pending_mine = false;
            self.pending_use = None;
            self.eating = None;
        }

        let mut ticks = 0;
        while self.accumulated >= STEP {
            self.accumulated -= STEP;
            ticks += 1;
            let previous_eye = player.eye();
            self.previous_eye = Some(previous_eye);
            self.previous_posture = Some(Self::posture_weights(player));
            self.previous_feet = Some(player.feet);
            movement.jump_pressed = std::mem::take(&mut self.jump_pressed);
            movement.toggle_flight = std::mem::take(&mut self.toggle_flight);
            let previous_y = player.feet.y;
            if self.survival_damage.is_some() {
                player.flying = false;
                movement.toggle_flight = false;
            }
            let mut step = movement;
            if self.survival_damage.is_some() {
                step.sprint &= player.hunger.food > 6;
            }
            if self.eating.is_some() {
                step.sprint = false;
                step.forward *= 0.2;
                step.strafe *= 0.2;
            }
            let jumped = player.move_step(world, step);
            let fall = player.landing_distance(world, previous_y);
            if let Some(distance) = fall.filter(|&distance| distance > 0.5) {
                world.trample_farmland(player, distance, &mut on_edit);
            }
            if let Some(rules) = self.survival_damage {
                player.tick_survival_damage(world, fall.filter(|_| rules.fall), rules.drowning);
                if !player.dead() {
                    if jumped {
                        player.hunger.exhaust(if step.sprint && !player.crouching() { 0.2 } else { 0.05 });
                    }
                    let moved = player.eye() - previous_eye;
                    if world.submerged(player.eye()) {
                        player
                            .hunger
                            .exhaust((moved.length() * 100.).round() * 0.0001);
                    } else if step.sprint && !player.crouching() && player.grounded() {
                        player
                            .hunger
                            .exhaust((moved.with_y(0.).length() * 100.).round() * 0.001);
                    }
                    player.hunger.tick(
                        &mut player.vitals.health,
                        rules.natural_regeneration,
                        rules.difficulty,
                    );
                }
                if player.dead() {
                    self.actions.clear();
                    break;
                }
            }
            let distance = (player.eye() - previous_eye).with_y(0.0).length();
            if player.grounded() && !step.descend_held {
                let support = (player.feet - Vec3::Y * 0.01).floor().as_ivec3();
                if distance > 0. || matches!(world.get(support.to_array()), Block::RedstoneOre | Block::DeepslateRedstoneOre) {
                    self.activate_redstone_ore(world, support, &mut on_edit);
                }
            }
            self.previous_stride = self.stride;
            self.previous_gait = self.gait;
            self.stride += distance * 4.0;
            self.gait += ((distance * 4.0).min(1.0) - self.gait) * 0.4;
            // Java applies half of the remaining FOV change on each game tick.
            self.previous_sprint_fov = self.sprint_fov;
            let target_fov = if step.sprint && !player.flying && !player.crouching() {
                SPRINT_FOV_BOOST
            } else {
                0.0
            };
            self.sprint_fov += (target_fov - self.sprint_fov) * 0.5;
            self.break_particles.tick(world);

            player.effects.tick();
            if let Some(input) = &mut survival {
                if creative_drink {
                    let queued = self.pending_use.take();
                    if self.tick_drink(world, player, input, queued, true) {
                        self.actions.retain(|(action, _)| action.remove);
                    }
                    self.pending_mine = false;
                } else {
                    self.tick_survival(world, player, input, &mut on_edit);
                }
            }
            while let Some((action, sneak)) = self.actions.pop_front() {
                self.apply_action(world, player, action, sneak, None, &mut on_edit);
            }
            self.attack_swing_previous = self.attack_swing_current;
            self.attack_swing_current = self
                .attack_swing_age
                .filter(|&age| age <= ATTACK_SWING_TICKS)
                .unwrap_or(0);
            self.attack_swing_age = self
                .attack_swing_age
                .and_then(|age| (age <= ATTACK_SWING_TICKS).then_some(age + 1));
            world.tick_blocks(Some(player), &mut on_edit);
            if let Some(hand) = self.animal_hand {
                world.tick_cows(player.feet, hand);
            }
            world.tick_spiders(player, self.survival_damage.map(|rules| rules.difficulty));
            world.tick_blazes(player, self.survival_damage.map(|rules| rules.difficulty), &mut on_edit);
            world.tick_drops(player.feet);
            player.experience = player
                .experience
                .saturating_add(world.tick_experience(player.feet));
            world.tick_plates(player, &mut on_edit);
            for &impact in world.snowball_impacts() {
                self.break_particles.snowball_impact(world.seed(), impact);
            }
            if let Some(point) = player.tick_portal(world, self.survival_damage.is_some()) {
                self.portal_entry = Some(point);
                break;
            }
        }
        ticks
    }

    fn tick_survival(
        &mut self,
        world: &mut World,
        player: &mut Player,
        input: &mut SurvivalInput<'_>,
        on_edit: &mut impl FnMut([i32; 3], Block),
    ) {
        let use_item = self.pending_use.take();
        let cooling_down = self.break_delay != 0;
        self.break_delay = self.break_delay.saturating_sub(1);
        if self.tick_drink(world, player, input, use_item, false) {
            return;
        }
        let item = input.hand.map_or(Block::Air, |stack| stack.item);
        let food = item.food();
        let use_target = food.is_some()
            && input.use_held
            && pick(world, player.eye(), input.direction, SURVIVAL_REACH)
                .map(|hit| world.get(hit.block.to_array()))
                .is_some_and(|block| {
                    block.compost_level().is_some_and(|level| level != 7)
                        || matches!(block.item(), Block::RedstoneOre | Block::DeepslateRedstoneOre)
                });
        if input.use_held
            && !input.mine
            && !self.pending_mine
            && player.hunger.food < FULL_FOOD
            && (!use_target || use_item.is_some_and(|queued| queued.sneak))
            && let Some((nutrition, saturation)) = food
        {
            let previous = self.eating.map_or(0, |(_, _, ticks)| ticks);
            let ticks = previous + 1;
            // Java checks remaining use time before decrementing it.
            let crumbs = if ticks == EATING_TICKS {
                16
            } else if previous > 7 && previous % 4 == 0 {
                5
            } else {
                0
            };
            if crumbs > 0 {
                let right = input.direction.cross(Vec3::Y).normalize_or_zero();
                let up = right.cross(input.direction);
                self.break_particles.eat_food(
                    world.seed(),
                    player.eye() + input.direction * 0.68 + right * 0.23 - up * 0.26,
                    item,
                    crumbs,
                );
            }
            if ticks == EATING_TICKS {
                player.hunger.eat(nutrition, saturation);
                consume_one(input.hand);
                self.eating = None;
            } else {
                self.eating = Some((input.selected, item, ticks));
            }
            return;
        }
        self.eating = None;
        let attack_pressed = std::mem::take(&mut self.pending_mine);
        if attack_pressed || input.mine {
            self.swing();
            if let Some(blaze) = pick_blaze(world, player.eye(), input.direction) {
                self.mining = None;
                let tier = mining::pickaxe_tier(item);
                let damage = (tier + 1).saturating_add(player.effects.melee_bonus());
                if attack_pressed && world.hit_blaze(blaze, damage) && tier != 0 {
                    *input.hand = input.hand.and_then(ItemStack::wear).and_then(ItemStack::wear);
                }
                return;
            }
            if let Some(spider) = pick_spider(world, player.eye(), input.direction) {
                self.mining = None;
                if attack_pressed {
                    let tier = mining::pickaxe_tier(item);
                    let damage = (tier + 1).saturating_add(player.effects.melee_bonus());
                    if world.hit_spider(spider, damage) {
                        *input.hand = input.hand.and_then(|stack| {
                            if tier != 0 {
                                stack.wear().and_then(ItemStack::wear)
                            } else {
                                Some(stack)
                            }
                        });
                    }
                }
                return;
            }
            let Some(hit) = pick(world, player.eye(), input.direction, SURVIVAL_REACH) else {
                self.mining = None;
                return;
            };
            if !cooling_down && self.mining.is_none_or(|mining| !mining.targets(hit.block)) {
                self.activate_redstone_ore(world, hit.block, on_edit);
            }
            let mined = world.get(hit.block.to_array());
            if !cooling_down
                && mining::Mining::advance(
                    &mut self.mining,
                    hit.block,
                    mined,
                    item,
                    player.mining_speed(world),
                )
            {
                self.apply_action(
                    world,
                    player,
                    BlockAction {
                        direction: input.direction,
                        block: item,
                        remove: true,
                    },
                    false,
                    Some(input.hand),
                    on_edit,
                );
                if world.get(hit.block.to_array()) != mined {
                    player.hunger.exhaust(0.005);
                }
                self.break_delay = 5;
            }
        } else if let Some(queued) =
            use_item.filter(|queued| queued.selected == input.selected && queued.item == item)
        {
            self.apply_action(
                world,
                player,
                BlockAction {
                    direction: queued.direction,
                    block: item,
                    remove: false,
                },
                queued.sneak,
                Some(input.hand),
                on_edit,
            );
        }
    }

    fn tick_drink(
        &mut self,
        world: &World,
        player: &mut Player,
        input: &mut SurvivalInput<'_>,
        queued: Option<PendingUse>,
        creative: bool,
    ) -> bool {
        let Some(stack) = *input.hand else { return false };
        let drink = stack.item;
        if !input.use_held || input.mine || self.pending_mine || !drink.is_drink() {
            return false;
        }
        let previous = self.eating.filter(|&(slot, item, _)| {
            slot == input.selected && item == drink
        });
        if previous.is_none() {
            let Some(use_item) = queued.filter(|use_item| {
                use_item.selected == input.selected && use_item.item == drink
            }) else { return false };
            let reach = if creative { REACH } else { SURVIVAL_REACH };
            if !use_item.sneak && pick(world, player.eye(), use_item.direction, reach).is_some_and(|hit| {
                let block = world.get(hit.block.to_array());
                matches!(block.item(), Block::RedstoneOre | Block::DeepslateRedstoneOre)
                    || block.compost_level() == Some(8)
                    || cauldron_bottle_exchange(block, drink).is_some()
            }) {
                return false;
            }
        }

        let ticks = previous.map_or(1, |(_, _, ticks)| ticks + 1);
        if ticks == EATING_TICKS || (ticks >= 9 && (ticks - 1) % 4 == 0) {
            self.drink_sounds.push(ticks);
        }
        if ticks == EATING_TICKS {
            let container = match drink {
                Block::SwiftnessPotion => {
                    EffectStack::apply(&mut player.effects.speed, TimedEffect::new(3600, 0, false));
                    Block::GlassBottle
                }
                Block::SlownessPotion => {
                    EffectStack::apply(&mut player.effects.slowness, TimedEffect::new(1800, 0, false));
                    Block::GlassBottle
                }
                Block::StrengthPotion => {
                    EffectStack::apply(&mut player.effects.strength, TimedEffect::new(3600, 0, false));
                    Block::GlassBottle
                }
                Block::MilkBucket => {
                    player.effects = Default::default();
                    Block::EmptyBucket
                }
                _ => Block::GlassBottle,
            };
            if !creative {
                *input.hand = Some(ItemStack::new(container, 1));
            }
            self.eating = None;
        } else {
            self.eating = Some((input.selected, drink, ticks));
        }
        true
    }

    pub fn swing(&mut self) {
        if self
            .attack_swing_age
            .is_none_or(|age| age == 0 || age > ATTACK_SWING_TICKS / 2)
        {
            self.attack_swing_age = Some(0);
        }
    }

    fn activate_redstone_ore(
        &mut self,
        world: &mut World,
        point: IVec3,
        on_edit: &mut impl FnMut([i32; 3], Block),
    ) -> bool {
        let position = point.to_array();
        let block = world.get(position);
        match block {
            Block::RedstoneOre | Block::DeepslateRedstoneOre => {
                let lit = if block == Block::RedstoneOre { Block::LitRedstoneOre } else { Block::LitDeepslateRedstoneOre };
                if world
                    .edit_with_events(position, lit, on_edit)
                    .is_none()
                {
                    return false;
                }
            }
            Block::LitRedstoneOre | Block::LitDeepslateRedstoneOre => {}
            _ => return false,
        }
        self.break_particles.redstone_sparks(world, point);
        true
    }

    fn apply_action(
        &mut self,
        world: &mut World,
        player: &Player,
        action: BlockAction,
        sneak: bool,
        hand: Option<&mut Option<ItemStack>>,
        on_edit: &mut impl FnMut([i32; 3], Block),
    ) {
        let survival = hand.is_some();
        let reach = if survival { SURVIVAL_REACH } else { REACH };
        let use_target = allows_block_use(sneak, action.block);
        if !action.remove && action.block == Block::Snowball {
            if use_target
                && let Some(hit) = pick(world, player.eye(), action.direction, reach)
                && self.activate_redstone_ore(world, hit.block, on_edit)
            {
                return;
            }
            if world.throw_snowball(player.eye(), action.direction)
                && let Some(hand) = hand
            {
                consume_one(hand);
            }
            return;
        }
        if action.remove {
            self.swing();
        }
        let pick_target = match (action.remove, action.block) {
            (false, Block::EmptyBucket) => pick_with_bucket_sources,
            (false, Block::GlassBottle) => pick_with_water_sources,
            _ => pick,
        };
        let Some(hit) = pick_target(world, player.eye(), action.direction, reach) else {
            return;
        };
        let target = hit.block.to_array();
        if !action.remove
            && use_target
            && self.activate_redstone_ore(world, hit.block, on_edit)
            && (action.block == Block::Air || action.block.item_only())
        {
            return;
        }
        if !action.remove && use_target && world.get(target).compost_level().is_some() {
            if world.empty_composter(target, on_edit) {
                return;
            }
            if world.fill_composter(target, action.block, on_edit) {
                if let Some(hand) = hand {
                    consume_one(hand);
                }
                return;
            }
        }
        if !action.remove {
            let block = world.get(target);
            if use_target
                && let Some((next, result)) = cauldron_bottle_exchange(block, action.block)
            {
                if world.edit_with_events(target, next, on_edit).is_some() {
                    self.exchange_container(hand, result);
                }
                return;
            }
            if action.block == Block::GlassBottle && block.fluid_level() == Some(0) {
                self.exchange_container(hand, Block::WaterBottle);
                return;
            }
        }
        if !action.remove && action.block == Block::BoneMeal {
            if let Some((point, spreads)) = world.apply_bone_meal(target, on_edit) {
                self.break_particles
                    .growth(world.seed(), IVec3::from_array(point), spreads);
                if let Some(hand) = hand {
                    consume_one(hand);
                }
            }
            return;
        }
        if !action.remove && action.block == Block::FlintAndSteel {
            let axis = if action.direction.x.abs() > action.direction.z.abs() {
                IVec3::Z
            } else {
                IVec3::X
            };
            if let Some(point) = hit.neighbor
                && world.ignite(point, axis, on_edit)
            {
                self.swing();
                if let Some(hand) = hand {
                    *hand = hand.and_then(ItemStack::wear);
                }
            }
            return;
        }
        if !action.remove && action.block == Block::PoplarSlab {
            if let Some((point, block)) =
                crate::player::slab_placement(world, player, &hit, action.direction)
                && world
                    .edit_with_events(point.to_array(), block, on_edit)
                    .is_some()
                && let Some(hand) = hand
            {
                consume_one(hand);
            }
            return;
        }
        if !action.remove && action.block == Block::WoodenHoe {
            let [x, y, z] = target;
            if hit.neighbor != Some(hit.block - IVec3::Y)
                && matches!(world.get(target), Block::Grass | Block::Soil)
                && world.get([x, y + 1, z]) == Block::Air
                && world
                    .edit_with_events(target, Block::Farmland0, on_edit)
                    .is_some()
                && let Some(hand) = hand
            {
                *hand = hand.and_then(ItemStack::wear);
            }
            return;
        }
        if !action.remove && action.block == Block::WheatSeeds {
            let crop = (hit.block + IVec3::Y).to_array();
            if hit.neighbor == Some(hit.block + IVec3::Y)
                && world.get(target).farmland_moisture().is_some()
                && world.get(crop) == Block::Air
                && world
                    .edit_with_events(crop, Block::WheatCrop0, on_edit)
                    .is_some()
                && let Some(hand) = hand
            {
                consume_one(hand);
            }
            return;
        }
        if !action.remove && action.block == Block::NetherWart {
            let crop = (hit.block + IVec3::Y).to_array();
            if hit.neighbor == Some(hit.block + IVec3::Y)
                && world.get(target) == Block::SoulSand
                && world.get(crop) == Block::Air
                && world.edit_with_events(crop, Block::NetherWartCrop0, on_edit).is_some()
            {
                self.swing();
                if let Some(hand) = hand {
                    consume_one(hand);
                }
            }
            return;
        }
        if !action.remove
            && action.block == Block::EmptyBucket
            && let Some(bucket) = world.take_bucket_source(target, on_edit)
        {
            self.exchange_container(hand, bucket);
            return;
        }
        if !action.remove
            && action.block == Block::Water
            && world.get(target).leaf_item().is_some()
            && world.waterlog_block(target, on_edit)
        {
            if let Some(hand) = hand {
                *hand = Some(ItemStack::new(Block::EmptyBucket, 1));
            }
            return;
        }
        let edit = if action.remove {
            Some((hit.block, Block::Air))
        } else {
            use_or_place_block(world, player, &hit, action.block, sneak)
        };
        let Some((point, mut block)) = edit else {
            return;
        };
        if !action.remove
            && let Some(facing) = block.chest_facing()
        {
            block = world.chest_for_placement(point, point - hit.block, facing, sneak);
        }
        let position = point.to_array();
        let contents = action
            .remove
            .then(|| world.chest_stacks(position))
            .flatten();
        let hopper_contents = action
            .remove
            .then(|| world.hopper_stacks(position))
            .flatten();
        let ejector_contents = action
            .remove
            .then(|| world.ejector_slots(position))
            .flatten();
        let furnace_contents = if action.remove {
            world.furnace_at(position).map(|contents| contents.slots)
        } else {
            None
        };
        let brewing_contents = action.remove.then(|| world.brewing_stand_at(position).map(|stand| stand.slots)).flatten();
        let Some(previous) = world.edit_with_events(position, block, on_edit) else {
            return;
        };
        if previous.repeater_state().is_none()
            && let Some(state) = block.repeater_state()
        {
            world.repeater_placed(position, state);
        }
        if action.remove {
            if let Some(contents) = contents {
                world.spill_chest(position, contents.into_iter().flatten());
            }
            if let Some(contents) = hopper_contents {
                world.spill_chest(position, contents.into_iter().flatten());
            }
            if let Some(contents) = ejector_contents {
                world.spill_chest(position, contents.into_iter().flatten());
            }
            if let Some(contents) = furnace_contents {
                world.spill_chest(position, contents.into_iter().flatten());
            }
            if let Some(contents) = brewing_contents {
                world.spill_chest(position, contents.into_iter().flatten());
            }
            if survival && let Some(mut item) = mining::loot(previous, action.block) {
                let count = match previous {
                    Block::Gravel if world.gravel_drops_flint(position) => {
                        item = Block::Flint;
                        1
                    }
                    Block::DiamondOre | Block::DeepslateDiamondOre => {
                        world.diamond_ore_experience(position);
                        1
                    }
                    Block::RedstoneOre | Block::LitRedstoneOre | Block::DeepslateRedstoneOre | Block::LitDeepslateRedstoneOre => {
                        world.redstone_ore_yield(position)
                    }
                    Block::PoplarSlabDouble => 2,
                    _ => 1,
                };
                world.spill_chest(position, [ItemStack::new(item, count)]);
            }
            if survival && (previous.grass_plant() || previous.wheat_age().is_some()
                || previous.nether_wart_age().is_some())
            {
                world.drop_farm_loot(position, previous);
            }
            if survival && previous.leaf_item().is_some() && action.block != Block::Shears {
                world.drop_leaf_loot(position, previous);
            }
            if let Some(hand) = hand
                && let Some(stack) = *hand
                && stack.max_damage() > 0
                && mining::wears_tool(previous, stack.item)
            {
                *hand = stack.wear();
            }
            self.break_particles.spawn(world.seed(), point, previous);
            if self.block_breaks.len() < MAX_PENDING_ACTIONS {
                self.block_breaks.push(BlockBreak {
                    point,
                    block: previous,
                });
            }
        } else {
            self.swing();
            if point != hit.block
                && block != Block::Air
                && !matches!(action.block, Block::Water | Block::Lava | Block::EmptyBucket)
                && self.block_placements.len() < MAX_PENDING_ACTIONS
            {
                self.block_placements.push(BlockPlacement { point, block });
            }
            if let Some(hand) = hand {
                if matches!(action.block, Block::Water | Block::Lava)
                    && (point != hit.block || block.cauldron_level().is_some())
                {
                    *hand = Some(ItemStack::new(Block::EmptyBucket, 1));
                } else if point != hit.block {
                    consume_one(hand);
                }
            }
        }
    }

    pub fn eating_progress(&self) -> Option<f32> {
        self.eating
            .map(|(_, _, ticks)| f32::from(ticks) / f32::from(EATING_TICKS))
    }

    pub fn active_drink(&self) -> Option<Block> {
        self.eating.and_then(|(_, item, _)| item.is_drink().then_some(item))
    }

    pub fn drink_progress(&self, held: Block) -> Option<f32> {
        let (_, item, ticks) = self.eating?;
        (item == held && item.is_drink())
            .then(|| (f32::from(ticks) + self.tick_fraction()) / f32::from(EATING_TICKS))
    }

    pub fn take_drink_sounds(&mut self) -> impl Iterator<Item = u8> + '_ {
        self.drink_sounds.drain(..)
    }

    pub fn mining_progress(&self) -> f32 {
        self.mining.map_or(0., mining::Mining::progress)
    }

    fn exchange_container(&mut self, hand: Option<&mut Option<ItemStack>>, item: Block) {
        let Some(hand) = hand else {
            self.creative_container_results.push(item);
            return;
        };
        let result = ItemStack::new(item, 1);
        consume_one(hand);
        if hand.is_none() {
            *hand = Some(result);
        } else {
            self.container_output = Some(result);
        }
    }

    pub fn take_container_output(&mut self) -> Option<ItemStack> {
        self.container_output.take()
    }

    pub fn eye(&self, player: &Player) -> Vec3 {
        let current = player.eye();
        self.previous_eye.map_or(current, |previous| {
            previous.lerp(current, self.tick_fraction())
        })
    }

    pub fn avatar_feet(&self, player: &Player) -> Vec3 {
        self.previous_feet.map_or(player.feet, |previous| previous.lerp(player.feet, self.tick_fraction()))
    }

    fn posture_weights(player: &Player) -> Vec2 {
        Vec2::new(f32::from(player.crouching()), f32::from(player.prone()))
    }

    pub fn posture_blend(&self, player: &Player) -> Vec2 {
        let current = Self::posture_weights(player);
        self.previous_posture.unwrap_or(current).lerp(current, self.tick_fraction())
    }

    pub fn sprint_field_of_view(&self, base: f32) -> f32 {
        let boost = self.previous_sprint_fov
            + (self.sprint_fov - self.previous_sprint_fov) * self.tick_fraction();
        base * (1.0 + boost)
    }

    pub fn limb_swing(&self) -> f32 {
        let fraction = self.tick_fraction();
        let stride = self.previous_stride + (self.stride - self.previous_stride) * fraction;
        let gait = self.previous_gait + (self.gait - self.previous_gait) * fraction;
        (stride * 0.6662).cos() * gait * 1.4
    }

    pub fn attack_swing(&self) -> f32 {
        let previous = self.attack_swing_previous;
        let current = self.attack_swing_current;
        let distance = if current < previous {
            current + ATTACK_SWING_TICKS - previous
        } else {
            current - previous
        };
        (f32::from(previous) + f32::from(distance) * self.tick_fraction())
            / f32::from(ATTACK_SWING_TICKS)
    }

    pub fn break_particles(&self) -> impl ExactSizeIterator<Item = (Vec3, &BreakParticle)> {
        let fraction = self.tick_fraction();
        self.break_particles
            .live
            .iter()
            .map(move |particle| (particle.position(fraction), particle))
    }

    pub fn clear_break_particles(&mut self) {
        self.break_particles.live.clear();
    }

    pub fn take_block_breaks(&mut self) -> impl Iterator<Item = BlockBreak> + '_ {
        self.block_breaks.drain(..)
    }

    pub fn take_portal_entry(&mut self) -> Option<IVec3> {
        self.portal_entry.take()
    }

    pub fn take_block_placements(&mut self) -> impl Iterator<Item = BlockPlacement> + '_ {
        self.block_placements.drain(..)
    }

    pub fn take_creative_container_results(&mut self) -> impl Iterator<Item = Block> + '_ {
        self.creative_container_results.drain(..)
    }

    pub fn tick_fraction(&self) -> f32 {
        self.accumulated.as_secs_f32() / STEP.as_secs_f32()
    }

    pub fn reset(&mut self) {
        self.accumulated = Duration::ZERO;
        self.previous_eye = None;
        self.previous_posture = None;
        self.previous_feet = None;
        self.previous_stride = self.stride;
        self.previous_gait = 0.0;
        self.gait = 0.0;
        self.previous_sprint_fov = 0.0;
        self.sprint_fov = 0.0;
        self.jump_pressed = false;
        self.toggle_flight = false;
        self.actions.clear();
        self.block_breaks.clear();
        self.block_placements.clear();
        self.drink_sounds.clear();
        self.creative_container_results.clear();
        self.container_output = None;
        self.mining = None;
        self.pending_mine = false;
        self.pending_use = None;
        self.portal_entry = None;
        self.break_delay = 0;
        self.eating = None;
        self.attack_swing_age = None;
        self.attack_swing_previous = 0;
        self.attack_swing_current = 0;
    }
}

fn cauldron_bottle_exchange(cauldron: Block, held: Block) -> Option<(Block, Block)> {
    const LEVELS: [Block; 4] = [Block::Cauldron, Block::WaterCauldron1, Block::WaterCauldron2, Block::WaterCauldron3];
    let level = usize::from(cauldron.cauldron_level()?);
    match held {
        Block::GlassBottle if level > 0 => Some((LEVELS[level - 1], Block::WaterBottle)),
        Block::WaterBottle if level < 3 => Some((LEVELS[level + 1], Block::GlassBottle)),
        _ => None,
    }
}

fn consume_one(hand: &mut Option<ItemStack>) {
    *hand = hand.filter(|stack| stack.count > 1).map(|stack| ItemStack {
        count: stack.count - 1,
        ..stack
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn milk_waits_for_the_last_tick_and_clears_effects_in_both_modes() {
        use crate::effects::{EffectStack, TimedEffect};

        for creative in [false, true] {
            let mut world = World::generate(42);
            let mut player = Player::at_spawn(&world);
            EffectStack::apply(&mut player.effects.speed, TimedEffect::new(600, 0, false));
            EffectStack::apply(&mut player.effects.slowness, TimedEffect::new(600, 1, false));
            let mut simulation = Simulation::default();
            let mut hand = Some(ItemStack::new(Block::MilkBucket, 1));
            let mut tick = |sim: &mut Simulation, player: &mut Player, hand: &mut Option<ItemStack>, press, hold| {
                let input = SurvivalInput {
                    direction: Vec3::Y, mine: false, mine_pressed: false,
                    use_pressed: press, use_held: hold, selected: 0, hand,
                };
                if creative {
                    sim.advance_creative_drink(&mut world, player, STEP, Movement::default(), None, input, |_, _| {});
                } else {
                    sim.advance_survival(&mut world, player, STEP, Movement::default(), input, |_, _| {});
                }
            };
            for step in 0..31 {
                tick(&mut simulation, &mut player, &mut hand, step == 0, true);
            }
            assert_eq!(simulation.eating_progress(), Some(31. / 32.));
            assert!(!player.effects.is_empty());
            let milk = hand;

            tick(&mut simulation, &mut player, &mut hand, false, false);
            assert_eq!(simulation.eating_progress(), None);
            assert_eq!(hand, milk);
            assert!(!player.effects.is_empty());

            for step in 0..32 {
                tick(&mut simulation, &mut player, &mut hand, step == 0, true);
            }
            assert_eq!(simulation.eating_progress(), None);
            assert_eq!(hand.unwrap().item, if creative { Block::MilkBucket } else { Block::EmptyBucket });
            assert!(player.effects.is_empty());
            assert_eq!(player.hunger, Default::default());
        }
    }

    #[test]
    fn potion_finishes_at_full_hunger_and_keeps_unrelated_effects() {
        let mut world = World::generate(42);
        let mut player = Player::at_spawn(&world);
        EffectStack::apply(&mut player.effects.slowness, TimedEffect::new(600, 1, false));
        let mut simulation = Simulation::default();
        let potion = Some(ItemStack::new(Block::SwiftnessPotion, 1));
        let mut hand = potion;
        for step in 1..=32 {
            let input = SurvivalInput {
                direction: Vec3::Y,
                mine: false,
                mine_pressed: false,
                use_pressed: step == 1,
                use_held: true,
                selected: 0,
                hand: &mut hand,
            };
            simulation.advance_survival(&mut world, &mut player, STEP, Movement::default(), input, |_, _| {});
            if step < 32 {
                assert_eq!(hand, potion);
                assert!(player.effects.speed.is_none());
            }
        }
        assert_eq!(hand, Some(ItemStack::new(Block::GlassBottle, 1)));
        assert_eq!(player.effects.speed.unwrap().active.ticks, 3600);
        assert_eq!(player.effects.slowness.unwrap().active.ticks, 568);
        assert_eq!(player.hunger, Default::default());
        assert_eq!(simulation.take_drink_sounds().collect::<Vec<_>>(), [9, 13, 17, 21, 25, 29, 32]);
    }

    #[test]
    fn survival_short_press_reaches_the_next_game_tick() {
        let target = [79, 46, 79];
        let mut world = World::restore(
            42,
            [
                ([77, 44, 79], Block::Stone),
                ([78, 46, 79], Block::Air),
                ([79, 45, 79], Block::Stone),
                (target, Block::RedstoneDust),
            ],
        );
        let mut player = Player::from_pose(
            &world,
            crate::player::Pose {
                feet: [77.5, 45., 79.5],
                yaw: 0.,
                pitch: 0.,
                flying: true,
            },
        );
        let mut sim = Simulation::default();
        let mut hand = None;
        let mut advance = |world: &mut World, step, pressed| {
            sim.advance_survival(
                world,
                &mut player,
                step,
                Movement::default(),
                SurvivalInput {
                    direction: Vec3::new(1., -0.38, 0.).normalize(),
                    mine: pressed,
                    mine_pressed: pressed,
                    use_pressed: false,
                    use_held: false,
                    selected: 0,
                    hand: &mut hand,
                },
                |_, _| {},
            )
        };
        assert_eq!(advance(&mut world, STEP / 2, true), 0);
        assert_eq!(advance(&mut world, STEP / 2, false), 1);
        assert_eq!(world.get(target), Block::Air);
        assert_eq!(world.dropped_items()[0].stack.item, Block::RedstoneDust);
    }
    use crate::player::Pose;

    #[test]
    fn placing_a_repeater_with_live_input_powers_dust_on_the_first_tick() {
        let mut world = World::restore(
            42,
            [
                ([78, 49, 72], Block::RedstoneBlock),
                ([79, 48, 72], Block::Stone),
                ([80, 48, 72], Block::Stone),
                ([81, 48, 72], Block::Stone),
                ([80, 49, 72], Block::RedstoneDust),
                ([81, 49, 72], Block::RedstoneDust),
            ],
        );
        let mut player = Player::from_pose(
            &world,
            Pose {
                feet: [79.5, 49., 72.5],
                yaw: 0.,
                pitch: 0.,
                flying: true,
            },
        );
        Simulation::default().advance(
            &mut world,
            &mut player,
            STEP,
            Movement::default(),
            Some(BlockAction {
                direction: Vec3::NEG_Y,
                block: Block::RepeaterNorth1,
                remove: false,
            }),
            |_, _| {},
        );
        assert_eq!(world.get([79, 49, 72]), Block::RepeaterWest1On);
        assert_eq!(world.get([80, 49, 72]).wire_power(), Some(15));
        assert_eq!(world.get([81, 49, 72]).wire_power(), Some(14));
        assert!(world.repeater_ticks().next().is_none());
    }

    #[test]
    fn sprint_field_of_view_interpolates_at_the_fixed_tick_rate() {
        let mut world = World::generate(42);
        let mut player = Player::at_spawn(&world);
        let mut simulation = Simulation::default();
        let sprint = Movement {
            forward: 1.0,
            sprint: true,
            ..Default::default()
        };
        let mut advance = |simulation: &mut Simulation, ms, movement| {
            simulation.advance(
                &mut world,
                &mut player,
                Duration::from_millis(ms),
                movement,
                None,
                |_, _| {},
            );
            simulation.sprint_field_of_view(70.0)
        };
        assert_eq!(advance(&mut simulation, 50, sprint), 70.0);
        assert!((advance(&mut simulation, 25, sprint) - 72.625).abs() < 0.0001);
        assert!((advance(&mut simulation, 25, sprint) - 75.25).abs() < 0.0001);
        for _ in 0..4 {
            advance(&mut simulation, 250, sprint);
        }
        assert!((simulation.sprint_field_of_view(70.0) - 80.5).abs() < 0.0001);
        for _ in 0..4 {
            advance(&mut simulation, 250, Movement::default());
        }
        assert!((simulation.sprint_field_of_view(70.0) - 70.0).abs() < 0.0001);
    }

    fn replay(frame_ms: u64) -> (Pose, Vec<([i32; 3], Block)>) {
        let mut world = World::generate(42);
        let mut player = Player::from_pose(
            &world,
            Pose {
                feet: [77.5, 45.0, 79.5],
                yaw: 0.0,
                pitch: 0.0,
                flying: false,
            },
        );
        assert!(world.edit([80, 46, 79], Block::Stone));
        let mut sim = Simulation::default();
        let mut events = Vec::new();
        let mut ticks = 0;
        for time in (0..1000).step_by(frame_ms as usize) {
            let action = match time {
                0 | 500 | 550 => Some(BlockAction {
                    direction: Vec3::X,
                    block: Block::Glass,
                    remove: time != 0,
                }),
                _ => None,
            };
            ticks += sim.advance(
                &mut world,
                &mut player,
                Duration::from_millis(frame_ms),
                Movement {
                    forward: 1.0,
                    toggle_flight: time == 0,
                    ..Default::default()
                },
                action,
                |point, block| events.push((point, block)),
            );
        }
        assert_eq!(ticks, 20);
        assert!(player.flying && player.feet.x > 80.0);
        (player.pose(), events)
    }

    #[test]
    fn input_edges_and_cross_column_edits_match_at_different_frame_rates() {
        let slow = replay(50);
        assert_eq!(slow, replay(10));
        assert_eq!(
            slow.1,
            [
                ([79, 46, 79], Block::Glass),
                ([79, 46, 79], Block::Air),
                ([80, 46, 79], Block::Air),
            ]
        );
    }

    #[test]
    fn red_shrub_placement_and_support_loss_match_the_creative_fixture() {
        const GROUND: [i32; 3] = [79, 44, 79];
        const SHRUB: [i32; 3] = [79, 45, 79];
        let mut world = World::restore(
            42,
            [
                (GROUND, Block::Stone),
                (SHRUB, Block::Air),
                ([77, 44, 79], Block::Air),
                ([78, 44, 79], Block::Air),
            ],
        );
        let mut sim = Simulation::default();
        let mut act = |world: &mut World, feet, direction, remove| {
            let mut player = Player::from_pose(
                world,
                Pose {
                    feet,
                    yaw: 0.0,
                    pitch: 0.0,
                    flying: true,
                },
            );
            assert_eq!(player.pose().feet, feet);
            let mut edits = Vec::new();
            sim.advance(
                world,
                &mut player,
                STEP,
                Movement::default(),
                Some(BlockAction {
                    direction,
                    block: Block::RedShrub,
                    remove,
                }),
                |point, block| edits.push((point, block)),
            );
            edits
        };
        for (substrate, can_plant) in [
            (Block::Stone, false),
            (Block::Sand, false),
            (Block::Grass, true),
            (Block::Soil, true),
        ] {
            world.edit(GROUND, substrate);
            let edit = act(
                &mut world,
                [77.5, 45.0, 79.5],
                Vec3::new(2.0, -1.66, 0.0).normalize(),
                false,
            );
            if can_plant {
                assert_eq!(edit, [(SHRUB, Block::RedShrub)]);
                assert_eq!(
                    act(&mut world, [77.5, 43.0, 79.5], Vec3::X, true),
                    [(GROUND, Block::Air), (SHRUB, Block::Air)]
                );
            } else {
                assert!(
                    edit.is_empty(),
                    "unexpected placement on {substrate:?}: {edit:?}"
                );
            }
            assert_eq!(world.get(SHRUB), Block::Air);
        }
        let restored = World::restore(world.seed(), world.edits());
        assert_eq!(restored.get(GROUND), Block::Air);
        assert_eq!(restored.get(SHRUB), Block::Air);
    }

    #[test]
    fn shelf_mushroom_uses_clicked_wall_and_breaks_across_chunk_boundary() {
        let wall = [80, 46, 79];
        let shelf = [79, 46, 79];
        let mut world = World::restore(
            42,
            [
                (wall, Block::Glass),
                (shelf, Block::Air),
                ([81, 46, 79], Block::Air),
            ],
        );
        let mut player = Player::from_pose(
            &world,
            Pose {
                feet: [77.5, 45., 79.5],
                yaw: 0.,
                pitch: 0.,
                flying: true,
            },
        );
        let mut sim = Simulation::default();
        let mut edits = Vec::new();
        sim.advance(
            &mut world,
            &mut player,
            STEP,
            Movement::default(),
            Some(BlockAction {
                direction: Vec3::X,
                block: Block::ShelfMushroom,
                remove: false,
            }),
            |point, block| edits.push((point, block)),
        );
        assert_eq!(edits, [(shelf, Block::ShelfMushroomWest)]);
        player.feet = Vec3::new(82.5, 45., 79.5);
        sim.advance(
            &mut world,
            &mut player,
            STEP,
            Movement::default(),
            Some(BlockAction {
                direction: Vec3::NEG_X,
                block: Block::Air,
                remove: true,
            }),
            |point, block| edits.push((point, block)),
        );
        assert_eq!(edits[1..], [(wall, Block::Air), (shelf, Block::Air)]);
        assert_eq!(world.get(shelf), Block::Air);
    }

    #[test]
    fn pause_clears_pending_input_and_long_frame_has_a_tick_budget() {
        let mut world = World::generate(42);
        let mut player = Player::at_spawn(&world);
        let mut sim = Simulation::default();
        let start = sim.advance(
            &mut world,
            &mut player,
            Duration::from_millis(20),
            Movement {
                toggle_flight: true,
                ..Default::default()
            },
            None,
            |_, _| {},
        );
        assert_eq!(start, 0);
        sim.reset();
        let ticks = sim.advance(
            &mut world,
            &mut player,
            Duration::from_secs(10),
            Movement::default(),
            None,
            |_, _| {},
        );
        assert_eq!(ticks, 5);
        assert!(!player.flying);
    }

    #[test]
    fn placed_water_reaches_the_java_fixture_below_and_sideways() {
        let mut world = World::restore(
            42,
            (72..=80)
                .map(|x| ([x, 44, 79], Block::Stone))
                .chain([([79, 46, 79], Block::Stone)]),
        );
        let mut player = Player::from_pose(
            &world,
            Pose {
                feet: [77.5, 45.0, 79.5],
                yaw: 0.0,
                pitch: 0.0,
                flying: true,
            },
        );
        let mut simulation = Simulation::default();
        for tick in 0..120 {
            simulation.advance(
                &mut world,
                &mut player,
                STEP,
                Movement::default(),
                (tick == 0).then_some(BlockAction {
                    direction: Vec3::X,
                    block: Block::Water,
                    remove: false,
                }),
                |_, _| {},
            );
        }
        for (point, level) in [([78, 46, 79], 0), ([78, 45, 79], 8), ([77, 45, 79], 8)] {
            assert_eq!(world.get(point).water_level(), Some(level), "{point:?}");
        }
    }

    #[test]
    fn sand_exists_in_flight_before_it_lands_after_breaking_its_support() {
        let mut world = World::restore(
            42,
            [
                ([79, 46, 79], Block::Stone),
                ([78, 45, 79], Block::Stone),
                ([78, 44, 79], Block::Stone),
            ],
        );
        let mut player = Player::from_pose(
            &world,
            Pose {
                feet: [77.5, 45.0, 79.5],
                yaw: 0.0,
                pitch: 0.0,
                flying: true,
            },
        );
        let mut simulation = Simulation::default();
        let mut events = Vec::new();
        let mut seen_falling = false;
        for tick in 0..25 {
            let action = match tick {
                0 => Some(BlockAction {
                    direction: Vec3::X,
                    block: Block::Sand,
                    remove: false,
                }),
                1 => Some(BlockAction {
                    direction: Vec3::new(1.0, -2.0, 0.0).normalize(),
                    block: Block::Sand,
                    remove: true,
                }),
                _ => None,
            };
            simulation.advance(
                &mut world,
                &mut player,
                STEP,
                Movement::default(),
                action,
                |point, block| events.push((point, block)),
            );
            seen_falling |= !world.falling_sand().is_empty();
        }
        assert!(seen_falling);
        assert_eq!(
            events,
            [
                ([78, 46, 79], Block::Sand),
                ([78, 45, 79], Block::Air),
                ([78, 46, 79], Block::Air),
                ([78, 45, 79], Block::Sand),
            ]
        );
        assert_eq!(world.get([78, 44, 79]), Block::Stone);
        assert!(world.falling_sand().is_empty());
    }
}
