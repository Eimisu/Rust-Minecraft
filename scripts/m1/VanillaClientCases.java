import java.nio.file.Files;
import java.nio.file.Path;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.HexFormat;
import java.util.List;
import java.util.Locale;
import java.util.Set;
import java.util.concurrent.Callable;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.TimeUnit;

import com.mojang.blaze3d.platform.InputConstants;
import com.mojang.blaze3d.platform.SDLEventHandler;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.client.Screenshot;
import net.minecraft.client.input.MouseButtonInfo;
import net.minecraft.client.main.Main;
import net.minecraft.client.particle.ParticleEngine;
import net.minecraft.client.particle.TerrainParticle;
import net.minecraft.client.player.ClientInput;
import net.minecraft.client.resources.sounds.SoundInstance;
import net.minecraft.client.sounds.SoundEventListener;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.Identifier;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.sounds.SoundSource;
import net.minecraft.util.debugchart.SampleStorage;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.MoverType;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Input;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;
import net.minecraft.world.item.component.SwingAnimation;
import net.minecraft.world.level.ChunkPos;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.LeavesBlock;
import net.minecraft.world.level.block.LiquidBlock;
import net.minecraft.world.level.block.RotatedPillarBlock;
import net.minecraft.world.level.block.ShelfMushroomBlock;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.block.state.properties.BlockStateProperties;
import net.minecraft.world.level.gamerules.GameRules;
import net.minecraft.world.phys.BlockHitResult;
import net.minecraft.world.phys.HitResult;
import net.minecraft.world.phys.Vec3;
import org.lwjgl.sdl.SDLEvents;
import org.lwjgl.sdl.SDLVideo;
import org.lwjgl.sdl.SDL_Event;

class VanillaClientCases {
    private static final BlockPos TARGET = new BlockPos(79, 46, 79);
    private static final BlockPos PLACEMENT = TARGET.west();
    private static final Aim WEST_FACE = new Aim(77.5, 45, 79.5, -90, 0);
    private static final Aim EAST_FACE = new Aim(82.5, 45, 79.5, 90, 0);
    private static final boolean SDL_MOUSE_EVENTS = Boolean.getBoolean("rustcraft.m1.sdlMouseEvents");
    private static final boolean MOUSE_CALLBACKS = Boolean.getBoolean("rustcraft.m1.mouseCallbacks");
    private static final boolean WINDOW_MOUSE = Boolean.getBoolean("rustcraft.m1.windowMouse");
    private static final boolean PALETTE_CASES = Boolean.getBoolean("rustcraft.m1.paletteCases");
    private static final boolean BLOCK_EDGES = Boolean.getBoolean("rustcraft.m1.blockEdges");
    private static final boolean PICK_BLOCK = Boolean.getBoolean("rustcraft.m1.pickBlock");
    private static final boolean SHELF_GROWTH = Boolean.getBoolean("rustcraft.m1.shelfGrowth");
    private static final boolean SHELF_COLLISION = Boolean.getBoolean("rustcraft.m1.shelfCollision");
    private static final boolean CREATIVE_SWING = Boolean.getBoolean("rustcraft.m1.creativeSwing");
    private static final boolean BREAK_PARTICLES = Boolean.getBoolean("rustcraft.m1.breakParticles");
    private static final boolean BREAK_AUDIO = Boolean.getBoolean("rustcraft.m1.breakAudio");
    private static final boolean HAND_REFERENCE = Boolean.getBoolean("rustcraft.m1.handReference");
    private static final boolean GROUND_JUMP = Boolean.getBoolean("rustcraft.m1.groundJump");
    private static Minecraft client;

    private record Aim(double x, double y, double z, float yaw, float pitch) {}
    private record LayoutCell(BlockPos position, Block block) {}

    public static void main(String[] args) {
        Thread.ofPlatform().daemon().name("M1-case-driver").start(() -> {
            try {
                retry("world ready", () -> {
                    client = Minecraft.getInstance();
                    return client != null && client.isGameLoadFinished() && game(() ->
                        client.player != null && client.level != null && client.gameMode != null
                            && client.getSingleplayerServer() != null);
                }, 40);
                System.out.println("M1_READY width=" + game(() -> client.getWindow().getWidth())
                    + " height=" + game(() -> client.getWindow().getHeight()));
                int benchmarkSeconds = Integer.getInteger("rustcraft.m1.benchmarkSeconds", 0);
                if (benchmarkSeconds > 0) {
                    benchmark(benchmarkSeconds);
                } else if (Boolean.getBoolean("rustcraft.m1.verifyRestart")) {
                    verifyRestart();
                } else if (WINDOW_MOUSE) {
                    checkWindowMouse();
                } else if (BLOCK_EDGES) {
                    checkBlockEdges();
                } else if (PICK_BLOCK) {
                    checkPickBlock();
                } else if (SHELF_GROWTH) {
                    checkShelfGrowth();
                } else if (SHELF_COLLISION) {
                    checkShelfCollision();
                } else if (CREATIVE_SWING) {
                    checkCreativeSwing();
                } else if (BREAK_PARTICLES) {
                    checkBreakParticles();
                } else if (BREAK_AUDIO) {
                    checkBreakAudio();
                } else if (HAND_REFERENCE) {
                    captureHandReference();
                } else if (GROUND_JUMP) {
                    checkGroundJump();
                } else {
                    runCases();
                }
                System.out.println("M1_FINISHED");
            } catch (Throwable error) {
                error.printStackTrace();
                System.out.println("M1_FAILED " + error);
            } finally {
                if (client != null && client.isGameLoadFinished()) {
                    client.execute(client::stop);
                }
            }
        });
        Main.main(args);
    }

    private static <T> T game(Callable<T> action) throws Exception {
        var result = new CompletableFuture<T>();
        client.execute(() -> {
            try {
                result.complete(action.call());
            } catch (Throwable error) {
                result.completeExceptionally(error);
            }
        });
        return result.get(5, TimeUnit.SECONDS);
    }

    private static <T> T server(Callable<T> action) throws Exception {
        var result = new CompletableFuture<T>();
        client.getSingleplayerServer().execute(() -> {
            try {
                result.complete(action.call());
            } catch (Throwable error) {
                result.completeExceptionally(error);
            }
        });
        return result.get(5, TimeUnit.SECONDS);
    }

    private static ServerPlayer player() {
        return client.getSingleplayerServer().getPlayerList().getPlayers().getFirst();
    }

    private static void retry(String name, Callable<Boolean> predicate, int seconds) throws Exception {
        long deadline = System.nanoTime() + TimeUnit.SECONDS.toNanos(seconds);
        do {
            if (predicate.call()) return;
            Thread.sleep(50);
        } while (System.nanoTime() < deadline);
        throw new AssertionError("Timeout: " + name);
    }

    private static void check(String name, boolean passed, Object observation) {
        System.out.println("M1_CASE " + name + " " + (passed ? "passed " : "failed ") + observation);
        if (!passed) throw new AssertionError(name);
    }

    private static void prepare(double x, Item item) throws Exception {
        prepare(new Aim(x, 45, 79.5, -90, 0), item, Direction.WEST);
    }

    private static void prepare(Aim aim, Item item, Direction face) throws Exception {
        BlockPos destination = TARGET.relative(face);
        server(() -> {
            var player = player();
            var level = player.level();
            for (int i = 72; i <= 80; i++) {
                level.setBlockAndUpdate(new BlockPos(i, 44, 79), Blocks.STONE.defaultBlockState());
                level.setBlockAndUpdate(new BlockPos(i, 45, 79), Blocks.AIR.defaultBlockState());
                level.setBlockAndUpdate(new BlockPos(i, 46, 79), Blocks.AIR.defaultBlockState());
            }
            level.setBlockAndUpdate(destination, Blocks.AIR.defaultBlockState());
            level.setBlockAndUpdate(BlockPos.containing(aim.x(), aim.y() - 1, aim.z()),
                Blocks.STONE.defaultBlockState());
            level.setBlockAndUpdate(TARGET, Blocks.STONE.defaultBlockState());
            return null;
        });
        equipAndMove(aim, item);
        retry("fixture blocks", () -> game(() -> client.level.getBlockState(TARGET).is(Blocks.STONE)
            && client.level.getBlockState(destination).isAir()), 6);
    }

