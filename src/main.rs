#[cfg(target_os = "macos")]
mod audio;
mod chest_menu;
mod commands;
mod item_catalog;
mod item_icons;
mod keyboard;
mod m0;
mod options;
mod render;
mod save;
mod textures;
mod ui;
mod ui_font;

use chest_menu::{ChestMenu, close_chest};
use macroquad::input::utils::{register_input_subscriber, repeat_all_miniquad_input};
use macroquad::miniquad::{EventHandler, KeyMods, window::order_quit};
use macroquad::prelude::*;
use macroquad::window::get_internal_gl;
use options::{Binding, Control, Input, Options};
use render::{HORIZON, Renderer, ZENITH, highlight};
use rustcraft::player::{Movement, Player, allows_block_use, camera_distance, pick, pick_cow};
use rustcraft::simulation::{
    BlockAction, REACH, SURVIVAL_REACH, Simulation, SurvivalDamage, SurvivalInput,
};
use rustcraft::world::{
    Block, CHUNK, ChunkStream, DIAMOND_GENERATOR_VERSION, Dimension,
    NETHER_GARDEN_GENERATOR_VERSION, World,
};
use save::{Hotbar, InventorySlot, SaveSlot, Snapshot};
use std::time::Duration;
use ui::{MenuAction, Screen, Ui};

const GAME_NAME: &str = "Minecraft";
const SEED: u64 = 2_603_152;
const EXIT_SAVE_FAILED: &str = "存档失败，请再次保存";
const SAVE_TO_TITLE: &str = "save_to_title";

#[derive(Default)]
struct InputEvents {
    focus_lost: bool,
    modifiers: KeyMods,
    log_modifiers: bool,
    escape_pressed: bool,
    escape_released: bool,
}

impl EventHandler for InputEvents {
    fn update(&mut self) {}

    fn draw(&mut self) {}

    fn window_minimized_event(&mut self) {
        self.focus_lost = true;
        self.modifiers = KeyMods::default();
    }

    fn key_down_event(&mut self, key: KeyCode, native: KeyMods, repeat: bool) {
        self.escape_pressed |= key == KeyCode::Escape && !repeat;
        self.modifiers = keyboard::modifiers(native);
        if self.log_modifiers && !repeat && (native.ctrl || native.alt || native.logo) {
            eprintln!(
                "modifiers native_ctrl={} native_option={} native_command={} ctrl={} win={} alt={}",
                native.ctrl,
                native.alt,
                native.logo,
                self.modifiers.ctrl,
                self.modifiers.logo,
                self.modifiers.alt
            );
        }
    }

    fn key_up_event(&mut self, key: KeyCode, native: KeyMods) {
        self.escape_released |= key == KeyCode::Escape;
        self.modifiers = keyboard::modifiers(native);
    }
}

#[derive(Default)]
struct MouseLook {
    previous: Option<(Vec2, f32)>,
}

impl MouseLook {
    fn capture(&mut self, position: Vec2, dpi: f32) {
        // Keep the capture-frame reference even when entering from a menu.
        // Relative events can arrive before the next iteration of the game loop.
        self.previous = Some((position, dpi));
    }

    fn sample(&mut self, position: Vec2, dpi: f32) -> Vec2 {
        // Macroquad accumulates relative motion into its pixel position while captured.
        // Comparing positions normalized to the window would turn a resize into motion.
        self.previous
            .replace((position, dpi))
            .filter(|(_, previous_dpi)| *previous_dpi == dpi)
            .map_or(Vec2::ZERO, |(previous, _)| position - previous)
    }

    fn reset(&mut self) {
        self.previous = None;
    }
}

fn capture_look(mouse: &mut MouseLook) {
    let (x, y) = mouse_position();
    mouse.capture(vec2(x, y), screen_dpi_scale());
    set_cursor_grab(true);
}

#[cfg(test)]
mod mouse_look_tests {
    use super::*;

    #[test]
    fn a_stationary_cursor_does_not_turn_the_camera_after_a_resize() {
        let position = vec2(328.5, 590.5);
        let before = vec2(1140.0, 720.0);
        let after = vec2(1470.0, 812.0);
        // A previously normalized sample would create motion when scaled to the new viewport.
        let stale_delta = position - position / before * after;
        assert!(stale_delta.x.abs() > 20. && stale_delta.y.abs() > 20.);

        let mut mouse = MouseLook::default();
        mouse.sample(position, 1.);
        assert_eq!(mouse.sample(position, 1.), Vec2::ZERO);
        let motion = vec2(32., -24.);
        assert_eq!(mouse.sample(position + motion, 1.), motion);
    }

    #[test]
    fn recapture_and_dpi_changes_discard_stale_mouse_positions() {
        let mut mouse = MouseLook::default();
        let position = vec2(300., 200.);
        assert_eq!(mouse.sample(position, 1.), Vec2::ZERO);
        assert_eq!(mouse.sample(position / 2., 2.), Vec2::ZERO);
        assert_eq!(mouse.sample(position / 2. + vec2(2., 3.), 2.), vec2(2., 3.));

        mouse.reset();
        assert_eq!(mouse.sample(vec2(30., 50.), 2.), Vec2::ZERO);
        assert_eq!(mouse.sample(vec2(40., 35.), 2.), vec2(10., -15.));
    }

    #[test]
    fn the_first_captured_frame_includes_both_axes() {
        let mut mouse = MouseLook::default();
        mouse.sample(vec2(115., 201.), 1.);
        mouse.reset();
        mouse.capture(vec2(570., 360.), 1.);
        assert_eq!(mouse.sample(vec2(602., 336.), 1.), vec2(32., -24.));
        assert_eq!(mouse.sample(vec2(602., 336.), 1.), Vec2::ZERO);
    }
}

