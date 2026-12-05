#[cfg(target_os = "macos")]
mod audio;
mod keyboard;
mod m0;
mod options;
mod render;
mod save;
mod textures;
mod ui;
mod ui_font;

use macroquad::input::utils::{register_input_subscriber, repeat_all_miniquad_input};
use macroquad::miniquad::{EventHandler, KeyMods, window::order_quit};
use macroquad::prelude::*;
use options::{Control, Input, Options};
use render::{HORIZON, Renderer, ZENITH, highlight};
use rustcraft::player::{Movement, Player, camera_distance, pick};
use rustcraft::simulation::{BlockAction, REACH, Simulation};
use rustcraft::world::{Block, CHUNK, ChunkStream, World};
use save::{Hotbar, InventoryCursor, SaveSlot, Snapshot};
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
}

impl EventHandler for InputEvents {
    fn update(&mut self) {}

    fn draw(&mut self) {}

    fn window_minimized_event(&mut self) {
        self.focus_lost = true;
        self.modifiers = KeyMods::default();
    }

    fn key_down_event(&mut self, _key: KeyCode, native: KeyMods, repeat: bool) {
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

    fn key_up_event(&mut self, _key: KeyCode, native: KeyMods) {
        self.modifiers = keyboard::modifiers(native);
    }
}

#[derive(Default)]
struct MouseLook {
    previous: Option<(Vec2, f32)>,
}

impl MouseLook {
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
    let (mut world, mut player, mut inventory) = if let Some(data) = loaded {
        (data.world, data.player, data.hotbar)
    } else {
        let world = World::generate(SEED);
        let player = Player::at_spawn(&world);
        (world, player, Hotbar::default())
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
    let mut screen = if run.is_some() {
        Screen::Game
    } else {
        Screen::Title
    };
    let settings_path = slot.as_ref().map(|slot| Options::path(slot.path()));
    let mut options = if run.is_some() {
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
    if options.fullscreen {
        set_fullscreen(true);
    }
    let mut options_origin = Screen::Title;
    let mut selection_name_until = 0.;
    let mut inventory_cursor = InventoryCursor::default();
    let mut perspective = 0;
    let mut show_hud = true;
    let mut last_jump = None;
    let mut last_forward = None;
    let mut sprinting = false;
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
    loop {
        let mut perspective_changed = false;
        input_events.focus_lost = false;
        input_events.log_modifiers = log_stream && screen == Screen::Game && run.is_none();
        repeat_all_miniquad_input(&mut input_events, input_subscriber);
        let previous_screen = screen;
        let input = Input::read();
        let key = |key| keyboard::pressed(key);
        let pressed = |control| input.pressed(control, &options);
        let now = get_time();
        let escape = key(KeyCode::Escape) && !ui.capturing_binding();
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
            Screen::Game => active_input = true,
            Screen::Inventory if escape || pressed(Control::Inventory) => {
                inventory_cursor.return_item(&mut inventory);
                screen = Screen::Game;
                set_cursor_grab(true);
            }
            Screen::Pause if escape && quit.is_none() && closing.is_none() => {
                screen = Screen::Game;
                confirm_exit = false;
                set_cursor_grab(true);
            }
            Screen::Worlds if escape => screen = Screen::Title,
            Screen::Options if escape => screen = options_origin,
            Screen::Controls | Screen::Sounds | Screen::Video if escape => screen = Screen::Options,
            Screen::KeyBinds | Screen::Mouse | Screen::Trackpad if escape => {
                screen = Screen::Controls;
            }
            _ => {}
        }

        if active_input && run.is_none() {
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
            let target = pick(&world, player.eye(), player.direction(), REACH);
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
            if pressed(Control::Pick)
                && let Some(hit) = &target
            {
                let block = world.get(hit.block.to_array()).item();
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
            let sneak = down(Control::Sneak);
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
            if jump_pressed {
                toggle_flight = last_jump.is_some_and(|previous| now - previous <= 0.35);
                last_jump = (!toggle_flight).then_some(now);
                if log_stream && toggle_flight {
                    eprintln!("flight_toggle");
                }
            }
            let remove = pressed(Control::Attack);
            let place = pressed(Control::Use) && inventory.blocks[inventory.selected] != Block::Air;
            let action = (remove || place).then(|| BlockAction {
                direction: player.direction(),
                block: inventory.blocks[inventory.selected],
                remove,
            });
            simulation.advance(
                &mut world,
                &mut player,
                Duration::try_from_secs_f32(get_frame_time()).unwrap_or_default(),
                Movement {
                    forward: held(Control::Forward) - held(Control::Back),
                    strafe: held(Control::Right) - held(Control::Left),
                    sprint: forward && !sneak && (down(Control::Sprint) || sprinting),
                    descend_held: sneak,
                    jump_held: down(Control::Jump),
                    jump_pressed,
                    toggle_flight,
                },
                action,
                |point, block| {
                    if log_stream {
                        eprintln!("block_edit point={point:?} block={block:?}");
                    }
                },
            );
        } else if run.is_none() {
            mouse_look.reset();
            simulation.reset();
            last_jump = None;
            last_forward = None;
            sprinting = false;
        }

        if let Some(run) = &mut run {
            run.update(&mut world, &mut player, &mut simulation);
        }
        #[cfg(target_os = "macos")]
        if let Some(audio) = &mut break_audio {
            audio.set_gain(options.block_audio_gain());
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
        let eye = simulation.eye(&player);
        let direction = player.direction();
        let in_game =
            screen.is_world() || (screen.is_settings() && options_origin == Screen::Pause);
        if in_game {
            let draw_distance = f32::from(options.render_distance) * CHUNK as f32;
            renderer.set_draw_distance(draw_distance);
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
            draw_sky(player.pitch, underwater);
            set_camera(&camera);
            if !underwater {
                draw_clouds(now as f32);
            }
            renderer.draw_falling_sand(&world, camera_eye);
            renderer.draw(camera_eye, view_dir, underwater, &simulation);
            if screen == Screen::Game
                && show_hud
                && let Some(hit) = pick(&world, player.eye(), direction, REACH)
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
                );
            }
        }

        ui.resize(options.gui_scale);
        match screen {
            Screen::Title | Screen::Worlds | Screen::Pause => {
                match ui.menu(
                    screen,
                    existing,
                    menu_message,
                    closing.is_some() || (confirm_exit && pending.is_some()),
                    confirm_exit,
                ) {
                    Some(MenuAction::Play) => {
                        screen = Screen::Game;
                        last_save = now;
                        confirm_exit = false;
                        set_cursor_grab(true);
                        if log_stream {
                            eprintln!("game_entered");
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
            Screen::Game if show_hud => {
                ui.hud(
                    &renderer.atlas,
                    &inventory.blocks,
                    inventory.selected,
                    now < selection_name_until,
                );
            }
            Screen::Game => {}
            Screen::Inventory => {
                ui.inventory(
                    &renderer.atlas,
                    &mut inventory,
                    &mut inventory_cursor,
                    &input,
                    &options,
                );
            }
            _ => {
                let parent = match screen {
                    Screen::Controls | Screen::Sounds | Screen::Video => Screen::Options,
                    Screen::KeyBinds | Screen::Mouse | Screen::Trackpad => Screen::Controls,
                    _ => options_origin,
                };
                if let Some(next) = ui.settings(screen, parent, in_game, &mut options) {
                    screen = next;
                }
            }
        }

        if previous_screen != screen {
            ui.change_screen(previous_screen, screen, log_stream);
        }
        if run.is_none()
            && (quit.is_some() || (previous_screen.is_settings() && !screen.is_settings()))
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
            inventory_cursor.return_item(&mut inventory);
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
                        player = data.player;
                        inventory = data.hotbar;
                        existing = true;
                    }
                    Some(Ok(None)) => {
                        world = World::generate(SEED);
                        player = Player::at_spawn(&world);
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
                    .and_then(|slot| {
                        let inventory = inventory_cursor.for_save(inventory);
                        slot.schedule(Snapshot::capture(&world, &player, inventory))
                    });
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

fn draw_sky(pitch: f32, underwater: bool) {
    if underwater {
        clear_background(Color::new(0.20, 0.43, 0.48, 1.));
        return;
    }
    clear_background(HORIZON);
    let width = screen_width();
    let height = screen_height();
    for row in 0..32 {
        let y = row as f32 / 32.0;
        let above = (pitch + (0.54 - y * 1.08)).clamp(0.0, 0.95);
        let t = (above * 1.38).min(1.0);
        let color = Color::new(
            HORIZON.r + (ZENITH.r - HORIZON.r) * t,
            HORIZON.g + (ZENITH.g - HORIZON.g) * t,
            HORIZON.b + (ZENITH.b - HORIZON.b) * t,
            1.0,
        );
        draw_rectangle(0., y * height, width, height / 32. + 1., color);
    }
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