    private static void equipAndMove(Aim aim, Item item) throws Exception {
        server(() -> {
            var player = player();
            player.getInventory().setSelectedSlot(0);
            player.getInventory().setItem(0, new ItemStack(item));
            return null;
        });
        game(() -> {
            client.player.getInventory().setSelectedSlot(0);
            client.player.getInventory().setItem(0, new ItemStack(item));
            return null;
        });
        move(aim);
        retry("client selected item", () -> game(() -> client.player.getMainHandItem().is(item)), 6);
    }

    private static void move(Aim aim) throws Exception {
        server(() -> {
            var player = player();
            player.teleportTo(player.level(), aim.x(), aim.y(), aim.z(), Set.of(), aim.yaw(), aim.pitch(), true);
            return null;
        });
        try {
            retry("client received teleport", () -> game(() ->
                Math.abs(client.player.getX() - aim.x()) < 0.001
                && Math.abs(client.player.getZ() - aim.z()) < 0.001
                && Math.abs(client.player.getYRot() - aim.yaw()) < 0.001
                && Math.abs(client.player.getXRot() - aim.pitch()) < 0.001), 8);
        } catch (AssertionError failure) {
            System.out.println("M1_FIXTURE " + game(() ->
                "x=" + client.player.getX() + " y=" + client.player.getY()
                + " z=" + client.player.getZ() + " yaw=" + client.player.getYRot()
                + " pitch=" + client.player.getXRot()));
            throw failure;
        }
    }

    private static BlockHitResult hit() throws Exception {
        return game(() -> (BlockHitResult) client.hitResult);
    }

    private static void assertHit(String name, BlockPos expected) throws Exception {
        retry(name, () -> game(() -> client.hitResult != null), 3);
        Thread.sleep(200);
        var actual = hit();
        check(name, expected == null ? actual.getType() == HitResult.Type.MISS
            : actual.getType() == HitResult.Type.BLOCK && actual.getBlockPos().equals(expected),
            actual.getType() + " " + actual.getBlockPos().toShortString() + " " + actual.getDirection());
    }

    private static InteractionResult place() throws Exception {
        var result = game(() -> client.gameMode.useItemOn(client.player,
            InteractionHand.MAIN_HAND, (BlockHitResult) client.hitResult));
        System.out.println("M1_USE_RESULT " + result);
        return result;
    }

    private static void breakPickedBlock() throws Exception {
        game(() -> {
            var target = (BlockHitResult) client.hitResult;
            return client.gameMode.startDestroyBlock(target.getBlockPos(), target.getDirection());
        });
    }

    private static BlockState serverBlock(BlockPos pos) throws Exception {
        return server(() -> player().level().getBlockState(pos));
    }

    private static void waitBlock(String name, BlockPos pos, Block expected) throws Exception {
        retry(name, () -> serverBlock(pos).is(expected)
            && game(() -> client.level.getBlockState(pos).is(expected)), 6);
        check(name, true, serverBlock(pos));
    }

    private static void runCases() throws Exception {
        prepare(74.01, Items.GLASS);
        assertHit("creative_pick_inside_4_99", TARGET);
        prepare(73.99, Items.GLASS);
        assertHit("creative_pick_outside_5_01", null);
        checkPickEdges();
        checkDistanceActions();

        prepare(78.5, Items.GLASS);
        assertHit("occupied_target_hit", TARGET);
        placeForOccupancy();
        Thread.sleep(400);
        var occupied = serverBlock(PLACEMENT);
        check("occupied_glass_rejected", occupied.isAir(), occupied);

        prepare(77.695, Items.GLASS);
        assertHit("narrow_gap_target_hit", TARGET);
        placeForOccupancy();
        waitBlock("narrow_gap_glass_placed", PLACEMENT, Blocks.GLASS);

        prepare(77.5, Items.GLASS);
        assertHit("clear_target_hit", TARGET);
        place();
        waitBlock("same_chunk_glass_placed", PLACEMENT, Blocks.GLASS);
        assertHit("glass_occludes_stone", PLACEMENT);
        breakPickedBlock();
        waitBlock("same_chunk_glass_broken", PLACEMENT, Blocks.AIR);
        check("stone_remained", serverBlock(TARGET).is(Blocks.STONE), serverBlock(TARGET));

        prepare(77.5, Items.POPLAR_LOG);
        assertHit("poplar_target_hit", TARGET);
        place();
        waitBlock("poplar_placed_on_west_face", PLACEMENT, Blocks.POPLAR_LOG);
        var log = serverBlock(PLACEMENT);
        check("poplar_axis_x", log.getValue(RotatedPillarBlock.AXIS).getName().equals("x"), log);
        checkPoplarAxis(new Aim(77.5, 47, 79.5, -90, 37), Direction.UP);
        checkPoplarAxis(new Aim(79.5, 45, 77.5, 0, 0), Direction.NORTH);
        checkChunkRoundTrip();
        checkRedShrub();
        checkSolidWalls();
        checkWaterFlow();
        if (SDL_MOUSE_EVENTS || PALETTE_CASES) {
            checkPalette();
        }
        equipAndMove(EAST_FACE, Items.GLASS);
        assertHit("restart_checkpoint_hit", TARGET);
        place();
        waitBlock("restart_checkpoint_cross_chunk_glass", TARGET.east(), Blocks.GLASS);
        checkCheckpoint("before_exit");
    }

    private static void checkPickEdges() throws Exception {
        server(() -> {
            var level = player().level();
            for (int x = 73; x <= 80; x++) {
                for (int z = 78; z <= 80; z++) {
                    level.setBlockAndUpdate(new BlockPos(x, 44, z), Blocks.STONE.defaultBlockState());
                    for (int y = 45; y <= 48; y++) {
                        var pos = new BlockPos(x, y, z);
                        var block = pos.equals(TARGET) ? Blocks.STONE : Blocks.AIR;
                        level.setBlockAndUpdate(pos, block.defaultBlockState());
                    }
                }
            }
            return null;
        });
        waitBlock("pick_fixture_ready", TARGET, Blocks.STONE);
        checkPickRay("pick_north_edge_inside", new Aim(77.5, 45, 79.01, -90, 0), true);
        checkPickRay("pick_north_edge_outside", new Aim(77.5, 45, 78.99, -90, 0), false);
        checkPickRay("pick_south_edge_inside", new Aim(77.5, 45, 79.99, -90, 0), true);
        checkPickRay("pick_south_edge_outside", new Aim(77.5, 45, 80.01, -90, 0), false);
        checkPickRay("pick_top_edge_inside", topEdgeAim(46.99), true);
        checkPickRay("pick_top_edge_outside", topEdgeAim(47.01), false);
        checkPickRay("pick_distance_inside", new Aim(74.01, 45, 79.5, -90, 0), true);
        checkPickRay("pick_distance_outside", new Aim(73.99, 45, 79.5, -90, 0), false);
    }

    private static void checkDistanceActions() throws Exception {
        prepare(74.01, Items.GLASS);
        assertHit("action_distance_inside_hit", TARGET);
        clickBinding(client.options.keyUse);
        waitBlock("action_reachable_glass_placed", PLACEMENT, Blocks.GLASS);

        // Clear the placement cell before attacking the original target at the same distance.
        prepare(74.01, Items.GLASS);
        assertHit("attack_distance_inside_hit", TARGET);
        clickBinding(client.options.keyAttack);
        waitBlock("action_reachable_stone_broken", TARGET, Blocks.AIR);

        prepare(73.99, Items.GLASS);
        assertHit("action_distance_outside_miss", null);
        clickBinding(client.options.keyUse);
        Thread.sleep(350);
        waitBlock("action_unreachable_glass_not_placed", PLACEMENT, Blocks.AIR);
        clickBinding(client.options.keyAttack);
        Thread.sleep(350);
        waitBlock("action_unreachable_stone_retained", TARGET, Blocks.STONE);
    }