fn window() -> macroquad::conf::Conf {
    let title = if std::env::var_os("RUSTCRAFT_M0_OUTPUT").is_some() {
        format!("{GAME_NAME} · Benchmark")
    } else {
        GAME_NAME.to_owned()
    };
    macroquad::conf::Conf {
        miniquad_conf: Conf {
            window_title: title,
            window_width: 1140,
            window_height: 720,
            window_resizable: true,
            high_dpi: false,
            sample_count: 1,
            ..Default::default()
        },
        draw_call_vertex_capacity: 12_000,
        draw_call_index_capacity: 18_000,
        ..Default::default()
    }
}

#[macroquad::main(window)]
async fn main() {
    prevent_quit();
    let mut ui = match Ui::new() {
        Ok(ui) => ui,
        Err(error) => {
            eprintln!("startup_failed interface: {error}");
            ui::startup_error("Could not load the interface font.").await;
            order_quit();
            return;
        }
    };
    let mut renderer = match Renderer::new() {
        Ok(renderer) => renderer,
        Err(error) => {
            eprintln!("startup_failed terrain: {error}");
            ui::startup_error("Could not load terrain graphics.").await;
            order_quit();
            return;
        }
    };
    let input_subscriber = register_input_subscriber();
    let load_start = std::time::Instant::now();
    let (mut slot, loaded, initial_message) = match save::path().and_then(SaveSlot::open) {
        Ok(slot) => match slot.load() {
            Ok(loaded) => {
                let message = loaded
                    .as_ref()
                    .filter(|data| data.recovered)
                    .map(|_| "已从备份恢复");
                (Some(slot), loaded, message)
            }
            Err(error) => {
                eprintln!("save_load_failed: {error}");
                (None, None, Some("存档读取失败，原始文件已保留"))
            }
        },
        Err(error) => {
            eprintln!("save_open_failed: {error}");
            (None, None, Some("存档目录不可用"))
        }
    };
    let mut existing = loaded.is_some();
    eprintln!(
        "world_loaded existing={existing} recovered={}",
        loaded.as_ref().is_some_and(|data| data.recovered)
    );
    let (mut world, mut idle_world, mut player, mut inventory) = if let Some(data) = loaded {
        (data.world, data.idle, data.player, data.hotbar)
    } else {
        let world = World::generate_version(SEED, DIAMOND_GENERATOR_VERSION);
        let player = Player::at_spawn(&world);
        (world, None, player, Hotbar::default())
    };
    eprintln!(
        "world_ready duration_us={}",
        load_start.elapsed().as_micros()
    );
    let data_radius = renderer.data_radius();
    let mut chunk_stream = ChunkStream::new(data_radius, data_radius + CHUNK as f32);
    let log_stream = m0::logging();
    let mut run = m0::Run::from_env();
    #[cfg(target_os = "macos")]
    let mut break_audio = if run.as_ref().is_none_or(m0::Run::plays_break_sounds) {
        audio::BreakAudio::load(log_stream)
    } else {
        None
    };
    let mut simulation = Simulation::default();
    let mut screen = run.as_ref().map_or(Screen::Title, m0::Run::initial_screen);
    if run.as_ref().is_some_and(m0::Run::opens_catalog) {
        ui.show_catalog_search();
    }
    let settings_path = slot.as_ref().map(|slot| Options::path(slot.path()));
    let mut options = if run.as_ref().is_some_and(|run| !run.uses_saved_options()) {
        let mut options = Options::default();
        options.fov = 58.;
        options.gui_scale = 2;
        options
    } else {
        settings_path
            .as_deref()
            .map_or_else(Options::default, Options::load)
    };
    let mut saved_options = options.clone();
    let mut new_world_survival = true;
    if options.fullscreen {
        set_fullscreen(true);
    }
    let mut options_origin = Screen::Title;
    let mut console = commands::Console::default();
    let mut selection_name_until = 0.;
    let mut chest_menu = None;
    let mut crafting_table = None;
    let mut perspective = run.as_ref().map_or(0, m0::Run::perspective);
    let mut show_hud = true;
    let mut death_handled = player.dead();
    let mut last_jump = None;
    let mut last_forward = None;
    let mut sprinting = false;
    let mut sneak_toggled = false;
    let mut scroll_remainder: f32 = 0.;
    let mut movement_log = false;
    let mut mouse_look = MouseLook::default();
    let mut menu_message = initial_message;
    let mut last_save = get_time();
    let mut pending = None;
    let mut closing = None;
    let mut confirm_exit = false;
    eprintln!(
        "window_ready width={} height={}",
        screen_width(),
        screen_height()
    );

    let mut input_events = InputEvents::default();
    let mut escape_started = None;
    loop {
        let mut perspective_changed = false;
        input_events.focus_lost = false;
        input_events.escape_pressed = false;
        input_events.escape_released = false;
        input_events.log_modifiers = log_stream && screen == Screen::Game && run.is_none();
        repeat_all_miniquad_input(&mut input_events, input_subscriber);
        let previous_screen = screen;
        let input = Input::read();
        let key = |key| keyboard::pressed(key);
        let now = get_time();
        let old_fullscreen = options.fullscreen;
        let old_sneak_mode = options.toggle_sneak;
        let old_sneak_binding = options.binding(Control::Sneak);
        if input_events.focus_lost || ui.capturing_binding() {
            escape_started = None;
        } else if input_events.escape_pressed {
            escape_started = Some(now);
        }
        if options.fullscreen && escape_started.is_some_and(|start| now - start >= 1.8) {
            options.fullscreen = false;
            escape_started = None;
        }
        let escape = input_events.escape_released && escape_started.take().is_some();
        let pressed = |control| input.pressed(control, &options);
        let mut active_input = false;
        let mut quit = is_quit_requested().then_some("window");
        let mut exit_now = false;
        match screen {
            Screen::Game
                if escape
                    || (input_events.focus_lost
                        && !run.as_ref().is_some_and(m0::Run::captures_gameplay))
                    || quit.is_some() =>
            {
                screen = Screen::Pause;
                menu_message = initial_message;
                set_cursor_grab(false);
            }
            Screen::Game if pressed(Control::Inventory) => {
                screen = Screen::Inventory;
                set_cursor_grab(false);
            }
            Screen::Game if run.is_none() && pressed(Control::Command) => {
                console.open();
                screen = Screen::Command;
                set_cursor_grab(false);
            }
            Screen::Game => active_input = true,
            Screen::Command if escape || input_events.focus_lost => {
                if input_events.focus_lost {
                    screen = Screen::Pause;
                } else {
                    screen = Screen::Game;
                    capture_look(&mut mouse_look);
                }
            }
            Screen::Command if quit.is_none() && console.edit() => {
                let success = console.submit(&mut player.effects, options.allow_commands, now);
                if log_stream {
                    eprintln!("command_submitted success={success}");
                }
                screen = Screen::Game;
                capture_look(&mut mouse_look);
            }
            Screen::Inventory if escape && ui.inventory_search_focused() => {
                ui.blur_inventory_search();
            }
            Screen::Inventory if ui.inventory_search_focused() => {}
            Screen::Inventory if escape || pressed(Control::Inventory) => {
                inventory.close_crafting(&mut world, &player);
                screen = Screen::Game;
                capture_look(&mut mouse_look);
            }
            Screen::CraftingTable
                if escape
                    || pressed(Control::Inventory)
                    || crafting_table
                        .is_some_and(|point| world.get(point) != Block::CraftingTable) =>
            {
                crafting_table = None;
                inventory.close_crafting(&mut world, &player);
                screen = Screen::Game;
                capture_look(&mut mouse_look);
            }
            Screen::Chest
                if escape
                    || pressed(Control::Inventory)
                    || chest_menu
                        .as_ref()
                        .is_some_and(|menu: &ChestMenu| !menu.is_valid(&world)) =>
            {
                close_chest(&mut inventory, &mut world, &player);
                chest_menu = None;
                screen = Screen::Game;
                capture_look(&mut mouse_look);
            }
            Screen::Pause if escape && quit.is_none() && closing.is_none() => {
                screen = Screen::Game;
                confirm_exit = false;
                capture_look(&mut mouse_look);
            }
            Screen::Worlds if escape => screen = Screen::Title,
            Screen::Options if escape => screen = options_origin,
            Screen::Display if escape => screen = Screen::Video,
            Screen::Controls | Screen::Sounds | Screen::Video | Screen::WorldRules if escape => {
                screen = Screen::Options;
            }
            Screen::KeyBinds | Screen::Mouse | Screen::Trackpad if escape => {
                screen = Screen::Controls;
            }
            _ => {}
        }

        simulation.survival_damage = options.survival.then_some(SurvivalDamage {
            fall: options.fall_damage,
            drowning: options.drowning_damage,
            natural_regeneration: options.natural_regeneration,
            difficulty: options.difficulty,
        });
        simulation.animal_hand = None;
        if active_input && run.is_none() && (!options.survival || !player.dead()) {
            let previous_crouch = player.crouching();
            if log_stream {
                keyboard::log_modifier_presses();
            }
            let (x, y) = mouse_position();
            let delta = mouse_look.sample(vec2(x, y), screen_dpi_scale());
            if log_stream && delta != Vec2::ZERO {
                eprintln!("mouse_look dx={:.5} dy={:.5}", delta.x, delta.y);
            }
            player.look(options.turn(delta));
            if pressed(Control::Perspective) {
                perspective = (perspective + 1) % 3;
                perspective_changed = true;
            }
            if key(KeyCode::F1) {
                show_hud = !show_hud;
            }
            let reach = if options.survival {
                SURVIVAL_REACH
            } else {
                REACH
            };
            let target = pick(&world, player.eye(), player.direction(), reach);
            let old_selection = (inventory.selected, inventory.blocks[inventory.selected]);
            if let Some(index) = Control::HOTBAR.iter().position(|control| pressed(*control)) {
                inventory.selected = index;
            }
            let scroll = mouse_wheel().1;
            if scroll != 0. {
                let scroll = if options.discrete_scroll {
                    scroll.signum()
                } else {
                    scroll
                };
                if scroll_remainder.signum() != scroll.signum() {
                    scroll_remainder = 0.;
                }
                scroll_remainder += scroll * options.wheel_sensitivity;
                let steps = scroll_remainder.trunc();
                scroll_remainder -= steps;
                inventory.selected = (inventory.selected as i32 - steps as i32)
                    .rem_euclid(inventory.blocks.len() as i32)
                    as usize;
            }
            if !options.survival
                && pressed(Control::Pick)
                && let Some(hit) = &target
            {
                let block = world.get(hit.block.to_array());
                let block = if block.wheat_age().is_some() {
                    Block::WheatSeeds
                } else if block.farmland_moisture().is_some() {
                    Block::Soil
                } else {
                    block.item()
                };
                if block != Block::Air && block.water_level().is_none() {
                    inventory.pick(block);
                    if log_stream {
                        eprintln!(
                            "block_picked block={block:?} slot={}",
                            inventory.selected + 1
                        );
                    }
                }
            }
            if (inventory.selected, inventory.blocks[inventory.selected]) != old_selection {
                selection_name_until = now + 2.;
                if log_stream {
                    eprintln!("hotbar_selected slot={}", inventory.selected + 1);
                }
            }
            let down = |control| input.down(control, &options);
            let held = |control| f32::from(down(control));
            let sneak = if options.toggle_sneak {
                sneak_toggled ^= pressed(Control::Sneak);
                sneak_toggled
            } else {
                down(Control::Sneak)
            };
            let forward = down(Control::Forward);
            if pressed(Control::Forward) {
                sprinting = last_forward.is_some_and(|previous| now - previous <= 0.35);
                last_forward = Some(now);
            }
            sprinting &= forward && !sneak;
            if log_stream && forward && !movement_log {
                eprintln!(
                    "forward_started x={:.5} y={:.5} z={:.5}",
                    player.feet.x, player.feet.y, player.feet.z
                );
                movement_log = true;
            } else if !forward {
                movement_log = false;
            }
            let jump_pressed = pressed(Control::Jump);
            if log_stream && jump_pressed {
                eprintln!("jump_pressed y={:.5}", player.feet.y);
            }
            let mut toggle_flight = false;
            if jump_pressed && !options.survival {
                toggle_flight = last_jump.is_some_and(|previous| now - previous <= 0.35);
                last_jump = (!toggle_flight).then_some(now);
                if log_stream && toggle_flight {
                    eprintln!("flight_toggle");
                }
            }
            let remove = pressed(Control::Attack);
            let mine = options.survival && down(Control::Attack);
            let place = pressed(Control::Use);
            let direction = player.direction();
            let slot = InventorySlot::Hotbar(inventory.selected);
            let mut used_animal = false;
            if place && !remove && !mine
                && let Some(mut stack) = inventory.stack(slot)
                && matches!(stack.item, Block::EmptyBucket | Block::Wheat)
                && let Some(index) = pick_cow(&world, player.eye(), direction, if options.survival { 3. } else { 5. })
            {
                if stack.item == Block::EmptyBucket && !world.cows()[index].is_baby() {
                    if options.survival {
                        inventory.fill_milk_bucket(|stack| world.drop_player_stack(stack, player.eye(), direction));
                    } else {
                        inventory.add_creative_container_result(Block::MilkBucket);
                    }
                    used_animal = true;
                    selection_name_until = now + 2.;
                    if log_stream {
                        eprintln!("cow_milk survival={}", options.survival);
                    }
                } else if stack.item == Block::Wheat && world.feed_cow(index) {
                    if options.survival {
                        stack.count -= 1;
                        inventory.replace(slot, (stack.count > 0).then_some(stack));
                    }
                    used_animal = true;
                    simulation.swing();
                    if log_stream {
                        eprintln!("cow_feed survival={} calf={}", options.survival, world.cows()[index].is_baby());
                    }
                }
            }
            let used_chest = place
                && !used_animal
                && !remove
                && !mine
                && allows_block_use(sneak, inventory.blocks[inventory.selected])
                && target.as_ref().is_some_and(|hit| {
                    let point = hit.block.to_array();
                    if world.get(point) == Block::CraftingTable {
                        crafting_table = Some(point);
                        screen = Screen::CraftingTable;
                        set_cursor_grab(false);
                        if log_stream {
                            eprintln!("crafting_table_opened point={point:?}");
                        }
                        return true;
                    }
                    if world.get(point).chest_facing().is_none()
                        && world.get(point).hopper_output().is_none()
                        && world.get(point).ejector_state().is_none()
                        && world.furnace_at(point).is_none()
                        && world.brewing_stand_at(point).is_none()
                    {
                        return false;
                    }
                    if let Some(menu) = ChestMenu::new(&world, point) {
                        let slots = menu.size();
                        chest_menu = Some(menu);
                        screen = Screen::Chest;
                        set_cursor_grab(false);
                        if log_stream {
                            eprintln!("chest_opened point={point:?} slots={slots}");
                        }
                    }
                    true
                });
            simulation.animal_hand = Some(inventory.blocks[inventory.selected]);
            let elapsed = Duration::try_from_secs_f32(get_frame_time()).unwrap_or_default();
            let movement = Movement {
                forward: held(Control::Forward) - held(Control::Back),
                strafe: held(Control::Right) - held(Control::Left),
                sprint: forward && !sneak && (down(Control::Sprint) || sprinting),
                descend_held: sneak,
                jump_held: down(Control::Jump),
                jump_pressed,
                toggle_flight,
            };
            let log_edit = |point, block| {
                if log_stream {
                    eprintln!("block_edit point={point:?} block={block:?}");
                }
            };
            let drink_in_hand = inventory.blocks[inventory.selected].is_drink();
            let previous_drink = simulation.active_drink();
            let action = (!options.survival && (remove || (place && !used_chest && !used_animal)))
                .then(|| BlockAction {
                    direction,
                    block: inventory.blocks[inventory.selected],
                    remove,
                });
            if options.survival || drink_in_hand {
                let original = inventory.stack(slot);
                let mut hand = original;
                let input = SurvivalInput {
                    direction,
                    mine,
                    mine_pressed: remove,
                    use_pressed: place && !used_chest && !used_animal,
                    use_held: down(Control::Use) && !used_chest && !used_animal,
                    selected: inventory.selected,
                    hand: &mut hand,
                };
                if options.survival {
                    simulation.advance_survival(&mut world, &mut player, elapsed, movement, input, log_edit);
                } else {
                    simulation.advance_creative_drink(&mut world, &mut player, elapsed, movement, action, input, log_edit);
                }
                if hand != original {
                    inventory.replace(slot, hand);
                }
                if let Some(output) = simulation.take_container_output()
                    && let Some(stack) = inventory.insert(output)
                {
                    world.drop_player_stack(stack, player.eye(), direction);
                }
            } else {
                simulation.advance(&mut world, &mut player, elapsed, movement, action, log_edit);
            }
            let active_drink = simulation.active_drink();
            if log_stream && previous_drink != active_drink {
                if let Some(drink) = previous_drink {
                    log_drink(drink, false);
                }
                if let Some(drink) = active_drink {
                    log_drink(drink, true);
                }
            }
            if log_stream && previous_crouch != player.crouching() {
                eprintln!("crouch_changed active={}", player.crouching());
            }
        } else if (matches!(screen, Screen::Chest | Screen::CraftingTable | Screen::Command)
            || (screen == Screen::Inventory && options.survival))
            && run.is_none()
        {
            if screen == Screen::Command {
                simulation.animal_hand = Some(inventory.blocks[inventory.selected]);
            }
            simulation.advance(
                &mut world,
                &mut player,
                Duration::try_from_secs_f32(get_frame_time()).unwrap_or_default(),
                Movement::default(),
                None,
                |_, _| {},
            );
        } else if run.is_none() {
            if screen != Screen::Game {
                mouse_look.reset();
            }
            simulation.reset();
            last_jump = None;
            last_forward = None;
            sprinting = false;
        }

        if let Some(run) = &mut run {
            run.update(&mut world, &mut player, &mut simulation, &mut inventory);
        }
        if let Some(point) = simulation.take_portal_entry()
            && let Some(axis) = world.get(point.to_array()).portal_axis()
        {
            let destination = idle_world.get_or_insert_with(|| {
                let dimension = world.dimension().other();
                let generator = if dimension == Dimension::Nether {
                    NETHER_GARDEN_GENERATOR_VERSION
                } else {
                    DIAMOND_GENERATOR_VERSION
                };
                World::generate_dimension(world.seed(), generator, dimension)
            });
            if let Some((feet, exit_axis)) = destination.portal_destination(player.feet, axis) {
                if chest_menu.take().is_some() {
                    close_chest(&mut inventory, &mut world, &player);
                }
                if screen == Screen::CraftingTable || screen == Screen::Inventory {
                    inventory.close_crafting(&mut world, &player);
                }
                crafting_table = None;
                world.release_columns();
                std::mem::swap(&mut world, destination);
                player.arrive_at_portal(&world, feet, axis != exit_axis);
                renderer.clear_world();
                simulation.reset();
                simulation.clear_break_particles();
                sprinting = false;
                sneak_toggled = false;
                last_jump = None;
                last_forward = None;
                screen = Screen::Game;
                capture_look(&mut mouse_look);
                if log_stream {
                    eprintln!("portal_travel dimension={:?} feet={feet:?}", world.dimension());
                }
            }
        }
        if options.survival
            && matches!(
                screen,
                Screen::Game | Screen::Chest | Screen::CraftingTable | Screen::Inventory | Screen::Command
            )
            && player.dead()
        {
            if !death_handled {
                sneak_toggled = false;
                if chest_menu.take().is_some() {
                    close_chest(&mut inventory, &mut world, &player);
                }
                if options.keep_inventory {
                    inventory.close_crafting(&mut world, &player);
                } else {
                    inventory.drop_on_death(&mut world, &player);
                    let lost = (player.experience_display().0 * 7).min(100);
                    world.drop_experience(player.feet + Vec3::Y * 0.6, lost);
                    player.experience = 0;
                }
                crafting_table = None;
                death_handled = true;
                if log_stream {
                    eprintln!("survival_death keep_inventory={}", options.keep_inventory);
                }
            }
            if options.immediate_respawn {
                let experience = player.experience;
                player = respawn(&mut world, &mut idle_world, &mut renderer);
                player.experience = experience;
                simulation.reset();
                death_handled = false;
                screen = Screen::Game;
                if run.is_none() {
                    capture_look(&mut mouse_look);
                }
                if log_stream {
                    eprintln!("survival_respawn immediate=true");
                }
            } else {
                screen = Screen::Death;
                set_cursor_grab(false);
            }
        }

        if run.is_none() && matches!(screen, Screen::Game | Screen::Chest | Screen::Command) && quit.is_none() {
            for item in simulation.take_creative_container_results() {
                inventory.add_creative_container_result(item);
            }
            world.collect_arrows(player.feet, |stack| inventory.insert(stack));
            world.collect_drops(player.feet, |stack| {
                let remainder = inventory.insert(stack);
                let added = stack.count - remainder.map_or(0, |stack| stack.count);
                if log_stream && added > 0 {
                    eprintln!("drop_picked item={:?} count={added}", stack.item);
                }
                remainder
            });
        }
        #[cfg(target_os = "macos")]
        if let Some(audio) = &mut break_audio {
            audio.set_gains(options.block_audio_gain(), options.player_audio_gain());
            audio.update(&player);
        }
        for block_break in simulation.take_block_breaks() {
            #[cfg(target_os = "macos")]
            if let Some(audio) = &mut break_audio {
                audio.play(block_break, &player);
            }
            #[cfg(not(target_os = "macos"))]
            let _ = block_break;
        }
        for placed in simulation.take_block_placements() {
            if log_stream {
                eprintln!("block_placed point={:?} block={:?}", placed.point.to_array(), placed.block);
            }
            #[cfg(target_os = "macos")]
            if let Some(audio) = &mut break_audio {
                audio.play_placement(placed, &player);
            }
        }
        for tick in simulation.take_drink_sounds() {
            if log_stream {
                eprintln!("drink_sound_event tick={tick}");
            }
            #[cfg(target_os = "macos")]
            if let Some(audio) = &mut break_audio {
                audio.play_drink(tick);
            }
        }
        let eye = simulation.eye(&player);
        let direction = player.direction();
        let in_game =
            screen.is_world() || (screen.is_settings() && options_origin == Screen::Pause);
        if in_game {
            let draw_distance = f32::from(options.render_distance) * CHUNK as f32;
            renderer.set_draw_distance(draw_distance);
            renderer.set_foliage_motion(options.foliage_motion);
            let radius = renderer.data_radius();
            chunk_stream.set_radii(radius, radius + CHUNK as f32);
            let streamed = chunk_stream.update(&mut world, eye.x, eye.z);
            if log_stream && streamed.loaded + streamed.evicted + streamed.discarded > 0 {
                eprintln!(
                    "world_stream loaded={} evicted={} discarded={} resident={} pending={}",
                    streamed.loaded,
                    streamed.evicted,
                    streamed.discarded,
                    streamed.resident,
                    streamed.pending
                );
            }
            renderer.sync(&world, eye);
            let view_dir = if perspective == 2 {
                -direction
            } else {
                direction
            };
            let fov = simulation.sprint_field_of_view(options.fov);
            let near_plane = 0.055;
            let offset = if perspective == 0 {
                0.
            } else {
                let half_height = near_plane * (0.5 * fov.to_radians()).tan();
                let aspect = screen_width() / screen_height().max(1.);
                camera_distance(
                    &world,
                    eye,
                    view_dir,
                    4.,
                    vec2(half_height * aspect, half_height),
                )
            };
            if log_stream && perspective_changed {
                eprintln!("view_perspective mode={perspective} distance={offset:.4}");
            }
            let camera_eye = eye - view_dir * offset;
            let underwater = world.submerged(camera_eye);
            if let Some(run) = &run {
                run.log_sprint_camera(fov);
            }
            let camera = Camera3D {
                position: camera_eye,
                target: camera_eye + view_dir,
                up: Vec3::Y,
                fovy: fov.to_radians(),
                z_near: near_plane,
                z_far: 190.0_f32.max(draw_distance + 32.0),
                ..Default::default()
            };
            let nether = world.dimension() == Dimension::Nether;
            if nether {
                clear_background(Color::new(0.26, 0.10, 0.09, 1.));
            } else {
                draw_sky(view_dir.y.asin(), fov.to_radians(), underwater);
            }
            set_camera(&camera);
            if !underwater && !nether {
                draw_clouds(now as f32);
            }
            renderer.draw_falling_sand(&world, camera_eye);
            renderer.draw(
                &world,
                camera_eye,
                view_dir,
                underwater,
                &simulation,
                (perspective != 0 && offset >= 0.45)
                    .then_some((&player, inventory.blocks[inventory.selected])),
            );
            if matches!(screen, Screen::Game | Screen::Command)
                && show_hud
                && let Some(hit) = pick(
                    &world,
                    player.eye(),
                    direction,
                    if options.survival {
                        SURVIVAL_REACH
                    } else {
                        REACH
                    },
                )
            {
                highlight(hit.block, world.get(hit.block.to_array()));
            }
            set_default_camera();
            if screen == Screen::Game
                && show_hud
                && perspective == 0
                && run.as_ref().is_none_or(m0::Run::shows_first_person_item)
            {
                renderer.draw_first_person_item(
                    inventory.blocks[inventory.selected],
                    simulation.attack_swing(),
                    direction,
                    simulation.eating_progress(),
                );
            }
        }

        ui.resize(options.gui_scale, options.fullscreen);
        ui.prepare_item_icons(&renderer.atlas, options.item_edges);
        match screen {
            Screen::Title | Screen::Worlds | Screen::Pause => {
                match ui.menu(
                    screen,
                    existing.then_some(options.survival),
                    new_world_survival,
                    menu_message,
                    closing.is_some() || (confirm_exit && pending.is_some()),
                    confirm_exit,
                ) {
                    Some(MenuAction::ToggleNewWorldMode) => {
                        new_world_survival = !new_world_survival;
                    }
                    Some(action @ (MenuAction::Play | MenuAction::CreateWorld)) => {
                        let create = matches!(action, MenuAction::CreateWorld);
                        let ready = if create {
                            let mut starting_options = options.clone();
                            starting_options.survival = new_world_survival;
                            match settings_path.as_deref().map(|path| starting_options.save(path)) {
                                Some(Ok(())) => {
                                    options = starting_options;
                                    saved_options = options.clone();
                                    inventory = if options.survival {
                                        Hotbar::empty()
                                    } else {
                                        Hotbar::default()
                                    };
                                    true
                                }
                                Some(Err(error)) => {
                                    eprintln!("options_save_failed: {error}");
                                    menu_message = Some("无法保存游戏模式，请检查存档目录");
                                    false
                                }
                                None => {
                                    menu_message = initial_message.or(Some("存档目录不可用"));
                                    false
                                }
                            }
                        } else {
                            true
                        };
                        if ready {
                            if inventory.carried.is_some()
                                || inventory.crafting.iter().any(Option::is_some)
                            {
                                inventory.close_crafting(&mut world, &player);
                            }
                            screen = Screen::Game;
                            menu_message = None;
                            last_save = now;
                            confirm_exit = false;
                            capture_look(&mut mouse_look);
                            if log_stream {
                                eprintln!("game_entered survival={} created={create}", options.survival);
                            }
                        }
                    }
                    Some(MenuAction::Open(next)) => {
                        if next == Screen::Options {
                            options_origin = screen;
                        }
                        screen = next;
                    }
                    Some(MenuAction::SaveToTitle) => quit = Some(SAVE_TO_TITLE),
                    Some(MenuAction::Quit) => quit = Some("menu"),
                    None => {}
                }
            }
            Screen::Game | Screen::Command if show_hud => {
                ui.hud(
                    &renderer.atlas,
                    &inventory,
                    if run.as_ref().is_some_and(m0::Run::shows_item_name) {
                        1.
                    } else {
                        ((selection_name_until - now) / 0.5).clamp(0., 1.) as f32
                    },
                    perspective == 0,
                );
                if options.show_coordinates {
                    ui.coordinates(player.feet);
                }
                ui.status_effects(&player.effects);
                if options.survival {
                    ui.health(player.vitals.health.ceil() as u8);
                    ui.hunger(player.hunger.food, player.hunger.saturation);
                    ui.experience(player.experience_display());
                    ui.mining_progress(simulation.mining_progress());
                }
                ui.command_overlay(&console, screen == Screen::Command, now);
            }
            Screen::Game => {}
            Screen::Command => ui.command_overlay(&console, true, now),
            Screen::Death => match ui.death() {
                Some(MenuAction::Play) => {
                    let experience = player.experience;
                    player = respawn(&mut world, &mut idle_world, &mut renderer);
                    player.experience = experience;
                    simulation.reset();
                    death_handled = false;
                    screen = Screen::Game;
                    capture_look(&mut mouse_look);
                    if log_stream {
                        eprintln!("survival_respawn immediate=false");
                    }
                }
                Some(MenuAction::SaveToTitle) => quit = Some(SAVE_TO_TITLE),
                _ => {}
            },
            Screen::Inventory => {
                ui.inventory(
                    &mut renderer,
                    &mut inventory,
                    &input,
                    &options,
                    previous_screen == screen && quit.is_none(),
                );
            }
            Screen::CraftingTable => {
                ui.crafting(
                    &renderer.atlas,
                    &mut inventory,
                    3,
                    previous_screen == screen && quit.is_none(),
                );
            }
            Screen::Chest => {
                if let Some(menu) = &mut chest_menu {
                    ui.chest(
                        &renderer.atlas,
                        menu,
                        &mut world,
                        &mut inventory,
                        &input,
                        &options,
                        previous_screen == Screen::Chest && quit.is_none(),
                        player.feet + Vec3::Y * 0.6,
                    );
                }
            }
            _ => {
                let parent = match screen {
                    Screen::Controls | Screen::Sounds | Screen::Video | Screen::WorldRules => {
                        Screen::Options
                    }
                    Screen::KeyBinds | Screen::Mouse | Screen::Trackpad => Screen::Controls,
                    Screen::Display => Screen::Video,
                    _ => options_origin,
                };
                if let Some(next) = ui.settings(screen, parent, in_game, &mut options) {
                    screen = next;
                }
            }
        }

        if old_fullscreen != options.fullscreen {
            set_fullscreen(options.fullscreen);
            mouse_look.reset();
            if log_stream {
                eprintln!("fullscreen_requested enabled={}", options.fullscreen);
            }
        }
        if previous_screen != screen {
            ui.change_screen(previous_screen, screen, log_stream);
        }
        if old_sneak_mode != options.toggle_sneak
            || old_sneak_binding != options.binding(Control::Sneak)
            || (previous_screen == Screen::Game
                && screen != Screen::Game
                && matches!(old_sneak_binding, Binding::Mouse(_)))
            || matches!(quit, Some(SAVE_TO_TITLE))
        {
            sneak_toggled = false;
        }
        if run.is_none()
            && (quit.is_some() || old_fullscreen != options.fullscreen
                || (previous_screen.is_settings() && !screen.is_settings()))
            && saved_options != options
            && let Some(path) = settings_path.as_deref()
        {
            match options.save(path) {
                Ok(()) => {
                    saved_options = options.clone();
                    if log_stream {
                        eprintln!("options_saved");
                    }
                }
                Err(error) => eprintln!("options_save_failed: {error}"),
            }
        }

        if run.as_mut().is_some_and(m0::Run::frame) {
            run = None;
            quit = Some("benchmark");
        }

        if let Some(reason) = quit {
            if matches!(screen, Screen::CraftingTable | Screen::Inventory) {
                crafting_table = None;
                inventory.close_crafting(&mut world, &player);
            }
            if chest_menu.take().is_some() {
                close_chest(&mut inventory, &mut world, &player);
            }
            if let Some(interrupted) = run.take() {
                interrupted.record_interruption(reason);
            }
            let world_open =
                screen.is_world() || (screen.is_settings() && options_origin == Screen::Pause);
            if !world_open {
                exit_now = true;
                eprintln!("quit reason={reason} saved=false");
            } else if confirm_exit && reason == SAVE_TO_TITLE {
                // Discard only after an explicit confirmation following a failed save.
                match slot.as_ref().map(SaveSlot::load) {
                    Some(Ok(Some(data))) => {
                        world = data.world;
                        idle_world = data.idle;
                        player = data.player;
                        death_handled = player.dead();
                        inventory = data.hotbar;
                        existing = true;
                    }
                    Some(Ok(None)) => {
                        world = World::generate_version(SEED, DIAMOND_GENERATOR_VERSION);
                        idle_world = None;
                        player = Player::at_spawn(&world);
                        death_handled = false;
                        inventory = Hotbar::default();
                        existing = false;
                    }
                    _ => {
                        // Reopen on the next process when the save could not be read safely.
                        exit_now = true;
                    }
                }
                renderer.clear_world();
                simulation.clear_break_particles();
                screen = Screen::Title;
                menu_message = initial_message;
                confirm_exit = false;
                set_cursor_grab(false);
                eprintln!("world_left reason={reason} saved=false");
            } else {
                // A window close during Save to Title still waits for that write.
                if closing.is_none() || reason == "window" {
                    closing = Some(reason);
                }
                if screen != Screen::Pause {
                    screen = Screen::Pause;
                    set_cursor_grab(false);
                }
            }
        }

        if let Some(result) = slot.as_mut().and_then(SaveSlot::poll)
            && let Some((kind, since)) = pending.take()
        {
            let (message, ok) = save_result(result, kind, since);
            if ok {
                confirm_exit = false;
                existing = true;
            } else {
                menu_message = Some(message);
            }
            if kind == "exit"
                && let Some(reason) = closing.take()
            {
                if ok && reason == SAVE_TO_TITLE {
                    simulation.clear_break_particles();
                    screen = Screen::Title;
                    menu_message = None;
                    set_cursor_grab(false);
                    ui.change_screen(Screen::Pause, screen, log_stream);
                    eprintln!("world_left reason={reason} saved=true");
                } else if ok {
                    exit_now = true;
                    eprintln!("quit reason={reason} saved=true");
                } else {
                    confirm_exit = true;
                    menu_message = Some(EXIT_SAVE_FAILED);
                }
            }
        }

        if !exit_now && in_game && pending.is_none() {
            let kind = if closing.is_some() {
                Some("exit")
            } else if !confirm_exit && now - last_save >= 20.0 {
                Some("auto")
            } else {
                None
            };
            if let Some(kind) = kind {
                last_save = now;
                let since = std::time::Instant::now();
                let result = slot
                    .as_mut()
                    .ok_or_else(|| std::io::Error::other("save slot unavailable"))
                    .and_then(|slot| slot.schedule(Snapshot::capture_session(
                        &world, idle_world.as_ref(), &player, inventory,
                    )));
                match result {
                    Ok(true) => {
                        pending = Some((kind, since));
                        if kind == "exit" {
                            menu_message = Some("正在保存");
                        }
                    }
                    Ok(false) => {}
                    Err(error) => {
                        let (message, _) = save_result(Err(error), kind, since);
                        menu_message = Some(message);
                        if closing.take().is_some() {
                            confirm_exit = true;
                            menu_message = Some(EXIT_SAVE_FAILED);
                        }
                    }
                }
            }
        }

        if exit_now {
            set_cursor_grab(false);
            drop(slot.take());
            next_frame().await;
            renderer.release();
            order_quit();
            return;
        }
        next_frame().await;
    }
}

