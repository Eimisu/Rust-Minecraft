use crate::save::{Hotbar, InventorySlot};
use macroquad::math::Vec3;
use rustcraft::{
    player::{Movement, Player},
    simulation::{Simulation, SurvivalInput},
    world::World,
};
use std::time::Duration;

pub(super) fn length(case: &str) -> usize {
    match case {
        "dirt" | "sand" | "glass" => 24,
        "grass" => 28,
        "log" => 67,
        "stone" => 155,
        "loop" => 52,
        "reject" | "bucket" | "snowball" | "lever" => 8,
        _ => 0,
    }
}

pub(super) fn replay(
    case: &str,
    tick: usize,
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    inventory: &mut Hotbar,
) {
    let (mine, use_pressed, forward) = match case {
        "loop" => (
            tick <= 7 || (9..=24).contains(&tick),
            matches!(tick, 46 | 49),
            (25..=42).contains(&tick),
        ),
        "reject" | "snowball" | "lever" => (false, tick == 1, false),
        "bucket" => (false, matches!(tick, 1 | 3), false),
        _ => (true, false, false),
    };
    let slot = InventorySlot::Hotbar(inventory.selected);
    let mut hand = inventory.stack(slot);
    simulation.advance_survival(
        world,
        player,
        Duration::from_millis(50),
        Movement {
            forward: f32::from(forward),
            ..Default::default()
        },
        SurvivalInput {
            direction: Vec3::X,
            mine,
            mine_pressed: false,
            use_pressed,
            use_held: use_pressed,
            selected: inventory.selected,
            hand: &mut hand,
        },
        |point, block| eprintln!("M3_MINING_EDIT {tick} {point:?} {block:?}"),
    );
    inventory.replace(slot, hand);
    if let Some(output) = simulation.take_container_output() {
        inventory.insert(output);
    }
    if case == "loop" {
        world.collect_drops(player.feet, |stack| inventory.insert(stack));
    }
    let drops: Vec<_> = world
        .dropped_items()
        .iter()
        .map(|drop| drop.stack)
        .collect();
    eprintln!(
        "M3_MINING_STATE {tick} {:.9} {:.4} {:?} {:?} {}",
        simulation.mining_progress(),
        player.feet.x,
        inventory.stack(slot),
        drops,
        world.snowballs().len(),
    );
}