    private static void clickBinding(KeyMapping binding) throws Exception {
        if (SDL_MOUSE_EVENTS) {
            clickSdlBinding(binding);
            return;
        }
        game(() -> {
            if (!binding.isDefault() || client.gui.screen() != null || client.isPaused()) {
                throw new IllegalStateException("Expected default in-world binding " + binding.getName());
            }
            if (MOUSE_CALLBACKS) {
                boolean attack = binding == client.options.keyAttack;
                if (!attack && binding != client.options.keyUse) {
                    throw new IllegalArgumentException("No mouse case for " + binding.getName());
                }
                var mouse = client.mouseHandler;
                if (!mouse.isMouseGrabbed()) {
                    throw new IllegalStateException("Expected captured gameplay mouse");
                }
                var button = new MouseButtonInfo(
                    attack ? InputConstants.MOUSE_BUTTON_LEFT : InputConstants.MOUSE_BUTTON_RIGHT, 0);
                long window = client.getWindow().handle();
                mouse.onButton(window, button, InputConstants.PRESS);
                boolean pressed = attack ? mouse.isLeftPressed() : mouse.isRightPressed();
                mouse.onButton(window, button, InputConstants.RELEASE);
                boolean released = !(attack ? mouse.isLeftPressed() : mouse.isRightPressed());
                if (!pressed || !released) {
                    throw new IllegalStateException("Mouse callback did not update " + binding.getName());
                }
                System.out.println("M1_MOUSE_CALLBACK " + binding.getName());
            } else {
                KeyMapping.click(binding.getDefaultKey());
            }
            return null;
        });
    }

    private record WindowClick(String name, double x, boolean attack, boolean inReach,
                               BlockPos changed, Block expected) {}

    private static void checkWindowMouse() throws Exception {
        var cases = List.of(
            new WindowClick("place_4_99", 74.01, false, true, PLACEMENT, Blocks.GLASS),
            new WindowClick("break_4_99", 74.01, true, true, TARGET, Blocks.AIR),
            new WindowClick("place_5_01", 73.99, false, false, PLACEMENT, Blocks.AIR),
            new WindowClick("break_5_01", 73.99, true, false, TARGET, Blocks.STONE),
            new WindowClick("occupied_place", 78.5, false, true, PLACEMENT, Blocks.AIR),
            new WindowClick("narrow_gap_place", 77.695, false, true, PLACEMENT, Blocks.GLASS)
        );
        for (var scenario : cases) {
            prepare(scenario.x(), Items.GLASS);
            assertHit(scenario.name() + "_ray", scenario.inReach() ? TARGET : null);
            retry("active captured gameplay window", () -> game(() ->
                client.gui.screen() == null && !client.isPaused() && client.mouseHandler.isMouseGrabbed()
                && (scenario.attack() ? client.options.keyAttack : client.options.keyUse).isDefault()
                && !client.mouseHandler.isLeftPressed() && !client.mouseHandler.isRightPressed()), 25);
            System.out.println("M1_WINDOW_AWAIT " + scenario.name()
                + " button=" + (scenario.attack() ? "left" : "right"));
            Callable<Boolean> pressed = () -> game(() -> scenario.attack()
                ? client.mouseHandler.isLeftPressed() : client.mouseHandler.isRightPressed());
            retry("window press " + scenario.name(), pressed, 55);
            retry("window release " + scenario.name(), () -> !pressed.call(), 8);
            System.out.println("M1_WINDOW_BUTTON " + scenario.name());
            Thread.sleep(400);
            waitBlock(scenario.name() + "_state", scenario.changed(), scenario.expected());
        }
    }

    private static void clickSdlBinding(KeyMapping binding) throws Exception {
        boolean attack = binding == client.options.keyAttack;
        if (!attack && binding != client.options.keyUse) {
            throw new IllegalArgumentException("No mouse case for " + binding.getName());
        }
        byte button = (byte) (attack ? InputConstants.MOUSE_BUTTON_LEFT : InputConstants.MOUSE_BUTTON_RIGHT);
        game(() -> {
            if (!binding.isDefault() || client.gui.screen() != null || client.isPaused()
                || !client.mouseHandler.isMouseGrabbed()) {
                throw new IllegalStateException("Expected default in-world mouse binding " + binding.getName());
            }
            sendMouseButton(button, true);
            return null;
        });
        retry("SDL press " + binding.getName(), () -> game(() ->
            attack ? client.mouseHandler.isLeftPressed() : client.mouseHandler.isRightPressed()), 3);
        game(() -> {
            sendMouseButton(button, false);
            return null;
        });
        retry("SDL release " + binding.getName(), () -> game(() ->
            !(attack ? client.mouseHandler.isLeftPressed() : client.mouseHandler.isRightPressed())), 3);
        System.out.println("M1_SDL_MOUSE_EVENT " + binding.getName());
    }

    private static void sendMouseButton(byte button, boolean down) {
        var window = client.getWindow();
        try (var event = SDL_Event.calloc()) {
            event.button().type(down ? SDLEvents.SDL_EVENT_MOUSE_BUTTON_DOWN : SDLEvents.SDL_EVENT_MOUSE_BUTTON_UP)
                .windowID(SDLVideo.SDL_GetWindowID(window.handle())).button(button)
                .down(down).clicks((byte) 1);
            if (SDLEvents.SDL_GetWindowFromEvent(event) != window.handle()) {
                throw new IllegalStateException("SDL did not resolve the current game window");
            }
            if (!SDLEvents.SDL_PushEvent(event)) {
                throw new IllegalStateException("SDL rejected mouse button event");
            }
        }
        new SDLEventHandler(client, window).pollEvents();
    }

    private static void placeForOccupancy() throws Exception {
        if (MOUSE_CALLBACKS || SDL_MOUSE_EVENTS) {
            clickBinding(client.options.keyUse);
        } else {
            place();
        }
    }

    private static Aim topEdgeAim(double targetY) {
        return new Aim(77.5, 45, 79.5, -90, (float) -Math.toDegrees(Math.atan2(targetY - 46.62, 1.5)));
    }

    private static void checkPickRay(String name, Aim aim, boolean expectedHit) throws Exception {
        move(aim);
        Thread.sleep(200);
        game(() -> {
            var actual = (BlockHitResult) client.hitResult;
            var eye = client.player.getEyePosition();
            var direction = client.player.getViewVector(1);
            boolean hit = actual.getType() == HitResult.Type.BLOCK;
            String result = hit ? "block:" + actual.getBlockPos().toShortString().replace(" ", "")
                + "/" + actual.getBlockPos().relative(actual.getDirection()).toShortString().replace(" ", "")
                : "miss";
            boolean matches = expectedHit
                ? hit && actual.getBlockPos().equals(TARGET) && actual.getDirection() == Direction.WEST
                : !hit;
            check(name, matches, "eye=" + eye.x + "," + eye.y + "," + eye.z
                + " direction=" + direction.x + "," + direction.y + "," + direction.z
                + " reach=" + client.player.blockInteractionRange() + " result=" + result);
            return null;
        });
    }

    private static void checkCheckpoint(String stage) throws Exception {
        var positions = List.of(TARGET, TARGET.east(), TARGET.above(), TARGET.north());
        var expected = List.of(Blocks.STONE.defaultBlockState(), Blocks.GLASS.defaultBlockState(),
            Blocks.POPLAR_LOG.defaultBlockState(),
            Blocks.POPLAR_LOG.defaultBlockState().setValue(RotatedPillarBlock.AXIS, Direction.Axis.Z));
        var serverStates = server(() -> positions.stream().map(player().level()::getBlockState).toList());
        var clientStates = game(() -> positions.stream().map(client.level::getBlockState).toList());
        check("checkpoint_states_" + stage, expected.equals(serverStates) && expected.equals(clientStates),
            "server=" + serverStates + " client=" + clientStates);
        check("checkpoint_player_" + stage,
            server(() -> matchesCheckpoint(player())) && game(() -> matchesCheckpoint(client.player)),
            "position=82.5,45,79.5 yaw=90 pitch=0 held=glass");
    }

    private static boolean matchesCheckpoint(net.minecraft.world.entity.player.Player player) {
        return Math.abs(player.getX() - EAST_FACE.x()) < 0.001
            && Math.abs(player.getY() - EAST_FACE.y()) < 0.001
            && Math.abs(player.getZ() - EAST_FACE.z()) < 0.001
            && Math.abs(player.getYRot() - EAST_FACE.yaw()) < 0.001
            && Math.abs(player.getXRot() - EAST_FACE.pitch()) < 0.001
            && player.getInventory().getSelectedSlot() == 0
            && player.getMainHandItem().is(Items.GLASS);
    }