fn respawn(world: &mut World, idle: &mut Option<World>, renderer: &mut Renderer) -> Player {
    if world.dimension() == Dimension::Nether && let Some(overworld) = idle {
        world.release_columns();
        std::mem::swap(world, overworld);
        renderer.clear_world();
    }
    Player::at_spawn(world)
}

fn log_drink(drink: Block, active: bool) {
    if drink == Block::MilkBucket {
        eprintln!("milk_drink active={active}");
    } else {
        eprintln!("potion_drink item={drink:?} active={active}");
    }
}

fn save_result(
    result: std::io::Result<()>,
    kind: &str,
    since: std::time::Instant,
) -> (&'static str, bool) {
    match result {
        Ok(()) => {
            eprintln!(
                "save_completed kind={kind} duration_us={}",
                since.elapsed().as_micros()
            );
            ("世界已保存", true)
        }
        Err(error) => {
            eprintln!("save_failed kind={kind} error={error}");
            ("存档失败", false)
        }
    }
}

fn draw_sky(pitch: f32, fov: f32, underwater: bool) {
    if underwater {
        clear_background(Color::new(0.20, 0.43, 0.48, 1.));
        return;
    }
    clear_background(HORIZON);
    let width = screen_width();
    let height = screen_height();
    let horizon = 0.5 + pitch / fov;
    let span = 0.725 / fov;
    let stops = [
        0.,
        (horizon - span).clamp(0., 1.),
        horizon.clamp(0., 1.),
        1.,
    ];
    let vertices: [Vertex; 8] = std::array::from_fn(|index| {
        let row = stops[index / 2];
        let t = ((horizon - row) / span).clamp(0., 1.);
        let color = Color::new(
            HORIZON.r + (ZENITH.r - HORIZON.r) * t,
            HORIZON.g + (ZENITH.g - HORIZON.g) * t,
            HORIZON.b + (ZENITH.b - HORIZON.b) * t,
            1.0,
        );
        Vertex::new2(
            vec3((index % 2) as f32 * width, row * height, 0.),
            Vec2::ZERO,
            color,
        )
    });
    let gl = unsafe { get_internal_gl() }.quad_gl;
    gl.texture(None);
    gl.draw_mode(DrawMode::Triangles);
    gl.geometry(
        &vertices,
        &[0, 1, 3, 0, 3, 2, 2, 3, 5, 2, 5, 4, 4, 5, 7, 4, 7, 6],
    );
}

fn draw_clouds(time: f32) {
    let drift = time * 0.13 % 200.0;
    for (x, z, width, depth) in [
        (85., 60., 15., 5.),
        (122., 64., 24., 8.),
        (139., 108., 17., 7.),
        (56., 91., 21., 7.),
        (91., 128., 26., 8.),
        (41., 32., 15., 6.),
        (155., 32., 19., 9.),
        (30., 125., 20., 6.),
    ] {
        let x = (x + drift).rem_euclid(200.0) - 14.0;
        draw_cube(
            vec3(x, 43., z),
            vec3(width, 1.4, depth),
            None,
            Color::new(0.89, 0.92, 0.85, 1.),
        );
        draw_cube(
            vec3(x + 3., 43.9, z + 2.),
            vec3(width * 0.65, 1.0, depth),
            None,
            Color::new(0.94, 0.94, 0.88, 1.),
        );
    }
}
