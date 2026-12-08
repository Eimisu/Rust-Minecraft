use super::farming::step;
use crate::chest_menu::{ChestMenu, Slot};
use crate::save::{Hotbar, InventorySlot};
use macroquad::math::Vec3;
use rustcraft::{
    player::Player,
    simulation::Simulation,
    world::{Block, FURNACE_OUTPUT, World},
};

const FURNACES: [[i32; 3]; 2] = [[81, 46, 75], [81, 46, 82]];

pub(super) fn replay(
    case: &str,
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    inventory: &mut Hotbar,
) {
    let phases = match case {
        "full" => 0..2,
        "checkpoint" => 0..1,
        "resume" => 1..2,
        _ => return,
    };
    for phase in phases {
        let point = FURNACES[phase];
        let Some(menu) = ChestMenu::new(world, point) else {
            return;
        };
        let hand = InventorySlot::Hotbar(0);
        let aim = player.eye() + Vec3::X;
        step(world, player, simulation, inventory, aim, 0, false, true);
        menu.quick_move(world, inventory, Slot::Chest(FURNACE_OUTPUT));
        let before = world.experience_orbs().len();
        world.release_furnace_experience(point, Vec3::from_array(point.map(|v| v as f32 + 0.5)));
        let points: u32 = world.experience_orbs()[before..]
            .iter()
            .map(|orb| orb.points)
            .sum();
        let remaining = inventory
            .stack(hand)
            .filter(|stack| stack.item == Block::Snowball)
            .map_or(0, |stack| stack.count);
        eprintln!("M3_RANDOM_ACTION phase={phase} xp={points} snowballs_left={remaining}");

        if phase == 0 {
            for _ in 0..12 {
                step(world, player, simulation, inventory, aim, 0, false, false);
            }
        }
    }
}