    private static void verifyRestart() throws Exception {
        retry("restart chunks arrived", VanillaClientCases::clientChunksResident, 15);
        checkCheckpoint("after_restart");
        assertHit("restart_checkpoint_glass_hit", TARGET.east());
    }

    private static void benchmark(int seconds) throws Exception {
        String layoutPath = System.getProperty("rustcraft.m1.benchmarkLayout");
        List<LayoutCell> layout = layoutPath == null ? List.of() : prepareBenchmarkLayout(Path.of(layoutPath));
        if (layout.isEmpty()) prepare(WEST_FACE, Items.GLASS, Direction.WEST);
        System.out.println("M1_BENCHMARK_CONFIG " + game(() ->
            "width=" + client.getWindow().getWidth() + " height=" + client.getWindow().getHeight()
                + " vsync=" + client.options.enableVsync().get()
                + " render_distance=" + client.options.renderDistance().get()
                + " simulation_distance=" + client.options.simulationDistance().get()
                + " fov=" + client.options.fov().get()
                + " fps_limit=" + client.options.framerateLimit().get()
                + " paused=" + client.isPaused()));
        var loggerField = client.getDebugOverlay().getClass().getDeclaredField("frameTimeLogger");
        loggerField.setAccessible(true);
        var logger = (SampleStorage) loggerField.get(client.getDebugOverlay());
        Thread.sleep(10_000);
        if (!layout.isEmpty()) {
            verifyBenchmarkLayout(layout, "before");
            captureBenchmarkFrame();
        }
        var frames = new ArrayList<Long>(seconds * 60);
        long start = game(() -> {
            logger.reset();
            System.out.println("M1_BENCHMARK_START");
            return System.nanoTime();
        });
        long end;
        do {
            Thread.sleep(500);
            end = game(() -> {
                int count = logger.size();
                if (count >= logger.capacity() || client.isPaused()) {
                    throw new IllegalStateException("Frame logger filled or world paused");
                }
                for (int index = 0; index < count; index++) {
                    frames.add(logger.get(index));
                }
                logger.reset();
                return System.nanoTime();
            });
        } while (end - start < TimeUnit.SECONDS.toNanos(seconds));
        System.out.println("M1_BENCHMARK_END elapsed_ns=" + (end - start));
        if (!layout.isEmpty()) verifyBenchmarkLayout(layout, "after");
        var csv = new StringBuilder("elapsed_s,frame_ms\n");
        long elapsed = 0;
        for (long nanos : frames) {
            elapsed += nanos;
            csv.append(String.format(Locale.ROOT, "%.9f,%.6f%n", elapsed / 1e9, nanos / 1e6));
        }
        Files.writeString(Path.of("frames.csv"), csv);
        System.out.println("M1_BENCHMARK_COMPLETE frames=" + frames.size());
    }

