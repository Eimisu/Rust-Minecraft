use std::time::Duration;

use macroquad::math::{IVec3, Vec3};
use rustcraft::player::{Movement, Player};
use rustcraft::simulation::Simulation;
use rustcraft::world::{Block, FURNACE_FUEL, FURNACE_INPUT, FURNACE_OUTPUT, ItemStack, World};

use super::farming::step;
use crate::chest_menu::{ChestMenu, Slot};
use crate::save::{Hotbar, InventorySlot};

const TARGET: IVec3 = IVec3::new(2, -19, 0);
const FURNACES: [[i32; 3]; 2] = [[0, -22, 3], [2, -22, 3]];

pub(super) fn replay(
    phase: &str,
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    inventory: &mut Hotbar,
) {
    if matches!(phase, "axes" | "axes-reopen") {
        let original_pose = player.pose();
        let directions = [
            ("east", IVec3::X), ("west", IVec3::NEG_X),
            ("up", IVec3::Y), ("down", IVec3::NEG_Y),
            ("south", IVec3::Z), ("north", IVec3::NEG_Z),
        ];
        let center = TARGET.as_vec3() + Vec3::splat(0.5);
        let hand = InventorySlot::Hotbar(0);
        for (name, face) in directions {
            if phase == "axes" {
                let distance = match face {
                    IVec3::Y => 3.5,
                    IVec3::NEG_Y => 1.75,
                    _ => 2.25,
                };
                let camera = center + face.as_vec3() * distance;
                let feet = (camera - (player.eye() - player.feet)).to_array();
                *player = Player::from_pose(world, rustcraft::player::Pose { feet, ..original_pose });
                inventory.replace(hand, Some(ItemStack::new(Block::Deepslate, 2)));
                step(world, player, simulation, inventory, center, 0, false, true);
            }
            let block = world.get((TARGET + face).to_array());
            let count = inventory.stack(hand).map_or(0, |stack| stack.count);
            eprintln!("M3_DEEPSLATE_AXIS {name} {block:?} {count}");
        }
        *player = Player::from_pose(world, original_pose);
        return;
    }

    if phase != "resume" {
        for (point, kind) in FURNACES.into_iter().zip([Block::Furnace, Block::BlastFurnace]) {
            world.edit(point, kind);
            world.set_furnace_slot(point, FURNACE_INPUT, Some(ItemStack::new(Block::CobbledDeepslate, 10)));
            world.set_furnace_slot(point, FURNACE_FUEL, Some(ItemStack::new(Block::Charcoal, 2)));
        }
    }
    let start = if phase == "resume" { 1999 } else { 0 };
    let end = if phase == "checkpoint" { 1999 } else { 2000 };
    for tick in start + 1..=end {
        simulation.advance(
            world, player, Duration::from_millis(50), Movement::default(), None, |_, _| {},
        );
        if matches!(tick, 199 | 200 | 1999 | 2000) {
            for (lane, point) in FURNACES.into_iter().enumerate() {
                let Some(furnace) = world.furnace_at(point) else { return };
                let slots = furnace.slots;
                let output = slots[FURNACE_OUTPUT].map_or((Block::Air, 0), |stack| (stack.item, stack.count));
                let input = slots[FURNACE_INPUT].map_or(0, |stack| stack.count);
                let fuel = slots[FURNACE_FUEL].map_or(0, |stack| stack.count);
                eprintln!("M3_DEEPSLATE_COOK {tick} {lane} {:?} {} {input} {fuel}", output.0, output.1);
            }
        }
    }
    if phase == "checkpoint" {
        return;
    }
    let point = FURNACES[0];
    let Some(menu) = ChestMenu::new(world, point) else { return };
    let experience = |world: &World| world.experience_orbs().iter().map(|orb| orb.points).sum::<u32>();
    for (take, right) in [(1, true), (2, false)] {
        let before = experience(world);
        menu.click(world, inventory, Slot::Chest(FURNACE_OUTPUT), right);
        world.release_furnace_experience(point, IVec3::from_array(point).as_vec3() + Vec3::splat(0.5));
        let (item, count) = inventory.carried.map_or((Block::Air, 0), |stack| (stack.item, stack.count));
        if let Some(stack) = inventory.carried.take() {
            inventory.carried = inventory.insert(stack);
        }
        eprintln!("M3_DEEPSLATE_TAKE {take} {item:?} {count} {}", experience(world) - before);
    }
}
