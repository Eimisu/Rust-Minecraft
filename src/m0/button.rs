use super::{Block, Movement, Player, Simulation, World};
use std::time::Duration;

const BUTTONS: [([i32; 3], [i32; 3], Block); 3] = [
    ([79, 49, 79], [79, 48, 79], Block::StoneButtonFloorNorthOn),
    ([79, 49, 83], [78, 49, 83], Block::OakButtonWallEastOn),
    ([79, 49, 87], [79, 50, 87], Block::StoneButtonCeilingNorthOn),
];

pub(super) fn replay(
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    start: usize,
    tick: usize,
) {
    if tick > start {
        simulation.advance(
            world,
            player,
            Duration::from_millis(50),
            Movement::default(),
            None,
            |_, _| {},
        );
    }
    match tick {
        0 => {
            for (button @ [x, y, z], support, state) in BUTTONS {
                world.edit(support, Block::Stone);
                world.edit([x + 1, y, z], Block::RedstoneLamp);
                world.edit(button, state);
            }
        }
        10 => {
            for (point, _, state) in BUTTONS {
                world.edit(point, state);
            }
        }
        13 => {
            world.edit(BUTTONS[2].1, Block::Air);
        }
        _ => {}
    }
    let mut row = String::new();
    for (point @ [x, y, z], _, _) in BUTTONS {
        let pressed = match world.get(point).button_state().map(|state| state.powered) {
            Some(true) => "true",
            Some(false) => "false",
            None => "air",
        };
        let lit = world.get([x + 1, y, z]) == Block::LitRedstoneLamp;
        use std::fmt::Write;
        let _ = write!(&mut row, " {pressed} {lit}");
    }
    eprintln!("M3_BUTTON {tick}{row}");
}