    private static List<LayoutCell> prepareBenchmarkLayout(Path path) throws Exception {
        byte[] input = Files.readAllBytes(path);
        var cells = new ArrayList<LayoutCell>();
        for (String line : Files.readAllLines(path)) {
            String[] columns = line.split("\t");
            var block = BuiltInRegistries.BLOCK.getValue(Identifier.withDefaultNamespace(columns[3]));
            if (block == null) throw new IllegalArgumentException("Unknown fixture block " + columns[3]);
            cells.add(new LayoutCell(new BlockPos(Integer.parseInt(columns[0]), Integer.parseInt(columns[1]),
                Integer.parseInt(columns[2])), block));
        }
        if (cells.isEmpty()) throw new IllegalArgumentException("Empty benchmark layout");
        server(() -> {
            var level = player().level();
            var gameServer = client.getSingleplayerServer();
            level.getGameRules().set(GameRules.SPAWN_MOBS, false, gameServer);
            level.getGameRules().set(GameRules.RANDOM_TICK_SPEED, 0, gameServer);
            for (var cell : cells) level.setBlockAndUpdate(cell.position(), cell.block().defaultBlockState());
            return null;
        });
        equipAndMove(WEST_FACE, Items.GRASS_BLOCK);
        retry("benchmark layout arrives", () -> game(() -> cells.stream().allMatch(cell ->
            cell.block().defaultBlockState().equals(client.level.getBlockState(cell.position())))), 12);
        System.out.println("M1_BENCHMARK_LAYOUT cells=" + cells.size() + " sha256="
            + HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(input)));
        return cells;
    }

    private static void verifyBenchmarkLayout(List<LayoutCell> cells, String phase) throws Exception {
        boolean serverMatches = server(() -> cells.stream().allMatch(cell ->
            cell.block().defaultBlockState().equals(player().level().getBlockState(cell.position()))));
        boolean clientMatches = game(() -> cells.stream().allMatch(cell ->
            cell.block().defaultBlockState().equals(client.level.getBlockState(cell.position()))));
        if (!serverMatches || !clientMatches) throw new IllegalStateException("Benchmark layout changed: " + phase);
        System.out.println("M1_BENCHMARK_POSE " + phase + " " + game(() -> {
            var camera = client.gameRenderer.mainCamera();
            var point = camera.position();
            return String.format(Locale.ROOT, "%.6f %.6f %.6f %.6f %.6f", point.x, point.y, point.z,
                camera.yRot(), camera.xRot());
        }));
    }

    private static void captureBenchmarkFrame() throws Exception {
        captureFrame("frame.png");
    }

    private static void captureFrame(String filename) throws Exception {
        var captured = new CompletableFuture<Void>();
        game(() -> {
            Screenshot.takeScreenshot(client.gameRenderer.mainRenderTarget(), image -> {
                try (image) {
                    image.writeToFile(Path.of(filename));
                    captured.complete(null);
                } catch (Exception failure) {
                    captured.completeExceptionally(failure);
                }
            });
            return null;
        });
        captured.get(8, TimeUnit.SECONDS);
    }

    private static void captureHandReference() throws Exception {
        prepare(WEST_FACE, Items.AIR, Direction.WEST);
        var backdrop = BuiltInRegistries.BLOCK.getValue(Identifier.withDefaultNamespace("orange_concrete"));
        if (backdrop == null || backdrop == Blocks.AIR) {
            throw new IllegalStateException("Missing the orange concrete reference block");
        }
        server(() -> {
            var level = player().level();
            for (int y = 42; y <= 50; y++) {
                for (int z = 75; z <= 84; z++) {
                    for (int x = 78; x <= 79; x++) {
                        level.setBlockAndUpdate(new BlockPos(x, y, z), Blocks.AIR.defaultBlockState());
                    }
                    level.setBlockAndUpdate(new BlockPos(80, y, z), backdrop.defaultBlockState());
                }
            }
            return null;
        });
        game(() -> {
            client.options.mainHand().set(net.minecraft.world.entity.HumanoidArm.RIGHT);
            client.options.bobView().set(false);
            return null;
        });
        retry("in-game hand backdrop", () -> game(() -> client.gui.screen() == null
            && client.player.getMainHandItem().isEmpty()
            && client.level.getBlockState(new BlockPos(80, 46, 79)).is(backdrop)), 8);
        Thread.sleep(650);
        captureFrame("empty.png");
        check("hand_empty", Files.size(Path.of("empty.png")) > 0, "empty.png");
        game(() -> {
            client.options.vignette().set(false);
            return null;
        });
        Thread.sleep(250);
        captureFrame("empty-light.png");
        check("hand_empty_light", Files.size(Path.of("empty-light.png")) > 0, "empty-light.png");
        equipAndMove(WEST_FACE, Items.STONE);
        Thread.sleep(650);
        captureFrame("stone-light.png");
        check("hand_stone_light", Files.size(Path.of("stone-light.png")) > 0, "stone-light.png");
        game(() -> {
            client.options.vignette().set(true);
            return null;
        });
        Thread.sleep(250);
        captureFrame("stone.png");
        check("hand_stone", Files.size(Path.of("stone.png")) > 0, "stone.png");
        server(() -> {
            var level = player().level();
            for (int y = 42; y <= 50; y++) {
                for (int z = 75; z <= 81; z++) {
                    level.setBlockAndUpdate(new BlockPos(80, y, z), Blocks.AIR.defaultBlockState());
                }
                for (int x = 73; x <= 82; x++) {
                    for (int z = 80; z <= 81; z++) {
                        level.setBlockAndUpdate(new BlockPos(x, y, z), Blocks.AIR.defaultBlockState());
                    }
                    level.setBlockAndUpdate(new BlockPos(x, y, 82), backdrop.defaultBlockState());
                }
            }
            return null;
        });
        game(() -> {
            client.options.vignette().set(false);
            return null;
        });
        var south = new Aim(WEST_FACE.x(), WEST_FACE.y(), WEST_FACE.z(), 0, 0);
        equipAndMove(south, Items.AIR);
        retry("south hand backdrop", () -> game(() -> client.level
            .getBlockState(new BlockPos(77, 46, 82)).is(backdrop)), 8);
        Thread.sleep(650);
        captureFrame("empty-south.png");
        check("hand_empty_south", Files.size(Path.of("empty-south.png")) > 0, "empty-south.png");
        equipAndMove(south, Items.STONE);
        Thread.sleep(650);
        captureFrame("stone-south.png");
        check("hand_stone_south", Files.size(Path.of("stone-south.png")) > 0, "stone-south.png");
    }

    private static void checkPoplarAxis(Aim aim, Direction face) throws Exception {
        String axis = face.getAxis().getName();
        prepare(aim, Items.POPLAR_LOG, face);
        assertHit("poplar_target_" + axis, TARGET);
        var hit = hit();
        check("poplar_face_" + axis, hit.getDirection() == face, hit.getDirection());
        place();
        var position = TARGET.relative(face);
        waitBlock("poplar_placed_" + axis, position, Blocks.POPLAR_LOG);
        var log = serverBlock(position);
        check("poplar_axis_" + axis, log.getValue(RotatedPillarBlock.AXIS) == face.getAxis(), log);
    }

    private static boolean clientChunksResident() throws Exception {
        return game(() -> client.level.getChunkSource().getChunk(4, 4, false) != null
            && client.level.getChunkSource().getChunk(5, 4, false) != null);
    }

    private static boolean serverChunksResident() throws Exception {
        return server(() -> player().level().getChunkSource().getChunkNow(4, 4) != null
            && player().level().getChunkSource().getChunkNow(5, 4) != null);
    }

    private static void checkChunkRoundTrip() throws Exception {
        // Prevent age changes during the trip so the saved block states can be compared exactly.
        server(() -> {
            player().level().getGameRules().set(GameRules.RANDOM_TICK_SPEED, 0, client.getSingleplayerServer());
            return null;
        });
        prepare(WEST_FACE, Items.SHELF_MUSHROOM, Direction.WEST);
        assertHit("shelf_support_hit", TARGET);
        place();
        waitBlock("shelf_placed", PLACEMENT, Blocks.SHELF_MUSHROOM);
        var shelf = serverBlock(PLACEMENT);
        check("shelf_age_and_facing", shelf.getValue(ShelfMushroomBlock.AGE) == 0
            && shelf.getValue(BlockStateProperties.HORIZONTAL_FACING) == Direction.WEST, shelf);

        var across = TARGET.east();
        server(() -> {
            player().level().setBlockAndUpdate(new BlockPos(82, 44, 79), Blocks.STONE.defaultBlockState());
            return null;
        });
        equipAndMove(EAST_FACE, Items.GLASS);
        assertHit("cross_chunk_support_hit", TARGET);
        place();
        waitBlock("cross_chunk_glass_placed", across, Blocks.GLASS);
        var before = List.of(shelf, serverBlock(TARGET), serverBlock(across));
        check("round_trip_chunks_loaded", clientChunksResident() && serverChunksResident(), "4,4 5,4");

        // Leave both the configured view distance and the server's surrounding chunk ticket margin.
        move(new Aim(1032.5, 45, 79.5, -90, 0));
        retry("both client chunks absent", () -> game(() -> client.level.getChunkSource().getChunk(4, 4, false) == null
            && client.level.getChunkSource().getChunk(5, 4, false) == null), 18);
        check("round_trip_client_evicted", true, "4,4 5,4");
        try {
            retry("both server chunks absent", () -> server(() -> {
                var chunks = player().level().getChunkSource();
                return chunks.getChunkNow(4, 4) == null && chunks.getChunkNow(5, 4) == null
                    && chunks.chunkMap.getUpdatingChunkIfPresent(ChunkPos.pack(4, 4)) == null
                    && chunks.chunkMap.getUpdatingChunkIfPresent(ChunkPos.pack(5, 4)) == null;
            }), 24);
        } catch (AssertionError failure) {
            System.out.println("M1_CHUNK_DIAGNOSTICS " + server(() -> {
                var chunks = player().level().getChunkSource();
                return "4,4=" + chunks.getChunkDebugData(new ChunkPos(4, 4))
                    + " 5,4=" + chunks.getChunkDebugData(new ChunkPos(5, 4))
                    + " player_x=" + player().getX();
            }));
            throw failure;
        }
        check("round_trip_server_evicted", true, "4,4 5,4 absent from full and updating chunk maps");
        move(WEST_FACE);
        retry("both chunks reloaded", () -> clientChunksResident() && serverChunksResident(), 24);
        check("round_trip_chunks_reloaded", true, "4,4 5,4");
        var clientAfter = game(() -> List.of(client.level.getBlockState(PLACEMENT),
            client.level.getBlockState(TARGET), client.level.getBlockState(across)));
        var serverAfter = server(() -> List.of(player().level().getBlockState(PLACEMENT),
            player().level().getBlockState(TARGET), player().level().getBlockState(across)));
        check("round_trip_states_restored", before.equals(clientAfter) && before.equals(serverAfter), serverAfter);

        move(EAST_FACE);
        assertHit("round_trip_glass_hit", across);
        breakPickedBlock();
        waitBlock("round_trip_glass_broken", across, Blocks.AIR);
        assertHit("shelf_support_hit_from_east", TARGET);
        breakPickedBlock();
        waitBlock("shelf_support_broken", TARGET, Blocks.AIR);
        waitBlock("shelf_removed_without_support", PLACEMENT, Blocks.AIR);
    }

    private static void checkWaterFlow() throws Exception {
        prepare(WEST_FACE, Items.WATER_BUCKET, Direction.WEST);
        assertHit("water_support_hit", TARGET);
        var result = game(() -> client.gameMode.useItem(client.player, InteractionHand.MAIN_HAND));
        System.out.println("M1_BUCKET_RESULT " + result);
        waitBlock("water_bucket_placed", PLACEMENT, Blocks.WATER);
        var source = serverBlock(PLACEMENT);
        check("water_source_level_0", source.getValue(LiquidBlock.LEVEL) == 0 && source.getFluidState().isSource(),
            source);
        waitBlock("water_flows_down", PLACEMENT.below(), Blocks.WATER);
        var flowing = serverBlock(PLACEMENT.below());
        check("water_below_is_flowing", !flowing.getFluidState().isSource() && flowing.getValue(LiquidBlock.LEVEL) > 0,
            flowing);
        var sideways = PLACEMENT.below().west();
        waitBlock("water_spreads_sideways_on_stone", sideways, Blocks.WATER);
        var spread = serverBlock(sideways);
        check("water_sideways_is_flowing", !spread.getFluidState().isSource()
            && spread.getValue(LiquidBlock.LEVEL) > 0, spread);
    }

    private static void checkShelfCollision() throws Exception {
        var support = TARGET.east();
        prepare(WEST_FACE, Items.SHELF_MUSHROOM, Direction.WEST);
        server(() -> {
            var level = player().level();
            level.setBlockAndUpdate(support, Blocks.STONE.defaultBlockState());
            level.setBlockAndUpdate(TARGET, Blocks.AIR.defaultBlockState());
            return null;
        });
        waitBlock("shelf_collision_fixture_ready", TARGET, Blocks.AIR);
        assertHit("shelf_collision_support_hit", support);
        place();
        waitBlock("shelf_collision_placed", TARGET, Blocks.SHELF_MUSHROOM);
        var shelf = serverBlock(TARGET);
        check("shelf_collision_facing", shelf.getValue(ShelfMushroomBlock.AGE) == 0
            && shelf.getValue(BlockStateProperties.HORIZONTAL_FACING) == Direction.WEST, shelf);

        for (double height : new double[] {45.0, 46.72}) {
            boolean low = height == 45.0;
            double endX = server(() -> {
                var player = player();
                try {
                    player.setPos(WEST_FACE.x(), height, WEST_FACE.z());
                    player.move(MoverType.SELF, new Vec3(3.0, 0, 0));
                    if (Math.abs(player.getY() - height) > .001) throw new AssertionError("Vertical drift");
                    return player.getX();
                } finally {
                    player.setPos(WEST_FACE.x(), WEST_FACE.y(), WEST_FACE.z());
                }
            });
            check(low ? "shelf_collision_cap_blocks" : "shelf_collision_above_cap_clears",
                low ? endX >= 79.15 && endX < 79.32 : endX > 79.50 && endX < 79.80,
                "start_x=" + WEST_FACE.x() + " y=" + height + " end_x=" + endX + " support_x=80");
        }
    }

    private static void checkGroundJump() throws Exception {
        var floor = new BlockPos(77, 44, 79);
        for (String scenario : List.of("tap", "held", "ceiling")) {
            boolean ceiling = scenario.equals("ceiling");
            server(() -> {
                var level = player().level();
                level.setBlockAndUpdate(floor, Blocks.STONE.defaultBlockState());
                level.setBlockAndUpdate(floor.above(), Blocks.AIR.defaultBlockState());
                level.setBlockAndUpdate(floor.above(2), Blocks.AIR.defaultBlockState());
                level.setBlockAndUpdate(floor.above(3),
                    (ceiling ? Blocks.STONE : Blocks.AIR).defaultBlockState());
                return null;
            });
            move(WEST_FACE);
            retry("ground jump fixture " + scenario, () -> game(() -> client.gui.screen() == null
                && client.player.onGround() && !client.player.getAbilities().flying
                && client.level.getBlockState(floor).is(Blocks.STONE)
                && client.level.getBlockState(floor.above(3)).is(ceiling ? Blocks.STONE : Blocks.AIR)), 8);
            var heights = new ArrayList<Double>();
            var completed = new CompletableFuture<Boolean>();
            int heldTicks = scenario.equals("held") ? 26 : 1;
            try {
                game(() -> {
                    var player = client.player;
                    var original = player.input;
                    player.input = new ClientInput() {
                        @Override
                        public void tick() {
                            int tick = heights.size();
                            double height = player.getY() - WEST_FACE.y();
                            System.out.printf(Locale.ROOT, "M1_JUMP %s %d %.9f %s%n",
                                scenario, tick, height, player.onGround());
                            heights.add(height);
                            keyPresses = new Input(false, false, false, false, tick < heldTicks, false, false);
                            if (tick == 32) {
                                player.input = original;
                                completed.complete(!player.getAbilities().flying);
                            }
                        }
                    };
                    return null;
                });
                check("jump_" + scenario + "_ground_mode", completed.get(8, TimeUnit.SECONDS), "33 samples");
            } catch (Exception failure) {
                throw new IllegalStateException("Could not sample " + scenario, failure);
            }
        }
    }

    private static void checkShelfGrowth() throws Exception {
        prepare(WEST_FACE, Items.SHELF_MUSHROOM, Direction.WEST);
        assertHit("shelf_growth_support_hit", TARGET);
        place();
        waitBlock("shelf_growth_placed", PLACEMENT, Blocks.SHELF_MUSHROOM);
        var young = serverBlock(PLACEMENT);
        check("shelf_growth_initial_state", young.getValue(ShelfMushroomBlock.AGE) == 0
            && young.getValue(BlockStateProperties.HORIZONTAL_FACING) == Direction.WEST, young);

        var integratedServer = client.getSingleplayerServer();
        int startTick = server(() -> {
            player().level().getGameRules().set(GameRules.RANDOM_TICK_SPEED, 128, integratedServer);
            return integratedServer.getTickCount();
        });
        retry("40 live server ticks", () -> server(integratedServer::getTickCount) - startTick >= 40, 10);
        var afterTicks = serverBlock(PLACEMENT);
        check("shelf_growth_no_random_tick", !young.isRandomlyTicking() && young.equals(afterTicks),
            "randomTickSpeed=128 elapsedTicks=" + (server(integratedServer::getTickCount) - startTick)
                + " state=" + afterTicks);

        equipAndMove(WEST_FACE, Items.BONE_MEAL);
        assertHit("shelf_growth_bone_meal_hit", PLACEMENT);
        var applied = place();
        check("shelf_growth_bone_meal_applied", applied.consumesAction(), applied);
        var mature = young.setValue(ShelfMushroomBlock.AGE, 1);
        retry("mature shelf state synchronizes", () -> mature.equals(serverBlock(PLACEMENT))
            && game(() -> mature.equals(client.level.getBlockState(PLACEMENT))), 6);
        check("shelf_growth_mature_state", true, serverBlock(PLACEMENT));

        assertHit("shelf_growth_mature_hit", PLACEMENT);
        var reapplied = place();
        int secondUseTick = server(integratedServer::getTickCount);
        retry("second interaction processed", () -> server(integratedServer::getTickCount) - secondUseTick >= 4, 3);
        check("shelf_growth_mature_unchanged", mature.equals(serverBlock(PLACEMENT))
            && game(() -> mature.equals(client.level.getBlockState(PLACEMENT))),
            "use=" + reapplied + " state=" + serverBlock(PLACEMENT));
    }

    private static void checkPickBlock() throws Exception {
        var concrete = BuiltInRegistries.BLOCK.getValue(Identifier.withDefaultNamespace("orange_concrete"));
        if (concrete == null || concrete == Blocks.AIR) {
            throw new AssertionError("Missing orange concrete block");
        }
        checkPickSlot("existing", Blocks.STONE, 0, List.of(), 1);
        checkPickSlot("empty", concrete, 4, List.of(1, 6), 6);
        checkPickSlot("full", concrete, 0, List.of(), 0);
        checkPickSlot("stored", concrete, 4, List.of(), 4);
        checkPickSlot("packed", concrete, 4, List.of(), 4);
    }

    private static void checkPickSlot(String name, Block target, int selected, List<Integer> empty,
                                      int expectedSlot) throws Exception {
        prepare(WEST_FACE, Items.GRASS_BLOCK, Direction.WEST);
        var hotbar = List.of(Items.GRASS_BLOCK, Items.STONE, Items.POPLAR_PLANKS, Items.POPLAR_LOG,
            Items.YELLOW_POPLAR_LEAVES, Items.RED_SHRUB, Items.SHELF_MUSHROOM, Items.GLASS, Items.SEA_LANTERN);
        server(() -> {
            var player = player();
            player.level().setBlockAndUpdate(TARGET, target.defaultBlockState());
            setPickInventory(player.getInventory(), hotbar, empty, selected, name, target.asItem());
            return null;
        });
        game(() -> {
            setPickInventory(client.player.getInventory(), hotbar, empty, selected, name, target.asItem());
            return null;
        });
        retry("pick target arrives", () -> game(() -> client.level.getBlockState(TARGET).is(target)), 6);
        assertHit("pick_" + name + "_ray", TARGET);
        game(() -> {
            var mouse = client.mouseHandler;
            check("pick_" + name + "_default_binding",
                client.options.keyPickItem.isDefault() && mouse.isMouseGrabbed() && client.gui.screen() == null,
                "default middle mouse with cursor captured");
            var button = new MouseButtonInfo(InputConstants.MOUSE_BUTTON_MIDDLE, 0);
            long window = client.getWindow().handle();
            mouse.onButton(window, button, InputConstants.PRESS);
            boolean pressed = mouse.isMiddlePressed();
            mouse.onButton(window, button, InputConstants.RELEASE);
            check("pick_" + name + "_callback", pressed && !mouse.isMiddlePressed(), "middle press/release");
            return null;
        });
        retry("pick result " + name, () -> game(() -> client.player.getMainHandItem().is(target.asItem())), 6);
        game(() -> {
            var inventory = client.player.getInventory();
            check("pick_" + name + "_slot", inventory.getSelectedSlot() == expectedSlot,
                "slot=" + (inventory.getSelectedSlot() + 1) + " item=" + client.player.getMainHandItem());
            if (name.equals("full")) {
                var moved = inventory.getItem(9);
                check("pick_full_previous_item_preserved", moved.is(Items.GRASS_BLOCK),
                    "inventory_slot=10 item=" + moved);
            } else if (name.equals("stored")) {
                var source = inventory.getItem(20);
                check("pick_stored_swapped", source.is(Items.YELLOW_POPLAR_LEAVES)
                    && inventory.getItem(9).isEmpty(), "inventory_slot=21 item=" + source);
            } else if (name.equals("packed")) {
                boolean storageKept = java.util.stream.IntStream.range(9, 36)
                    .allMatch(slot -> inventory.getItem(slot).is(Items.DIRT));
                check("pick_packed_replaced", storageKept && inventory.getItem(selected).is(target.asItem()),
                    "storage_intact=" + storageKept + " item=" + inventory.getItem(selected));
            }
            return null;
        });
    }

    private static void setPickInventory(net.minecraft.world.entity.player.Inventory inventory,
                                         List<Item> hotbar, List<Integer> empty, int selected,
                                         String name, Item target) {
        inventory.clearContent();
        for (int slot = 0; slot < hotbar.size(); slot++) {
            if (!empty.contains(slot)) {
                inventory.setItem(slot, new ItemStack(hotbar.get(slot)));
            }
        }
        if (name.equals("stored")) {
            inventory.setItem(20, new ItemStack(target));
        } else if (name.equals("packed")) {
            for (int slot = 9; slot < 36; slot++) inventory.setItem(slot, new ItemStack(Items.DIRT));
        }
        inventory.setSelectedSlot(selected);
    }

    private static void checkCreativeSwing() throws Exception {
        prepare(WEST_FACE, Items.GLASS, Direction.WEST);
        assertHit("swing_fixture_stone_hit", TARGET);
        var attack = Minecraft.class.getDeclaredMethod("startAttack");
        attack.setAccessible(true);
        var broken = game(() -> {
            attack.invoke(client);
            return client.level.getBlockState(TARGET).isAir();
        });
        check("swing_removed_locally_on_attack", broken, broken);
        var hittingSwing = game(() -> client.player.getCurrentSwing());
        check("swing_hit_duration", hittingSwing != null && hittingSwing.durationTicks() == 6,
            hittingSwing);
        waitBlock("swing_server_removed_stone", TARGET, Blocks.AIR);
        retry("attack animation settled", () -> game(() -> !client.player.isSwinging()), 3);
        move(new Aim(WEST_FACE.x(), WEST_FACE.y(), WEST_FACE.z(), WEST_FACE.yaw(), -70));
        assertHit("swing_fixture_air_miss", null);
        var missingSwing = game(() -> {
            attack.invoke(client);
            return client.player.getCurrentSwing();
        });
        check("swing_miss_duration", missingSwing != null && missingSwing.durationTicks() == 6,
            missingSwing);
        var state = new LivingEntity.SwingState();
        state.startIfAble(InteractionHand.MAIN_HAND, SwingAnimation.DEFAULT, 6);
        var phases = new ArrayList<Float>();
        for (int tick = 0; tick < 8; tick++) {
            state.tick();
            phases.add(state.getAnimation(0.0f));
        }
        check("swing_frame_phase", phases.equals(List.of(0f, 0f, 1f / 6, 2f / 6,
            3f / 6, 4f / 6, 5f / 6, 1f)), phases);
    }

    private static void checkBreakParticles() throws Exception {
        prepare(WEST_FACE, Items.GLASS, Direction.WEST);
        assertHit("debris_stone_hit", TARGET);
        var attack = Minecraft.class.getDeclaredMethod("startAttack");
        attack.setAccessible(true);
        var pending = ParticleEngine.class.getDeclaredField("particlesToAdd");
        pending.setAccessible(true);
        var debris = game(() -> {
            var queue = (java.util.Queue<?>) pending.get(client.particleEngine);
            int before = queue.size();
            attack.invoke(client);
            return queue.stream().skip(before).filter(TerrainParticle.class::isInstance)
                .map(TerrainParticle.class::cast).toList();
        });
        check("debris_stone_count", debris.size() == 64, debris.size());
        var lifetimes = debris.stream().mapToInt(TerrainParticle::getLifetime).summaryStatistics();
        check("debris_stone_lifetime", lifetimes.getMin() >= 4 && lifetimes.getMax() <= 40,
            lifetimes.getMin() + " " + lifetimes.getMax());
        waitBlock("debris_stone_removed", TARGET, Blocks.AIR);
        retry("stone fragments expired", () -> game(() -> debris.stream().noneMatch(TerrainParticle::isAlive)), 5);
        check("debris_stone_expired", true, debris.size());
        move(new Aim(WEST_FACE.x(), WEST_FACE.y(), WEST_FACE.z(), WEST_FACE.yaw(), -70));
        assertHit("debris_air_miss", null);
        int missed = game(() -> {
            var queue = (java.util.Queue<?>) pending.get(client.particleEngine);
            int before = queue.size();
            attack.invoke(client);
            return queue.size() - before;
        });
        check("debris_air_count", missed == 0, missed);
    }

    private static void checkBreakAudio() throws Exception {
        prepare(WEST_FACE, Items.GLASS, Direction.WEST);
        var attack = Minecraft.class.getDeclaredMethod("startAttack");
        attack.setAccessible(true);
        var manager = client.getSoundManager();
        var materials = game(() -> List.of("grass_block", "dirt", "stone", "sand",
            "poplar_log", "yellow_poplar_leaves", "red_shrub", "shelf_mushroom",
            "poplar_planks", "cobblestone", "cyan_wool", "orange_concrete", "bricks",
            "glass", "sea_lantern", "bedrock").stream().map(id -> {
                var block = BuiltInRegistries.BLOCK.getValue(Identifier.withDefaultNamespace(id));
                var type = block.defaultBlockState().getSoundType();
                return BuiltInRegistries.BLOCK.getKey(block).getPath() + "="
                    + type.getBreakSound().location().getPath() + ","
                    + type.getVolume() + "," + type.getPitch();
            }).toList());
        check("audio_materials", materials.size() == 16 && manager.getAvailableSounds().size() > 0,
            materials);
        for (String material : List.of("stone", "glass", "air")) {
            if (material.equals("glass")) {
                server(() -> player().level().setBlockAndUpdate(TARGET, Blocks.GLASS.defaultBlockState()));
                waitBlock("audio_glass_ready", TARGET, Blocks.GLASS);
            }
            boolean air = material.equals("air");
            if (air) {
                move(new Aim(WEST_FACE.x(), WEST_FACE.y(), WEST_FACE.z(), WEST_FACE.yaw(), -70));
            }
            assertHit("audio_" + material + (air ? "_miss" : "_hit"), air ? null : TARGET);
            var sounds = game(() -> {
                var heard = new ArrayList<SoundInstance>();
                SoundEventListener listener = (sound, event, range) -> {
                    if (sound.getSource() == SoundSource.BLOCKS) heard.add(sound);
                };
                manager.addListener(listener);
                try {
                    attack.invoke(client);
                } finally {
                    manager.removeListener(listener);
                }
                return List.copyOf(heard);
            });
            var details = sounds.stream().map(sound -> List.of(sound.getIdentifier(),
                sound.getSound().getLocation(), sound.getVolume(), sound.getPitch(),
                sound.getX(), sound.getY(), sound.getZ())).toList();
            boolean matched = air ? sounds.isEmpty() : sounds.size() == 1
                && sounds.getFirst().getIdentifier().getPath().equals("block." + material + ".break")
                && Math.abs(sounds.getFirst().getVolume() - 1f) < 0.0001
                && Math.abs(sounds.getFirst().getPitch() - 0.8f) < 0.0001
                && sounds.getFirst().getX() == TARGET.getX() + 0.5
                && sounds.getFirst().getY() == TARGET.getY() + 0.5
                && sounds.getFirst().getZ() == TARGET.getZ() + 0.5;
            check("audio_" + material + "_event", matched, details);
            if (!air) waitBlock("audio_" + material + "_removed", TARGET, Blocks.AIR);
        }
    }

    private static void checkBlockEdges() throws Exception {
        prepare(WEST_FACE, Items.SAND, Direction.WEST);
        var support = PLACEMENT.below();
        server(() -> player().level().setBlockAndUpdate(support, Blocks.STONE.defaultBlockState()));
        waitBlock("sand_support_ready", support, Blocks.STONE);
        assertHit("sand_placement_target", TARGET);
        place();
        waitBlock("sand_supported", PLACEMENT, Blocks.SAND);
        game(() -> client.gameMode.startDestroyBlock(support, Direction.WEST));
        waitBlock("sand_original_cell_empty", PLACEMENT, Blocks.AIR);
        waitBlock("sand_landed_one_cell_lower", support, Blocks.SAND);
        waitBlock("sand_landing_floor_retained", support.below(), Blocks.STONE);

        var shelfPosition = PLACEMENT.south();
        server(() -> {
            var level = player().level();
            level.setBlockAndUpdate(support, Blocks.STONE.defaultBlockState());
            level.setBlockAndUpdate(PLACEMENT, Blocks.SAND.defaultBlockState());
            level.setBlockAndUpdate(shelfPosition, Blocks.SHELF_MUSHROOM.defaultBlockState()
                .setValue(BlockStateProperties.HORIZONTAL_FACING, Direction.SOUTH));
            return null;
        });
        waitBlock("sand_shelf_attached", shelfPosition, Blocks.SHELF_MUSHROOM);
        game(() -> client.gameMode.startDestroyBlock(support, Direction.WEST));
        waitBlock("sand_shelf_removed", shelfPosition, Blocks.AIR);
        waitBlock("sand_shelf_support_landed", support, Blocks.SAND);

        var bedrock = new BlockPos(79, 0, 79);
        server(() -> {
            var level = player().level();
            for (int x = 76; x <= 80; x++) {
                level.setBlockAndUpdate(new BlockPos(x, 0, 79), Blocks.BEDROCK.defaultBlockState());
                for (int y = 1; y <= 4; y++) {
                    level.setBlockAndUpdate(new BlockPos(x, y, 79), Blocks.AIR.defaultBlockState());
                }
            }
            return null;
        });
        equipAndMove(new Aim(77.5, 1, 79.5, -90, 38), Items.GLASS);
        waitBlock("bedrock_ready", bedrock, Blocks.BEDROCK);
        assertHit("bedrock_creative_hit", bedrock);
        breakPickedBlock();
        waitBlock("bedrock_creative_broken", bedrock, Blocks.AIR);
    }

    private static void checkPalette() throws Exception {
        for (String id : List.of("grass_block", "dirt", "sand", "poplar_planks", "yellow_poplar_leaves",
                                "cobblestone", "cyan_wool", "orange_concrete", "bricks", "sea_lantern")) {
            var block = BuiltInRegistries.BLOCK.getValue(Identifier.withDefaultNamespace(id));
            if (block == null || block == Blocks.AIR || block.asItem() == Items.AIR) {
                throw new AssertionError("Unresolved palette item " + id);
            }
            prepare(WEST_FACE, block.asItem(), Direction.WEST);
            // The placement cell has a stone floor immediately beneath it, including for sand.
            var floor = PLACEMENT.below();
            server(() -> {
                player().level().setBlockAndUpdate(floor, Blocks.STONE.defaultBlockState());
                return null;
            });
            retry("stone beneath palette fixture", () -> game(() -> client.level.getBlockState(floor).is(Blocks.STONE)), 6);
            assertHit("palette_" + id + "_support_hit", TARGET);
            if (SDL_MOUSE_EVENTS) {
                clickBinding(client.options.keyUse);
            } else {
                place();
            }
            waitBlock("palette_" + id + "_placed", PLACEMENT, block);
            if (block == Blocks.YELLOW_POPLAR_LEAVES) {
                var state = serverBlock(PLACEMENT);
                check("palette_yellow_poplar_leaves_persistent", state.getValue(LeavesBlock.PERSISTENT), state);
            }
            // Inherited fixture velocity or a mouse move can change the aim after placement.
            // Reapply the same test pose before asserting that the new block is pickable.
            move(WEST_FACE);
            assertHit("palette_" + id + "_placed_hit", PLACEMENT);
            if (SDL_MOUSE_EVENTS) {
                clickBinding(client.options.keyAttack);
            } else {
                breakPickedBlock();
            }
            waitBlock("palette_" + id + "_broken", PLACEMENT, Blocks.AIR);
        }
    }

    private static void checkRedShrub() throws Exception {
        var ground = new BlockPos(77, 44, 79);
        var shrub = ground.above();
        var start = new Aim(75.5, 45, 79.5, -90, 37);
        for (var substrate : List.of(Blocks.STONE, Blocks.SAND, Blocks.GRASS_BLOCK)) {
            var id = BuiltInRegistries.BLOCK.getKey(substrate).getPath();
            prepare(start, Items.RED_SHRUB, Direction.WEST);
            server(() -> {
                var level = player().level();
                level.setBlockAndUpdate(ground.below(), Blocks.STONE.defaultBlockState());
                level.setBlockAndUpdate(ground, substrate.defaultBlockState());
                return null;
            });
            waitBlock("shrub_" + id + "_ready", ground, substrate);
            assertHit("shrub_" + id + "_hit", ground);
            boolean allowed = substrate == Blocks.GRASS_BLOCK;
            var result = place();
            check("shrub_" + id + "_placement_result", result.consumesAction() == allowed, result);
            waitBlock("shrub_" + id + "_after_placement", shrub, allowed ? Blocks.RED_SHRUB : Blocks.AIR);
        }
        prepare(start, Items.RED_SHRUB, Direction.WEST);
        server(() -> {
            player().level().setBlockAndUpdate(ground, Blocks.DIRT.defaultBlockState());
            return null;
        });
        waitBlock("shrub_dirt_ready", ground, Blocks.DIRT);
        assertHit("shrub_dirt_hit", ground);
        place();
        waitBlock("shrub_placed", shrub, Blocks.RED_SHRUB);
        verifyEastCollision("shrub_collision", start.x(), shrub, false);
        move(start);
        var fromAbove = new Aim(75.5, 46, 79.5, -90, 57);
        move(fromAbove);
        // Use the same dirt block as the support fixture. Remove it through the client, below the shrub.
        game(() -> client.gameMode.startDestroyBlock(ground, Direction.WEST));
        waitBlock("shrub_support_broken", ground, Blocks.AIR);
        waitBlock("shrub_removed_without_support", shrub, Blocks.AIR);
    }

    private static void checkSolidWalls() throws Exception {
        var start = new Aim(75.5, 45, 79.5, -90, 0);
        var wall = new BlockPos(77, 45, 79);
        for (var block : List.of(Blocks.STONE, Blocks.GLASS)) {
            String name = block == Blocks.STONE ? "stone" : "glass";
            prepare(start, Items.GLASS, Direction.WEST);
            server(() -> {
                var level = player().level();
                level.setBlockAndUpdate(wall, block.defaultBlockState());
                level.setBlockAndUpdate(wall.above(), block.defaultBlockState());
                return null;
            });
            waitBlock(name + "_wall_ready", wall, block);
            verifyEastCollision(name + "_wall_collision", start.x(), wall, true);
        }
    }

    private static void verifyEastCollision(String name, double startX, BlockPos obstacle, boolean solid)
        throws Exception {
        double endX = server(() -> {
            var player = player();
            if (Math.abs(player.getX() - startX) > .001) {
                throw new AssertionError("Unexpected collision start x=" + player.getX());
            }
            player.move(MoverType.SELF, new Vec3(2.25, 0, 0));
            return player.getX();
        });
        double face = obstacle.getX();
        check(name, solid ? endX >= face - .6 && endX < face : endX > face + .5,
            "start_x=" + startX + " end_x=" + endX + " obstacle_x=" + face);
    }
}
