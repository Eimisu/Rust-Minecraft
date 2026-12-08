use crate::save::{Hotbar, InventorySlot};
use macroquad::math::Vec3;
use rustcraft::{
    hunger::Difficulty,
    player::{Movement, Player},
    simulation::{Simulation, SurvivalDamage, SurvivalInput},
    world::{Block, World},
};
use std::time::Duration;

pub(super) fn end(case: &str) -> usize {
    match case {
        "exact" | "saturation" | "food" => 1,
        "fast" | "fast-resume" => 20,
        "fast-checkpoint" => 9,
        "slow" => 81,
        "disabled" | "starve_easy" | "starve_normal" | "starve_hard" | "floor_easy"
        | "floor_normal" | "floor_hard" => 80,
        "bread" | "apple" | "full" | "interrupted" | "switch" => 34,
        _ => 0,
    }
}

pub(super) fn tick(
    case: &str,
    tick: usize,
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    inventory: &mut Hotbar,
) {
    let difficulty = if case.ends_with("_easy") {
        Difficulty::Easy
    } else if case.ends_with("_hard") {
        Difficulty::Hard
    } else {
        Difficulty::Normal
    };
    simulation.survival_damage = Some(SurvivalDamage {
        fall: false,
        drowning: false,
        natural_regeneration: case != "disabled",
        difficulty,
    });
    let held = match case {
        "bread" | "apple" | "full" => tick <= 32,
        "interrupted" => tick <= 20,
        "switch" => tick <= 32,
        _ => false,
    };
    if case == "switch" && tick == 20 {
        inventory.selected = 1;
    }
    let slot = InventorySlot::Hotbar(inventory.selected);
    let mut hand = inventory.stack(slot);
    simulation.advance_survival(
        world,
        player,
        Duration::from_millis(50),
        Movement::default(),
        SurvivalInput {
            direction: Vec3::X,
            mine: false,
            mine_pressed: false,
            use_pressed: tick == 1 && held,
            use_held: held,
            selected: inventory.selected,
            hand: &mut hand,
        },
        |_, _| {},
    );
    inventory.replace(slot, hand);
    let state = player.hunger;
    let item = hand.map_or(Block::Air, |stack| stack.item);
    let count = hand.map_or(0, |stack| stack.count);
    eprintln!(
        "M3_HUNGER {case} {tick} {} {:.6} {:.6} {:.6} {} {item:?}:{count}",
        state.food, state.saturation, state.exhaustion, player.vitals.health, state.timer,
    );
}
