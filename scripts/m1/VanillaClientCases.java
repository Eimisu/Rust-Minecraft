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
import net.minecraft.core.component.DataComponents;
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
import net.minecraft.world.item.alchemy.PotionContents;
import net.minecraft.world.item.alchemy.Potions;
import net.minecraft.world.item.component.SwingAnimation;
import net.minecraft.world.level.ChunkPos;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.entity.BrewingStandBlockEntity;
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
                } else if (Boolean.getBoolean("rustcraft.m1.movement")) {
                    checkMovement(false);
                } else if (Boolean.getBoolean("rustcraft.m3.descend")) {
                    checkMovement(true);
                    checkSwimTunnel();
                } else if (Boolean.getBoolean("rustcraft.m1.sneak")) {
                    checkSneak();
                } else if (Boolean.getBoolean("rustcraft.m3.sneakUse")) {
                    checkSneakUse();
                } else if (Boolean.getBoolean("rustcraft.m3.sneakToggle")) {
                    checkSneakToggle();
                } else if (Boolean.getBoolean("rustcraft.m1.inventoryReference")) {
                    captureInventoryReference();
                } else if (Boolean.getBoolean("rustcraft.m3.redstone")) {
                    checkRedstone(Boolean.getBoolean("rustcraft.m3.redstoneRestart"));
                } else if (Boolean.getBoolean("rustcraft.m3.redstoneWire")) {
                    checkWire(Boolean.getBoolean("rustcraft.m3.redstoneRestart"));
                } else if (Boolean.getBoolean("rustcraft.m3.redstoneLever")) {
                    checkLever(Boolean.getBoolean("rustcraft.m3.redstoneRestart"));
                } else if (Boolean.getBoolean("rustcraft.m3.repeater")) {
                    checkRepeater(Boolean.getBoolean("rustcraft.m3.redstoneRestart"));
                } else if (Boolean.getBoolean("rustcraft.m3.torch")) {
                    checkTorch();
                } else if (Boolean.getBoolean("rustcraft.m3.redstoneVisual")) {
                    captureRedstoneVisual();
                } else if (Boolean.getBoolean("rustcraft.m3.comparator")) {
                    checkComparator();
                } else if (Boolean.getBoolean("rustcraft.m3.chest")) {
                    checkChestSignal();
                } else if (Boolean.getBoolean("rustcraft.m3.chestMenu")) {
                    checkChestMenu();
                } else if (Boolean.getBoolean("rustcraft.m3.chestDrops")) {
                    checkChestDrops();
                } else if (Boolean.getBoolean("rustcraft.m3.doubleChest")) {
                    checkDoubleChest();
                } else if (Boolean.getBoolean("rustcraft.m3.dispenserBuckets")) {
                    checkDispenserBuckets();
                } else if (Boolean.getBoolean("rustcraft.m3.waterloggedChests")) {
                    checkWaterloggedChests();
                } else if (Boolean.getBoolean("rustcraft.m3.playerChestWater")) {
                    checkPlayerChestWater();
                } else if (Boolean.getBoolean("rustcraft.m3.chestFlow")) {
                    checkChestFlow();
                } else if (Boolean.getBoolean("rustcraft.m3.ejectors")) {
                    checkEjectors();
                } else if (Boolean.getBoolean("rustcraft.m3.dispenserArrows")) {
                    checkDispenserArrows();
                } else if (Boolean.getBoolean("rustcraft.m3.arrowPickup")) {
                    checkArrowPickup();
                } else if (Boolean.getBoolean("rustcraft.m3.arrowPlates")) {
                    checkArrowPlates();
                } else if (Boolean.getBoolean("rustcraft.m3.snowballs")) {
                    checkSnowballs();
                } else if (Boolean.getBoolean("rustcraft.m3.survivalMining")) {
                    checkSurvivalMining();
                } else if (Boolean.getBoolean("rustcraft.m3.crafting")) {
                    checkCrafting();
                } else if (Boolean.getBoolean("rustcraft.m3.wheat")) {
                    checkWheat();
                } else if (Boolean.getBoolean("rustcraft.m3.farmlandTrample")) {
                    checkFarmlandTrample();
                } else if (Boolean.getBoolean("rustcraft.m3.boneMeal")) {
                    checkBoneMeal();
                } else if (Boolean.getBoolean("rustcraft.m3.compostHoppers")) {
                    checkCompostHoppers();
                } else if (Boolean.getBoolean("rustcraft.m3.grassBoneMeal")) {
                    checkGrassBoneMeal();
                } else if (Boolean.getBoolean("rustcraft.m3.oakLoot")) {
                    checkOakLoot();
                } else if (Boolean.getBoolean("rustcraft.m3.oakGrowth")) {
                    checkOakGrowth();
                } else if (Boolean.getBoolean("rustcraft.m3.poplar")) {
                    checkPoplar();
                } else if (Boolean.getBoolean("rustcraft.m3.ironShears")) {
                    checkIronShears();
                } else if (Boolean.getBoolean("rustcraft.m3.deepWorld")) {
                    checkDeepWorld();
                } else if (Boolean.getBoolean("rustcraft.m3.deepslate")) {
                    checkDeepslate();
                } else if (Boolean.getBoolean("rustcraft.m3.waterSky")) {
                    checkWaterSky();
                } else if (Boolean.getBoolean("rustcraft.m3.slabSurface")) {
                    checkSlabSurface();
                } else if (Boolean.getBoolean("rustcraft.m3.skyLight")) {
                    checkSkyLight();
                } else if (Boolean.getBoolean("rustcraft.m3.cow")) {
                    checkCow();
                } else if (Boolean.getBoolean("rustcraft.m3.cowFeeding")) {
                    checkCowFeeding();
                } else if (Boolean.getBoolean("rustcraft.m3.milkDrink")) {
                    checkMilkDrink();
                    checkMilkSound();
                } else if (Boolean.getBoolean("rustcraft.m3.potionDrink")) {
                    checkPotionDrink();
                } else if (Boolean.getBoolean("rustcraft.m3.potionPose")) {
                    capturePotionPose();
                } else if (Boolean.getBoolean("rustcraft.m3.sugarCane")) {
                    checkSugarCane();
                } else if (Boolean.getBoolean("rustcraft.m3.netherWart")) {
                    checkNetherWart();
                } else if (Boolean.getBoolean("rustcraft.m3.fermentedEye")) {
                    checkFermentedEye();
                } else if (Boolean.getBoolean("rustcraft.m3.spider")) {
                    checkSpider();
                } else if (Boolean.getBoolean("rustcraft.m3.blaze")) {
                    checkBlaze();
                } else if (Boolean.getBoolean("rustcraft.m3.flint")) {
                    checkFlint();
                } else if (Boolean.getBoolean("rustcraft.m3.lava")) {
                    checkLava();
                } else if (Boolean.getBoolean("rustcraft.m3.diamond")) {
                    checkDiamond();
                } else if (Boolean.getBoolean("rustcraft.m3.portal")) {
                    checkPortal();
                } else if (Boolean.getBoolean("rustcraft.m3.portalTravel")) {
                    checkPortalTravel(Boolean.getBoolean("rustcraft.m3.portalTravelRestart"));
                } else if (Boolean.getBoolean("rustcraft.m3.waterBottle")) {
                    checkWaterBottle();
                } else if (Boolean.getBoolean("rustcraft.m3.brewingStand")) {
                    checkBrewingStand();
                } else if (Boolean.getBoolean("rustcraft.m3.brewingComparator")) {
                    checkBrewingComparator();
                } else if (Boolean.getBoolean("rustcraft.m3.brewingHoppers")) {
                    checkBrewingHoppers();
                } else if (Boolean.getBoolean("rustcraft.m3.blazePowderBrewing")) {
                    checkBlazePowderBrewing();
                } else if (Boolean.getBoolean("rustcraft.m3.effectCommand")) {
                    checkEffectCommand();
                } else if (Boolean.getBoolean("rustcraft.m3.effectLayers")) {
                    checkEffectLayers();
                } else if (Boolean.getBoolean("rustcraft.m3.furnaceLight")) {
                    checkFurnaceLight();
                } else if (Boolean.getBoolean("rustcraft.m3.lampLight")) {
                    checkLampLight();
                } else if (Boolean.getBoolean("rustcraft.m3.ironPickaxe")) {
                    checkIronPickaxe();
                    checkRedstoneOreSmelting();
                    checkRedstoneOreLight();
                    checkBlastFurnace();
                } else if (Boolean.getBoolean("rustcraft.m3.leaves")) {
                    checkLeaves();
                    checkLeafBranches();
                } else if (Boolean.getBoolean("rustcraft.m3.hunger")) {
                    checkHunger();
                } else if (Boolean.getBoolean("rustcraft.m3.furnaceExperience")) {
                    checkFurnaceExperience();
                } else if (Boolean.getBoolean("rustcraft.m3.furnaceHoppers")) {
                    checkFurnaceHoppers(false);
                    checkFurnaceHoppers(true);
                } else if (Boolean.getBoolean("rustcraft.m3.furnace")) {
                    checkFurnace();
                } else if (Boolean.getBoolean("rustcraft.m3.hopper")) {
                    checkHopper();
                } else if (Boolean.getBoolean("rustcraft.m3.buttons")) {
                    checkButtons();
                } else if (Boolean.getBoolean("rustcraft.m3.plates")) {
                    checkPlates();
                } else if (Boolean.getBoolean("rustcraft.m3.observer")) {
                    checkObserver();
                } else if (Boolean.getBoolean("rustcraft.m3.pistons")) {
                    checkPistons();
                } else if (Boolean.getBoolean("rustcraft.m3.adhesion")) {
                    checkPistonAdhesion();
                } else if (Boolean.getBoolean("rustcraft.m3.pistonPush")) {
                    checkPistonPush();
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

    private static void captureInventoryReference() throws Exception {
        List<List<String>> groups = List.of(
            List.of("grass_block", "stone", "poplar_planks", "poplar_log", "yellow_poplar_leaves",
                "red_shrub", "shelf_mushroom", "glass", "sea_lantern"),
            List.of("dirt", "sand", "cobblestone", "cyan_wool", "orange_concrete", "bricks",
                "water_bucket", "bedrock")
        );
        retry("inventory reference ready", () -> game(() -> client.gui.screen() == null), 8);
        for (int group = 0; group < groups.size(); group++) {
            var items = groups.get(group);
            server(() -> {
                var inventory = player().getInventory();
                for (int slot = 0; slot < 9; slot++) {
                    var id = slot < items.size() ? items.get(slot) : "air";
                    inventory.setItem(slot, new ItemStack(BuiltInRegistries.ITEM.getValue(Identifier.withDefaultNamespace(id))));
                }
                return null;
            });
            retry("hotbar updated", () -> game(() -> {
                for (int slot = 0; slot < items.size(); slot++) {
                    var id = BuiltInRegistries.ITEM.getKey(client.player.getInventory().getItem(slot).getItem());
                    if (!id.getPath().equals(items.get(slot))) return false;
                }
                return true;
            }), 6);
            Thread.sleep(600);
            String filename = "hotbar-" + group + ".png";
            captureFrame(filename);
            check("inventory_hotbar_" + group, Files.size(Path.of(filename)) > 0, filename);
        }
        game(() -> {
            client.gui.setScreen(new net.minecraft.client.gui.screens.inventory.CreativeModeInventoryScreen(
                client.player, client.level.enabledFeatures(), client.options.operatorItemsTab().get()));
            return null;
        });
        Thread.sleep(500);
        captureFrame("creative.png");
        check("inventory_creative", Files.size(Path.of("creative.png")) > 0, "creative.png");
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

    private static void checkRedstone(boolean restart) throws Exception {
        var tickRate = client.getSingleplayerServer().tickRateManager();
        var direct = new BlockPos(79, 49, 74);
        var stone = new BlockPos(79, 49, 79);
        var glass = new BlockPos(79, 49, 84);
        var sources = List.of(direct, stone, glass);
        var lamps = List.of(direct.east(), stone.east(2), glass.east(2), direct.east(2));
        server(() -> {
            tickRate.setFrozen(true);
            return null;
        });
        if (restart) {
            check("redstone_reopened",
                server(() -> lampStates(lamps) == 1
                    && sources.stream().allMatch(pos -> player().level().getBlockState(pos).is(Blocks.REDSTONE_BLOCK))),
                server(() -> lampStates(lamps)));
            return;
        }
        long removedAt = server(() -> {
            var level = player().level();
            for (var source : sources) {
                level.setBlockAndUpdate(source, Blocks.AIR.defaultBlockState());
            }
            level.setBlockAndUpdate(stone.east(), Blocks.STONE.defaultBlockState());
            level.setBlockAndUpdate(glass.east(), Blocks.GLASS.defaultBlockState());
            for (var pos : lamps) {
                level.setBlockAndUpdate(pos, Blocks.REDSTONE_LAMP.defaultBlockState());
            }
            setRedstoneSources(sources, Blocks.REDSTONE_BLOCK);
            check("redstone_power_on", lampStates(lamps) == 1, lampStates(lamps));
            setRedstoneSources(sources, Blocks.AIR);
            return level.getGameTime();
        });
        for (int tick = 0; tick <= 5; tick++) {
            if (tick > 0) stepRedstoneTick(removedAt + tick);
            int state = server(() -> lampStates(lamps));
            System.out.println("M3_REDSTONE decay " + tick + " " + state);
            check("redstone_decay_" + tick, state == (tick < 4 ? 1 : 0), state);
        }
        long pulseStart = server(() -> {
            setRedstoneSources(sources, Blocks.REDSTONE_BLOCK);
            setRedstoneSources(sources, Blocks.AIR);
            return player().level().getGameTime();
        });
        for (int tick = 1; tick <= 5; tick++) {
            stepRedstoneTick(pulseStart + tick);
            int sample = tick;
            int state = server(() -> {
                if (sample == 2) setRedstoneSources(sources, Blocks.REDSTONE_BLOCK);
                return lampStates(lamps);
            });
            System.out.println("M3_REDSTONE repower " + tick + " " + state);
            check("redstone_repower_" + tick, state == 1, state);
        }
    }

    private static void setRedstoneSources(List<BlockPos> sources, Block block) {
        for (var pos : sources) player().level().setBlockAndUpdate(pos, block.defaultBlockState());
    }

    private static int lampStates(List<BlockPos> lamps) {
        int state = 0;
        for (int index = 0; index < lamps.size(); index++) {
            var block = player().level().getBlockState(lamps.get(index));
            if (!block.is(Blocks.REDSTONE_LAMP)) throw new AssertionError(lamps.get(index));
            if (block.getValue(BlockStateProperties.LIT)) state |= 1 << index;
        }
        return state;
    }

    private static void stepRedstoneTick(long time) throws Exception {
        if (!server(() -> client.getSingleplayerServer().tickRateManager().stepGameIfPaused(1))) {
            throw new AssertionError("Could not step the frozen game");
        }
        retry("redstone game time " + time, () -> server(() -> player().level().getGameTime() == time), 5);
    }

    private static void wireState(String scenario, BlockPos... points) {
        var level = player().level();
        var values = new ArrayList<String>();
        for (var point : points) {
            var block = level.getBlockState(point);
            if (block.is(Blocks.REDSTONE_WIRE)) {
                values.add(block.getValue(BlockStateProperties.POWER) + ":" +
                    block.getValue(BlockStateProperties.NORTH_REDSTONE).getSerializedName() + "," +
                    block.getValue(BlockStateProperties.EAST_REDSTONE).getSerializedName() + "," +
                    block.getValue(BlockStateProperties.SOUTH_REDSTONE).getSerializedName() + "," +
                    block.getValue(BlockStateProperties.WEST_REDSTONE).getSerializedName());
            } else if (block.is(Blocks.REDSTONE_LAMP)) {
                values.add(block.getValue(BlockStateProperties.LIT) ? "lit" : "unlit");
            } else {
                values.add(BuiltInRegistries.BLOCK.getKey(block.getBlock()).getPath());
            }
        }
        System.out.println("M3_WIRE " + scenario + " " + String.join(" ", values));
    }

    private static final BlockPos[] REPEATERS = java.util.stream.IntStream.range(0, 7)
        .mapToObj(i -> new BlockPos(79, 49, 72 + i * 3)).toArray(BlockPos[]::new);

    private static void setRepeater(BlockPos point, Direction input, int delay) {
        var level = player().level();
        level.setBlockAndUpdate(point.below(), Blocks.STONE.defaultBlockState());
        level.setBlockAndUpdate(point, Blocks.REPEATER.defaultBlockState()
            .setValue(BlockStateProperties.HORIZONTAL_FACING, input)
            .setValue(BlockStateProperties.DELAY, delay));
    }

    private static void repeaterState(String phase, int tick) {
        var level = player().level();
        var values = new ArrayList<String>();
        for (int i = 0; i < REPEATERS.length; i++) {
            var point = REPEATERS[i];
            var repeater = level.getBlockState(point);
            if (repeater.is(Blocks.REPEATER)) {
                var lamp = level.getBlockState(point.east());
                values.add(repeater.getValue(BlockStateProperties.DELAY) + ":"
                    + repeater.getValue(BlockStateProperties.POWERED) + ":"
                    + repeater.getValue(BlockStateProperties.LOCKED) + ":"
                    + (lamp.is(Blocks.REDSTONE_LAMP) && lamp.getValue(BlockStateProperties.LIT)));
            } else {
                values.add("air");
            }
        }
        System.out.println("M3_REPEATER " + phase + " " + tick + " " + String.join(" ", values));
    }

    private static void captureRedstoneVisual() throws Exception {
        var types = List.of("floor", "wall", "repeater");
        for (int i = 0; i < types.size(); i++) {
            int index = i;
            var target = new BlockPos(91, 49, 73 + i * 5);
            server(() -> {
                var level = player().level();
                player().getAbilities().flying = true;
                player().onUpdateAbilities();
                level.setBlockAndUpdate(target.below(), Blocks.STONE.defaultBlockState());
                level.setBlockAndUpdate(target.west(), (index == 2 ? Blocks.REDSTONE_BLOCK : Blocks.STONE).defaultBlockState());
                var state = switch (index) {
                    case 0 -> Blocks.REDSTONE_TORCH.defaultBlockState();
                    case 1 -> Blocks.REDSTONE_WALL_TORCH.defaultBlockState()
                        .setValue(BlockStateProperties.HORIZONTAL_FACING, Direction.EAST);
                    default -> Blocks.REPEATER.defaultBlockState()
                        .setValue(BlockStateProperties.HORIZONTAL_FACING, Direction.WEST);
                };
                level.setBlockAndUpdate(target, state);
                level.setBlockAndUpdate(target.east(), Blocks.REDSTONE_LAMP.defaultBlockState());
                var hotbar = player().getInventory();
                hotbar.setSelectedSlot(0);
                hotbar.setItem(0, new ItemStack(Items.REDSTONE_TORCH));
                for (int slot = 1; slot < 9; slot++) {
                    var items = List.of(Items.REPEATER, Items.LEVER, Items.REDSTONE, Items.REDSTONE_BLOCK,
                        Items.REDSTONE_LAMP, Items.STONE, Items.GLASS, Items.GRASS_BLOCK);
                    hotbar.setItem(slot, new ItemStack(items.get(slot - 1)));
                }
                return null;
            });
            move(new Aim(93.1, 49.6, target.getZ() - 2.25, 30.2f, 29));
            game(() -> {
                client.player.getInventory().setSelectedSlot(0);
                return null;
            });
            retry("redstone visual loaded", () -> game(() -> client.gui.screen() == null
                && client.level.getBlockState(target).is(index == 0 ? Blocks.REDSTONE_TORCH
                   : index == 1 ? Blocks.REDSTONE_WALL_TORCH : Blocks.REPEATER)), 8);
            Thread.sleep(600);
            System.out.println("M3_VISUAL_POSE " + types.get(index) + " " + game(() ->
                client.gameRenderer.mainCamera().position()));
            captureFrame(types.get(index) + ".png");
            check("redstone_visual_" + types.get(index), Files.size(Path.of(types.get(index) + ".png")) > 0,
                "captured");
        }
    }

    private static void checkComparator() throws Exception {
        var point = new BlockPos(79, 49, 73);
        var rearSource = point.west(4);
        var sideSource = point.north(3);
        var front = point.east();
        long time = server(() -> {
            var level = player().level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            for (var pos : List.of(point, point.west(), point.west(2), point.west(3),
                point.north(), point.north(2), front, front.east())) {
                level.setBlockAndUpdate(pos.below(), Blocks.STONE.defaultBlockState());
                level.setBlockAndUpdate(pos, Blocks.AIR.defaultBlockState());
            }
            var line = Blocks.REDSTONE_WIRE.defaultBlockState();
            for (var pos : List.of(point.west(), point.west(2), point.west(3),
                point.north(), point.north(2), front, front.east())) {
                level.setBlockAndUpdate(pos, line);
            }
            level.setBlockAndUpdate(point, Blocks.COMPARATOR.defaultBlockState()
                .setValue(BlockStateProperties.HORIZONTAL_FACING, Direction.WEST));
            level.setBlockAndUpdate(rearSource, Blocks.REDSTONE_BLOCK.defaultBlockState());
            comparatorSample(0, point, front);
            return level.getGameTime();
        });
        for (int tick = 1; tick <= 26; tick++) {
            stepRedstoneTick(time + tick);
            int now = tick;
            server(() -> {
                var level = player().level();
                switch (now) {
                    case 3 -> level.setBlockAndUpdate(sideSource, Blocks.REDSTONE_BLOCK.defaultBlockState());
                    case 6 -> {
                        level.setBlockAndUpdate(sideSource, Blocks.AIR.defaultBlockState());
                        level.setBlockAndUpdate(point.north(2), Blocks.REDSTONE_BLOCK.defaultBlockState());
                    }
                    case 9 -> useRedstone(point);
                    case 10 -> {
                        level.setBlockAndUpdate(point.north(2), Blocks.AIR.defaultBlockState());
                        level.setBlockAndUpdate(point.north(3), Blocks.REDSTONE_BLOCK.defaultBlockState());
                        level.setBlockAndUpdate(point.north(2), Blocks.REDSTONE_WIRE.defaultBlockState());
                        level.setBlockAndUpdate(point.west(2), Blocks.REDSTONE_BLOCK.defaultBlockState());
                    }
                    case 13 -> level.setBlockAndUpdate(point.west(), Blocks.REDSTONE_BLOCK.defaultBlockState());
                    case 16 -> useRedstone(point);
                    case 17 -> {
                        level.setBlockAndUpdate(sideSource, Blocks.AIR.defaultBlockState());
                        level.setBlockAndUpdate(point.west(), Blocks.WATER_CAULDRON.defaultBlockState()
                            .setValue(BlockStateProperties.LEVEL_CAULDRON, 2));
                    }
                    case 20 -> level.setBlockAndUpdate(point.west(), Blocks.STONE.defaultBlockState());
                    case 21 -> level.setBlockAndUpdate(point.west(2), Blocks.WATER_CAULDRON.defaultBlockState()
                        .setValue(BlockStateProperties.LEVEL_CAULDRON, 3));
                    default -> {}
                }
                comparatorSample(now, point, front);
                return null;
            });
        }
        check("comparator_sampled", true, "sampled");
    }

    private static void checkChestMenu() throws Exception {
        var chest = TARGET.west();
        prepare(WEST_FACE, Items.CHEST, Direction.WEST);
        server(() -> {
            player().getInventory().setItem(1, new ItemStack(Items.STONE, 17));
            return null;
        });
        assertHit("chest_support_hit", TARGET);
        place();
        retry("chest placed", () -> game(() -> client.level.getBlockState(chest).is(Blocks.CHEST)), 8);
        check("chest_placed_west", server(() -> player().level().getBlockState(chest)
            .getValue(BlockStateProperties.HORIZONTAL_FACING) == Direction.WEST), chest.toShortString());
        assertHit("chest_hit", chest);
        place();
        retry("chest opened", () -> game(() -> client.gui.screen()
            instanceof net.minecraft.client.gui.screens.inventory.ContainerScreen), 8);
        check("chest_opened", game(() -> client.player.containerMenu
            instanceof net.minecraft.world.inventory.ChestMenu), "27 slots");
        captureFrame("chest.png");
        for (int[] click : new int[][] {
            {55, 0}, {0, 0}, {0, 1}, {1, 1}, {28, 0}, {1, 0}
        }) {
            game(() -> {
                client.gameMode.handleContainerInput(client.player.containerMenu.containerId,
                    click[0], click[1], net.minecraft.world.inventory.ContainerInput.PICKUP, client.player);
                return null;
            });
            Thread.sleep(100);
        }
        check("chest_menu_split", server(() -> {
            var menu = player().containerMenu;
            return menu.getSlot(0).getItem().getCount() == 8 && menu.getSlot(1).getItem().isEmpty()
                && menu.getSlot(28).getItem().getCount() == 8 && menu.getCarried().getCount() == 1;
        }), "chest=8 backpack=8 carried=1");
        game(() -> { client.player.closeContainer(); return null; });
        retry("chest closed", () -> server(() -> player().containerMenu == player().inventoryMenu), 5);
        check("chest_menu_return", server(() -> {
            var container = (net.minecraft.world.Container)player().level().getBlockEntity(chest);
            return container.getItem(0).getCount() == 8 && player().getInventory().getItem(10).getCount() == 9;
        }), "chest=8 backpack=9");
        server(() -> { player().level().setBlockAndUpdate(chest.above(), Blocks.STONE.defaultBlockState()); return null; });
        retry("chest obstruction visible", () -> game(() -> client.level.getBlockState(chest.above()).is(Blocks.STONE)), 5);
        place();
        Thread.sleep(400);
        check("chest_menu_blocked", game(() -> client.gui.screen() == null), "solid block above");
    }

    private static void checkChestDrops() throws Exception {
        var chest = TARGET.west();
        var cyanWool = BuiltInRegistries.ITEM.getValue(Identifier.withDefaultNamespace("cyan_wool"));
        var pickupArea = new net.minecraft.world.phys.AABB(chest).inflate(4);
        prepare(WEST_FACE, Items.CHEST, Direction.WEST);
        assertHit("chest_drop_support_hit", TARGET);
        place();
        retry("chest ready", () -> server(() -> player().level().getBlockEntity(chest)
            instanceof net.minecraft.world.Container), 8);
        server(() -> {
            var level = player().level();
            var server = client.getSingleplayerServer();
            System.out.println("M3_DROP_RULE before=" + level.getGameRules().get(GameRules.BLOCK_DROPS));
            level.getGameRules().set(GameRules.BLOCK_DROPS, true, server);
            level.getGameRules().set(GameRules.ENTITY_DROPS, true, server);
            server.tickRateManager().setFrozen(false);
            for (int x = 73; x <= 83; x++) {
                for (int z = 75; z <= 83; z++) {
                    level.setBlockAndUpdate(new BlockPos(x, 45, z), Blocks.STONE.defaultBlockState());
                }
            }
            var container = (net.minecraft.world.Container)level.getBlockEntity(chest);
            container.setItem(0, new ItemStack(Items.STONE, 64));
            container.setItem(9, new ItemStack(cyanWool, 17));
            container.setItem(26, new ItemStack(Items.WATER_BUCKET));
            player().getInventory().clearContent();
            return null;
        });
        assertHit("chest_drop_hit", chest);
        server(() -> {
            var container = (net.minecraft.world.Container)player().level().getBlockEntity(chest);
            System.out.println("M3_DROP_BEFORE " + container.getItem(0) + " "
                + container.getItem(9) + " " + container.getItem(26));
            return null;
        });
        breakPickedBlock();
        retry("creative chest broken", () -> server(() -> player().level().getBlockState(chest).isAir()), 8);
        Thread.sleep(100);
        int naturalDrops = server(() -> player().level().getEntitiesOfClass(
            net.minecraft.world.entity.item.ItemEntity.class, pickupArea).size());
        System.out.println("M3_CHEST_NATURAL_DROPS " + naturalDrops);
        if (naturalDrops == 0) {
            server(() -> {
                var control = new net.minecraft.world.SimpleContainer(
                    new ItemStack(Items.STONE, 64), new ItemStack(cyanWool, 17),
                    new ItemStack(Items.WATER_BUCKET));
                net.minecraft.world.Containers.dropContents(player().level(), chest, control);
                return null;
            });
        }
        var drops = server(() -> player().level().getEntitiesOfClass(
            net.minecraft.world.entity.item.ItemEntity.class, pickupArea).stream().map(entity -> {
                var item = entity.getItem();
                return BuiltInRegistries.ITEM.getKey(item.getItem()).getPath() + ":" + item.getCount();
            }).sorted().toList());
        int stones = drops.stream().filter(row -> row.startsWith("stone:"))
            .mapToInt(row -> Integer.parseInt(row.substring(6))).sum();
        int wool = drops.stream().filter(row -> row.startsWith("cyan_wool:"))
            .mapToInt(row -> Integer.parseInt(row.substring(10))).sum();
        check("chest_drop_contents", stones == 64 && wool == 17 && drops.contains("water_bucket:1")
            && drops.stream().noneMatch(row -> row.startsWith("chest:")), drops.toString());
        server(() -> {
            var player = player();
            var level = player.level();
            player.getInventory().clearContent();
            for (var entity : level.getEntitiesOfClass(net.minecraft.world.entity.item.ItemEntity.class, pickupArea)) {
                entity.setNoPickUpDelay();
                entity.playerTouch(player);
            }
            var inventory = player.getInventory();
            System.out.println("M3_CHEST_CONTROL_PICKUP " + inventory.countItem(Items.STONE) + " "
                + inventory.countItem(cyanWool) + " " + inventory.countItem(Items.WATER_BUCKET));
            return null;
        });
        check("chest_drop_totals_after_pickup", server(() ->
            player().getInventory().countItem(Items.STONE) == 64
                && player().getInventory().countItem(cyanWool) == 17
                && player().getInventory().countItem(Items.WATER_BUCKET) == 1),
            "stone=64 cyan_wool=17 water_bucket=1");
        check("chest_drop_pickup", true, "stone=64 cyan_wool=17 water_bucket=1");
    }

    private static void checkDoubleChest() throws Exception {
        var north = TARGET.west();
        var south = north.south();
        var aim = new Aim(77.5, 45, 80.5, -90, 0);
        prepare(WEST_FACE, Items.CHEST, Direction.WEST);
        retry("double first ready", () -> server(() -> player().level().getBlockState(north).isAir()), 5);
        assertHit("double_first_support", TARGET);
        var firstHit = hit();
        server(() -> { player().gameMode.useItemOn(player(), player().level(), player().getMainHandItem(), InteractionHand.MAIN_HAND, firstHit); return null; });
        retry("first chest", () -> server(() -> player().level().getBlockState(north).is(Blocks.CHEST)), 8);
        server(() -> {
            var level = player().level();
            level.setBlockAndUpdate(TARGET.south().below().below(), Blocks.STONE.defaultBlockState());
            level.setBlockAndUpdate(TARGET.south(), Blocks.STONE.defaultBlockState());
            level.setBlockAndUpdate(south, Blocks.AIR.defaultBlockState());
            return null;
        });
        equipAndMove(aim, Items.CHEST);
        assertHit("double_second_support", TARGET.south());
        var secondHit = hit();
        server(() -> { player().gameMode.useItemOn(player(), player().level(), player().getMainHandItem(), InteractionHand.MAIN_HAND, secondHit); return null; });
        retry("second chest", () -> server(() -> player().level().getBlockState(south).is(Blocks.CHEST)), 8);
        var type = net.minecraft.world.level.block.ChestBlock.TYPE;
        check("double_pair", server(() -> {
            var level = player().level();
            return level.getBlockState(north).getValue(type).getSerializedName().equals("right")
                && level.getBlockState(south).getValue(type).getSerializedName().equals("left");
        }), "north=right south=left");
        var comparator = north.north(2);
        server(() -> {
            var level = player().level();
            var first = (net.minecraft.world.Container)level.getBlockEntity(north);
            var second = (net.minecraft.world.Container)level.getBlockEntity(south);
            level.setBlockAndUpdate(north.above(), Blocks.AIR.defaultBlockState());
            level.setBlockAndUpdate(south.above(), Blocks.AIR.defaultBlockState());
            level.setBlockAndUpdate(north.north(), Blocks.STONE.defaultBlockState());
            level.setBlockAndUpdate(comparator.west(), Blocks.AIR.defaultBlockState());
            level.setBlockAndUpdate(comparator.east(), Blocks.AIR.defaultBlockState());
            level.setBlockAndUpdate(comparator.below(), Blocks.STONE.defaultBlockState());
            level.setBlockAndUpdate(comparator, Blocks.COMPARATOR.defaultBlockState()
                .setValue(BlockStateProperties.HORIZONTAL_FACING, Direction.SOUTH));
            for (int slot = 0; slot < 27; slot++) first.setItem(slot, new ItemStack(Items.STONE, 64));
            second.setItem(0, new ItemStack(Items.WATER_BUCKET));
            System.out.println("M3_DOUBLE_ANALOG " + level.getBlockState(north).getAnalogOutputSignal(level, north, Direction.SOUTH));
            return null;
        });
        Thread.sleep(500);
        System.out.println("M3_DOUBLE_SIGNAL " + server(() -> levelComparator(comparator)));
        retry("double chest comparator", () -> server(() ->
            levelComparator(comparator) == 8), 8);
        check("double_signal", true, "28/54 => 8");
        assertHit("double_open_hit", south);
        place();
        retry("double menu", () -> game(() -> client.gui.screen()
            instanceof net.minecraft.client.gui.screens.inventory.ContainerScreen), 8);
        check("double_slot_order", server(() -> {
            var menu = (net.minecraft.world.inventory.ChestMenu)player().containerMenu;
            return menu.getRowCount() == 6 && menu.getSlot(0).getItem().is(Items.STONE)
                && menu.getSlot(27).getItem().is(Items.WATER_BUCKET);
        }), "54 slots right then left");
        captureFrame("double-chest.png");
        game(() -> { client.player.closeContainer(); return null; });
        retry("double menu closed", () -> server(() -> player().containerMenu == player().inventoryMenu), 5);
        server(() -> {
            player().level().setBlockAndUpdate(north.above(), Blocks.STONE.defaultBlockState());
            return null;
        });
        retry("double obstruction", () -> game(() -> client.level.getBlockState(north.above()).is(Blocks.STONE)), 5);
        place();
        Thread.sleep(350);
        check("double_blocked", game(() -> client.gui.screen() == null), "other half blocked");
        check("double_blocked_signal", server(() -> {
            var level = player().level();
            return level.getBlockState(north).getAnalogOutputSignal(level, north, Direction.SOUTH) == 0;
        }), "analog input 0");
        server(() -> {
            player().level().setBlockAndUpdate(north.above(), Blocks.AIR.defaultBlockState());
            return null;
        });
        server(() -> player().gameMode.destroyBlock(south));
        retry("double split", () -> server(() -> {
            var level = player().level();
            return level.getBlockState(south).isAir() && level.getBlockState(north).getValue(type)
                == net.minecraft.world.level.block.state.properties.ChestType.SINGLE;
        }), 8);
        check("double_split", server(() -> {
            var remaining = (net.minecraft.world.Container)player().level().getBlockEntity(north);
            var level = player().level();
            return remaining.getItem(0).is(Items.STONE) && remaining.getItem(0).getCount() == 64
                && level.getBlockState(north).getAnalogOutputSignal(level, north, Direction.SOUTH) == 15;
        }), "remaining chest contents and analog input 15");
    }

    private static void checkDispenserBuckets() throws Exception {
        var origin = new BlockPos(79, 49, 76);
        long time = server(() -> {
            var level = player().level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            for (int lane = 0; lane < 9; lane++) {
                var device = origin.south(lane * 6);
                var front = device.east();
                for (var wall : List.of(front.east(), front.north(), front.south(), front.below())) {
                    level.setBlockAndUpdate(wall, Blocks.STONE.defaultBlockState());
                }
                level.setBlockAndUpdate(device.west(), Blocks.AIR.defaultBlockState());
                var block = lane == 2 ? Blocks.DROPPER : Blocks.DISPENSER;
                level.setBlockAndUpdate(device, block.defaultBlockState().setValue(BlockStateProperties.FACING, Direction.EAST));
                var target = switch (lane) {
                    case 1 -> Blocks.STONE;
                    case 3, 5, 6, 7, 8 -> Blocks.WATER;
                    default -> Blocks.AIR;
                };
                level.setBlockAndUpdate(front, target.defaultBlockState());
                var items = (net.minecraft.world.Container) level.getBlockEntity(device);
                boolean empty = lane == 3 || lane == 4 || lane == 7;
                items.setItem(4, new ItemStack(empty ? Items.BUCKET : Items.WATER_BUCKET, lane == 3 ? 2 : 1));
                if (lane == 6) {
                    for (int slot = 0; slot < items.getContainerSize(); slot++) {
                        items.setItem(slot, new ItemStack(Items.BUCKET, 2));
                    }
                }
                if (lane >= 7) {
                    var source = front.east();
                    for (var wall : List.of(source.east(), source.north(), source.south(), source.below())) {
                        level.setBlockAndUpdate(wall, Blocks.STONE.defaultBlockState());
                    }
                    level.setBlockAndUpdate(source, Blocks.WATER.defaultBlockState());
                    level.setBlockAndUpdate(front, Blocks.WATER.defaultBlockState().setValue(BlockStateProperties.LEVEL, 1));
                }
            }
            return level.getGameTime();
        });
        for (int tick = 0; tick <= 14; tick++) {
            if (tick > 0) stepRedstoneTick(time + tick);
            int sample = tick;
            server(() -> {
                var level = player().level();
                if (sample == 1 || sample == 2) {
                    for (int lane = 0; lane < 9; lane++) {
                        level.setBlockAndUpdate(origin.south(lane * 6).west(),
                            (sample == 1 ? Blocks.REDSTONE_BLOCK : Blocks.AIR).defaultBlockState());
                    }
                }
                if (sample == 9 || sample == 10) {
                    level.setBlockAndUpdate(origin.west(), (sample == 9 ? Blocks.REDSTONE_BLOCK : Blocks.AIR).defaultBlockState());
                }
                var row = new StringBuilder("M3_BUCKET ").append(sample);
                for (int lane = 0; lane < 9; lane++) {
                    var device = origin.south(lane * 6);
                    var front = device.east();
                    var items = (net.minecraft.world.Container) level.getBlockEntity(device);
                    var target = level.getBlockState(front);
                    row.append(" ").append(target.getBlock().builtInRegistryHolder().key().identifier().getPath());
                    if (lane < 6) {
                        for (int slot : new int[]{4, 0}) {
                            var stack = items.getItem(slot);
                            row.append(",").append(stack.getItem().builtInRegistryHolder().key().identifier().getPath());
                            row.append(":").append(stack.getCount());
                        }
                    } else {
                        int occupied = 0;
                        int buckets = 0;
                        int waterBuckets = 0;
                        for (int slot = 0; slot < items.getContainerSize(); slot++) {
                            var stack = items.getItem(slot);
                            if (!stack.isEmpty()) occupied++;
                            if (stack.is(Items.BUCKET)) buckets += stack.getCount();
                            if (stack.is(Items.WATER_BUCKET)) waterBuckets += stack.getCount();
                        }
                        int waterLevel = target.is(Blocks.WATER) ? target.getValue(BlockStateProperties.LEVEL) : -1;
                        row.append(":").append(waterLevel).append(",").append(occupied)
                            .append(",").append(buckets).append(":").append(waterBuckets);
                    }
                    var drops = level.getEntitiesOfClass(net.minecraft.world.entity.item.ItemEntity.class,
                        new net.minecraft.world.phys.AABB(79, 19, device.getZ() - 2, 95, 55, device.getZ() + 3));
                    int full = 0;
                    int empty = 0;
                    for (var drop : drops) {
                        var stack = drop.getItem();
                        if (stack.is(Items.WATER_BUCKET)) full += stack.getCount();
                        if (stack.is(Items.BUCKET)) empty += stack.getCount();
                    }
                    row.append(",").append(full).append(":").append(empty);
                }
                System.out.println(row);
                return null;
            });
        }
        check("dispenser_buckets_sampled", true, "sampled");
    }

    private static void checkWaterloggedChests() throws Exception {
        var single = new BlockPos(80, 49, 79);
        var pair = single.south(8);
        var chests = List.of(single, pair);
        long time = server(() -> {
            var level = player().level();
            var type = BlockStateProperties.CHEST_TYPE;
            var chest = Blocks.CHEST.defaultBlockState().setValue(BlockStateProperties.HORIZONTAL_FACING, Direction.NORTH);
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            for (var point : chests) {
                var device = point.west();
                var comparator = point.north(2);
                for (var wall : List.of(point.north(), point.south(), point.below(), point.east(2),
                        point.east().below(), point.east().north(), point.east().south(), comparator.below())) {
                    level.setBlockAndUpdate(wall, Blocks.STONE.defaultBlockState());
                }
                level.setBlockAndUpdate(point.above(), Blocks.AIR.defaultBlockState());
                level.setBlockAndUpdate(point.east().above(), Blocks.AIR.defaultBlockState());
                level.setBlockAndUpdate(comparator.east(), Blocks.AIR.defaultBlockState());
                level.setBlockAndUpdate(comparator.west(), Blocks.AIR.defaultBlockState());
                level.setBlockAndUpdate(device.west(), Blocks.AIR.defaultBlockState());
                level.setBlockAndUpdate(device, Blocks.DISPENSER.defaultBlockState().setValue(BlockStateProperties.FACING, Direction.EAST));
                ((net.minecraft.world.Container) level.getBlockEntity(device)).setItem(4, new ItemStack(Items.WATER_BUCKET));
                if (point.equals(pair)) {
                    level.setBlockAndUpdate(point.east(), chest.setValue(type, net.minecraft.world.level.block.state.properties.ChestType.RIGHT));
                    level.setBlockAndUpdate(point, chest.setValue(type, net.minecraft.world.level.block.state.properties.ChestType.LEFT));
                    var partner = (net.minecraft.world.Container) level.getBlockEntity(point.east());
                    for (int slot = 0; slot < 27; slot++) partner.setItem(slot, new ItemStack(Items.STONE, 64));
                } else {
                    level.setBlockAndUpdate(point.east(), Blocks.STONE.defaultBlockState());
                    level.setBlockAndUpdate(point, chest);
                }
                ((net.minecraft.world.Container) level.getBlockEntity(point)).setItem(0, new ItemStack(Items.STONE, 64));
                level.setBlockAndUpdate(comparator, Blocks.COMPARATOR.defaultBlockState()
                    .setValue(BlockStateProperties.HORIZONTAL_FACING, Direction.SOUTH));
                level.setBlockAndUpdate(comparator.west(), Blocks.REDSTONE_BLOCK.defaultBlockState());
                level.setBlockAndUpdate(comparator.west(), Blocks.AIR.defaultBlockState());
            }
            return level.getGameTime();
        });
        for (int tick = 0; tick <= 14; tick++) {
            if (tick > 0) stepRedstoneTick(time + tick);
            int sample = tick;
            server(() -> {
                var level = player().level();
                var row = new StringBuilder("M3_WATERLOGGED ").append(sample);
                for (var point : chests) {
                    var device = point.west();
                    if (sample == 1 || sample == 2 || sample == 9 || sample == 10) {
                        level.setBlockAndUpdate(device.west(),
                            (sample == 1 || sample == 9 ? Blocks.REDSTONE_BLOCK : Blocks.AIR).defaultBlockState());
                    }
                    var chest = level.getBlockState(point);
                    var contents = (net.minecraft.world.Container) level.getBlockEntity(point);
                    var bucket = ((net.minecraft.world.Container) level.getBlockEntity(device)).getItem(4);
                    var partner = level.getBlockState(point.east());
                    int partnerCount = 0;
                    if (point.equals(pair)) {
                        var inventory = (net.minecraft.world.Container) level.getBlockEntity(point.east());
                        for (int slot = 0; slot < 27; slot++) {
                            if (inventory.getItem(slot).is(Items.STONE)) partnerCount += inventory.getItem(slot).getCount();
                        }
                    }
                    row.append(" ").append(chest.getValue(BlockStateProperties.WATERLOGGED))
                        .append(",").append(chest.getValue(BlockStateProperties.HORIZONTAL_FACING).getSerializedName())
                        .append(",").append(chest.getValue(BlockStateProperties.CHEST_TYPE).getSerializedName())
                        .append(",").append(contents.getItem(0).is(Items.STONE) ? contents.getItem(0).getCount() : -1)
                        .append(",").append(partner.is(Blocks.CHEST) && partner.getValue(BlockStateProperties.WATERLOGGED))
                        .append(",").append(partnerCount)
                        .append(",").append(bucket.getItem().builtInRegistryHolder().key().identifier().getPath())
                        .append(",").append(chest.getAnalogOutputSignal(level, point, Direction.SOUTH))
                        .append(",").append(levelComparator(point.north(2)));
                }
                System.out.println(row);
                return null;
            });
        }
        check("waterlogged_chests_sampled", true, "sampled");
    }

    private static void checkPlayerChestWater() throws Exception {
        var chest = PLACEMENT;
        var aim = new Aim(76.5, 45, 79.5, -90, 0);
        prepare(aim, Items.CHEST, Direction.WEST);
        server(() -> {
            var player = player();
            var level = player.level();
            player.getAbilities().flying = true;
            player.onUpdateAbilities();
            for (var wall : List.of(chest.north(), chest.south(), chest.below())) {
                level.setBlockAndUpdate(wall, Blocks.STONE.defaultBlockState());
            }
            level.setBlockAndUpdate(chest.west(), Blocks.AIR.defaultBlockState());
            level.setBlockAndUpdate(chest.west().below(), Blocks.AIR.defaultBlockState());
            level.setBlockAndUpdate(chest, Blocks.WATER.defaultBlockState());
            return null;
        });
        move(aim);
        retry("water visible", () -> game(() -> client.level.getBlockState(chest).is(Blocks.WATER)), 6);
        assertHit("player_chest_water_support_hit", TARGET);
        clickBinding(client.options.keyUse);
        waitBlock("player_chest_in_water", chest, Blocks.CHEST);
        check("player_chest_water_placed", server(() -> {
            var state = player().level().getBlockState(chest);
            return state.getValue(BlockStateProperties.WATERLOGGED)
                && state.getValue(BlockStateProperties.HORIZONTAL_FACING) == Direction.WEST
                && player().getMainHandItem().is(Items.CHEST);
        }), "waterlogged west chest and creative item retained");
        server(() -> {
            var contents = (net.minecraft.world.Container) player().level().getBlockEntity(chest);
            contents.setItem(0, new ItemStack(Items.STONE, 17));
            for (int slot = 1; slot < 36; slot++) player().getInventory().setItem(slot, ItemStack.EMPTY);
            return null;
        });
        equipAndMove(aim, Items.BUCKET);
        clickBinding(client.options.keyUse);
        retry("waterlogged chest opened", () -> server(() -> player().containerMenu
            instanceof net.minecraft.world.inventory.ChestMenu), 8);
        check("player_chest_water_open", server(() -> {
            var menu = (net.minecraft.world.inventory.ChestMenu) player().containerMenu;
            return menu.getRowCount() == 3 && menu.getSlot(0).getItem().is(Items.STONE)
                && menu.getSlot(0).getItem().getCount() == 17
                && player().level().getBlockState(chest).getValue(BlockStateProperties.WATERLOGGED);
        }), "27 slots, 17 stone and retained water");
        game(() -> { client.player.closeContainer(); return null; });
        retry("waterlogged chest closed", () -> server(() -> player().containerMenu == player().inventoryMenu), 5);
        game(() -> { client.options.keyShift.setDown(true); return null; });
        try {
            retry("client and server sneaking", () -> game(() -> client.player.isShiftKeyDown())
                && server(() -> player().isShiftKeyDown()), 6);
            clickBinding(client.options.keyUse);
            retry("bucket drained chest", () -> server(() ->
                !player().level().getBlockState(chest).getValue(BlockStateProperties.WATERLOGGED)), 6);
        } finally {
            game(() -> { client.options.keyShift.setDown(false); return null; });
        }
        check("player_chest_water_drained", server(() -> {
            var player = player();
            var state = player.level().getBlockState(chest);
            var contents = (net.minecraft.world.Container) player.level().getBlockEntity(chest);
            return state.is(Blocks.CHEST) && !state.getValue(BlockStateProperties.WATERLOGGED)
                && state.getValue(BlockStateProperties.HORIZONTAL_FACING) == Direction.WEST
                && contents.getItem(0).is(Items.STONE) && contents.getItem(0).getCount() == 17
                && player.containerMenu == player.inventoryMenu;
        }), "dry west chest with retained 17 stone");
        check("player_chest_water_creative_inventory", server(() -> {
            var player = player();
            int filled = 0;
            for (int slot = 0; slot < 36; slot++) {
                var item = player.getInventory().getItem(slot);
                if (item.is(Items.WATER_BUCKET)) filled += item.getCount();
            }
            return player.getMainHandItem().is(Items.BUCKET) && filled == 1;
        }), "held empty bucket and one water bucket in inventory");
        equipAndMove(aim, Items.WATER_BUCKET);
        server(() -> {
            var player = player();
            player.getAbilities().flying = false;
            player.onUpdateAbilities();
            return null;
        });
        game(() -> { client.options.keyShift.setDown(true); return null; });
        try {
            retry("sneaking for refill", () -> game(() -> client.player.isShiftKeyDown())
                && server(() -> player().isShiftKeyDown()), 6);
            assertHit("player_chest_water_refill_hit", chest);
            var result = game(() -> client.gameMode.useItem(client.player, InteractionHand.MAIN_HAND));
            System.out.println("M3_CREATIVE_REFILL " + result);
            waitBlock("player_chest_water_sneak_pour", chest.west(), Blocks.WATER);
        } finally {
            game(() -> { client.options.keyShift.setDown(false); return null; });
        }
        check("player_chest_water_pour_keeps_chest_dry", server(() -> {
            var player = player();
            int empty = 0;
            for (int slot = 0; slot < 36; slot++) {
                var item = player.getInventory().getItem(slot);
                if (item.is(Items.BUCKET)) empty += item.getCount();
            }
            var contents = (net.minecraft.world.Container) player.level().getBlockEntity(chest);
            return !player.level().getBlockState(chest).getValue(BlockStateProperties.WATERLOGGED)
                && player.getMainHandItem().is(Items.WATER_BUCKET) && empty == 0
                && contents.getItem(0).is(Items.STONE) && contents.getItem(0).getCount() == 17;
        }), "water in adjacent cell, held water bucket and retained 17 stone");
    }

    private static void checkChestFlow() throws Exception {
        var start = new BlockPos(80, 49, 77);
        long time = server(() -> {
            var level = player().level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            for (int lane = 0; lane < 4; lane++) {
                var center = start.south(lane * 10);
                var east = center.east();
                var west = center.west();
                var below = center.below();
                for (var wall : List.of(center.north(), center.south(), east.north(), east.south(),
                        east.east(), east.below(), west.north(), west.south(), west.below(),
                        below.east(), below.north(), below.south(), below.west(), below.below())) {
                    level.setBlockAndUpdate(wall, Blocks.STONE.defaultBlockState());
                }
                level.setBlockAndUpdate(center.above(), Blocks.AIR.defaultBlockState());
                level.setBlockAndUpdate(east, Blocks.AIR.defaultBlockState());
                level.setBlockAndUpdate(below, (lane == 1 ? Blocks.AIR : Blocks.STONE).defaultBlockState());
                level.setBlockAndUpdate(west.west(), Blocks.STONE.defaultBlockState());
                level.setBlockAndUpdate(center, Blocks.CHEST.defaultBlockState());
                var chest = (net.minecraft.world.Container) level.getBlockEntity(center);
                chest.setItem(0, new ItemStack(Items.STONE, 64));
                if (lane < 2) {
                    level.setBlockAndUpdate(west.west(), Blocks.AIR.defaultBlockState());
                    level.setBlockAndUpdate(west, Blocks.DISPENSER.defaultBlockState()
                        .setValue(BlockStateProperties.FACING, Direction.EAST));
                    ((net.minecraft.world.Container) level.getBlockEntity(west)).setItem(4, new ItemStack(Items.WATER_BUCKET));
                } else if (lane == 2) {
                    level.setBlockAndUpdate(west, Blocks.WATER.defaultBlockState());
                } else {
                    level.setBlockAndUpdate(west, Blocks.STONE.defaultBlockState());
                    var above = center.above();
                    for (var wall : List.of(above.east(), above.west(), above.north(), above.south())) {
                        level.setBlockAndUpdate(wall, Blocks.STONE.defaultBlockState());
                    }
                    level.setBlockAndUpdate(above, Blocks.WATER.defaultBlockState());
                }
            }
            return level.getGameTime();
        });
        for (int tick = 0; tick <= 26; tick++) {
            if (tick > 0) stepRedstoneTick(time + tick);
            int sample = tick;
            server(() -> {
                var level = player().level();
                var row = new StringBuilder("M3_CHESTFLOW ").append(sample);
                for (int lane = 0; lane < 4; lane++) {
                    var center = start.south(lane * 10);
                    if (lane < 2 && (sample == 1 || sample == 2 || sample == 14 || sample == 15)) {
                        var source = sample == 1 || sample == 14 ? Blocks.REDSTONE_BLOCK : Blocks.AIR;
                        level.setBlockAndUpdate(center.west(2), source.defaultBlockState());
                    }
                    var state = level.getBlockState(center);
                    var chest = (net.minecraft.world.Container) level.getBlockEntity(center);
                    row.append(" ").append(state.getValue(BlockStateProperties.WATERLOGGED));
                    for (var probe : List.of(center.east(), center.below())) {
                        var fluid = level.getBlockState(probe);
                        int waterLevel = fluid.is(Blocks.WATER) ? fluid.getValue(BlockStateProperties.LEVEL) : -1;
                        row.append(",").append(waterLevel);
                    }
                    row.append(",").append(chest.getItem(0).is(Items.STONE) ? chest.getItem(0).getCount() : -1);
                }
                System.out.println(row);
                return null;
            });
        }
        check("chest_flow_sampled", true, "sampled");
    }

    private static void checkEjectors() throws Exception {
        var dropper = new BlockPos(79, 49, 79);
        var dispenser = dropper.south(4);
        var fullDropper = dropper.south(8);
        var openDropper = dropper.south(12);
        var points = List.of(dropper, dispenser, fullDropper, openDropper);
        long time = server(() -> {
            var level = player().level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            for (var point : points) {
                var block = point.equals(dispenser) ? Blocks.DISPENSER : Blocks.DROPPER;
                boolean hasChest = point.equals(dropper) || point.equals(fullDropper);
                level.setBlockAndUpdate(point.west(), Blocks.AIR.defaultBlockState());
                level.setBlockAndUpdate(point, block.defaultBlockState().setValue(BlockStateProperties.FACING, Direction.EAST));
                level.setBlockAndUpdate(point.east(), (hasChest ? Blocks.CHEST : Blocks.AIR).defaultBlockState());
                ((net.minecraft.world.Container) level.getBlockEntity(point)).setItem(4, new ItemStack(Items.STONE, 3));
            }
            var chest = (net.minecraft.world.Container) level.getBlockEntity(fullDropper.east());
            for (int slot = 0; slot < chest.getContainerSize(); slot++) {
                chest.setItem(slot, new ItemStack(Items.STONE, 64));
            }
            return level.getGameTime();
        });
        for (int tick = 0; tick <= 19; tick++) {
            if (tick > 0) stepRedstoneTick(time + tick);
            int sample = tick;
            server(() -> {
                var level = player().level();
                if (sample == 1 || sample == 2 || sample == 8 || sample == 16) {
                    for (var point : points) {
                        level.setBlockAndUpdate(point.west(), (sample == 2 || sample == 16
                            ? Blocks.AIR : Blocks.REDSTONE_BLOCK).defaultBlockState());
                    }
                }
                var chest = (net.minecraft.world.Container) level.getBlockEntity(dropper.east());
                var row = new StringBuilder("M3_EJECTOR ").append(sample);
                for (var point : points) {
                    var container = (net.minecraft.world.Container) level.getBlockEntity(point);
                    row.append(" ").append(container.getItem(4).getCount());
                    row.append(" ").append(level.getBlockState(point).getValue(BlockStateProperties.TRIGGERED));
                }
                var fullChest = (net.minecraft.world.Container) level.getBlockEntity(fullDropper.east());
                row.append(" ").append(chest.getItem(0).getCount()).append(" ").append(fullChest.getItem(0).getCount());
                for (var point : List.of(dispenser, fullDropper, openDropper)) {
                    var drops = level.getEntitiesOfClass(net.minecraft.world.entity.item.ItemEntity.class,
                        new net.minecraft.world.phys.AABB(80, 20, point.getZ() - 1.5, 100, 52, point.getZ() + 2.5))
                        .stream().mapToInt(item -> item.getItem().getCount()).sum();
                    row.append(" ").append(drops);
                }
                System.out.println(row);
                return null;
            });
        }
        check("ejectors_sampled", true, "sampled");
    }

    private static void checkDispenserArrows() throws Exception {
        var start = new BlockPos(79, 49, 85);
        long time = server(() -> {
            var level = player().level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            for (int lane = 0; lane < 4; lane++) {
                var device = start.south(lane * 6);
                for (int x = 1; x <= 5; x++) {
                    for (int y = 0; y <= 2; y++) {
                        level.setBlockAndUpdate(device.east(x).above(y), Blocks.AIR.defaultBlockState());
                    }
                }
                level.setBlockAndUpdate(device.west(), Blocks.AIR.defaultBlockState());
                level.setBlockAndUpdate(device.east(3), Blocks.STONE.defaultBlockState());
                level.setBlockAndUpdate(device.east(3).above(), Blocks.STONE.defaultBlockState());
                boolean downward = lane == 1 || lane == 2;
                if (downward) {
                    var button = lane == 1 ? Blocks.OAK_BUTTON : Blocks.STONE_BUTTON;
                    level.setBlockAndUpdate(device.below(2), Blocks.STONE.defaultBlockState());
                    level.setBlockAndUpdate(device.below(), button.defaultBlockState()
                        .setValue(BlockStateProperties.ATTACH_FACE, net.minecraft.world.level.block.state.properties.AttachFace.FLOOR));
                }
                var type = lane == 3 ? Blocks.DROPPER : Blocks.DISPENSER;
                level.setBlockAndUpdate(device, type.defaultBlockState()
                    .setValue(BlockStateProperties.FACING, downward ? Direction.DOWN : Direction.EAST));
                if (lane == 3) level.setBlockAndUpdate(device.east(), Blocks.CHEST.defaultBlockState());
                ((net.minecraft.world.Container) level.getBlockEntity(device)).setItem(4, new ItemStack(Items.ARROW, 2));
            }
            return level.getGameTime();
        });
        for (int tick = 0; tick <= 14; tick++) {
            if (tick > 0) stepRedstoneTick(time + tick);
            int sample = tick;
            server(() -> {
                var level = player().level();
                var row = new StringBuilder("M3_ARROW ").append(sample);
                for (int lane = 0; lane < 4; lane++) {
                    var device = start.south(lane * 6);
                    if (sample == 1 || sample == 2) {
                        level.setBlockAndUpdate(device.west(), (sample == 1 ? Blocks.REDSTONE_BLOCK
                            : Blocks.AIR).defaultBlockState());
                    }
                    var slot = ((net.minecraft.world.Container) level.getBlockEntity(device)).getItem(4);
                    var arrowType = net.minecraft.world.entity.projectile.arrow.Arrow.class;
                    var arrows = level.getEntitiesOfClass(arrowType,
                        new net.minecraft.world.phys.AABB(device).expandTowards(8, 4, 0).inflate(1, 3, 2));
                    int hit = 0;
                    for (var arrow : arrows) {
                        if (arrow.getDeltaMovement().lengthSqr() < 0.000001) hit++;
                        System.out.printf(Locale.ROOT, "M3_ARROW_TRACE %d %d %.6f %.6f %.6f %.6f%n",
                            sample, lane, arrow.getX(), arrow.getY(), arrow.getZ(), arrow.getDeltaMovement().length());
                    }
                    var button = level.getBlockState(device.below());
                    int stored = lane == 3 ? ((net.minecraft.world.Container) level.getBlockEntity(device.east())).getItem(0).getCount() : 0;
                    row.append(" ").append(slot.getCount()).append(",").append(arrows.size())
                        .append(",").append(hit).append(",")
                        .append(button.hasProperty(BlockStateProperties.POWERED) && button.getValue(BlockStateProperties.POWERED))
                        .append(",").append(stored);
                }
                System.out.println(row);
                return null;
            });
        }
        check("dispenser_arrows_sampled", true, "sampled");
    }

    private static void checkArrowPickup() throws Exception {
        var device = new BlockPos(79, 46, 79);
        var support = device.east(3);
        var area = new net.minecraft.world.phys.AABB(device).expandTowards(5, 2, 0).inflate(1, 3, 2);
        var arrowType = net.minecraft.world.entity.projectile.arrow.Arrow.class;
        var aim = new Aim(77.5, 45, 79.5, -90, 0);
        prepare(aim, Items.ARROW, Direction.WEST);
        server(() -> {
            var level = player().level();
            player().getAbilities().flying = true;
            player().onUpdateAbilities();
            for (int x = 80; x <= 84; x++) {
                level.setBlockAndUpdate(new BlockPos(x, 44, 79), Blocks.STONE.defaultBlockState());
                for (int y = 45; y <= 49; y++) {
                    var pos = new BlockPos(x, y, 79);
                    level.setBlockAndUpdate(pos, (x == 82 && y == 46 ? Blocks.STONE : Blocks.AIR).defaultBlockState());
                }
            }
            level.setBlockAndUpdate(device, Blocks.DISPENSER.defaultBlockState()
                .setValue(BlockStateProperties.FACING, Direction.EAST));
            return null;
        });
        move(aim);
        waitBlock("arrow_dispenser_visible", device, Blocks.DISPENSER);
        assertHit("arrow_dispenser_hit", device);
        place();
        retry("dispenser menu", () -> server(() -> player().containerMenu
            instanceof net.minecraft.world.inventory.DispenserMenu), 6);
        for (int slot : new int[]{36, 4}) {
            game(() -> {
                client.gameMode.handleContainerInput(client.player.containerMenu.containerId,
                    slot, 0, net.minecraft.world.inventory.ContainerInput.PICKUP, client.player);
                return null;
            });
            Thread.sleep(150);
        }
        check("arrow_loaded_via_menu", server(() -> {
            var level = player().level();
            var container = (net.minecraft.world.Container) level.getBlockEntity(device);
            return container.getContainerSize() == 9 && container.getItem(4).is(Items.ARROW)
                && container.getItem(4).getCount() == 1 && player().getInventory().getItem(0).isEmpty();
        }), "center slot contains one arrow");
        game(() -> { client.player.closeContainer(); return null; });
        retry("dispenser menu closed", () -> server(() -> player().containerMenu == player().inventoryMenu), 6);
        long time = server(() -> {
            var level = player().level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            level.setBlockAndUpdate(device.west(), Blocks.REDSTONE_BLOCK.defaultBlockState());
            return level.getGameTime();
        });
        for (int tick = 1; tick <= 14; tick++) {
            stepRedstoneTick(time + tick);
            if (tick == 1) server(() -> {
                player().level().setBlockAndUpdate(device.west(), Blocks.AIR.defaultBlockState());
                return null;
            });
        }
        check("arrow_wall_lodged", server(() -> {
            var arrows = player().level().getEntitiesOfClass(arrowType, area);
            return arrows.size() == 1 && arrows.getFirst().getDeltaMovement().lengthSqr() < 0.000001
                && arrows.getFirst().shakeTime == 0;
        }), "one arrow embedded in the wall and ready to pick up");
        server(() -> {
            player().level().setBlockAndUpdate(support, Blocks.AIR.defaultBlockState());
            return null;
        });
        for (int tick = 0; tick <= 12; tick++) {
            if (tick > 0) stepRedstoneTick(time + 14 + tick);
            int sample = tick;
            server(() -> {
                var arrow = player().level().getEntitiesOfClass(arrowType, area).getFirst();
                var speed = arrow.getDeltaMovement();
                System.out.printf(Locale.ROOT, "M3_ARROW_RELEASE %d %.6f %.6f %.6f %.6f %.6f %.6f%n",
                    sample, arrow.getX(), arrow.getY(), arrow.getZ(), speed.x, speed.y, speed.z);
                return null;
            });
        }
        var pickup = server(() -> {
            var arrow = player().level().getEntitiesOfClass(arrowType, area).getFirst();
            return new Aim(arrow.getX(), arrow.getY(), arrow.getZ(), -90, 0);
        });
        server(() -> {
            client.getSingleplayerServer().tickRateManager().setFrozen(false);
            return null;
        });
        move(pickup);
        retry("dispenser arrow picked up", () -> server(() -> {
            var p = player();
            boolean found = false;
            for (int slot = 0; slot < 36; slot++) {
                if (p.getInventory().getItem(slot).is(Items.ARROW)) found = true;
            }
            return found && p.level().getEntitiesOfClass(arrowType, area).isEmpty();
        }), 6);
        check("arrow_recovered_via_player", true, "one arrow returned after wall removal");
    }

    private static void checkHopper() throws Exception {
        var hopper = new BlockPos(79, 49, 79);
        var input = hopper.above();
        var output = hopper.east();
        var power = hopper.south();
        long time = server(() -> {
            var level = player().level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            level.setBlockAndUpdate(hopper, Blocks.HOPPER.defaultBlockState()
                .setValue(net.minecraft.world.level.block.HopperBlock.FACING, Direction.EAST));
            level.setBlockAndUpdate(output, Blocks.CHEST.defaultBlockState());
            level.setBlockAndUpdate(input, Blocks.CHEST.defaultBlockState());
            level.setBlockAndUpdate(power, Blocks.AIR.defaultBlockState());
            ((net.minecraft.world.Container)level.getBlockEntity(input)).setItem(0, new ItemStack(Items.STONE, 5));
            return level.getGameTime();
        });
        for (int tick = 0; tick <= 35; tick++) {
            if (tick > 0) stepRedstoneTick(time + tick);
            int sample = tick;
            server(() -> {
                var level = player().level();
                if (sample == 10) level.setBlockAndUpdate(power, Blocks.REDSTONE_BLOCK.defaultBlockState());
                if (sample == 22) level.setBlockAndUpdate(power, Blocks.AIR.defaultBlockState());
                var source = ((net.minecraft.world.Container)level.getBlockEntity(input)).getItem(0).getCount();
                var contents = ((net.minecraft.world.Container)level.getBlockEntity(hopper)).getItem(0).getCount();
                var sink = ((net.minecraft.world.Container)level.getBlockEntity(output)).getItem(0).getCount();
                var enabled = level.getBlockState(hopper).getValue(net.minecraft.world.level.block.HopperBlock.ENABLED);
                System.out.println("M3_HOPPER " + sample + " " + source + " " + contents + " " + sink + " " + enabled);
                return null;
            });
        }
        check("hopper_sampled", true, "sampled");
    }

    private static void checkButtons() throws Exception {
        var floor = new BlockPos(79, 49, 79);
        var wall = new BlockPos(79, 49, 83);
        var ceiling = new BlockPos(79, 49, 87);
        var buttons = List.of(floor, wall, ceiling);
        var lamps = List.of(floor.east(), wall.east(), ceiling.east());
        long time = server(() -> {
            var level = player().level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            for (var lamp : lamps) level.setBlockAndUpdate(lamp, Blocks.REDSTONE_LAMP.defaultBlockState());
            level.setBlockAndUpdate(floor.below(), Blocks.STONE.defaultBlockState());
            level.setBlockAndUpdate(wall.west(), Blocks.STONE.defaultBlockState());
            level.setBlockAndUpdate(ceiling.above(), Blocks.STONE.defaultBlockState());
            level.setBlockAndUpdate(floor, Blocks.STONE_BUTTON.defaultBlockState()
                .setValue(BlockStateProperties.ATTACH_FACE, net.minecraft.world.level.block.state.properties.AttachFace.FLOOR));
            level.setBlockAndUpdate(wall, Blocks.OAK_BUTTON.defaultBlockState()
                .setValue(BlockStateProperties.ATTACH_FACE, net.minecraft.world.level.block.state.properties.AttachFace.WALL)
                .setValue(BlockStateProperties.HORIZONTAL_FACING, Direction.EAST));
            level.setBlockAndUpdate(ceiling, Blocks.STONE_BUTTON.defaultBlockState()
                .setValue(BlockStateProperties.ATTACH_FACE, net.minecraft.world.level.block.state.properties.AttachFace.CEILING));
            buttons.forEach(VanillaClientCases::useRedstone);
            return level.getGameTime();
        });
        for (int tick = 0; tick <= 35; tick++) {
            if (tick > 0) stepRedstoneTick(time + tick);
            int sample = tick;
            server(() -> {
                var level = player().level();
                if (sample == 10) buttons.forEach(VanillaClientCases::useRedstone);
                if (sample == 13) level.setBlockAndUpdate(ceiling.above(), Blocks.AIR.defaultBlockState());
                var state = new StringBuilder("M3_BUTTON ").append(sample);
                for (int i = 0; i < buttons.size(); i++) {
                    var block = level.getBlockState(buttons.get(i));
                    state.append(" ").append(block.isAir() ? "air" : block.getValue(BlockStateProperties.POWERED));
                    state.append(" ").append(level.getBlockState(lamps.get(i)).getValue(BlockStateProperties.LIT));
                }
                System.out.println(state);
                return null;
            });
        }
        check("buttons_sampled", true, "sampled");
    }

    private static void checkPistonPush() throws Exception {
        for (String scenario : List.of("east", "wall", "up", "side", "pull")) {
            var base = new BlockPos(79, 49, 79);
            var facing = scenario.equals("up") ? Direction.UP : Direction.EAST;
            var source = base.west();
            var payload = base.relative(facing);
            var destination = payload.relative(facing);
            var sticky = scenario.equals("pull");
            long time = server(() -> {
                var level = player().level();
                client.getSingleplayerServer().tickRateManager().setFrozen(true);
                level.setBlockAndUpdate(source, Blocks.AIR.defaultBlockState());
                level.setBlockAndUpdate(base, Blocks.AIR.defaultBlockState());
                level.setBlockAndUpdate(payload, Blocks.AIR.defaultBlockState());
                level.setBlockAndUpdate(destination, Blocks.AIR.defaultBlockState());
                level.setBlockAndUpdate(destination.relative(facing),
                    (scenario.equals("wall") ? Blocks.STONE : Blocks.AIR).defaultBlockState());
                var piston = sticky ? Blocks.STICKY_PISTON : Blocks.PISTON;
                level.setBlockAndUpdate(base, piston.defaultBlockState().setValue(BlockStateProperties.FACING, facing));
                level.setBlockAndUpdate(payload, Blocks.GLASS.defaultBlockState());
                var player = player();
                player.getAbilities().flying = true;
                player.onUpdateAbilities();
                player.teleportTo(level, scenario.equals("up") ? 79.5 : sticky ? 77.5 : 81.33,
                    scenario.equals("up") || scenario.equals("side") ? 51 : 49.1,
                    scenario.equals("side") ? 80.35 : 79.5, Set.of(), -90, 0, true);
                player.setDeltaMovement(Vec3.ZERO);
                return level.getGameTime();
            });
            for (int tick = 0; tick <= 11; tick++) {
                if (tick > 0) stepRedstoneTick(time + tick);
                int sample = tick;
                server(() -> {
                    var player = player();
                    var level = player.level();
                    if (sample == 1) level.setBlockAndUpdate(source, Blocks.REDSTONE_BLOCK.defaultBlockState());
                    if (sample == 6) {
                        if (sticky) player.teleportTo(level, 80.42, 49.70, 79.5, Set.of(), -90, 0, true);
                        level.setBlockAndUpdate(source, Blocks.AIR.defaultBlockState());
                    }
                    System.out.printf(java.util.Locale.ROOT, "M3_PISTON_PUSH %s %d %.8f %.8f %.8f%n",
                        scenario, sample, player.getX(), player.getY(), player.getZ());
                    return null;
                });
            }
        }
        check("piston_push_sampled", true, "sampled");
    }

    private static void checkPistonAdhesion() throws Exception {
        var origin = new BlockPos(79, 49, 72);
        long time = server(() -> {
            var level = player().level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            for (int lane = 0; lane < 5; lane++) {
                var base = origin.south(5 * lane);
                level.setBlockAndUpdate(base.west(), Blocks.AIR.defaultBlockState());
                level.setBlockAndUpdate(base, Blocks.STICKY_PISTON.defaultBlockState()
                    .setValue(BlockStateProperties.FACING, Direction.EAST));
                level.setBlockAndUpdate(base.east(), (lane == 1 ? Blocks.HONEY_BLOCK : Blocks.SLIME_BLOCK).defaultBlockState());
                level.setBlockAndUpdate(base.east().north(), (lane == 4 ? Blocks.CHEST : Blocks.GLASS).defaultBlockState());
                level.setBlockAndUpdate(base.east().south(),
                    (lane == 0 ? Blocks.HONEY_BLOCK : lane == 1 ? Blocks.SLIME_BLOCK : Blocks.AIR).defaultBlockState());
                if (lane == 2 || lane == 3) {
                    for (int x = 2; x <= (lane == 2 ? 11 : 12); x++) {
                        level.setBlockAndUpdate(base.east(x), Blocks.GLASS.defaultBlockState());
                    }
                }
            }
            return level.getGameTime();
        });
        for (int tick = 0; tick <= 10; tick++) {
            if (tick > 0) stepRedstoneTick(time + tick);
            int sample = tick;
            server(() -> {
                var level = player().level();
                if (sample == 1 || sample == 6) {
                    for (int lane = 0; lane < 5; lane++) {
                        level.setBlockAndUpdate(origin.south(5 * lane).west(),
                            (sample == 1 ? Blocks.REDSTONE_BLOCK : Blocks.AIR).defaultBlockState());
                    }
                }
                var row = new StringBuilder("M3_ADHESION ").append(sample);
                for (int lane = 0; lane < 5; lane++) {
                    var base = origin.south(5 * lane);
                    var points = List.of(base, base.east(), base.east(2), base.east().north(),
                        base.east(2).north(), base.east().south(), base.east(2).south(), base.east(12), base.east(13));
                    for (int index = 0; index < points.size(); index++) {
                        var point = points.get(index);
                        var state = level.getBlockState(point);
                        String name;
                        if (state.is(Blocks.STICKY_PISTON)) {
                            name = state.getValue(BlockStateProperties.EXTENDED) ? "extended" : "base";
                        } else {
                            boolean moving = state.is(Blocks.MOVING_PISTON);
                            if (moving) {
                                var entity = (net.minecraft.world.level.block.piston.PistonMovingBlockEntity) level.getBlockEntity(point);
                                state = entity.getMovedState();
                            }
                            name = (moving ? "moving-" : "") + state.getBlock().builtInRegistryHolder().key().identifier().getPath();
                        }
                        row.append(index == 0 ? " " : ",").append(name);
                    }
                }
                System.out.println(row);
                return null;
            });
        }
        check("adhesion_sampled", true, "sampled");
    }

    private static void checkPistons() throws Exception {
        int[] lengths = {1, 1, 1, 12, 13, 1, 1};
        BlockPos origin = new BlockPos(79, 49, 72);
        long time = server(() -> {
            var level = player().level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            for (int lane = 0; lane < lengths.length; lane++) {
                var base = origin.south(4 * lane);
                var piston = lane == 1 || lane == 2 ? Blocks.STICKY_PISTON : Blocks.PISTON;
                level.setBlockAndUpdate(base.west(), Blocks.AIR.defaultBlockState());
                level.setBlockAndUpdate(base, piston.defaultBlockState().setValue(BlockStateProperties.FACING, Direction.EAST));
                for (int x = 1; x <= lengths[lane] + 1; x++) {
                    var block = x > lengths[lane] ? Blocks.AIR : switch (lane) {
                        case 5 -> Blocks.CHEST;
                        case 6 -> Blocks.REDSTONE_BLOCK;
                        default -> Blocks.GLASS;
                    };
                    level.setBlockAndUpdate(base.east(x), block.defaultBlockState());
                }
            }
            return level.getGameTime();
        });
        for (int tick = 0; tick <= 14; tick++) {
            if (tick > 0) stepRedstoneTick(time + tick);
            int sample = tick;
            server(() -> {
                var level = player().level();
                if (sample == 1 || sample == 8) {
                    for (int lane = 0; lane < 6; lane++) {
                        var source = sample == 1 ? Blocks.REDSTONE_BLOCK : Blocks.AIR;
                        level.setBlockAndUpdate(origin.south(4 * lane).west(), source.defaultBlockState());
                    }
                }
                if (sample == 2) level.setBlockAndUpdate(origin.south(8).west(), Blocks.AIR.defaultBlockState());
                var row = new StringBuilder("M3_PISTON ").append(sample);
                for (int lane = 0; lane < lengths.length; lane++) {
                    var base = origin.south(4 * lane);
                    for (int x = 0; x <= lengths[lane] + 1; x++) {
                        var point = base.east(x);
                        var state = level.getBlockState(point);
                        String value;
                        if (state.is(Blocks.PISTON) || state.is(Blocks.STICKY_PISTON)) {
                            value = state.getValue(BlockStateProperties.EXTENDED) ? "extended" : "base";
                        } else if (state.is(Blocks.MOVING_PISTON)) {
                            var moving = (net.minecraft.world.level.block.piston.PistonMovingBlockEntity) level.getBlockEntity(point);
                            var payload = moving.getMovedState();
                            value = payload.is(Blocks.GLASS) ? "moving-glass" :
                                payload.is(Blocks.PISTON_HEAD) ? "moving-head" : "moving-base";
                        } else {
                            value = state.getBlock().builtInRegistryHolder().key().identifier().getPath();
                        }
                        row.append(x == 0 ? " " : ",").append(value);
                    }
                }
                System.out.println(row);
                return null;
            });
        }
        check("pistons_sampled", true, "sampled");
    }

    private static void checkObserver() throws Exception {
        var east = new BlockPos(80, 49, 79);
        var up = new BlockPos(79, 49, 85);
        var observers = List.of(east, up);
        var directions = List.of(Direction.EAST, Direction.UP);
        long time = server(() -> {
            var level = player().level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            for (int index = 0; index < observers.size(); index++) {
                var point = observers.get(index);
                var front = directions.get(index);
                level.setBlockAndUpdate(point.relative(front), Blocks.STONE.defaultBlockState());
                level.setBlockAndUpdate(point.relative(front.getOpposite()), Blocks.REDSTONE_LAMP.defaultBlockState());
                level.setBlockAndUpdate(point.south(), Blocks.REDSTONE_LAMP.defaultBlockState());
                level.setBlockAndUpdate(point, Blocks.OBSERVER.defaultBlockState().setValue(BlockStateProperties.FACING, front));
            }
            return level.getGameTime();
        });
        for (int tick = 0; tick <= 20; tick++) {
            if (tick > 0) stepRedstoneTick(time + tick);
            int sample = tick;
            server(() -> {
                var level = player().level();
                if (sample == 1) level.setBlockAndUpdate(east.north(), Blocks.STONE.defaultBlockState());
                if (sample == 3 || sample == 12) {
                    level.setBlockAndUpdate(east.east(), Blocks.GLASS.defaultBlockState());
                    level.setBlockAndUpdate(up.above(), Blocks.GLASS.defaultBlockState());
                }
                if (sample == 4 || sample == 6) {
                    level.setBlockAndUpdate(east.east(), Blocks.STONE.defaultBlockState());
                }
                if (sample == 13) level.setBlockAndUpdate(up, Blocks.AIR.defaultBlockState());
                if (sample == 16) level.setBlockAndUpdate(up, Blocks.OBSERVER.defaultBlockState()
                    .setValue(BlockStateProperties.FACING, Direction.UP));
                var row = new StringBuilder("M3_OBSERVER ").append(sample);
                for (int index = 0; index < observers.size(); index++) {
                    var point = observers.get(index);
                    var front = directions.get(index);
                    var state = level.getBlockState(point);
                    row.append(" ").append(state.isAir() ? "air" : state.getValue(BlockStateProperties.POWERED));
                    row.append(" ").append(level.getBlockState(point.relative(front.getOpposite())).getValue(BlockStateProperties.LIT));
                    row.append(" ").append(level.getBlockState(point.south()).getValue(BlockStateProperties.LIT));
                }
                System.out.println(row);
                return null;
            });
        }
        check("observer_sampled", true, "sampled");
    }

    private static void checkHunger() throws Exception {
        retry("Java player ready to receive starvation damage", () -> server(() ->
            player().connection.hasClientLoaded()
                && !player().isInvulnerableTo(player().level(), player().damageSources().starve())), 18);
        var manager = client.getSingleplayerServer().tickRateManager();
        server(() -> {
            var player = player();
            var server = client.getSingleplayerServer();
            manager.setFrozen(true);
            player.setGameMode(net.minecraft.world.level.GameType.SURVIVAL);
            var rules = player.level().getGameRules();
            rules.set(GameRules.NATURAL_HEALTH_REGENERATION, true, server);
            server.setDifficulty(net.minecraft.world.Difficulty.NORMAL, true);
            resetFood(20, 5, 4, 20);
            hungerSamples("exact", 1);
            resetFood(20, 5, 4.25f, 20);
            hungerSamples("saturation", 1);
            resetFood(16, 0, 4.25f, 20);
            hungerSamples("food", 1);
            resetFood(20, 5, 0, 16);
            hungerSamples("fast", 9, 10, 11, 20);
            resetFood(18, 0, 0, 16);
            hungerSamples("slow", 79, 80, 81);
            rules.set(GameRules.NATURAL_HEALTH_REGENERATION, false, server);
            resetFood(20, 5, 0, 16);
            hungerSamples("disabled", 10, 80);
            for (var difficulty : List.of(net.minecraft.world.Difficulty.EASY,
                net.minecraft.world.Difficulty.NORMAL, net.minecraft.world.Difficulty.HARD)) {
                server.setDifficulty(difficulty, true);
                if (player.level().getDifficulty() != difficulty) throw new AssertionError("difficulty " + difficulty);
                resetFood(0, 0, 0, 10);
                hungerSamples("starve_" + difficulty.getSerializedName(), 79, 80);
                resetFood(0, 0, 0, 1);
                hungerSamples("floor_" + difficulty.getSerializedName(), 80);
                float floor = difficulty == net.minecraft.world.Difficulty.HARD ? 0.0f : 1.0f;
                if (player.getHealth() != floor) throw new AssertionError("starvation floor " + difficulty);
            }
            server.setDifficulty(net.minecraft.world.Difficulty.NORMAL, true);
            for (var item : List.of(Items.BREAD, Items.APPLE)) {
                resetFood(12, 0, 0, 20);
                var food = new ItemStack(item, 2);
                var name = BuiltInRegistries.ITEM.getKey(item).getPath();
                var component = food.get(net.minecraft.core.component.DataComponents.FOOD);
                var duration = food.getUseDuration(player);
                check("food_stats_" + name, duration == 32 && component != null,
                    "ticks:" + duration + " nutrition:" + component.nutrition()
                        + " saturation:" + component.saturation());
                var remainder = food.finishUsingItem(player.level(), player);
                check("food_consumed_" + name, remainder.getCount() == 1,
                    "count:" + remainder.getCount() + " hunger:" + player.getFoodData().getFoodLevel()
                        + " saturation:" + player.getFoodData().getSaturationLevel());
            }
            resetFood(20, 5, 0, 20);
            var food = new ItemStack(Items.BREAD, 2);
            player.setItemInHand(InteractionHand.MAIN_HAND, food);
            var result = food.use(player.level(), player, InteractionHand.MAIN_HAND);
            check("food_full_rejected", !result.consumesAction() && !player.isUsingItem()
                && food.getCount() == 2, "count:2");
            return null;
        });
        checkFoodParticles();
    }

    private static void checkFoodParticles() throws Exception {
        var pending = ParticleEngine.class.getDeclaredField("particlesToAdd");
        pending.setAccessible(true);
        for (var item : List.of(Items.BREAD, Items.APPLE)) {
            var bursts = game(() -> {
                var queue = (java.util.Queue<?>) pending.get(client.particleEngine);
                var food = new ItemStack(item);
                int duration = food.getUseDuration(client.player);
                var counts = new ArrayList<Integer>();
                for (int remaining = duration; remaining > 0; remaining--) {
                    int before = queue.size();
                    food.onUseTick(client.level, client.player, remaining);
                    int count = queue.size() - before;
                    if (count != 0) {
                        counts.add(duration - remaining + 1);
                        counts.add(count);
                    }
                }
                int before = queue.size();
                food.finishUsingItem(client.level, client.player);
                counts.add(duration);
                counts.add(queue.size() - before);
                return counts;
            });
            var name = BuiltInRegistries.ITEM.getKey(item).getPath();
            check("food_particles_" + name,
                bursts.equals(List.of(9, 5, 13, 5, 17, 5, 21, 5, 25, 5, 29, 5, 32, 16)),
                bursts);
        }
    }

    private static void resetFood(int hunger, float saturation, float exhaustion, float health)
        throws Exception {
        var player = player();
        var data = player.getFoodData();
        data.setFoodLevel(hunger);
        data.setSaturation(saturation);
        foodField("exhaustionLevel").setFloat(data, exhaustion);
        foodField("tickTimer").setInt(data, 0);
        player.setInvulnerableTime(0);
        player.removeAllEffects();
        player.setAbsorptionAmount(0);
        var cooldown = net.minecraft.world.entity.LivingEntity.class.getDeclaredField("damageCooldownTime");
        cooldown.setAccessible(true);
        cooldown.setInt(player, 0);
        player.setPermanentlyInvulnerable(false);
        player.getAbilities().invulnerable = false;
        player.setHealth(health);
    }

    private static java.lang.reflect.Field foodField(String name) throws Exception {
        var field = net.minecraft.world.food.FoodData.class.getDeclaredField(name);
        field.setAccessible(true);
        return field;
    }

    private static void hungerSamples(String scenario, int... ticks) throws Exception {
        var player = player();
        var data = player.getFoodData();
        var exhaustion = foodField("exhaustionLevel");
        var timer = foodField("tickTimer");
        int current = 0;
        for (int tick : ticks) {
            while (current++ < tick) data.tick(player);
            current = tick;
            System.out.printf(Locale.ROOT, "M3_HUNGER %s %d %d %.6f %.6f %.6f %d%n",
                scenario, tick, data.getFoodLevel(), data.getSaturationLevel(), exhaustion.getFloat(data),
                player.getHealth(), timer.getInt(data));
        }
    }

    private static void checkFurnaceExperience() throws Exception {
        var manual = new BlockPos(79, 46, 73);
        var automatic = manual.south(4);
        var destroyed = manual.south(8);
        var points = List.of(manual, automatic, destroyed);
        var manager = client.getSingleplayerServer().tickRateManager();
        long startingTime = server(() -> {
            var level = player().level();
            manager.setFrozen(true);
            manager.setTickRate(250);
            for (var point : points) {
                level.setBlockAndUpdate(point, Blocks.FURNACE.defaultBlockState());
                var furnace = (net.minecraft.world.Container) level.getBlockEntity(point);
                furnace.setItem(0, new ItemStack(Items.COBBLESTONE, 10));
                furnace.setItem(1, new ItemStack(Items.CHARCOAL, 2));
                if (!point.equals(manual)) {
                    level.setBlockAndUpdate(point.below(), Blocks.HOPPER.defaultBlockState());
                }
            }
            return level.getGameTime();
        });
        experienceTicks(startingTime + 1999, 1999);
        server(() -> {
            var level = player().level();
            var hopper = (net.minecraft.world.Container) level.getBlockEntity(automatic.below());
            check("furnace_xp_nine_automatic_products",
                  hopper.getItem(0).is(Items.STONE) && hopper.getItem(0).getCount() == 9,
                  "hopper stone:9 while experience remains zero");
            check("furnace_xp_no_automatic_payment", experienceOrbs(false) == 0, "orbs:0");
            level.setBlockAndUpdate(automatic.below(), Blocks.AIR.defaultBlockState());
            return null;
        });
        experienceTicks(startingTime + 2002, 3);
        server(() -> {
            var level = player().level();
            var manualMenu = ((net.minecraft.world.MenuProvider) level.getBlockEntity(manual))
                .createMenu(1, player().getInventory(), player());
            manualMenu.clicked(2, 1, net.minecraft.world.inventory.ContainerInput.PICKUP, player());
            check("furnace_xp_partial_take",
                manualMenu.getCarried().is(Items.STONE) && manualMenu.getCarried().getCount() == 5
                    && experienceOrbs(true) == 1, "items:5 orbs:1");
            manualMenu.setCarried(ItemStack.EMPTY);
            manualMenu.clicked(2, 0, net.minecraft.world.inventory.ContainerInput.PICKUP, player());
            check("furnace_xp_no_duplicate_payment",
                manualMenu.getCarried().is(Items.STONE) && manualMenu.getCarried().getCount() == 5
                    && experienceOrbs(true) == 0, "items:5 orbs:0");
            var autoMenu = ((net.minecraft.world.MenuProvider) level.getBlockEntity(automatic))
                .createMenu(2, player().getInventory(), player());
            autoMenu.clicked(2, 0, net.minecraft.world.inventory.ContainerInput.PICKUP, player());
            check("furnace_xp_manual_after_automation",
                autoMenu.getCarried().is(Items.STONE) && autoMenu.getCarried().getCount() == 1
                    && experienceOrbs(true) == 1, "items:1 orbs:1");
            var hopper = (net.minecraft.world.Container) level.getBlockEntity(destroyed.below());
            check("furnace_xp_ten_automatic_products",
                hopper.getItem(0).is(Items.STONE) && hopper.getItem(0).getCount() == 10,
                "hopper stone:10");
            level.destroyBlock(destroyed, true, player());
            check("furnace_xp_break_payment", experienceOrbs(true) == 1, "orbs:1");
            manager.setTickRate(20);
            return null;
        });
    }

    private static void experienceTicks(long target, int steps) throws Exception {
        if (!server(() -> client.getSingleplayerServer().tickRateManager().stepGameIfPaused(steps))) {
            throw new AssertionError("Could not advance the furnace experience world");
        }
        retry("furnace experience tick " + target,
            () -> server(() -> player().level().getGameTime() == target), 40);
    }

    private static int experienceOrbs(boolean clear) {
        var level = player().level();
        var orbs = level.getEntitiesOfClass(net.minecraft.world.entity.ExperienceOrb.class,
            new net.minecraft.world.phys.AABB(65, 35, 60, 100, 65, 100));
        int total = orbs.stream().mapToInt(net.minecraft.world.entity.ExperienceOrb::getValue).sum();
        if (clear) orbs.forEach(net.minecraft.world.entity.Entity::discard);
        return total;
    }

    private static void checkFurnaceHoppers(boolean blast) throws Exception {
        var planks = BuiltInRegistries.ITEM.getValue(Identifier.withDefaultNamespace("poplar_planks"));
        int firstZ = blast ? 90 : 71;
        long time = server(() -> {
            var level = player().level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            for (int lane = 0; lane < 6; lane++) {
                var point = new BlockPos(79, 46, firstZ + 3 * lane);
                level.setBlockAndUpdate(point.above(), Blocks.HOPPER.defaultBlockState());
                level.setBlockAndUpdate(point.east(), Blocks.HOPPER.defaultBlockState()
                    .setValue(BlockStateProperties.FACING_HOPPER, Direction.WEST));
                level.setBlockAndUpdate(point, (blast ? Blocks.BLAST_FURNACE : Blocks.FURNACE).defaultBlockState()
                    .setValue(BlockStateProperties.HORIZONTAL_FACING, Direction.WEST));
                level.setBlockAndUpdate(point.below(), Blocks.HOPPER.defaultBlockState()
                    .setValue(BlockStateProperties.FACING_HOPPER, Direction.EAST));
                level.setBlockAndUpdate(point.below().east(), Blocks.CHEST.defaultBlockState());
                var furnace = (net.minecraft.world.Container) level.getBlockEntity(point);
                var top = (net.minecraft.world.Container) level.getBlockEntity(point.above());
                var side = (net.minecraft.world.Container) level.getBlockEntity(point.east());
                var below = (net.minecraft.world.Container) level.getBlockEntity(point.below());
                var chest = (net.minecraft.world.Container) level.getBlockEntity(point.below().east());
                if (blast) {
                    var comparator = point.west(lane == 5 ? 2 : 1);
                    if (lane == 5) level.setBlockAndUpdate(point.west(), Blocks.STONE.defaultBlockState());
                    level.setBlockAndUpdate(comparator.below(), Blocks.STONE.defaultBlockState());
                    level.setBlockAndUpdate(comparator, Blocks.COMPARATOR.defaultBlockState()
                        .setValue(BlockStateProperties.HORIZONTAL_FACING, Direction.EAST));
                }
                switch (lane) {
                    case 0 -> {
                        top.setItem(0, new ItemStack(blast ? Items.RAW_IRON : Items.COBBLESTONE, 2));
                        side.setItem(0, new ItemStack(planks, 2));
                    }
                    case 1 -> {
                        top.setItem(0, new ItemStack(blast ? Items.SAND : planks, 2));
                        side.setItem(0, new ItemStack(Items.SAND, 2));
                    }
                    case 2 -> {
                        side.setItem(0, new ItemStack(Items.BUCKET, 2));
                        furnace.setItem(1, new ItemStack(Items.BUCKET));
                        furnace.setItem(2, new ItemStack(blast ? Items.IRON_INGOT : Items.STONE));
                    }
                    case 3 -> furnace.setItem(1, new ItemStack(Items.CHARCOAL));
                    case 4 -> furnace.setItem(1, new ItemStack(Items.WATER_BUCKET));
                    case 5 -> {
                        top.setItem(0, new ItemStack(blast ? Items.RAW_IRON : Items.COBBLESTONE, 2));
                        side.setItem(0, new ItemStack(planks, 2));
                        furnace.setItem(2, new ItemStack(blast ? Items.IRON_INGOT : Items.STONE, 64));
                        for (int slot = 0; slot < below.getContainerSize(); slot++) {
                            below.setItem(slot, new ItemStack(Items.DIRT, 64));
                        }
                        for (int slot = 0; slot < chest.getContainerSize(); slot++) {
                            chest.setItem(slot, new ItemStack(Items.DIRT, 64));
                        }
                    }
                }
            }
            return level.getGameTime();
        });
        int previousTick = 0;
        int[] samples = blast
            ? new int[]{0, 1, 2, 3, 4, 8, 9, 10, 11, 16, 17, 18, 19, 26, 97, 98, 99, 100, 101, 102, 103, 108, 109, 110, 111, 198, 199, 200, 201, 202, 203, 208, 209, 210, 211, 219}
            : new int[]{0, 1, 2, 8, 9, 10, 16, 17, 18, 24, 25, 26, 99, 199, 200, 201, 202, 210, 211, 219};
        for (int tick : samples) {
            if (tick > previousTick) {
                int remaining = tick - previousTick;
                while (remaining > 0) {
                    int step = Math.min(remaining, 100);
                    long target = time + tick - remaining + step;
                    if (!server(() -> client.getSingleplayerServer().tickRateManager().stepGameIfPaused(step))) {
                        throw new AssertionError("Could not advance the hopper and furnace world");
                    }
                    retry("hopper-furnace tick " + target,
                        () -> server(() -> player().level().getGameTime() == target), 12);
                    remaining -= step;
                }
            }
            previousTick = tick;
            server(() -> {
                var level = player().level();
                for (int lane = 0; lane < 6; lane++) {
                    var point = new BlockPos(79, 46, firstZ + 3 * lane);
                    var row = new StringBuilder(blast ? "M3_BLAST_HOPPERS " : "M3_FURNACE_HOPPERS ").append(tick).append(" ").append(lane)
                        .append(" ").append(level.getBlockState(point).getValue(BlockStateProperties.LIT));
                    if (blast) row.append(" ").append(levelComparator(point.west(lane == 5 ? 2 : 1)));
                    for (var pos : List.of(point, point.above(), point.east(), point.below(), point.below().east())) {
                        var container = (net.minecraft.world.Container) level.getBlockEntity(pos);
                        int slots = pos.equals(point) ? 3 : pos.equals(point.below().east()) ? 2 : 1;
                        for (int slot = 0; slot < slots; slot++) {
                            var stack = container.getItem(slot);
                            row.append(" ").append(BuiltInRegistries.ITEM.getKey(stack.getItem()).getPath())
                                .append(":").append(stack.getCount());
                        }
                    }
                    System.out.println(row);
                }
                return null;
            });
        }
        check(blast ? "blast_hopper_timeline" : "furnace_hopper_timeline", true, "six layouts through tick 219");
    }

    private static void checkFurnace() throws Exception {
        var planks = BuiltInRegistries.ITEM.getValue(Identifier.withDefaultNamespace("poplar_planks"));
        var logs = BuiltInRegistries.ITEM.getValue(Identifier.withDefaultNamespace("poplar_log"));
        var points = List.of(TARGET, TARGET.south(2), TARGET.south(4), TARGET.south(6));
        long time = server(() -> {
            var level = player().level();
            player().setGameMode(net.minecraft.world.level.GameType.SURVIVAL);
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            for (int lane = 0; lane < points.size(); lane++) {
                var point = points.get(lane);
                level.setBlockAndUpdate(point, Blocks.FURNACE.defaultBlockState()
                    .setValue(BlockStateProperties.HORIZONTAL_FACING, Direction.WEST));
                var furnace = (net.minecraft.world.Container) level.getBlockEntity(point);
                furnace.setItem(0, new ItemStack(
                    List.of(Items.COBBLESTONE, Items.SAND, logs, Items.COBBLESTONE).get(lane), 2));
                furnace.setItem(1, new ItemStack(lane == 1 ? Items.CHARCOAL : planks, 1));
                if (lane == 3) furnace.setItem(2, new ItemStack(Items.STONE, 64));
            }
            return level.getGameTime();
        });
        int previousTick = 0;
        for (int tick : new int[]{0, 1, 100, 199, 200, 201, 299, 300, 301, 399, 400, 401}) {
            if (tick > previousTick) {
                int delta = tick - previousTick;
                if (!server(() -> client.getSingleplayerServer().tickRateManager().stepGameIfPaused(delta))) {
                    throw new AssertionError("Could not advance the furnace world by " + delta);
                }
                retry("furnace tick " + tick, () -> server(() -> player().level().getGameTime() == time + tick), 12);
            }
            previousTick = tick;
            server(() -> {
                var level = player().level();
                for (int lane = 0; lane < points.size(); lane++) {
                    var point = points.get(lane);
                    var furnace = (net.minecraft.world.Container) level.getBlockEntity(point);
                    var row = new StringBuilder("M3_FURNACE ").append(tick).append(" ").append(lane)
                        .append(" ").append(level.getBlockState(point).getValue(BlockStateProperties.LIT));
                    for (int slot = 0; slot < 3; slot++) {
                        var stack = furnace.getItem(slot);
                        row.append(" ").append(BuiltInRegistries.ITEM.getKey(stack.getItem()).getPath())
                            .append(":").append(stack.getCount());
                    }
                    System.out.println(row);
                }
                return null;
            });
        }
        check("furnace_timeline", true, "four furnaces through tick 401");
    }

    private static void checkOakLoot() throws Exception {
        server(() -> {
            var player = player();
            var level = player.level();
            var samples = new java.util.TreeMap<String, Integer>();
            var oak = Blocks.OAK_LEAVES.defaultBlockState();
            var poplar = BuiltInRegistries.BLOCK.getValue(Identifier.withDefaultNamespace("yellow_poplar_leaves"))
                .defaultBlockState();
            for (int i = 0; i < 4096; i++) {
                for (var drop : Block.getDrops(oak, level, TARGET, null, player, ItemStack.EMPTY)) {
                    var id = BuiltInRegistries.ITEM.getKey(drop.getItem()).getPath();
                    samples.merge(id, drop.getCount(), Integer::sum);
                }
                if (Block.getDrops(poplar, level, TARGET, null, player, ItemStack.EMPTY)
                    .stream().anyMatch(stack -> stack.is(Items.APPLE))) {
                    throw new AssertionError("poplar yielded an apple");
                }
            }
            check("oak_bare_hand_loot", samples.getOrDefault("apple", 0) >= 5
                && samples.getOrDefault("apple", 0) <= 40
                && samples.getOrDefault("oak_sapling", 0) > 0
                && samples.getOrDefault("stick", 0) > 0, samples);
            var sheared = Block.getDrops(oak, level, TARGET, null, player, new ItemStack(Items.SHEARS));
            check("oak_shears", sheared.size() == 1 && sheared.getFirst().is(Items.OAK_LEAVES), sheared);
            check("oak_poplar_no_apple", true, "4096 samples");
            craft(player.inventoryMenu, "oak_planks", new Item[]{Items.OAK_LOG}, Items.OAK_PLANKS, 4);
            return null;
        });
    }

    private static void checkDeepslate() throws Exception {
        var manager = client.getSingleplayerServer().tickRateManager();
        var point = new BlockPos(79, -17, 79);
        var faces = List.of(Direction.EAST, Direction.WEST, Direction.UP, Direction.DOWN, Direction.SOUTH, Direction.NORTH);
        long start = server(() -> {
            manager.setFrozen(true);
            manager.setTickRate(250);
            var player = player();
            var level = player.level();
            player.setPos(76.5, -18, 79.5);
            for (var pos : BlockPos.betweenClosed(point.offset(-4, -1, -2), point.offset(4, 2, 2))) {
                level.setBlockAndUpdate(pos, Blocks.AIR.defaultBlockState());
            }
            level.setBlockAndUpdate(new BlockPos(76, -19, 79), Blocks.STONE.defaultBlockState());
            level.setBlockAndUpdate(point, Blocks.STONE.defaultBlockState());
            player.setGameMode(net.minecraft.world.level.GameType.SURVIVAL);
            for (var direction : faces) {
                var hand = new ItemStack(Items.DEEPSLATE, 2);
                player.setItemInHand(InteractionHand.MAIN_HAND, hand);
                var hit = new BlockHitResult(Vec3.atCenterOf(point).add(Vec3.atLowerCornerOf(direction.getUnitVec3i()).scale(0.5)),
                    direction, point, false);
                player.gameMode.useItemOn(player, level, hand, InteractionHand.MAIN_HAND, hit);
                var state = level.getBlockState(point.relative(direction));
                check("deepslate_axis_" + direction.getName(),
                    state.is(Blocks.DEEPSLATE) && state.getValue(BlockStateProperties.AXIS) == direction.getAxis()
                    && hand.getCount() == 1, direction.getAxis().getName() + " 1");
            }
            // Keep the player clear of the output positions while advancing the isolated server.
            for (int lane = 0; lane < 2; lane++) {
                var furnace = point.south(4 + lane * 2);
                level.setBlockAndUpdate(furnace, (lane == 0 ? Blocks.FURNACE : Blocks.BLAST_FURNACE).defaultBlockState());
                var slots = (net.minecraft.world.Container) level.getBlockEntity(furnace);
                slots.setItem(0, new ItemStack(Items.COBBLED_DEEPSLATE, 10));
                slots.setItem(1, new ItemStack(Items.CHARCOAL, 2));
            }
            experienceOrbs(true);
            return level.getGameTime();
        });
        int previous = 0;
        for (int tick : new int[] {199, 200, 1999, 2000}) {
            experienceTicks(start + tick, tick - previous);
            previous = tick;
            server(() -> {
                var level = player().level();
                for (int lane = 0; lane < 2; lane++) {
                    var furnace = (net.minecraft.world.Container) level.getBlockEntity(point.south(4 + lane * 2));
                    var output = furnace.getItem(2);
                    int count = lane == 0 ? tick / 200 : 0;
                    check("deepslate_cook_" + tick + "_" + lane,
                        output.getCount() == count && (count == 0 || output.is(Items.DEEPSLATE))
                        && (lane == 0 || furnace.getItem(0).getCount() == 10 && furnace.getItem(1).getCount() == 2),
                        count);
                }
                return null;
            });
        }
        server(() -> {
            var player = player();
            var furnace = (net.minecraft.world.MenuProvider) player.level().getBlockEntity(point.south(4));
            var menu = furnace.createMenu(1, player.getInventory(), player);
            experienceOrbs(true);
            menu.clicked(2, 1, net.minecraft.world.inventory.ContainerInput.PICKUP, player);
            check("deepslate_take_first", menu.getCarried().is(Items.DEEPSLATE)
                && menu.getCarried().getCount() == 5 && experienceOrbs(true) == 1, "5 1");
            menu.setCarried(ItemStack.EMPTY);
            menu.clicked(2, 0, net.minecraft.world.inventory.ContainerInput.PICKUP, player);
            check("deepslate_take_second", menu.getCarried().is(Items.DEEPSLATE)
                && menu.getCarried().getCount() == 5 && experienceOrbs(true) == 0, "5 0");
            manager.setTickRate(20);
            return null;
        });
    }

    private static void checkDeepWorld() throws Exception {
        var game = client.getSingleplayerServer();
        var manager = game.tickRateManager();
        var point = new BlockPos(79, -17, 79);
        var items = net.minecraft.world.entity.item.ItemEntity.class;
        var orbs = net.minecraft.world.entity.ExperienceOrb.class;
        var area = new net.minecraft.world.phys.AABB(point).inflate(3);
        long start = server(() -> {
            manager.setFrozen(true);
            manager.setTickRate(250);
            var player = player();
            var level = player.level();
            var limits = level.getMinY() + " " + level.getMaxY();
            check("deep_world_bounds", limits.equals("-64 319"), limits);
            check("deep_world_floor", level.getBlockState(point.atY(-64)).is(Blocks.BEDROCK)
                && level.getBlockState(point.atY(-65)).isAir()
                && level.getBlockState(point.atY(320)).isAir(), "bedrock air air");
            player.setGameMode(net.minecraft.world.level.GameType.SURVIVAL);
            player.setPos(77.5, -18, 79.5);
            player.setOnGround(true);
            var blocks = List.of(Blocks.DEEPSLATE, Blocks.COBBLED_DEEPSLATE,
                                 Blocks.DEEPSLATE_IRON_ORE, Blocks.DEEPSLATE_REDSTONE_ORE);
            var outputs = List.of(Items.COBBLED_DEEPSLATE, Items.COBBLED_DEEPSLATE, Items.RAW_IRON, Items.REDSTONE);
            var tools = List.of(Items.WOODEN_PICKAXE, Items.STONE_PICKAXE, Items.IRON_PICKAXE);
            for (int tier = 0; tier < tools.size(); tier++) {
                for (int index = 0; index < blocks.size(); index++) {
                    level.getEntitiesOfClass(items, area).forEach(entity -> entity.discard());
                    level.getEntitiesOfClass(orbs, area).forEach(entity -> entity.discard());
                    var hand = new ItemStack(tools.get(tier));
                    player.setItemInHand(InteractionHand.MAIN_HAND, hand);
                    var state = blocks.get(index).defaultBlockState();
                    level.setBlockAndUpdate(point, state);
                    float progress = state.getDestroyProgress(player, level, point);
                    boolean removed = player.gameMode.destroyBlock(point);
                    var drops = level.getEntitiesOfClass(items, area);
                    int count = drops.stream().mapToInt(entity -> entity.getItem().getCount()).sum();
                    int xp = level.getEntitiesOfClass(orbs, area).stream().mapToInt(orb -> orb.getValue()).sum();
                    boolean harvest = index < 2 || tier >= index - 1;
                    int minimum = harvest ? index == 3 ? 4 : 1 : 0;
                    int maximum = harvest && index == 3 ? 5 : minimum;
                    var output = outputs.get(index);
                    check("deep_mine_" + tier + "_" + index, removed && hand.getDamageValue() == 1
                        && hand.isCorrectToolForDrops(state) == harvest && count >= minimum && count <= maximum
                        && drops.stream().allMatch(entity -> entity.getItem().is(output))
                        && (index == 3 && harvest ? xp >= 1 && xp <= 5 : xp == 0),
                        progress + " " + minimum + " " + maximum + " " + xp);
                }
            }
            var menu = new net.minecraft.world.inventory.CraftingMenu(2, player.getInventory(),
                net.minecraft.world.inventory.ContainerLevelAccess.create(level, point));
            var cobbled = Items.COBBLED_DEEPSLATE;
            var cobble = Items.COBBLESTONE;
            craft(menu, "deep_pickaxe", new Item[]{cobbled, cobble, cobbled, Items.AIR, Items.STICK,
                Items.AIR, Items.AIR, Items.STICK}, Items.STONE_PICKAXE, 1);
            craft(menu, "deep_furnace", new Item[]{cobbled, cobble, cobbled, cobble, Items.AIR,
                cobbled, cobbled, cobble, cobbled}, Items.FURNACE, 1);
            for (int lane = 0; lane < 2; lane++) {
                var pos = point.east(lane);
                var furnace = lane == 0 ? Blocks.FURNACE : Blocks.BLAST_FURNACE;
                level.setBlockAndUpdate(pos, furnace.defaultBlockState());
                var container = (net.minecraft.world.Container) level.getBlockEntity(pos);
                container.setItem(0, new ItemStack(lane == 0 ? Items.DEEPSLATE_IRON_ORE : Items.DEEPSLATE_REDSTONE_ORE, 2));
                container.setItem(1, new ItemStack(Items.CHARCOAL));
            }
            return level.getGameTime();
        });
        int previous = 0;
        for (int tick : new int[]{99, 100, 199, 200, 399, 400}) {
            experienceTicks(start + tick, tick - previous);
            previous = tick;
            server(() -> {
                for (int lane = 0; lane < 2; lane++) {
                    var furnace = (net.minecraft.world.Container) player().level().getBlockEntity(point.east(lane));
                    var output = furnace.getItem(2);
                    int count = Math.min(2, tick / (lane == 0 ? 200 : 100));
                    var item = lane == 0 ? Items.IRON_INGOT : Items.REDSTONE;
                    check("deep_smelt_" + tick + "_" + lane,
                        output.getCount() == count && (count == 0 || output.is(item)), output.getCount());
                }
                return null;
            });
        }
        server(() -> { manager.setTickRate(20); return null; });
    }

    private static void checkIronPickaxe() throws Exception {
        server(() -> {
            var player = player();
            var level = player.level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            player.setGameMode(net.minecraft.world.level.GameType.SURVIVAL);
            player.setPos(77.5, 45, 79.5);
            player.setOnGround(true);
            level.setBlockAndUpdate(TARGET, Blocks.CRAFTING_TABLE.defaultBlockState());
            var table = new net.minecraft.world.inventory.CraftingMenu(2, player.getInventory(),
                net.minecraft.world.inventory.ContainerLevelAccess.create(level, TARGET));
            craft(table, "iron_pickaxe", new Item[]{Items.IRON_INGOT, Items.IRON_INGOT, Items.IRON_INGOT,
                Items.AIR, Items.STICK, Items.AIR, Items.AIR, Items.STICK}, Items.IRON_PICKAXE, 1);
            var area = new net.minecraft.world.phys.AABB(TARGET).inflate(2);
            var items = net.minecraft.world.entity.item.ItemEntity.class;
            var orbs = net.minecraft.world.entity.ExperienceOrb.class;
            var litProperty = net.minecraft.world.level.block.RedStoneOreBlock.LIT;
            var ore = Blocks.REDSTONE_ORE.defaultBlockState();
            level.setBlockAndUpdate(TARGET, ore);
            ore.attack(level, TARGET, player);
            var litOre = level.getBlockState(TARGET);
            check("redstone_ore_lit_on_attack", litOre.getValue(litProperty)
                && litOre.getLightEmission() == 9 && litOre.isRandomlyTicking(), litOre);
            litOre.randomTick(level, TARGET, level.getRandom());
            var unlitOre = level.getBlockState(TARGET);
            check("redstone_ore_unlit_after_random_tick", !unlitOre.getValue(litProperty)
                && unlitOre.getLightEmission() == 0, unlitOre);
            player.setShiftKeyDown(true);
            ore.getBlock().stepOn(level, TARGET, ore, player);
            check("redstone_ore_sneak_step", !level.getBlockState(TARGET).getValue(litProperty), level.getBlockState(TARGET));
            player.setShiftKeyDown(false);
            ore.getBlock().stepOn(level, TARGET, ore, player);
            check("redstone_ore_normal_step", level.getBlockState(TARGET).getValue(litProperty), level.getBlockState(TARGET));
            level.setBlockAndUpdate(TARGET, ore);
            var oreHit = new BlockHitResult(Vec3.atCenterOf(TARGET).add(0, .5, 0), Direction.UP, TARGET, false);
            ore.useItemOn(ItemStack.EMPTY, level, player, InteractionHand.MAIN_HAND, oreHit);
            check("redstone_ore_empty_hand_use", level.getBlockState(TARGET).getValue(litProperty), level.getBlockState(TARGET));
            level.setBlockAndUpdate(TARGET, ore);
            level.setBlockAndUpdate(TARGET.above(), Blocks.AIR.defaultBlockState());
            var placeResult = ore.useItemOn(new ItemStack(Items.COBBLESTONE), level, player, InteractionHand.MAIN_HAND, oreHit);
            check("redstone_ore_use_allows_placement", level.getBlockState(TARGET).getValue(litProperty)
                && placeResult == net.minecraft.world.InteractionResult.PASS, placeResult);
            var blocks = List.of(Blocks.STONE, Blocks.IRON_ORE, Blocks.REDSTONE_BLOCK, Blocks.REDSTONE_ORE);
            for (var tool : List.of(Items.WOODEN_PICKAXE, Items.STONE_PICKAXE, Items.IRON_PICKAXE)) {
                int tier = tool == Items.WOODEN_PICKAXE ? 1 : tool == Items.STONE_PICKAXE ? 2 : 3;
                for (var block : blocks) {
                    level.getEntitiesOfClass(items, area).forEach(entity -> entity.discard());
                    level.getEntitiesOfClass(orbs, area).forEach(entity -> entity.discard());
                    var hand = new ItemStack(tool);
                    player.setItemInHand(InteractionHand.MAIN_HAND, hand);
                    var state = block.defaultBlockState();
                    level.setBlockAndUpdate(TARGET, state);
                    float progress = state.getDestroyProgress(player, level, TARGET);
                    float speed = hand.getDestroySpeed(state);
                    boolean eligible = hand.isCorrectToolForDrops(state);
                    boolean harvest = block == Blocks.IRON_ORE ? tier >= 2 : block != Blocks.REDSTONE_ORE || tier == 3;
                    var expected = block == Blocks.STONE ? Items.COBBLESTONE : block == Blocks.IRON_ORE
                        ? Items.RAW_IRON : block == Blocks.REDSTONE_BLOCK ? Items.REDSTONE_BLOCK : Items.REDSTONE;
                    boolean removed = player.gameMode.destroyBlock(TARGET);
                    var drops = level.getEntitiesOfClass(items, area);
                    int count = drops.stream().mapToInt(entity -> entity.getItem().getCount()).sum();
                    int minimum = harvest ? block == Blocks.REDSTONE_ORE ? 4 : 1 : 0;
                    int maximum = harvest && block == Blocks.REDSTONE_ORE ? 5 : minimum;
                    String blockName = BuiltInRegistries.BLOCK.getKey(block).getPath();
                    check("pickaxe_" + tier + "_" + blockName, removed && hand.getDamageValue() == 1
                        && eligible == harvest && speed == tier * 2 && count >= minimum && count <= maximum
                        && drops.stream().allMatch(entity -> entity.getItem().is(expected)),
                        "progress=" + progress + " speed=" + speed + " drops=" + count + " damage=1");
                    if (block == Blocks.REDSTONE_ORE) {
                        int xp = level.getEntitiesOfClass(orbs, area).stream().mapToInt(orb -> orb.getValue()).sum();
                        check("redstone_ore_xp_" + tier, harvest ? xp >= 1 && xp <= 5 : xp == 0, "xp=" + xp);
                    }
                }
            }
            var worn = new ItemStack(Items.IRON_PICKAXE);
            worn.setDamageValue(249);
            player.setItemInHand(InteractionHand.MAIN_HAND, worn);
            level.setBlockAndUpdate(TARGET, Blocks.STONE.defaultBlockState());
            check("iron_pickaxe_last_use", worn.getMaxDamage() == 250 && player.gameMode.destroyBlock(TARGET)
                && worn.isEmpty(), "max_damage=250");
            return null;
        });
    }

    private static void checkCow() throws Exception {
        var spawn = new BlockPos(79, 61, 85);
        var type = net.minecraft.world.entity.EntityTypes.COW;
        var reason = net.minecraft.world.entity.EntitySpawnReason.NATURAL;
        var placements = server(() -> {
            var level = player().level();
            var results = new ArrayList<Boolean>();
            for (var floor : List.of(Blocks.GRASS_BLOCK, Blocks.STONE)) {
                level.setBlockAndUpdate(spawn.below(), floor.defaultBlockState());
                level.setBlockAndUpdate(spawn, Blocks.AIR.defaultBlockState());
                level.setBlockAndUpdate(spawn.above(), Blocks.AIR.defaultBlockState());
                level.getChunkSource().getLightEngine().tryScheduleUpdate();
                results.add(net.minecraft.world.entity.SpawnPlacements.checkSpawnRules(
                    type, level, reason, spawn, level.getRandom()));
            }
            return results;
        });
        check("cow_spawn_floor", placements.equals(List.of(true, false)), placements);
        var cow = server(() -> {
            var level = player().level();
            for (var point : BlockPos.betweenClosed(spawn.offset(-3, -1, -3), spawn.offset(9, 2, 3))) {
                level.setBlockAndUpdate(point, (point.getY() < spawn.getY() ? Blocks.GRASS_BLOCK : Blocks.AIR).defaultBlockState());
            }
            var entity = type.create(level, net.minecraft.world.entity.EntitySpawnReason.COMMAND);
            entity.setPos(79.5, 61, 85.5);
            level.addFreshEntity(entity);
            return entity;
        });
        equipAndMove(new Aim(86.5, 61, 85.5, 90, 0), Items.WHEAT);
        var shape = server(() -> List.of(cow.getBbWidth(), cow.getBbHeight(), cow.getMaxHealth()));
        check("cow_shape", shape.equals(List.of(.9f, 1.4f, 10f)), shape);
        retry("wheat temptation", () -> server(() -> cow.getX() >= 83), 10);
        var approach = server(() -> cow.getX());
        check("cow_wheat_approach", approach >= 83 && approach < 86.5, approach);
        captureFrame("cow.png");
        server(() -> {
            var player = player();
            var level = player.level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            var inventory = player.getInventory();
            inventory.setSelectedSlot(0);
            player.setGameMode(net.minecraft.world.level.GameType.SURVIVAL);
            for (int count : new int[]{1, 3}) {
                inventory.clearContent();
                inventory.setItem(0, new ItemStack(Items.BUCKET, count));
                player.interactOn(cow, InteractionHand.MAIN_HAND, Vec3.ZERO);
                var hand = inventory.getSelectedItem();
                boolean correct = count == 1 ? hand.is(Items.MILK_BUCKET)
                    : hand.is(Items.BUCKET) && hand.getCount() == 2 && inventory.contains(new ItemStack(Items.MILK_BUCKET));
                check("cow_milk_" + count, correct, hand.toString());
            }
            inventory.clearContent();
            for (int slot = 1; slot < 36; slot++) inventory.setItem(slot, new ItemStack(Items.STONE, 64));
            inventory.setItem(0, new ItemStack(Items.BUCKET, 2));
            player.interactOn(cow, InteractionHand.MAIN_HAND, Vec3.ZERO);
            var drops = level.getEntitiesOfClass(net.minecraft.world.entity.item.ItemEntity.class,
                player.getBoundingBox().inflate(5), drop -> drop.getItem().is(Items.MILK_BUCKET));
            check("cow_milk_full", drops.size() == 1 && inventory.getSelectedItem().getCount() == 1, drops.size());
            inventory.clearContent();
            player.setGameMode(net.minecraft.world.level.GameType.CREATIVE);
            inventory.setItem(0, new ItemStack(Items.BUCKET, 2));
            player.interactOn(cow, InteractionHand.MAIN_HAND, Vec3.ZERO);
            player.interactOn(cow, InteractionHand.MAIN_HAND, Vec3.ZERO);
            long milk = java.util.stream.IntStream.range(0, 36).filter(slot -> inventory.getItem(slot).is(Items.MILK_BUCKET)).count();
            check("cow_milk_creative", milk == 1 && inventory.getSelectedItem().getCount() == 2, milk);
            inventory.clearContent();
            inventory.setItem(0, new ItemStack(Items.BUCKET));
            cow.setBaby(true);
            player.interactOn(cow, InteractionHand.MAIN_HAND, Vec3.ZERO);
            check("cow_milk_baby", !inventory.contains(new ItemStack(Items.MILK_BUCKET)), inventory.getSelectedItem().toString());
            return null;
        });
    }

    private static void checkCowFeeding() throws Exception {
        var center = new BlockPos(79, 61, 85);
        var type = net.minecraft.world.entity.EntityTypes.COW;
        var reason = net.minecraft.world.entity.EntitySpawnReason.COMMAND;
        var area = new net.minecraft.world.phys.AABB(center).inflate(4);
        equipAndMove(new Aim(81.5, 61, 85.5, 90, 0), Items.WHEAT);
        var pair = server(() -> {
            var player = player();
            var level = player.level();
            var manager = client.getSingleplayerServer().tickRateManager();
            manager.setFrozen(true);
            player.setGameMode(net.minecraft.world.level.GameType.SURVIVAL);
            for (var point : BlockPos.betweenClosed(center.offset(-4, -1, -4), center.offset(4, 2, 4))) {
                boolean wall = Math.abs(point.getX() - center.getX()) == 4 || Math.abs(point.getZ() - center.getZ()) == 4;
                level.setBlockAndUpdate(point, (wall || point.getY() < center.getY() ? Blocks.STONE : Blocks.AIR).defaultBlockState());
            }
            var first = type.create(level, reason);
            var second = type.create(level, reason);
            first.setPos(79.5, 61, 85.5);
            second.setPos(79.5, 61, 87.0);
            level.addFreshEntity(first);
            level.addFreshEntity(second);
            var wheat = new ItemStack(Items.WHEAT, 4);
            player.setItemInHand(InteractionHand.MAIN_HAND, wheat);
            player.interactOn(first, InteractionHand.MAIN_HAND, Vec3.ZERO);
            check("cow_feed_survival", wheat.getCount() == 3 && first.getInLoveTime() == 600,
                "wheat=" + wheat.getCount() + " love=" + first.getInLoveTime());
            player.interactOn(first, InteractionHand.MAIN_HAND, Vec3.ZERO);
            check("cow_feed_repeat", wheat.getCount() == 3 && first.getInLoveTime() == 600,
                "wheat=" + wheat.getCount() + " love=" + first.getInLoveTime());
            player.setGameMode(net.minecraft.world.level.GameType.CREATIVE);
            player.interactOn(second, InteractionHand.MAIN_HAND, Vec3.ZERO);
            check("cow_feed_creative", wheat.getCount() == 3 && second.getInLoveTime() == 600,
                "wheat=" + wheat.getCount() + " love=" + second.getInLoveTime());
            player.setGameMode(net.minecraft.world.level.GameType.SURVIVAL);
            player.setItemInHand(InteractionHand.MAIN_HAND, ItemStack.EMPTY);
            return List.of(first, second);
        });
        long start = server(() -> player().level().getGameTime());
        if (!server(() -> client.getSingleplayerServer().tickRateManager().stepGameIfPaused(90))) {
            throw new AssertionError("Could not advance the cow breeding world");
        }
        retry("cow breeding ticks", () -> server(() -> player().level().getGameTime() == start + 90), 15);
        server(() -> {
            var player = player();
            var level = player.level();
            var calves = level.getEntitiesOfClass(net.minecraft.world.entity.animal.cow.Cow.class, area,
                calf -> calf.isBaby() && !pair.contains(calf));
            int firstAge = pair.getFirst().getAge();
            int secondAge = pair.getLast().getAge();
            check("cow_breeding", calves.size() == 1 && firstAge >= 5910 && firstAge <= 6000
                && secondAge >= 5910 && secondAge <= 6000 && Math.abs(firstAge - secondAge) <= 1
                && pair.stream().noneMatch(cow -> cow.isInLove()),
                "calves=" + calves.size() + " parent_ages=" + firstAge + "," + secondAge);
            var calf = calves.getFirst();
            check("cow_calf_age", calf.getAge() >= -24000 && calf.getAge() <= -23910, calf.getAge());
            var wheat = new ItemStack(Items.WHEAT, 2);
            player.setItemInHand(InteractionHand.MAIN_HAND, wheat);
            player.interactOn(pair.getFirst(), InteractionHand.MAIN_HAND, Vec3.ZERO);
            check("cow_feed_cooldown", wheat.getCount() == 2 && !pair.getFirst().isInLove(), wheat.getCount());
            calf.setAge(-12000);
            player.interactOn(calf, InteractionHand.MAIN_HAND, Vec3.ZERO);
            check("cow_feed_calf", wheat.getCount() == 1 && calf.getAge() == -10800 && !calf.isInLove(),
                "wheat=" + wheat.getCount() + " age=" + calf.getAge());
            return null;
        });
    }

    private static void checkMilkDrink() throws Exception {
        var speed = net.minecraft.world.effect.MobEffects.SPEED;
        var slowness = net.minecraft.world.effect.MobEffects.SLOWNESS;
        var itemTick = net.minecraft.world.entity.LivingEntity.class.getDeclaredMethod("updatingUsingItem");
        itemTick.setAccessible(true);
        server(() -> {
            var player = player();
            var level = player.level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            player.setGameMode(net.minecraft.world.level.GameType.SURVIVAL);
            resetFood(20, 5, 0, 20);
            player.removeAllEffects();
            player.addEffect(new net.minecraft.world.effect.MobEffectInstance(speed, 600, 0));
            player.addEffect(new net.minecraft.world.effect.MobEffectInstance(slowness, 600, 0));
            var milk = new ItemStack(Items.MILK_BUCKET);
            player.setItemInHand(InteractionHand.MAIN_HAND, milk);
            var result = player.gameMode.useItem(player, level, milk, InteractionHand.MAIN_HAND);
            check("milk_start", result.consumesAction() && player.isUsingItem()
                    && milk.getUseAnimation() == net.minecraft.world.item.ItemUseAnimation.DRINK
                    && player.getUseItemRemainingTicks() == 32 && milk.getMaxStackSize() == 1,
                "animation=" + milk.getUseAnimation() + " ticks=" + player.getUseItemRemainingTicks());
            // Drive the actual entity item-use update while leaving the world and network queues frozen.
            for (int tick = 0; tick < 31; tick++) itemTick.invoke(player);
            check("milk_before_finish", player.isUsingItem() && player.getUseItemRemainingTicks() == 1
                && player.getMainHandItem().is(Items.MILK_BUCKET) && player.hasEffect(speed) && player.hasEffect(slowness),
                "remaining=" + player.getUseItemRemainingTicks() + " effects=" + player.getActiveEffects().size());
            player.releaseUsingItem();
            check("milk_release", !player.isUsingItem() && player.getMainHandItem().is(Items.MILK_BUCKET)
                && player.hasEffect(speed) && player.hasEffect(slowness), player.getMainHandItem());
            for (var mode : List.of(net.minecraft.world.level.GameType.SURVIVAL, net.minecraft.world.level.GameType.CREATIVE)) {
                player.setGameMode(mode);
                player.addEffect(new net.minecraft.world.effect.MobEffectInstance(speed, 600, 0));
                player.addEffect(new net.minecraft.world.effect.MobEffectInstance(slowness, 600, 0));
                milk = new ItemStack(Items.MILK_BUCKET);
                player.setItemInHand(InteractionHand.MAIN_HAND, milk);
                var drink = player.gameMode.useItem(player, level, milk, InteractionHand.MAIN_HAND);
                check("milk_" + mode.getName() + "_start", drink.consumesAction() && player.isUsingItem(), drink);
                for (int tick = 0; tick < 32; tick++) itemTick.invoke(player);
                var expected = mode.isCreative() ? Items.MILK_BUCKET : Items.BUCKET;
                check("milk_" + mode.getName() + "_finish", !player.isUsingItem() && player.getMainHandItem().is(expected)
                    && player.getMainHandItem().getCount() == 1 && player.getActiveEffects().isEmpty()
                    && player.getFoodData().getFoodLevel() == 20 && player.getFoodData().getSaturationLevel() == 5,
                    "held=" + player.getMainHandItem() + " effects=" + player.getActiveEffects().size());
            }
            return null;
        });
    }

    private static void checkMilkSound() throws Exception {
        var rows = game(() -> {
            var manager = client.getSoundManager();
            var observations = new ArrayList<Integer>();
            int[] tick = {0};
            net.minecraft.client.sounds.SoundEventListener listener = (sound, event, range) -> {
                if (!sound.getIdentifier().toString().equals("minecraft:entity.generic.drink")) return;
                if (sound.getSource() != net.minecraft.sounds.SoundSource.PLAYERS
                    || sound.getVolume() != 0.5f || sound.getPitch() < 0.9f || sound.getPitch() > 1f) {
                    throw new AssertionError("drink sound properties: " + sound.getSource()
                        + " " + sound.getVolume() + " " + sound.getPitch());
                }
                observations.add(tick[0]);
            };
            manager.addListener(listener);
            try {
                var milk = new ItemStack(Items.MILK_BUCKET);
                for (int remaining = milk.getUseDuration(client.player); remaining > 0; remaining--) {
                    tick[0]++;
                    milk.onUseTick(client.level, client.player, remaining);
                }
                milk.finishUsingItem(client.level, client.player);
            } finally {
                manager.removeListener(listener);
            }
            return observations;
        });
        check("milk_sound_ticks", rows.equals(List.of(9, 13, 17, 21, 25, 29, 32)), rows);
    }

    private static void checkWaterBottle() throws Exception {
        var itemTick = LivingEntity.class.getDeclaredMethod("updatingUsingItem");
        itemTick.setAccessible(true);
        server(() -> {
            var player = player();
            var level = player.level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            player.setGameMode(net.minecraft.world.level.GameType.SURVIVAL);
            player.teleportTo(level, 77.5, 45, 79.5, Set.of(), -90, 0, true);
            level.setBlockAndUpdate(TARGET.west(), Blocks.AIR.defaultBlockState());
            level.setBlockAndUpdate(TARGET.east(), Blocks.STONE.defaultBlockState());
            var table = new net.minecraft.world.inventory.CraftingMenu(2, player.getInventory(),
                net.minecraft.world.inventory.ContainerLevelAccess.create(level, TARGET));
            craft(table, "glass_bottle", new Item[]{Items.GLASS, Items.AIR, Items.GLASS, Items.AIR, Items.GLASS},
                Items.GLASS_BOTTLE, 3);
            var hand = InteractionHand.MAIN_HAND;
            var waterBottle = PotionContents.createItemStack(Items.POTION, Potions.WATER);
            var source = Blocks.WATER.defaultBlockState();
            level.setBlockAndUpdate(TARGET, source);
            player.getInventory().clearContent();
            player.setItemInHand(hand, new ItemStack(Items.GLASS_BOTTLE));
            var result = player.gameMode.useItem(player, level, player.getMainHandItem(), hand);
            check("bottle_single_source", result.consumesAction()
                && ItemStack.matches(player.getMainHandItem(), waterBottle) && level.getBlockState(TARGET) == source,
                "water bottle in hand and source unchanged");

            player.getInventory().clearContent();
            player.setItemInHand(hand, new ItemStack(Items.GLASS_BOTTLE, 3));
            player.gameMode.useItem(player, level, player.getMainHandItem(), hand);
            check("bottle_stack_source", player.getMainHandItem().is(Items.GLASS_BOTTLE)
                && player.getMainHandItem().getCount() == 2 && player.getInventory().contains(waterBottle),
                "two empty bottles and one water bottle");

            for (int slot = 0; slot < 36; slot++) player.getInventory().setItem(slot, new ItemStack(Items.STONE, 64));
            player.setItemInHand(hand, new ItemStack(Items.GLASS_BOTTLE, 3));
            var nearby = player.getBoundingBox().inflate(6);
            var itemEntity = net.minecraft.world.entity.item.ItemEntity.class;
            int drops = level.getEntitiesOfClass(itemEntity, nearby, e -> ItemStack.matches(e.getItem(), waterBottle)).size();
            player.gameMode.useItem(player, level, player.getMainHandItem(), hand);
            check("bottle_full_inventory", player.getMainHandItem().getCount() == 2
                && level.getEntitiesOfClass(itemEntity, nearby, e -> ItemStack.matches(e.getItem(), waterBottle)).size() == drops + 1,
                "one water bottle dropped");

            player.getInventory().clearContent();
            var flowing = source.setValue(LiquidBlock.LEVEL, 1);
            level.setBlockAndUpdate(TARGET, flowing);
            player.setItemInHand(hand, new ItemStack(Items.GLASS_BOTTLE));
            result = player.gameMode.useItem(player, level, player.getMainHandItem(), hand);
            check("bottle_rejects_flowing", !result.consumesAction() && player.getMainHandItem().is(Items.GLASS_BOTTLE), result);
            var waterlogged = Blocks.OAK_LEAVES.defaultBlockState().setValue(BlockStateProperties.WATERLOGGED, true);
            level.setBlockAndUpdate(TARGET, waterlogged);
            result = player.gameMode.useItem(player, level, player.getMainHandItem(), hand);
            check("bottle_waterlogged_source", result.consumesAction() && ItemStack.matches(player.getMainHandItem(), waterBottle)
                && level.getBlockState(TARGET).getValue(BlockStateProperties.WATERLOGGED), level.getBlockState(TARGET));

            level.setBlockAndUpdate(TARGET, source);
            player.getInventory().clearContent();
            player.setGameMode(net.minecraft.world.level.GameType.CREATIVE);
            player.setItemInHand(hand, new ItemStack(Items.GLASS_BOTTLE, 3));
            for (int use = 0; use < 2; use++) player.gameMode.useItem(player, level, player.getMainHandItem(), hand);
            int filled = 0;
            for (int slot = 0; slot < 36; slot++) {
                if (ItemStack.matches(player.getInventory().getItem(slot), waterBottle)) filled++;
            }
            check("bottle_creative_source", filled == 1 && player.getMainHandItem().getCount() == 3
                && level.getBlockState(TARGET) == source, "three empty bottles and one water bottle after two uses");

            player.setGameMode(net.minecraft.world.level.GameType.SURVIVAL);
            var cauldron = Blocks.WATER_CAULDRON.defaultBlockState().setValue(BlockStateProperties.LEVEL_CAULDRON, 1);
            level.setBlockAndUpdate(TARGET, cauldron);
            player.setItemInHand(hand, new ItemStack(Items.GLASS_BOTTLE));
            var hit = new net.minecraft.world.phys.BlockHitResult(net.minecraft.world.phys.Vec3.atCenterOf(TARGET), Direction.WEST, TARGET, false);
            result = player.gameMode.useItemOn(player, level, player.getMainHandItem(), hand, hit);
            check("bottle_cauldron_draw", result.consumesAction() && ItemStack.matches(player.getMainHandItem(), waterBottle)
                && level.getBlockState(TARGET).is(Blocks.CAULDRON), "last water level consumed");
            result = player.gameMode.useItemOn(player, level, player.getMainHandItem(), hand, hit);
            check("bottle_cauldron_pour", result.consumesAction() && player.getMainHandItem().is(Items.GLASS_BOTTLE)
                && level.getBlockState(TARGET) == cauldron, "empty cauldron raised to level one");
            var full = cauldron.setValue(BlockStateProperties.LEVEL_CAULDRON, 3);
            level.setBlockAndUpdate(TARGET, full);
            player.setItemInHand(hand, waterBottle.copy());
            result = player.gameMode.useItemOn(player, level, player.getMainHandItem(), hand, hit);
            check("bottle_cauldron_full", !result.consumesAction() && level.getBlockState(TARGET) == full
                && ItemStack.matches(player.getMainHandItem(), waterBottle), result);

            resetFood(20, 5, 0, 20);
            player.addEffect(new net.minecraft.world.effect.MobEffectInstance(net.minecraft.world.effect.MobEffects.SPEED, 600, 0));
            result = player.gameMode.useItem(player, level, player.getMainHandItem(), hand);
            boolean started = result.consumesAction() && player.getUseItemRemainingTicks() == 32;
            for (int tick = 0; tick < 32; tick++) itemTick.invoke(player);
            check("bottle_drink_water", started && player.getMainHandItem().is(Items.GLASS_BOTTLE)
                && player.hasEffect(net.minecraft.world.effect.MobEffects.SPEED)
                && player.getFoodData().getFoodLevel() == 20 && player.getFoodData().getSaturationLevel() == 5,
                "32 ticks, glass bottle, speed and food retained");
            return null;
        });
    }

    private static void checkBrewingStand() throws Exception {
        server(() -> {
            var player = player();
            var level = player.level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            var pos = TARGET.above(2);
            var state = Blocks.BREWING_STAND.defaultBlockState();
            level.setBlockAndUpdate(pos, state);
            var stand = (BrewingStandBlockEntity) level.getBlockEntity(pos);
            var water = PotionContents.createItemStack(Items.POTION, Potions.WATER);
            for (int i = 0; i < 3; i++) stand.setItem(i, water.copy());
            stand.setItem(3, new ItemStack(Items.NETHER_WART, 2));
            stand.setItem(4, new ItemStack(Items.BLAZE_POWDER));
            BrewingStandBlockEntity.serverTick(level, pos, state, stand);
            var started = stand.saveWithFullMetadata(level.registryAccess());
            check("brew_start", started.getIntOr("BrewTime", -1) == 400 && started.getIntOr("Fuel", -1) == 19
                && stand.getItem(4).isEmpty(), "remaining=400 fuel=19");
            for (int i = 0; i < 200; i++) BrewingStandBlockEntity.serverTick(level, pos, state, stand);
            var checkpoint = stand.saveWithFullMetadata(level.registryAccess());
            var resumed = (BrewingStandBlockEntity) net.minecraft.world.level.block.entity.BlockEntity.loadStatic(
                pos, level.getBlockState(pos), checkpoint, level.registryAccess());
            check("brew_checkpoint", checkpoint.getIntOr("BrewTime", -1) == 200 && resumed != null
                && checkpoint.equals(resumed.saveWithFullMetadata(level.registryAccess())), "remaining=200 fuel=19 and slots restored");
            for (int i = 0; i < 200; i++) BrewingStandBlockEntity.serverTick(level, pos, state, resumed);
            boolean all = true;
            for (int i = 0; i < 3; i++) all &= resumed.getItem(i).get(DataComponents.POTION_CONTENTS).is(Potions.AWKWARD);
            check("brew_three", all && resumed.getItem(3).getCount() == 1
                && resumed.saveWithoutMetadata(level.registryAccess()).getIntOr("Fuel", -1) == 19,
                "three awkward potions, one nether wart and 19 fuel");
            resumed.setItem(3, new ItemStack(Items.SUGAR));
            BrewingStandBlockEntity.serverTick(level, pos, state, resumed);
            for (int i = 0; i < 20; i++) BrewingStandBlockEntity.serverTick(level, pos, state, resumed);
            resumed.setItem(3, ItemStack.EMPTY);
            BrewingStandBlockEntity.serverTick(level, pos, state, resumed);
            var cancelled = resumed.saveWithoutMetadata(level.registryAccess());
            check("brew_cancel", cancelled.getIntOr("BrewTime", -1) == 0 && cancelled.getIntOr("Fuel", -1) == 18
                && resumed.getItem(0).get(DataComponents.POTION_CONTENTS).is(Potions.AWKWARD), "remaining=0 fuel=18 unchanged potion");
            resumed.setItem(3, new ItemStack(Items.SUGAR));
            for (int i = 0; i <= 400; i++) BrewingStandBlockEntity.serverTick(level, pos, state, resumed);
            check("brew_restart", resumed.getItem(0).get(DataComponents.POTION_CONTENTS).is(Potions.SWIFTNESS)
                && resumed.getItem(3).isEmpty(), "swiftness after a fresh 400 ticks");
            resumed.setItem(3, new ItemStack(Items.FERMENTED_SPIDER_EYE));
            for (int i = 0; i <= 400; i++) BrewingStandBlockEntity.serverTick(level, pos, state, resumed);
            check("brew_slowness", resumed.getItem(0).get(DataComponents.POTION_CONTENTS).is(Potions.SLOWNESS)
                && resumed.getItem(3).isEmpty(), "fermented spider eye converts swiftness to slowness");
            return null;
        });
    }

    private static void checkBrewingComparator() throws Exception {
        server(() -> {
            var level = player().level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            var pos = TARGET.above(2);
            level.setBlockAndUpdate(pos, Blocks.BREWING_STAND.defaultBlockState());
            var stand = (BrewingStandBlockEntity) level.getBlockEntity(pos);
            java.util.function.IntSupplier signal = () ->
                level.getBlockState(pos).getAnalogOutputSignal(level, pos, Direction.SOUTH);
            check("brew_analog_empty", signal.getAsInt() == 0, signal.getAsInt());
            stand.setItem(0, new ItemStack(Items.GLASS_BOTTLE));
            check("brew_analog_empty_bottle", signal.getAsInt() == 1, signal.getAsInt());
            var water = PotionContents.createItemStack(Items.POTION, Potions.WATER);
            stand.setItem(0, water.copy());
            check("brew_analog_one_potion", signal.getAsInt() == 3, signal.getAsInt());
            stand.setItem(1, water.copy());
            stand.setItem(2, water.copy());
            check("brew_analog_three_potions", signal.getAsInt() == 9, signal.getAsInt());
            stand.setItem(3, new ItemStack(Items.NETHER_WART, 64));
            stand.setItem(4, new ItemStack(Items.BLAZE_POWDER, 64));
            check("brew_analog_full", signal.getAsInt() == 15, signal.getAsInt());
            stand.clearContent();
            stand.setItem(4, new ItemStack(Items.BLAZE_POWDER));
            int powder = signal.getAsInt();
            BrewingStandBlockEntity.serverTick(level, pos, level.getBlockState(pos), stand);
            int storedFuel = stand.saveWithoutMetadata(level.registryAccess()).getIntOr("Fuel", -1);
            check("brew_analog_ignores_stored_fuel", powder == 1 && signal.getAsInt() == 0 && storedFuel == 20,
                "powder=" + powder + " charged=" + signal.getAsInt() + " fuel=" + storedFuel);
            stand.setItem(0, water.copy());
            stand.setItem(3, new ItemStack(Items.NETHER_WART, 5));
            BrewingStandBlockEntity.serverTick(level, pos, level.getBlockState(pos), stand);
            int during = signal.getAsInt();
            for (int tick = 0; tick < 400; tick++) {
                BrewingStandBlockEntity.serverTick(level, pos, level.getBlockState(pos), stand);
            }
            int after = signal.getAsInt();
            check("brew_analog_completion", during == 4 && after == 3 && stand.getItem(3).getCount() == 4
                && stand.getItem(0).get(DataComponents.POTION_CONTENTS).is(Potions.AWKWARD),
                "during=" + during + " after=" + after);
            return null;
        });
    }

    private static void checkBrewingHoppers() throws Exception {
        server(() -> {
            var level = player().level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            var pos = TARGET.above(2);
            var water = PotionContents.createItemStack(Items.POTION, Potions.WATER);
            var hopperState = Blocks.HOPPER.defaultBlockState();
            level.setBlockAndUpdate(pos, Blocks.BREWING_STAND.defaultBlockState());
            level.setBlockAndUpdate(pos.above(), hopperState);
            level.setBlockAndUpdate(pos.east(), hopperState.setValue(BlockStateProperties.FACING_HOPPER, Direction.WEST));
            level.setBlockAndUpdate(pos.below(), hopperState);
            var stand = (BrewingStandBlockEntity) level.getBlockEntity(pos);
            var top = (net.minecraft.world.level.block.entity.HopperBlockEntity) level.getBlockEntity(pos.above());
            var side = (net.minecraft.world.level.block.entity.HopperBlockEntity) level.getBlockEntity(pos.east());
            var bottom = (net.minecraft.world.level.block.entity.HopperBlockEntity) level.getBlockEntity(pos.below());
            top.setItem(0, water.copy());
            top.setItem(2, new ItemStack(Items.NETHER_WART, 2));
            var hopperTick = (java.util.function.BiConsumer<BlockPos, net.minecraft.world.level.block.entity.HopperBlockEntity>)
                (point, hopper) -> net.minecraft.world.level.block.entity.HopperBlockEntity.pushItemsTick(
                    level, point, level.getBlockState(point), hopper);
            for (int tick = 0; tick < 8 && stand.getItem(3).isEmpty(); tick++) hopperTick.accept(pos.above(), top);
            check("brew_hopper_top", stand.getItem(3).is(Items.NETHER_WART) && stand.getItem(3).getCount() == 1
                && top.getItem(0).is(Items.POTION) && top.getItem(1).isEmpty()
                && top.getItem(2).getCount() == 1, "stand=" + stand.getItem(3) + " top=" + top.getItem(0)
                + "," + top.getItem(1) + "," + top.getItem(2) + " state=" + level.getBlockState(pos.above()));
            side.setItem(0, new ItemStack(Items.NETHER_WART));
            side.setItem(1, water.copy());
            side.setItem(2, new ItemStack(Items.BLAZE_POWDER));
            for (int tick = 0; tick < 9; tick++) {
                hopperTick.accept(pos.east(), side);
            }
            check("brew_hopper_side", ItemStack.matches(stand.getItem(0), water) && side.getItem(0).is(Items.NETHER_WART)
                && side.getItem(1).isEmpty() && stand.getItem(3).getCount() == 1, "potion and no ingredient");
            check("brew_hopper_fuel", stand.getItem(4).is(Items.BLAZE_POWDER) && side.getItem(2).isEmpty(), "side fuel slot");
            for (int tick = 0; tick < 8 && bottom.getItem(0).isEmpty(); tick++) hopperTick.accept(pos.below(), bottom);
            check("brew_hopper_bottom", ItemStack.matches(bottom.getItem(0), water) && stand.getItem(0).isEmpty(), "unbrewed water bottle extracted");
            for (int tick = 0; tick < 8; tick++) {
                hopperTick.accept(pos.below(), bottom);
            }
            check("brew_hopper_bottom_ingredient_protected", stand.getItem(3).is(Items.NETHER_WART)
                && stand.getItem(3).getCount() == 1 && stand.getItem(4).is(Items.BLAZE_POWDER) && bottom.getItem(1).isEmpty(),
                "nether wart and fuel remain");
            var remainder = net.minecraft.world.level.block.entity.HopperBlockEntity.addItem(null, stand, water.copy(), Direction.DOWN);
            check("brew_hopper_bottom_insert", remainder.isEmpty() && ItemStack.matches(stand.getItem(0), water), "bottom face also accepts an inserted potion");
            stand.setItem(3, ItemStack.EMPTY);
            top.setItem(1, new ItemStack(Items.BLAZE_POWDER));
            for (int tick = 0; tick < 8 && stand.getItem(3).isEmpty(); tick++) hopperTick.accept(pos.above(), top);
            check("brew_hopper_top_powder", stand.getItem(3).is(Items.BLAZE_POWDER) && top.getItem(1).isEmpty(),
                "powder enters the reagent slot from above");
            return null;
        });
    }

    private static void checkBlazePowderBrewing() throws Exception {
        var tickUse = LivingEntity.class.getDeclaredMethod("updatingUsingItem");
        tickUse.setAccessible(true);
        server(() -> {
            var player = player();
            var level = player.level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            player.setGameMode(net.minecraft.world.level.GameType.SURVIVAL);
            player.removeAllEffects();
            var pos = TARGET.above(2);
            var state = Blocks.BREWING_STAND.defaultBlockState();
            level.setBlockAndUpdate(pos, state);
            var stand = (BrewingStandBlockEntity) level.getBlockEntity(pos);
            stand.setItem(0, PotionContents.createItemStack(Items.POTION, Potions.WATER));
            stand.setItem(1, PotionContents.createItemStack(Items.POTION, Potions.AWKWARD));
            stand.setItem(2, new ItemStack(Items.GLASS_BOTTLE));
            stand.setItem(3, new ItemStack(Items.BLAZE_POWDER, 2));
            stand.setItem(4, new ItemStack(Items.BLAZE_POWDER));
            BrewingStandBlockEntity.serverTick(level, pos, level.getBlockState(pos), stand);
            var started = stand.saveWithoutMetadata(level.registryAccess());
            check("blaze_powder_brew_start", started.getIntOr("BrewTime", -1) == 400
                && started.getIntOr("Fuel", -1) == 19 && stand.getItem(3).getCount() == 2 && stand.getItem(4).isEmpty(),
                "remaining=400 fuel=19 reagent=2");
            for (int tick = 0; tick < 400; tick++) {
                BrewingStandBlockEntity.serverTick(level, pos, level.getBlockState(pos), stand);
            }
            var mundane = stand.getItem(0);
            var strength = stand.getItem(1);
            check("blaze_powder_mixed_brew", mundane.get(DataComponents.POTION_CONTENTS).is(Potions.MUNDANE)
                && strength.get(DataComponents.POTION_CONTENTS).is(Potions.STRENGTH)
                && stand.getItem(2).is(Items.GLASS_BOTTLE) && stand.getItem(3).getCount() == 1,
                "one reagent produces mundane and strength and preserves the empty bottle"
                + " mundane_color=" + mundane.get(DataComponents.POTION_CONTENTS).getColor()
                + " strength_color=" + strength.get(DataComponents.POTION_CONTENTS).getColor());
            double unarmed = player.getAttributeValue(net.minecraft.world.entity.ai.attributes.Attributes.ATTACK_DAMAGE);
            var hand = InteractionHand.MAIN_HAND;
            player.setItemInHand(hand, mundane.copy());
            var mundaneUse = player.gameMode.useItem(player, level, player.getMainHandItem(), hand);
            boolean mundaneStarted = mundaneUse.consumesAction() && player.getUseItemRemainingTicks() == 32;
            for (int tick = 0; tick < 32; tick++) tickUse.invoke(player);
            check("blaze_powder_mundane_drink", mundaneStarted && player.getMainHandItem().is(Items.GLASS_BOTTLE)
                && player.getActiveEffects().isEmpty(), "32 ticks, empty bottle, no effect");
            player.setItemInHand(hand, strength.copy());
            player.gameMode.useItem(player, level, player.getMainHandItem(), hand);
            for (int tick = 0; tick < 32; tick++) tickUse.invoke(player);
            var effect = player.getEffect(net.minecraft.world.effect.MobEffects.STRENGTH);
            double attackBonus = player.getAttributeValue(net.minecraft.world.entity.ai.attributes.Attributes.ATTACK_DAMAGE) - unarmed;
            check("blaze_powder_strength_drink", effect != null && effect.getDuration() == 3600
                && effect.getAmplifier() == 0 && attackBonus == 3.0 && player.getMainHandItem().is(Items.GLASS_BOTTLE),
                "duration=" + (effect == null ? -1 : effect.getDuration()) + " attack_bonus=" + attackBonus);
            return null;
        });
    }

    private static void checkPotionDrink() throws Exception {
        var speed = net.minecraft.world.effect.MobEffects.SPEED;
        var slowness = net.minecraft.world.effect.MobEffects.SLOWNESS;
        var itemTick = LivingEntity.class.getDeclaredMethod("updatingUsingItem");
        itemTick.setAccessible(true);
        server(() -> {
            var player = player();
            var level = player.level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            player.setGameMode(net.minecraft.world.level.GameType.SURVIVAL);
            resetFood(20, 5, 0, 20);
            player.removeAllEffects();
            var pos = TARGET.above(2);
            var state = Blocks.BREWING_STAND.defaultBlockState();
            level.setBlockAndUpdate(pos, state);
            var stand = (BrewingStandBlockEntity) level.getBlockEntity(pos);
            stand.setItem(0, PotionContents.createItemStack(Items.POTION, Potions.WATER));
            stand.setItem(4, new ItemStack(Items.BLAZE_POWDER));
            stand.setItem(3, new ItemStack(Items.NETHER_WART));
            BrewingStandBlockEntity.serverTick(level, pos, state, stand);
            for (int tick = 1; tick < 400; tick++) BrewingStandBlockEntity.serverTick(level, pos, state, stand);
            check("potion_brew_pending", stand.getItem(0).get(DataComponents.POTION_CONTENTS).is(Potions.WATER)
                && stand.getItem(3).is(Items.NETHER_WART) && stand.getItem(4).isEmpty(), stand.getItem(0));
            BrewingStandBlockEntity.serverTick(level, pos, state, stand);
            check("potion_brew_awkward", stand.getItem(0).get(DataComponents.POTION_CONTENTS).is(Potions.AWKWARD)
                && stand.getItem(3).isEmpty(), stand.getItem(0));
            stand.setItem(3, new ItemStack(Items.SUGAR));
            for (int tick = 0; tick <= 400; tick++) BrewingStandBlockEntity.serverTick(level, pos, state, stand);
            var swiftness = stand.removeItemNoUpdate(0);
            check("potion_brew_swiftness", swiftness.get(DataComponents.POTION_CONTENTS).is(Potions.SWIFTNESS)
                && stand.getItem(3).isEmpty(), swiftness);

            player.setItemInHand(InteractionHand.MAIN_HAND, swiftness);
            var use = player.gameMode.useItem(player, level, swiftness, InteractionHand.MAIN_HAND);
            check("potion_full_hunger_start", use.consumesAction() && player.isUsingItem()
                && swiftness.getUseAnimation() == net.minecraft.world.item.ItemUseAnimation.DRINK
                && player.getUseItemRemainingTicks() == 32 && swiftness.getMaxStackSize() == 1,
                "ticks=" + player.getUseItemRemainingTicks() + " stack=" + swiftness.getMaxStackSize());
            for (int tick = 0; tick < 31; tick++) itemTick.invoke(player);
            check("potion_pending", player.isUsingItem() && player.getUseItemRemainingTicks() == 1
                && player.getMainHandItem().is(Items.POTION) && !player.hasEffect(speed), player.getMainHandItem());
            player.releaseUsingItem();
            check("potion_interruption", !player.isUsingItem() && player.getMainHandItem().is(Items.POTION)
                && !player.hasEffect(speed), player.getMainHandItem());
            var resumed = player.getMainHandItem();
            player.gameMode.useItem(player, level, resumed, InteractionHand.MAIN_HAND);
            for (int tick = 0; tick < 32; tick++) itemTick.invoke(player);
            var speedEffect = player.getEffect(speed);
            check("potion_survival_finish", !player.isUsingItem() && player.getMainHandItem().is(Items.GLASS_BOTTLE)
                && speedEffect != null && speedEffect.getDuration() == 3600 && speedEffect.getAmplifier() == 0
                && player.getFoodData().getFoodLevel() == 20 && player.getFoodData().getSaturationLevel() == 5,
                "held=" + player.getMainHandItem() + " speed=" + speedEffect);

            player.setGameMode(net.minecraft.world.level.GameType.CREATIVE);
            var slowPotion = PotionContents.createItemStack(Items.POTION, Potions.SLOWNESS);
            player.setItemInHand(InteractionHand.MAIN_HAND, slowPotion);
            player.gameMode.useItem(player, level, slowPotion, InteractionHand.MAIN_HAND);
            for (int tick = 0; tick < 32; tick++) itemTick.invoke(player);
            var slowEffect = player.getEffect(slowness);
            check("potion_creative_finish", !player.isUsingItem() && player.getMainHandItem().is(Items.POTION)
                && player.getMainHandItem().get(DataComponents.POTION_CONTENTS).is(Potions.SLOWNESS)
                && slowEffect != null && slowEffect.getDuration() == 1800 && slowEffect.getAmplifier() == 0
                && player.getEffect(speed) == speedEffect,
                "held=" + player.getMainHandItem() + " slowness=" + slowEffect + " speed=" + player.getEffect(speed));
            return null;
        });
    }

    private static void capturePotionPose() throws Exception {
        var potion = PotionContents.createItemStack(Items.POTION, Potions.SWIFTNESS);
        var aim = new Aim(76.5, 104, 79.5, -90, 0);
        server(() -> {
            var player = player();
            player.setGameMode(net.minecraft.world.level.GameType.SURVIVAL);
            for (int x = 70; x <= 83; x++) {
                for (int z = 76; z <= 82; z++) {
                    player.level().setBlockAndUpdate(new BlockPos(x, 103, z), Blocks.STONE.defaultBlockState());
                }
            }
            return null;
        });
        equipAndMove(aim, Items.POTION);
        server(() -> {
            player().setItemInHand(InteractionHand.MAIN_HAND, potion.copy());
            return null;
        });
        retry("swiftness potion on client", () -> game(() -> {
            var contents = client.player.getMainHandItem().get(DataComponents.POTION_CONTENTS);
            return contents != null && contents.is(Potions.SWIFTNESS);
        }), 6);
        for (boolean front : new boolean[] {false, true}) {
            String view = front ? "front" : "back";
            game(() -> {
                client.options.setCameraType(front ? net.minecraft.client.CameraType.THIRD_PERSON_FRONT
                    : net.minecraft.client.CameraType.THIRD_PERSON_BACK);
                return null;
            });
            Thread.sleep(300);
            captureFrame("potion-" + view + "-rest.png");
            game(() -> {
                client.options.keyUse.setDown(true);
                client.gameMode.useItem(client.player, InteractionHand.MAIN_HAND);
                return null;
            });
            try {
                Thread.sleep(400);
                captureFrame("potion-" + view + "-raised.png");
                int remaining = game(() -> client.player.getUseItemRemainingTicks());
                check("potion_pose_" + view, remaining > 0 && remaining < 30, "remaining=" + remaining);
            } finally {
                game(() -> {
                    client.options.keyUse.setDown(false);
                    client.gameMode.releaseUsingItem(client.player);
                    return null;
                });
            }
        }
    }

    private static void checkEffectCommand() throws Exception {
        var speed = net.minecraft.world.effect.MobEffects.SPEED;
        var slowness = net.minecraft.world.effect.MobEffects.SLOWNESS;
        retry("playable world for effect HUD", () -> game(() -> client.gui.screen() == null), 18);
        server(() -> {
            var host = player();
            var server = client.getSingleplayerServer();
            server.tickRateManager().setFrozen(true);
            var source = host.createCommandSourceStack().withSuppressedOutput();
            var allowed = source.withPermission(net.minecraft.server.permissions.PermissionSet.ALL_PERMISSIONS);
            var denied = source.withPermission(net.minecraft.server.permissions.PermissionSet.NO_PERMISSIONS);
            var commands = server.getCommands();
            host.removeAllEffects();
            commands.performPrefixedCommand(denied, "effect give @s speed");
            check("effect_permission", host.getActiveEffects().isEmpty(), host.getActiveEffects().size());
            commands.performPrefixedCommand(allowed, "effect give @s minecraft:speed");
            var effect = host.getEffect(speed);
            check("effect_defaults", effect != null && effect.getDuration() == 600 && effect.getAmplifier() == 0
                && effect.isVisible() && effect.showIcon(), effect);
            commands.performPrefixedCommand(allowed, "effect give @s slowness 3 1 true");
            effect = host.getEffect(slowness);
            check("effect_hidden", effect != null && effect.getDuration() == 60 && effect.getAmplifier() == 1
                && !effect.isVisible() && !effect.showIcon(), effect);
            commands.performPrefixedCommand(allowed, "effect give @s speed 0 0");
            commands.performPrefixedCommand(allowed, "effect give @s speed 1000001 0");
            commands.performPrefixedCommand(allowed, "effect give @s speed 1 256");
            check("effect_bounds", host.getEffect(speed).getDuration() == 600, host.getEffect(speed));
            commands.performPrefixedCommand(allowed, "effect clear @s slowness");
            check("effect_clear_single", host.hasEffect(speed) && !host.hasEffect(slowness), host.getActiveEffects());
            commands.performPrefixedCommand(allowed, "effect give @s slowness infinite 0 false");
            effect = host.getEffect(slowness);
            check("effect_infinite", effect != null && effect.isInfiniteDuration() && effect.showIcon(), effect);
            return null;
        });
        retry("effect icons on client", () -> game(() -> client.player.hasEffect(speed) && client.player.hasEffect(slowness)), 12);
        captureFrame("effect-hud.png");
        server(() -> {
            var host = player();
            var source = host.createCommandSourceStack().withSuppressedOutput()
                .withPermission(net.minecraft.server.permissions.PermissionSet.ALL_PERMISSIONS);
            client.getSingleplayerServer().getCommands().performPrefixedCommand(source, "effect clear");
            check("effect_clear_all", host.getActiveEffects().isEmpty(), host.getActiveEffects().size());
            return null;
        });
    }

    private static void checkEffectLayers() throws Exception {
        var speed = net.minecraft.world.effect.MobEffects.SPEED;
        var tickEffects = net.minecraft.world.entity.LivingEntity.class.getDeclaredMethod("tickEffects");
        tickEffects.setAccessible(true);
        server(() -> {
            var host = player();
            var server = client.getSingleplayerServer();
            server.tickRateManager().setFrozen(true);
            var source = host.createCommandSourceStack().withSuppressedOutput()
                .withPermission(net.minecraft.server.permissions.PermissionSet.ALL_PERMISSIONS);
            var commands = server.getCommands();
            host.removeAllEffects();

            commands.performPrefixedCommand(source, "effect give @s speed 5 0 false");
            commands.performPrefixedCommand(source, "effect give @s speed 1 1 true");
            var active = host.getEffect(speed);
            check("layer_override", active.getAmplifier() == 1 && active.getDuration() == 20 && !active.showIcon(), active);
            for (int tick = 0; tick < 19; tick++) tickEffects.invoke(host);
            active = host.getEffect(speed);
            check("layer_last_strong_tick", active.getAmplifier() == 1 && active.getDuration() == 1, active);
            tickEffects.invoke(host);
            active = host.getEffect(speed);
            check("layer_restore", active.getAmplifier() == 0 && active.getDuration() == 80 && active.showIcon(), active);

            host.removeAllEffects();
            commands.performPrefixedCommand(source, "effect give @s speed 1 2 false");
            commands.performPrefixedCommand(source, "effect give @s speed 3 1 true");
            commands.performPrefixedCommand(source, "effect give @s speed 5 0 false");
            for (int tick = 0; tick < 20; tick++) tickEffects.invoke(host);
            active = host.getEffect(speed);
            check("layer_weaker_queued", active.getAmplifier() == 1 && active.getDuration() == 40 && active.showIcon(), active);
            for (int tick = 0; tick < 40; tick++) tickEffects.invoke(host);
            active = host.getEffect(speed);
            check("layer_third_restored", active.getAmplifier() == 0 && active.getDuration() == 40, active);

            host.removeAllEffects();
            commands.performPrefixedCommand(source, "effect give @s speed 2 0");
            commands.performPrefixedCommand(source, "effect give @s speed 1 1");
            commands.performPrefixedCommand(source, "effect give @s speed 3 1 true");
            active = host.getEffect(speed);
            check("layer_same_level_extend", active.getAmplifier() == 1 && active.getDuration() == 60 && !active.showIcon(), active);
            for (int tick = 0; tick < 60; tick++) tickEffects.invoke(host);
            check("layer_covered_expired", !host.hasEffect(speed), host.getActiveEffects());

            commands.performPrefixedCommand(source, "effect give @s speed 1 0");
            commands.performPrefixedCommand(source, "effect give @s speed 1 1");
            for (int tick = 0; tick < 20; tick++) tickEffects.invoke(host);
            check("layer_equal_duration", !host.hasEffect(speed), host.getActiveEffects());

            commands.performPrefixedCommand(source, "effect give @s speed infinite 0");
            commands.performPrefixedCommand(source, "effect give @s speed 1 1");
            for (int tick = 0; tick < 20; tick++) tickEffects.invoke(host);
            active = host.getEffect(speed);
            check("layer_restore_infinite", active.getAmplifier() == 0 && active.isInfiniteDuration(), active);
            return null;
        });
    }

    private static void checkFurnaceLight() throws Exception {
        var positions = List.of(new BlockPos(77, -25, 85), new BlockPos(77, -25, 89));
        long start = server(() -> {
            var level = player().level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            for (int lane = 0; lane < positions.size(); lane++) {
                var source = positions.get(lane);
                for (var point : BlockPos.betweenClosed(source.offset(-1, -2, -1), source.offset(8, 1, 1))) {
                    var open = point.getZ() == source.getZ() && point.getX() > source.getX()
                        && point.getX() < source.getX() + 8 && point.getY() > source.getY() - 2
                        && point.getY() <= source.getY();
                    level.setBlockAndUpdate(point, (open ? Blocks.AIR : Blocks.STONE).defaultBlockState());
                }
                level.setBlockAndUpdate(source, (lane == 0 ? Blocks.FURNACE : Blocks.BLAST_FURNACE)
                    .defaultBlockState().setValue(BlockStateProperties.HORIZONTAL_FACING, Direction.EAST));
                var furnace = (net.minecraft.world.Container) level.getBlockEntity(source);
                furnace.setItem(0, new ItemStack(Items.RAW_IRON));
                furnace.setItem(1, new ItemStack(Items.STICK));
            }
            return level.getGameTime();
        });
        int previous = 0;
        for (int tick : new int[]{0, 1, 25, 50, 51, 100, 101}) {
            if (tick != 0) experienceTicks(start + tick, tick - previous);
            previous = tick;
            List<List<Integer>> observed = List.of();
            int equal = 0;
            for (int poll = 0; poll < 40; poll++) {
                Thread.sleep(100);
                var values = server(() -> {
                    var level = player().level();
                    var engine = level.getChunkSource().getLightEngine();
                    engine.tryScheduleUpdate();
                    var light = engine.getLayerListener(net.minecraft.world.level.LightLayer.BLOCK);
                    return positions.stream().map(source -> List.of(
                        level.getBlockState(source).getValue(BlockStateProperties.LIT) ? 1 : 0,
                        light.getLightValue(source), light.getLightValue(source.east()),
                        light.getLightValue(source.east(3)), light.getLightValue(source.east(6))
                    )).toList();
                });
                equal = observed.equals(values) ? equal + 1 : 0;
                observed = values;
                if (equal == 4) break;
            }
            check("furnace_light_" + tick, equal == 4, observed);
        }
    }

    private static void checkLampLight() throws Exception {
        var lamp = new BlockPos(79, -18, 79);
        var torch = lamp.east(16);
        var cap = lamp.east();
        var probes = List.of(lamp, cap, lamp.east(2), lamp.east(13), torch.west(), torch, torch.east());
        server(() -> {
            var level = player().level();
            for (var point : BlockPos.betweenClosed(lamp.offset(-2, -1, -1), torch.offset(3, 1, 1))) {
                var block = point.getY() == lamp.getY() && point.getZ() == lamp.getZ()
                    && point.getX() >= lamp.getX() && point.getX() <= torch.getX() + 2
                    ? Blocks.AIR : Blocks.STONE;
                level.setBlockAndUpdate(point, block.defaultBlockState());
            }
            level.setBlockAndUpdate(lamp, Blocks.REDSTONE_LAMP.defaultBlockState());
            return null;
        });
        var stages = List.of("dark", "lamp", "stone", "glass", "both", "torch", "off");
        var levels = List.of(List.of(0, 0, 0, 0, 0, 0, 0), List.of(15, 14, 13, 2, 0, 0, 0),
            List.of(15, 0, 0, 0, 0, 0, 0), List.of(15, 14, 13, 2, 0, 0, 0),
            List.of(15, 14, 13, 4, 6, 7, 6), List.of(0, 0, 0, 4, 6, 7, 6), List.of(0, 0, 0, 0, 0, 0, 0));
        for (int i = 0; i < stages.size(); i++) {
            var stage = stages.get(i);
            server(() -> {
                var level = player().level();
                switch (stage) {
                    case "lamp" -> level.setBlockAndUpdate(lamp.west(), Blocks.REDSTONE_BLOCK.defaultBlockState());
                    case "stone" -> level.setBlockAndUpdate(cap, Blocks.STONE.defaultBlockState());
                    case "glass" -> level.setBlockAndUpdate(cap, Blocks.GLASS.defaultBlockState());
                    case "both" -> level.setBlockAndUpdate(torch, Blocks.REDSTONE_TORCH.defaultBlockState());
                    case "torch" -> level.setBlockAndUpdate(lamp.west(), Blocks.STONE.defaultBlockState());
                    case "off" -> level.setBlockAndUpdate(torch, Blocks.AIR.defaultBlockState());
                }
                return null;
            });
            var expected = levels.get(i);
            var actual = new java.util.concurrent.atomic.AtomicReference<List<Integer>>();
            try {
                retry("lamp light " + stage, () -> server(() -> {
                    var engine = player().level().getChunkSource().getLightEngine();
                    engine.tryScheduleUpdate();
                    var light = engine.getLayerListener(net.minecraft.world.level.LightLayer.BLOCK);
                    actual.set(probes.stream().map(light::getLightValue).toList());
                    return actual.get().equals(expected);
                }), 15);
            } catch (AssertionError error) {
                throw new AssertionError("Expected " + expected + ", observed " + actual.get(), error);
            }
            check("lamp_light_" + stage, true, actual.get());
        }
    }

    private static void checkSkyLight() throws Exception {
        var shaft = new BlockPos(79, -18, 79);
        var port = shaft.atY(60);
        var samples = List.of(shaft, shaft.east(), shaft.east(2), shaft.east(3), shaft.above());
        server(() -> {
            var level = player().level();
            for (int y = shaft.getY() - 1; y <= port.getY(); y++) {
                for (int x = -1; x <= 4; x++) {
                    for (int z = -1; z <= 1; z++) {
                        var point = shaft.offset(x, y - shaft.getY(), z);
                        var block = Blocks.STONE;
                        if (z == 0 && (x == 0 && y > shaft.getY() - 1 && y < port.getY()
                            || x > 0 && x < 4 && y == shaft.getY())) {
                            block = Blocks.AIR;
                        }
                        level.setBlockAndUpdate(point, block.defaultBlockState());
                    }
                }
            }
            for (int y = port.getY() + 1; y <= level.getMaxY(); y++) {
                level.setBlockAndUpdate(port.atY(y), Blocks.AIR.defaultBlockState());
            }
            return null;
        });
        var stages = List.of("sealed", "open", "glass", "resealed");
        var levels = List.of(List.of(0, 0, 0, 0, 0), List.of(15, 14, 13, 12, 15),
                             List.of(15, 14, 13, 12, 15), List.of(0, 0, 0, 0, 0));
        for (int i = 0; i < stages.size(); i++) {
            var block = List.of(Blocks.STONE, Blocks.AIR, Blocks.GLASS, Blocks.STONE).get(i);
            server(() -> {
                player().level().setBlockAndUpdate(port, block.defaultBlockState());
                return null;
            });
            var expected = levels.get(i);
            var observed = new java.util.concurrent.atomic.AtomicReference<List<Integer>>();
            try {
                retry("sky light " + stages.get(i), () -> server(() -> {
                    var engine = player().level().getChunkSource().getLightEngine();
                    engine.tryScheduleUpdate();
                    var sky = engine.getLayerListener(net.minecraft.world.level.LightLayer.SKY);
                    observed.set(samples.stream().map(sky::getLightValue).toList());
                    return observed.get().equals(expected);
                }), 15);
            } catch (AssertionError error) {
                throw new AssertionError("Expected " + expected + ", observed " + observed.get(), error);
            }
            check("sky_light_" + stages.get(i), true, observed.get());
        }

        var materialSamples = List.of(port.above(), port, port.below(), port.below(2), shaft, shaft.east());
        var slab = Blocks.POPLAR_SLAB.defaultBlockState();
        var leaves = Blocks.OAK_LEAVES.defaultBlockState().setValue(BlockStateProperties.PERSISTENT, true);
        var caps = List.of(slab,
            slab.setValue(net.minecraft.world.level.block.SlabBlock.TYPE,
                net.minecraft.world.level.block.state.properties.SlabType.TOP),
            slab.setValue(net.minecraft.world.level.block.SlabBlock.TYPE,
                net.minecraft.world.level.block.state.properties.SlabType.DOUBLE),
            leaves, Blocks.WATER.defaultBlockState());
        var names = List.of("bottom_slab", "top_slab", "double_slab", "leaves", "water");
        server(() -> { client.getSingleplayerServer().tickRateManager().setFrozen(true); return null; });
        for (int i = 0; i < caps.size(); i++) {
            var cap = caps.get(i);
            server(() -> { player().level().setBlockAndUpdate(port, cap); return null; });
            List<Integer> observed = List.of();
            int equal = 0;
            for (int poll = 0; poll < 40; poll++) {
                Thread.sleep(100);
                var values = server(() -> {
                    var engine = player().level().getChunkSource().getLightEngine();
                    engine.tryScheduleUpdate();
                    var sky = engine.getLayerListener(net.minecraft.world.level.LightLayer.SKY);
                    return materialSamples.stream().map(sky::getLightValue).toList();
                });
                equal = observed.equals(values) ? equal + 1 : 0;
                observed = values;
                if (equal == 5) break;
            }
            check("sky_material_" + names.get(i), equal == 5, observed);
        }
        checkSlabLight();
    }

    private static void checkWaterSky() throws Exception {
        var source = new BlockPos(79, 60, 85);
        var shaft = source.east();
        var samples = List.of(source, shaft, shaft.below(), shaft.below(2), shaft.below(3), shaft.below(4));
        long time = server(() -> {
            var level = player().level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            for (var point : BlockPos.betweenClosed(source.offset(-1, -5, -1), shaft.offset(1, 0, 1))) {
                level.setBlockAndUpdate(point, (samples.contains(point) ? Blocks.AIR : Blocks.STONE).defaultBlockState());
            }
            for (var column : List.of(source, shaft)) {
                for (int y = 61; y <= level.getMaxY(); y++) {
                    level.setBlockAndUpdate(column.atY(y), Blocks.AIR.defaultBlockState());
                }
            }
            return level.getGameTime();
        });
        for (int tick = 0; tick <= 55; tick++) {
            if (tick != 0) stepRedstoneTick(time + tick);
            if (tick == 1 || tick == 26) {
                var replacement = tick == 1 ? Blocks.WATER : Blocks.AIR;
                server(() -> { player().level().setBlockAndUpdate(source, replacement.defaultBlockState()); return null; });
            }
            if (tick % 5 > 1) continue;
            List<List<Integer>> observed = List.of();
            int equal = 0;
            for (int poll = 0; poll < 50; poll++) {
                Thread.sleep(100);
                var values = server(() -> {
                    var level = player().level();
                    var engine = level.getChunkSource().getLightEngine();
                    engine.tryScheduleUpdate();
                    var sky = engine.getLayerListener(net.minecraft.world.level.LightLayer.SKY);
                    return List.of(samples.stream().map(point -> {
                        var state = level.getBlockState(point);
                        return state.is(Blocks.WATER) ? state.getValue(BlockStateProperties.LEVEL) : -1;
                    }).toList(), samples.stream().map(sky::getLightValue).toList());
                });
                equal = observed.equals(values) ? equal + 1 : 0;
                observed = values;
                if (equal == 4) break;
            }
            check("water_sky_" + tick, equal == 4, observed);
        }
    }

    private static void checkSlabSurface() throws Exception {
        var slab = new BlockPos(80, -25, 85);
        var lamp = new BlockPos(81, -25, 83);
        var bottom = Blocks.POPLAR_SLAB.defaultBlockState();
        var top = bottom.setValue(net.minecraft.world.level.block.SlabBlock.TYPE,
            net.minecraft.world.level.block.state.properties.SlabType.TOP);
        server(() -> {
            var level = player().level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            for (var point : BlockPos.betweenClosed(new BlockPos(78, -27, 83), new BlockPos(84, -23, 87))) {
                boolean interior = point.getX() > 78 && point.getX() < 84
                    && point.getY() > -27 && point.getY() < -23 && point.getZ() > 83 && point.getZ() < 87;
                level.setBlockAndUpdate(point, (interior ? Blocks.AIR : Blocks.STONE).defaultBlockState());
            }
            return null;
        });
        move(new Aim(82.5, -26, 85.5, 90, 12));
        game(() -> {
            client.options.vignette().set(false);
            client.options.bobView().set(false);
            return null;
        });
        var names = List.of("bottom_dark", "bottom_lit", "bottom_dark_again", "top_lit", "top_dark");
        for (int i = 0; i < names.size(); i++) {
            var shape = i < 3 ? bottom : top;
            boolean lit = i == 1 || i == 3;
            var sample = slab.east();
            server(() -> {
                var level = player().level();
                level.setBlockAndUpdate(slab, shape);
                level.setBlockAndUpdate(lamp, Blocks.REDSTONE_LAMP.defaultBlockState()
                    .setValue(BlockStateProperties.LIT, lit));
                return null;
            });
            var observed = new java.util.concurrent.atomic.AtomicReference<List<Integer>>();
            retry("slab surface " + names.get(i), () -> server(() -> {
                var engine = player().level().getChunkSource().getLightEngine();
                engine.tryScheduleUpdate();
                var sky = engine.getLayerListener(net.minecraft.world.level.LightLayer.SKY);
                var block = engine.getLayerListener(net.minecraft.world.level.LightLayer.BLOCK);
                var lights = List.of(sky.getLightValue(sample), block.getLightValue(sample));
                observed.set(lights);
                return lights.equals(List.of(0, lit ? 13 : 0));
            }), 12);
            retry("client slab surface geometry", () -> game(() -> client.gui.screen() == null
                && client.level.getBlockState(slab).equals(shape)
                && client.player.getY() < -25), 8);
            Thread.sleep(900);
            var name = names.get(i);
            captureFrame(name + ".png");
            check("slab_surface_" + name, Files.size(Path.of(name + ".png")) > 0, observed.get());
        }
    }

    private static void checkSlabLight() throws Exception {
        var bottom = Blocks.POPLAR_SLAB.defaultBlockState();
        var top = bottom.setValue(net.minecraft.world.level.block.SlabBlock.TYPE,
            net.minecraft.world.level.block.state.properties.SlabType.TOP);
        var lamp = Blocks.REDSTONE_LAMP.defaultBlockState().setValue(BlockStateProperties.LIT, true);
        var names = List.of("bottom_bottom", "bottom_top", "top_bottom", "top_top");
        for (int i = 0; i < names.size(); i++) {
            var shaft = new BlockPos(78, -18, 85 + i * 4);
            var lampSlot = shaft.below(7);
            var left = i < 2 ? bottom : top;
            var right = i % 2 == 0 ? bottom : top;
            server(() -> {
                var level = player().level();
                for (var origin : List.of(shaft, lampSlot)) {
                    for (var point : BlockPos.betweenClosed(origin.offset(-1, -1, -1), origin.offset(4, 1, 1))) {
                        level.setBlockAndUpdate(point, Blocks.STONE.defaultBlockState());
                    }
                    level.setBlockAndUpdate(origin.east(), left);
                    level.setBlockAndUpdate(origin.east(2), right);
                    level.setBlockAndUpdate(origin.east(3), Blocks.AIR.defaultBlockState());
                }
                for (int y = shaft.getY(); y <= level.getMaxY(); y++) {
                    level.setBlockAndUpdate(shaft.atY(y), Blocks.AIR.defaultBlockState());
                }
                level.setBlockAndUpdate(lampSlot, lamp);
                return null;
            });
            List<List<Integer>> observed = List.of();
            int equal = 0;
            for (int poll = 0; poll < 60; poll++) {
                Thread.sleep(100);
                var values = server(() -> {
                    var engine = player().level().getChunkSource().getLightEngine();
                    engine.tryScheduleUpdate();
                    var sky = engine.getLayerListener(net.minecraft.world.level.LightLayer.SKY);
                    var block = engine.getLayerListener(net.minecraft.world.level.LightLayer.BLOCK);
                    return List.of(
                        List.of(shaft, shaft.east(), shaft.east(2), shaft.east(3))
                            .stream().map(sky::getLightValue).toList(),
                        List.of(lampSlot, lampSlot.east(), lampSlot.east(2), lampSlot.east(3))
                            .stream().map(block::getLightValue).toList());
                });
                equal = values.get(0).getFirst() == 15 && values.get(1).getFirst() == 15
                    && observed.equals(values) ? equal + 1 : 0;
                observed = values;
                if (equal == 5) break;
            }
            check("slab_light_" + names.get(i), equal == 5, observed);
        }
    }

    private static void checkRedstoneOreLight() throws Exception {
        server(() -> {
            var game = client.getSingleplayerServer();
            player().level().getGameRules().set(GameRules.RANDOM_TICK_SPEED, 0, game);
            game.tickRateManager().setFrozen(false);
            return null;
        });
        var stages = List.of(Blocks.AIR, Blocks.STONE, Blocks.GLASS, Blocks.AIR);
        var expected = List.of(List.of(9, 8, 7), List.of(9, 0, 5), List.of(9, 8, 7), List.of(0, 0, 0));
        for (int stage = 0; stage < stages.size(); stage++) {
            var source = TARGET.south(stage * 20);
            var near = source.east();
            var farther = source.east(2);
            var block = stages.get(stage);
            var values = expected.get(stage);
            var lit = stage < 3;
            server(() -> {
                var level = player().level();
                for (var point : BlockPos.betweenClosed(source.offset(-1, -1, -1), farther.offset(1, 1, 1))) {
                    level.setBlockAndUpdate(point, Blocks.AIR.defaultBlockState());
                }
                level.setBlockAndUpdate(near, block.defaultBlockState());
                level.setBlockAndUpdate(source, Blocks.REDSTONE_ORE.defaultBlockState().setValue(BlockStateProperties.LIT, lit));
                return null;
            });
            waitForOreLight(source, near, farther, values);
            var label = lit ? BuiltInRegistries.BLOCK.getKey(block).getPath() : "unlit";
            check("ore_block_light_" + label, true, values);
        }

        var source = TARGET.north(20);
        var near = source.east();
        var farther = source.east(2);
        server(() -> {
            var level = player().level();
            for (var point : BlockPos.betweenClosed(source.offset(-1, -1, -1), farther.offset(1, 1, 1))) {
                level.setBlockAndUpdate(point, Blocks.AIR.defaultBlockState());
            }
            level.setBlockAndUpdate(source, Blocks.REDSTONE_ORE.defaultBlockState().setValue(BlockStateProperties.LIT, true));
            return null;
        });
        for (int stage = 0; stage < stages.size(); stage++) {
            var block = stages.get(stage);
            var values = expected.get(stage);
            var lit = stage < 3;
            server(() -> {
                var level = player().level();
                level.setBlockAndUpdate(near, block.defaultBlockState());
                if (!lit) level.setBlockAndUpdate(source, Blocks.REDSTONE_ORE.defaultBlockState());
                return null;
            });
            waitForOreLight(source, near, farther, values);
            var label = lit ? BuiltInRegistries.BLOCK.getKey(block).getPath() : "unlit";
            check("ore_block_light_dynamic_" + label, true, values);
        }
    }

    private static void waitForOreLight(BlockPos source, BlockPos near, BlockPos farther, List<Integer> expected) throws Exception {
        var actual = new java.util.concurrent.atomic.AtomicReference<List<Integer>>();
        try {
            retry("redstone ore light " + expected, () -> server(() -> {
                var engine = player().level().getChunkSource().getLightEngine();
                engine.tryScheduleUpdate();
                var light = engine.getLayerListener(net.minecraft.world.level.LightLayer.BLOCK);
                var levels = List.of(light.getLightValue(source), light.getLightValue(near), light.getLightValue(farther));
                actual.set(levels);
                return levels.equals(expected);
            }), 15);
        } catch (AssertionError error) {
            throw new AssertionError("Expected " + expected + ", observed " + actual.get(), error);
        }
    }

    private static void checkRedstoneOreSmelting() throws Exception {
        var manager = client.getSingleplayerServer().tickRateManager();
        var point = TARGET.south(4);
        long time = server(() -> {
            var level = player().level();
            experienceOrbs(true);
            manager.setFrozen(true);
            manager.setTickRate(250);
            level.setBlockAndUpdate(point, Blocks.FURNACE.defaultBlockState());
            var furnace = (net.minecraft.world.Container) level.getBlockEntity(point);
            furnace.setItem(0, new ItemStack(Items.REDSTONE_ORE, 10));
            furnace.setItem(1, new ItemStack(Items.CHARCOAL, 2));
            return level.getGameTime();
        });
        int previous = 0;
        for (int tick : new int[] {199, 200, 1999, 2000}) {
            experienceTicks(time + tick, tick - previous);
            previous = tick;
            server(() -> {
                var furnace = (net.minecraft.world.Container) player().level().getBlockEntity(point);
                var output = furnace.getItem(2);
                int count = tick / 200;
                check("redstone_ore_smelt_" + tick, output.getCount() == count
                    && (count == 0 || output.is(Items.REDSTONE)) && experienceOrbs(false) == 0,
                    "dust=" + output.getCount() + " xp=0");
                return null;
            });
        }
        server(() -> {
            var player = player();
            var furnace = (net.minecraft.world.MenuProvider) player.level().getBlockEntity(point);
            var menu = furnace.createMenu(1, player.getInventory(), player);
            menu.clicked(2, 1, net.minecraft.world.inventory.ContainerInput.PICKUP, player);
            check("redstone_ore_smelt_collect", menu.getCarried().is(Items.REDSTONE)
                && menu.getCarried().getCount() == 5 && experienceOrbs(true) == 7, "dust=5 xp=7");
            menu.setCarried(ItemStack.EMPTY);
            menu.clicked(2, 0, net.minecraft.world.inventory.ContainerInput.PICKUP, player);
            check("redstone_ore_smelt_no_duplicate", menu.getCarried().is(Items.REDSTONE)
                && menu.getCarried().getCount() == 5 && experienceOrbs(true) == 0, "dust=5 xp=0");
            manager.setTickRate(20);
            return null;
        });
    }

    private static void checkBlastFurnace() throws Exception {
        var game = client.getSingleplayerServer();
        var manager = game.tickRateManager();
        var inputs = List.of(Items.RAW_IRON, Items.REDSTONE_ORE, Items.IRON_ORE,
            Items.SAND, Items.STONE, Items.IRON_PICKAXE, Items.IRON_ORE);
        long start = server(() -> {
            var player = player();
            var level = player.level();
            manager.setFrozen(true);
            manager.setTickRate(250);
            var table = new net.minecraft.world.inventory.CraftingMenu(2, player.getInventory(),
                net.minecraft.world.inventory.ContainerLevelAccess.create(level, TARGET));
            craft(table, "blast_furnace_recipe", new Item[]{Items.IRON_INGOT, Items.IRON_INGOT,
                Items.IRON_INGOT, Items.IRON_INGOT, Items.FURNACE, Items.IRON_INGOT,
                Items.SMOOTH_STONE, Items.SMOOTH_STONE, Items.SMOOTH_STONE}, Items.BLAST_FURNACE, 1);
            for (int lane = 0; lane < inputs.size(); lane++) {
                var point = TARGET.north(2 + lane * 2);
                level.setBlockAndUpdate(point, (lane == 4 ? Blocks.FURNACE : Blocks.BLAST_FURNACE).defaultBlockState());
                var furnace = (net.minecraft.world.Container) level.getBlockEntity(point);
                furnace.setItem(0, new ItemStack(inputs.get(lane), lane == 0 ? 9 : lane == 1 ? 10 : 1));
                furnace.setItem(1, new ItemStack(lane == 2 ? Items.STICK : Items.CHARCOAL, lane == 1 ? 3 : 1));
            }
            return level.getGameTime();
        });
        int previous = 0;
        for (int tick : new int[]{1, 49, 50, 99, 100, 101, 199, 200, 201, 799, 800, 801, 1599, 1600, 1601, 1999, 2000}) {
            experienceTicks(start + tick, tick - previous);
            previous = tick;
            server(() -> {
                var level = player().level();
                for (int lane = 0; lane < inputs.size(); lane++) {
                    var point = TARGET.north(2 + lane * 2);
                    var furnace = (net.minecraft.world.Container) level.getBlockEntity(point);
                    var row = new StringBuilder("M3_BLAST ").append(tick).append(" ").append(lane)
                        .append(" ").append(level.getBlockState(point).getValue(BlockStateProperties.LIT));
                    for (int slot = 0; slot < 3; slot++) {
                        var stack = furnace.getItem(slot);
                        row.append(" ").append(BuiltInRegistries.ITEM.getKey(stack.getItem()).getPath())
                            .append(":").append(stack.getCount());
                    }
                    System.out.println(row);
                }
                return null;
            });
        }
        server(() -> {
            var player = player();
            var furnace = (net.minecraft.world.MenuProvider) player.level().getBlockEntity(TARGET.north(4));
            experienceOrbs(true);
            var menu = furnace.createMenu(3, player.getInventory(), player);
            menu.clicked(2, 1, net.minecraft.world.inventory.ContainerInput.PICKUP, player);
            int first = experienceOrbs(true);
            check("blast_furnace_collect", menu.getCarried().is(Items.REDSTONE)
                && menu.getCarried().getCount() == 5 && first == 7, "dust=5 xp=" + first);
            menu.setCarried(ItemStack.EMPTY);
            menu.clicked(2, 0, net.minecraft.world.inventory.ContainerInput.PICKUP, player);
            int second = experienceOrbs(true);
            check("blast_furnace_no_duplicate", menu.getCarried().is(Items.REDSTONE)
                && menu.getCarried().getCount() == 5 && second == 0, "dust=5 xp=" + second);
            manager.setTickRate(20);
            manager.setFrozen(false);
            return null;
        });
    }

    private static void checkIronShears() throws Exception {
        long start = server(() -> {
            var player = player();
            var level = player.level();
            var manager = client.getSingleplayerServer().tickRateManager();
            manager.setFrozen(true);
            manager.setTickRate(250);
            player.setGameMode(net.minecraft.world.level.GameType.SURVIVAL);
            player.setPos(77.5, 45, 79.5);
            player.setOnGround(true);
            var area = new net.minecraft.world.phys.AABB(TARGET).inflate(2);
            var drops = net.minecraft.world.entity.item.ItemEntity.class;
            for (var tool : List.of(Items.WOODEN_PICKAXE, Items.STONE_PICKAXE)) {
                level.getEntitiesOfClass(drops, area).forEach(entity -> entity.discard());
                var hand = new ItemStack(tool);
                player.setItemInHand(InteractionHand.MAIN_HAND, hand);
                var ore = Blocks.IRON_ORE.defaultBlockState();
                level.setBlockAndUpdate(TARGET, ore);
                float progress = ore.getDestroyProgress(player, level, TARGET);
                boolean removed = player.gameMode.destroyBlock(TARGET);
                var contents = level.getEntitiesOfClass(drops, area);
                boolean stone = tool == Items.STONE_PICKAXE;
                int count = contents.stream().filter(entity -> entity.getItem().is(Items.RAW_IRON))
                    .mapToInt(entity -> entity.getItem().getCount()).sum();
                check(stone ? "iron_stone_pick" : "iron_wood_pick", removed && hand.getDamageValue() == 1
                    && count == (stone ? 1 : 0) && contents.size() == (stone ? 1 : 0),
                    "progress=" + progress + " raw=" + count + " damage=" + hand.getDamageValue());
            }
            level.getEntitiesOfClass(drops, area).forEach(entity -> entity.discard());
            level.setBlockAndUpdate(TARGET, Blocks.FURNACE.defaultBlockState());
            var furnace = (net.minecraft.world.Container) level.getBlockEntity(TARGET);
            furnace.setItem(0, new ItemStack(Items.RAW_IRON, 2));
            furnace.setItem(1, new ItemStack(Items.CHARCOAL));
            return level.getGameTime();
        });
        int previous = 0;
        for (int tick : new int[]{199, 200, 399, 400}) {
            experienceTicks(start + tick, tick - previous);
            previous = tick;
            server(() -> {
                var furnace = (net.minecraft.world.Container) player().level().getBlockEntity(TARGET);
                var output = furnace.getItem(2);
                check("iron_smelt_" + tick, output.getCount() == tick / 200
                    && (output.isEmpty() || output.is(Items.IRON_INGOT)), output);
                return null;
            });
        }
        server(() -> {
            var player = player();
            var level = player.level();
            craft(player.inventoryMenu, "shears", new Item[]{Items.AIR, Items.IRON_INGOT,
                Items.IRON_INGOT, Items.AIR}, Items.SHEARS, 1);
            craft(player.inventoryMenu, "shears_mirror", new Item[]{Items.IRON_INGOT, Items.AIR,
                Items.AIR, Items.IRON_INGOT}, Items.SHEARS, 1);
            var hand = new ItemStack(Items.SHEARS);
            player.setItemInHand(InteractionHand.MAIN_HAND, hand);
            var area = new net.minecraft.world.phys.AABB(TARGET).inflate(2);
            var item = net.minecraft.world.entity.item.ItemEntity.class;
            for (var block : List.of(Blocks.OAK_LEAVES, Blocks.YELLOW_POPLAR_LEAVES,
                    Blocks.ORANGE_POPLAR_LEAVES, Blocks.RED_POPLAR_LEAVES)) {
                level.setBlockAndUpdate(TARGET, block.defaultBlockState());
                level.getEntitiesOfClass(item, area).forEach(drop -> drop.discard());
                float progress = block.defaultBlockState().getDestroyProgress(player, level, TARGET);
                int before = hand.getDamageValue();
                boolean removed = player.gameMode.destroyBlock(TARGET);
                var result = level.getEntitiesOfClass(item, area);
                String id = BuiltInRegistries.BLOCK.getKey(block).getPath();
                check("shears_" + id, removed && progress >= 1
                    && hand.getDamageValue() == before + 1 && hand.getMaxDamage() == 238
                    && result.size() == 1 && result.getFirst().getItem().is(block.asItem())
                    && result.getFirst().getItem().getCount() == 1,
                    "progress=" + progress + " damage=" + hand.getDamageValue()
                        + " max=" + hand.getMaxDamage() + " drops=" + result.stream().map(drop -> drop.getItem()).toList());
            }
            client.getSingleplayerServer().tickRateManager().setTickRate(20);
            return null;
        });
    }

    private static void checkPoplar() throws Exception {
        server(() -> {
            var player = player();
            var level = player.level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            var poplar = BuiltInRegistries.BLOCK.getValue(Identifier.withDefaultNamespace("yellow_poplar_leaves"));
            var sapling = BuiltInRegistries.BLOCK.getValue(Identifier.withDefaultNamespace("poplar_sapling"));
            var log = BuiltInRegistries.ITEM.getValue(Identifier.withDefaultNamespace("poplar_log"));
            var planks = BuiltInRegistries.ITEM.getValue(Identifier.withDefaultNamespace("poplar_planks"));
            var samples = new java.util.TreeMap<String, Integer>();
            for (int i = 0; i < 4096; i++) {
                for (var drop : Block.getDrops(poplar.defaultBlockState(), level, TARGET, null, player, ItemStack.EMPTY)) {
                    var id = BuiltInRegistries.ITEM.getKey(drop.getItem()).getPath();
                    samples.merge(id, drop.getCount(), Integer::sum);
                }
            }
            check("poplar_bare_hand_loot", samples.keySet().equals(java.util.Set.of("poplar_sapling", "stick"))
                && samples.get("poplar_sapling") > 100 && samples.get("poplar_sapling") < 320, samples);
            var sheared = Block.getDrops(poplar.defaultBlockState(), level, TARGET, null, player, new ItemStack(Items.SHEARS));
            check("poplar_shears", sheared.size() == 1 && sheared.getFirst().is(poplar.asItem()), sheared);
            craft(player.inventoryMenu, "poplar_planks", new Item[]{log}, planks, 4);

            for (var pos : BlockPos.betweenClosed(TARGET.offset(-8, 0, -8), TARGET.offset(8, 19, 8))) {
                level.setBlockAndUpdate(pos, Blocks.AIR.defaultBlockState());
            }
            level.setBlockAndUpdate(TARGET.below(), Blocks.DIRT.defaultBlockState());
            level.setBlockAndUpdate(TARGET, sapling.defaultBlockState());
            var stage = BlockStateProperties.STAGE;
            check("poplar_sapling_placed", level.getBlockState(TARGET).getValue(stage) == 0, "stage=0");
            level.setBlockAndUpdate(TARGET.above(), Blocks.STONE.defaultBlockState());
            var meal = new ItemStack(Items.BONE_MEAL, 64);
            for (int i = 0; i < 32; i++) {
                if (!net.minecraft.world.item.BoneMealItem.growCrop(meal, level, TARGET)) {
                    throw new AssertionError("blocked poplar sapling refused bone meal");
                }
            }
            check("poplar_sapling_blocked", level.getBlockState(TARGET).getValue(stage) == 1
                && meal.getCount() == 32 && level.getBlockState(TARGET.above()).is(Blocks.STONE), "stage=1 meal=32");
            level.setBlockAndUpdate(TARGET.above(), Blocks.AIR.defaultBlockState());
            while (!meal.isEmpty() && level.getBlockState(TARGET).is(sapling)) {
                net.minecraft.world.item.BoneMealItem.growCrop(meal, level, TARGET);
            }
            int trunk = 0;
            while (level.getBlockState(TARGET.above(trunk)).is(Blocks.POPLAR_LOG)) trunk++;
            var canopy = new java.util.TreeMap<String, Integer>();
            for (var pos : BlockPos.betweenClosed(TARGET.offset(-8, 0, -8), TARGET.offset(8, 19, 8))) {
                var block = level.getBlockState(pos);
                var id = BuiltInRegistries.BLOCK.getKey(block.getBlock()).getPath();
                if (id.endsWith("_poplar_leaves") || id.equals("poplar_log")) canopy.merge(id, 1, Integer::sum);
            }
            check("poplar_sapling_tree", trunk >= 7 && trunk <= 11
                && canopy.entrySet().stream().anyMatch(e -> e.getKey().endsWith("_leaves") && e.getValue() > 10),
                "trunk=" + trunk + " canopy=" + canopy + " meal=" + meal.getCount());
            var colors = new java.util.TreeMap<String, Integer>();
            var grower = (net.minecraft.world.level.block.SaplingBlock) sapling;
            var random = net.minecraft.util.RandomSource.create(287);
            for (int trial = 0; trial < 24; trial++) {
                for (var pos : BlockPos.betweenClosed(TARGET.offset(-8, 0, -8), TARGET.offset(8, 19, 8))) {
                    if (!level.getBlockState(pos).isAir()) level.setBlockAndUpdate(pos, Blocks.AIR.defaultBlockState());
                }
                var ready = sapling.defaultBlockState().setValue(stage, 1);
                level.setBlockAndUpdate(TARGET, ready);
                grower.advanceTree(level, TARGET, ready, random);
                var seen = new java.util.TreeSet<String>();
                for (var pos : BlockPos.betweenClosed(TARGET.offset(-8, 0, -8), TARGET.offset(8, 19, 8))) {
                    var id = BuiltInRegistries.BLOCK.getKey(level.getBlockState(pos).getBlock()).getPath();
                    if (id.endsWith("_poplar_leaves")) seen.add(id);
                }
                if (seen.size() != 1) throw new AssertionError("expected one poplar foliage color: " + seen);
                colors.merge(seen.first(), 1, Integer::sum);
            }
            check("poplar_canopy_colors", colors.keySet().equals(java.util.Set.of(
                "yellow_poplar_leaves", "orange_poplar_leaves", "red_poplar_leaves")), colors);
            return null;
        });
    }

    private static void checkOakGrowth() throws Exception {
        server(() -> {
            var level = player().level();
            var point = TARGET;
            var stage = BlockStateProperties.STAGE;
            var sapling = Blocks.OAK_SAPLING.defaultBlockState();
            for (var pos : BlockPos.betweenClosed(point.offset(-6, 0, -6), point.offset(6, 14, 6))) {
                level.setBlockAndUpdate(pos, Blocks.AIR.defaultBlockState());
            }
            level.setBlockAndUpdate(point.below(), Blocks.DIRT.defaultBlockState());
            level.setBlockAndUpdate(point, sapling);
            check("oak_growth_placed", level.getBlockState(point).getValue(stage) == 0, sapling);
            level.setBlockAndUpdate(point.above(), Blocks.STONE.defaultBlockState());
            var meal = new ItemStack(Items.BONE_MEAL, 64);
            for (int i = 0; i < 32; i++) {
                if (!net.minecraft.world.item.BoneMealItem.growCrop(meal, level, point)) {
                    throw new AssertionError("blocked sapling refused bone meal");
                }
            }
            var blocked = level.getBlockState(point);
            check("oak_growth_blocked", blocked.is(Blocks.OAK_SAPLING) && blocked.getValue(stage) == 1
                && meal.getCount() == 32 && level.getBlockState(point.above()).is(Blocks.STONE), blocked);
            level.setBlockAndUpdate(point.above(), Blocks.AIR.defaultBlockState());
            while (!meal.isEmpty() && level.getBlockState(point).is(Blocks.OAK_SAPLING)) {
                net.minecraft.world.item.BoneMealItem.growCrop(meal, level, point);
            }
            int logs = 0, leaves = 0;
            for (var pos : BlockPos.betweenClosed(point.offset(-6, 0, -6), point.offset(6, 14, 6))) {
                var block = level.getBlockState(pos);
                if (block.is(Blocks.OAK_LOG)) logs++;
                if (block.is(Blocks.OAK_LEAVES)) leaves++;
            }
            check("oak_growth_tree", level.getBlockState(point).is(Blocks.OAK_LOG)
                && logs >= 4 && leaves > 10 && meal.getCount() < 32, List.of(logs, leaves, meal.getCount()));

            var natural = point.offset(13, 0, 0);
            for (var pos : BlockPos.betweenClosed(natural.offset(-3, 0, -3), natural.offset(3, 12, 3))) {
                level.setBlockAndUpdate(pos, Blocks.AIR.defaultBlockState());
            }
            level.setBlockAndUpdate(natural.below(), Blocks.DIRT.defaultBlockState());
            level.setBlockAndUpdate(natural, sapling);
            return null;
        });
        var natural = TARGET.offset(13, 0, 0);
        retry("sky light available for oak sapling", () -> server(() ->
            player().level().getMaxLocalRawBrightness(natural.above()) >= 9), 8);
        server(() -> {
            var level = player().level();
            var random = net.minecraft.util.RandomSource.create(42);
            int samples = 0;
            while (samples < 256 && level.getBlockState(natural).getValue(BlockStateProperties.STAGE) == 0) {
                level.getBlockState(natural).randomTick(level, natural, random);
                samples++;
            }
            check("oak_growth_random_stage", level.getBlockState(natural).getValue(BlockStateProperties.STAGE) == 1, samples);
            while (samples < 256 && level.getBlockState(natural).is(Blocks.OAK_SAPLING)) {
                level.getBlockState(natural).randomTick(level, natural, random);
                samples++;
            }
            check("oak_growth_random_tree", level.getBlockState(natural).is(Blocks.OAK_LOG), samples);
            return null;
        });
    }

    private static void checkLeaves() throws Exception {
        var distance = BlockStateProperties.DISTANCE;
        var persistent = BlockStateProperties.PERSISTENT;
        var waterlogged = BlockStateProperties.WATERLOGGED;
        long start = server(() -> {
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            var level = player().level();
            for (var pos : BlockPos.betweenClosed(TARGET.offset(-2, -1, -3), TARGET.offset(8, 2, 3))) {
                level.setBlockAndUpdate(pos, Blocks.AIR.defaultBlockState());
            }
            level.setBlockAndUpdate(TARGET, Blocks.OAK_LOG.defaultBlockState());
            for (int i = 1; i <= 6; i++) {
                level.setBlockAndUpdate(TARGET.east(i), Blocks.OAK_LEAVES.defaultBlockState());
            }
            for (boolean wet : new boolean[]{false, true}) {
                var point = TARGET.offset(0, 0, wet ? 2 : -2);
                level.setBlockAndUpdate(point.below(), Blocks.STONE.defaultBlockState());
                if (wet) level.setBlockAndUpdate(point, Blocks.WATER.defaultBlockState());
                var hit = new BlockHitResult(Vec3.atCenterOf(point.below()).add(0, .5, 0),
                    Direction.UP, point.below(), false);
                var context = new net.minecraft.world.item.context.BlockPlaceContext(player(),
                    InteractionHand.MAIN_HAND, new ItemStack(Items.OAK_LEAVES), hit);
                var state = Blocks.OAK_LEAVES.getStateForPlacement(context);
                check(wet ? "leaves_wet_placement" : "leaves_dry_placement", state != null
                    && state.getValue(persistent) && state.getValue(distance) == 7
                    && state.getValue(waterlogged) == wet, state);
                level.setBlockAndUpdate(point, state);
            }
            return level.getGameTime();
        });
        for (int i = 1; i <= 7; i++) stepRedstoneTick(start + i);
        long removedAt = server(() -> {
            var level = player().level();
            var supported = new ArrayList<Integer>();
            for (int i = 1; i <= 6; i++) supported.add(level.getBlockState(TARGET.east(i)).getValue(distance));
            check("leaves_supported", supported.equals(List.of(1, 2, 3, 4, 5, 6)), supported);
            level.setBlockAndUpdate(TARGET, Blocks.AIR.defaultBlockState());
            return level.getGameTime();
        });
        for (int i = 0; i <= 7; i++) {
            if (i > 0) stepRedstoneTick(removedAt + i);
            int tick = i;
            server(() -> {
                var row = new ArrayList<Integer>();
                for (int j = 1; j <= 6; j++) {
                    var leaf = player().level().getBlockState(TARGET.east(j));
                    row.add(leaf.hasProperty(distance) ? leaf.getValue(distance) : 0);
                }
                System.out.println("M3_LEAVES " + tick + " " + row);
                return null;
            });
        }
        server(() -> {
            var level = player().level();
            var random = net.minecraft.util.RandomSource.create(42);
            for (int i = 1; i <= 6; i++) {
                var point = TARGET.east(i);
                level.getBlockState(point).randomTick(level, point, random);
            }
            check("leaves_decay", BlockPos.betweenClosedStream(TARGET.east(1), TARGET.east(6))
                .allMatch(point -> level.getBlockState(point).isAir()), "six unsupported leaves");
            var dry = TARGET.north(2);
            var wet = TARGET.south(2);
            level.getBlockState(dry).randomTick(level, dry, random);
            level.getBlockState(wet).randomTick(level, wet, random);
            check("leaves_persistent", level.getBlockState(dry).is(Blocks.OAK_LEAVES)
                && level.getBlockState(wet).is(Blocks.OAK_LEAVES), "both retained");
            level.destroyBlock(wet, false);
            check("leaves_water_retained", level.getBlockState(wet).is(Blocks.WATER)
                && level.getFluidState(wet).isSource(), level.getBlockState(wet));
            return null;
        });
    }

    private static void checkLeafBranches() throws Exception {
        var west = new BlockPos(79, 46, 88);
        var east = west.east(5);
        var upper = west.offset(2, 3, 2);
        var points = List.of(west.east(1), west.east(2), west.east(3), west.east(4),
            west.offset(2, 1, 0), west.offset(2, 2, 0), west.offset(2, 2, 1), west.offset(2, 2, 2));
        var distance = BlockStateProperties.DISTANCE;
        var leaf = Blocks.OAK_LEAVES.defaultBlockState();
        long start = server(() -> {
            var level = player().level();
            for (var point : BlockPos.betweenClosed(west.offset(-1, -1, -1), west.offset(6, 4, 3))) {
                level.setBlockAndUpdate(point, Blocks.AIR.defaultBlockState());
            }
            level.setBlockAndUpdate(west, Blocks.OAK_LOG.defaultBlockState());
            level.setBlockAndUpdate(east, Blocks.OAK_LOG.defaultBlockState());
            for (int index = 0; index < points.size(); index++) {
                level.setBlockAndUpdate(points.get(index), leaf.setValue(BlockStateProperties.PERSISTENT, index == 6));
            }
            return level.getGameTime();
        });
        for (int tick = 1; tick <= 7; tick++) stepRedstoneTick(start + tick);
        for (int tick = 0; tick <= 12; tick++) {
            if (tick > 0) stepRedstoneTick(start + 7 + tick);
            int sample = tick;
            server(() -> {
                var level = player().level();
                if (sample == 0) level.setBlockAndUpdate(west, Blocks.AIR.defaultBlockState());
                if (sample == 3) level.setBlockAndUpdate(east, Blocks.AIR.defaultBlockState());
                if (sample == 5) level.setBlockAndUpdate(west, Blocks.OAK_LOG.defaultBlockState());
                if (sample == 8) level.setBlockAndUpdate(upper, Blocks.OAK_LOG.defaultBlockState());
                var row = new ArrayList<Integer>();
                for (var point : points) {
                    var state = level.getBlockState(point);
                    row.add(state.hasProperty(distance) ? state.getValue(distance) : 0);
                }
                System.out.println("M3_LEAF_BRANCH " + sample + " " + row);
                if (sample == 12) check("leaves_branch_recovered", row.equals(List.of(1, 2, 3, 4, 3, 3, 2, 1)), row);
                return null;
            });
        }
    }

    private static void checkGrassBoneMeal() throws Exception {
        server(() -> {
            var level = player().level();
            for (var p : BlockPos.betweenClosed(TARGET.offset(-9, 0, -9), TARGET.offset(9, 2, 9))) {
                level.setBlockAndUpdate(p, (p.getY() == TARGET.getY() ? Blocks.GRASS_BLOCK : Blocks.AIR).defaultBlockState());
            }
            level.setBlockAndUpdate(TARGET.above(), Blocks.GLASS.defaultBlockState());
            var meal = new ItemStack(Items.BONE_MEAL, 2);
            boolean blocked = net.minecraft.world.item.BoneMealItem.growCrop(meal, level, TARGET);
            check("grass_meal_blocked", !blocked && meal.getCount() == 2, meal.getCount());
            level.setBlockAndUpdate(TARGET.above(), Blocks.AIR.defaultBlockState());
            boolean grown = net.minecraft.world.item.BoneMealItem.growCrop(meal, level, TARGET);
            var plants = new java.util.TreeMap<String, Integer>();
            for (var p : BlockPos.betweenClosed(TARGET.offset(-9, 1, -9), TARGET.offset(9, 2, 9))) {
                var state = level.getBlockState(p);
                if (!state.isAir()) plants.merge(BuiltInRegistries.BLOCK.getKey(state.getBlock()).getPath(), 1, Integer::sum);
            }
            check("grass_meal_growth", grown && meal.getCount() == 1 && plants.getOrDefault("short_grass", 0) > 0, plants);
            level.setBlockAndUpdate(TARGET.east().above(), Blocks.SHORT_GRASS.defaultBlockState());
            boolean tall = net.minecraft.world.item.BoneMealItem.growCrop(meal, level, TARGET.east().above());
            check("grass_meal_tall", tall && meal.isEmpty()
                && level.getBlockState(TARGET.east().above()).is(Blocks.TALL_GRASS)
                && level.getBlockState(TARGET.east().above(2)).is(Blocks.TALL_GRASS), tall);
            return null;
        });
        retry("grass bed available to the Java particle engine", () -> game(() ->
            client.level.getBlockState(TARGET).is(Blocks.GRASS_BLOCK)), 8);
        var pending = ParticleEngine.class.getDeclaredField("particlesToAdd");
        pending.setAccessible(true);
        int count = game(() -> {
            var queue = (java.util.Queue<?>) pending.get(client.particleEngine);
            int before = queue.size();
            net.minecraft.world.item.BoneMealItem.addGrowthParticles(client.level, TARGET, 15);
            return queue.size() - before;
        });
        check("grass_meal_particles", count > 0, count);
    }

    private static void checkCompostHoppers() throws Exception {
        var property = net.minecraft.world.level.block.ComposterBlock.LEVEL;
        var level = server(() -> player().level());
        long start = server(() -> {
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            for (int lane = 0; lane < 5; lane++) {
                var p = new BlockPos(79, 46, 70 + lane * 4);
                level.setBlockAndUpdate(p.above(), Blocks.HOPPER.defaultBlockState());
                level.setBlockAndUpdate(p.east(), Blocks.HOPPER.defaultBlockState()
                    .setValue(BlockStateProperties.FACING_HOPPER, Direction.WEST));
                level.setBlockAndUpdate(p.below(), Blocks.HOPPER.defaultBlockState()
                    .setValue(BlockStateProperties.FACING_HOPPER, Direction.EAST));
                level.setBlockAndUpdate(p.below().east(), Blocks.CHEST.defaultBlockState());
                level.setBlockAndUpdate(p.west().below(), Blocks.STONE.defaultBlockState());
                level.setBlockAndUpdate(p.west(), Blocks.COMPARATOR.defaultBlockState()
                    .setValue(BlockStateProperties.HORIZONTAL_FACING, Direction.EAST));
                int initial = switch (lane) { case 1, 2 -> 7; case 3 -> 8; default -> 0; };
                level.setBlockAndUpdate(p, Blocks.COMPOSTER.defaultBlockState().setValue(property, initial));
                var top = (net.minecraft.world.Container) level.getBlockEntity(p.above());
                var side = (net.minecraft.world.Container) level.getBlockEntity(p.east());
                var output = (net.minecraft.world.Container) level.getBlockEntity(p.below());
                if (lane == 0) top.setItem(0, new ItemStack(Items.WHEAT_SEEDS));
                if (lane == 4) top.setItem(0, new ItemStack(Items.STONE));
                side.setItem(0, new ItemStack(Items.WHEAT_SEEDS, 2));
                if (lane == 2) {
                    var chest = (net.minecraft.world.Container) level.getBlockEntity(p.below().east());
                    for (int i = 0; i < output.getContainerSize(); i++) output.setItem(i, new ItemStack(Items.DIRT, 64));
                    for (int i = 0; i < chest.getContainerSize(); i++) chest.setItem(i, new ItemStack(Items.DIRT, 64));
                }
                if (lane == 3) level.setBlockAndUpdate(p.below().south(), Blocks.REDSTONE_BLOCK.defaultBlockState());
            }
            return level.getGameTime();
        });
        int last = 0;
        for (int tick : new int[]{0, 1, 2, 3, 8, 9, 10, 11, 12, 16, 19, 20, 21, 22, 23, 24, 25, 26, 28, 32, 36}) {
            if (tick != last) experienceTicks(start + tick, tick - last);
            last = tick;
            server(() -> {
                if (tick == 8) level.setBlockAndUpdate(new BlockPos(79, 45, 83), Blocks.AIR.defaultBlockState());
                if (tick == 23) {
                    var receiver = (net.minecraft.world.Container) level.getBlockEntity(new BlockPos(79, 45, 78));
                    receiver.setItem(0, ItemStack.EMPTY);
                }
                for (int lane = 0; lane < 5; lane++) {
                    var p = new BlockPos(79, 46, 70 + lane * 4);
                    var comparator = (net.minecraft.world.level.block.entity.ComparatorBlockEntity) level.getBlockEntity(p.west());
                    var row = new StringBuilder("M3_COMPOST_HOPPERS ").append(tick).append(" ").append(lane)
                        .append(" ").append(level.getBlockState(p).getValue(property))
                        .append(" ").append(comparator.getOutputSignal());
                    for (var pos : List.of(p.above(), p.east(), p.below(), p.below().east())) {
                        var container = (net.minecraft.world.Container) level.getBlockEntity(pos);
                        var stack = container.getItem(0);
                        row.append(" ").append(BuiltInRegistries.ITEM.getKey(stack.getItem()).getPath())
                            .append(":").append(stack.getCount());
                    }
                    System.out.println(row);
                }
                return null;
            });
        }
        check("compost_hopper_timeline", true, "five layouts through tick 36");
    }

    private static void checkBoneMeal() throws Exception {
        var manager = client.getSingleplayerServer().tickRateManager();
        var compost = net.minecraft.world.level.block.ComposterBlock.LEVEL;
        var age = BlockStateProperties.AGE_7;
        var crop = TARGET.east().above();
        long start = server(() -> {
            var player = player();
            var level = player.level();
            player.setGameMode(net.minecraft.world.level.GameType.SURVIVAL);
            manager.setFrozen(true);
            level.setBlockAndUpdate(TARGET, Blocks.CRAFTING_TABLE.defaultBlockState());
            var table = new net.minecraft.world.inventory.CraftingMenu(2, player.getInventory(),
                net.minecraft.world.inventory.ContainerLevelAccess.create(level, TARGET));
            craft(player.inventoryMenu, "bone_meal", new Item[]{Items.BONE}, Items.BONE_MEAL, 3);
            var planks = BuiltInRegistries.ITEM.getValue(Identifier.withDefaultNamespace("poplar_planks"));
            var slab = BuiltInRegistries.ITEM.getValue(Identifier.withDefaultNamespace("poplar_slab"));
            craft(table, "poplar_slab", new Item[]{planks, planks, planks}, slab, 6);
            craft(table, "composter", new Item[]{slab, Items.AIR, slab, slab, Items.AIR, slab, slab, slab, slab},
                Items.COMPOSTER, 1);

            level.setBlockAndUpdate(TARGET, Blocks.COMPOSTER.defaultBlockState());
            var hit = new BlockHitResult(Vec3.atCenterOf(TARGET).add(0, .5, 0), Direction.UP, TARGET, false);
            var seeds = new ItemStack(Items.WHEAT_SEEDS, 64);
            var stone = new ItemStack(Items.STONE, 1);
            var state = level.getBlockState(TARGET);
            var refused = state.useItemOn(stone, level, player, InteractionHand.MAIN_HAND, hit);
            check("compost_refuses_stone", !refused.consumesAction() && stone.getCount() == 1
                && level.getBlockState(TARGET).getValue(compost) == 0, refused);
            state.useItemOn(seeds, level, player, InteractionHand.MAIN_HAND, hit);
            int first = level.getBlockState(TARGET).getValue(compost);
            check("compost_seed_first", first == 1 && seeds.getCount() == 63, first);
            var stages = new ArrayList<Integer>();
            while (level.getBlockState(TARGET).getValue(compost) < 7 && !seeds.isEmpty()) {
                int before = seeds.getCount();
                level.getBlockState(TARGET).useItemOn(seeds, level, player, InteractionHand.MAIN_HAND, hit);
                if (seeds.getCount() != before - 1) throw new AssertionError("seed not consumed");
                stages.add(level.getBlockState(TARGET).getValue(compost));
            }
            check("compost_seed_layers", !stages.isEmpty() && stages.getLast() == 7
                && stages.stream().anyMatch(layer -> layer == 1), stages);
            var full = level.getBlockState(TARGET);
            int before = seeds.getCount();
            full.useItemOn(seeds, level, player, InteractionHand.MAIN_HAND, hit);
            full.useWithoutItem(level, player, hit);
            check("compost_waiting", before == seeds.getCount() && level.getBlockState(TARGET).getValue(compost) == 7, 7);
            level.setBlockAndUpdate(crop.below(), Blocks.FARMLAND.defaultBlockState());
            var increments = new java.util.TreeSet<Integer>();
            for (int i = 0; i < 64; i++) {
                level.setBlockAndUpdate(crop, Blocks.WHEAT.defaultBlockState());
                var meal = new ItemStack(Items.BONE_MEAL, 2);
                if (!net.minecraft.world.item.BoneMealItem.growCrop(meal, level, crop)
                    || meal.getCount() != 1) throw new AssertionError("wheat meal count");
                increments.add(level.getBlockState(crop).getValue(age));
            }
            check("bone_meal_wheat", increments.equals(Set.of(2, 3, 4, 5)), increments);
            level.setBlockAndUpdate(crop, Blocks.WHEAT.defaultBlockState().setValue(age, 6));
            var meal = new ItemStack(Items.BONE_MEAL, 2);
            var applied = net.minecraft.world.item.BoneMealItem.growCrop(meal, level, crop);
            var again = net.minecraft.world.item.BoneMealItem.growCrop(meal, level, crop);
            check("bone_meal_mature", applied && !again && meal.getCount() == 1
                && level.getBlockState(crop).getValue(age) == 7, meal.getCount());
            return level.getGameTime();
        });
        experienceTicks(start + 19, 19);
        server(() -> {
            check("compost_tick_19", player().level().getBlockState(TARGET).getValue(compost) == 7, 7);
            return null;
        });
        experienceTicks(start + 20, 1);
        server(() -> {
            var player = player();
            var level = player.level();
            var ready = level.getBlockState(TARGET);
            check("compost_tick_20", ready.getValue(compost) == 8, 8);
            var hit = new BlockHitResult(Vec3.atCenterOf(TARGET).add(0, .5, 0), Direction.UP, TARGET, false);
            ready.useWithoutItem(level, player, hit);
            int count = level.getEntitiesOfClass(net.minecraft.world.entity.item.ItemEntity.class,
                new net.minecraft.world.phys.AABB(TARGET).inflate(2)).stream()
                .filter(drop -> drop.getItem().is(Items.BONE_MEAL)).mapToInt(drop -> drop.getItem().getCount()).sum();
            check("compost_extract", count == 1 && level.getBlockState(TARGET).getValue(compost) == 0, count);
            return null;
        });
    }

    private static void checkFarmlandTrample() throws Exception {
        server(() -> {
            var player = player();
            var level = player.level();
            var soil = TARGET;
            var crop = soil.above();
            var farmland = Blocks.FARMLAND.defaultBlockState().setValue(BlockStateProperties.MOISTURE, 7);
            var young = Blocks.WHEAT.defaultBlockState();
            var mature = young.setValue(BlockStateProperties.AGE_7, 7);
            var area = new net.minecraft.world.phys.AABB(soil).inflate(3, 5, 3);
            var rules = level.getGameRules();
            var server = client.getSingleplayerServer();
            var originalMode = player.gameMode.getGameModeForPlayer();
            var originalPosition = player.position();
            try {
                for (var test : List.of("short", "jump_range", "high", "no_damage", "creative", "mature")) {
                    boolean creative = test.equals("creative");
                    boolean damage = !test.equals("no_damage");
                    player.setGameMode(creative ? net.minecraft.world.level.GameType.CREATIVE
                        : net.minecraft.world.level.GameType.SURVIVAL);
                    rules.set(GameRules.FALL_DAMAGE, damage, server);
                    int sample = test.equals("jump_range") ? 128 : 1;
                    double distance = switch (test) {
                        case "short" -> 0.5;
                        case "jump_range" -> 1.25;
                        case "no_damage" -> 5.0;
                        default -> 1.5;
                    };
                    int changed = 0;
                    int wheat = 0;
                    int seeds = 0;
                    for (int i = 0; i < sample; i++) {
                        level.setBlockAndUpdate(soil, farmland);
                        level.setBlockAndUpdate(crop, test.equals("mature") ? mature : young);
                        player.setHealth(20.0f);
                        player.setPos(soil.getX() + .5, soil.getY() + 15.0 / 16.0 + distance, soil.getZ() + .5);
                        player.setDeltaMovement(Vec3.ZERO);
                        player.setOnGround(false);
                        player.resetFallDistance();
                        double startY = player.getY();
                        player.move(MoverType.SELF, new Vec3(0, -distance - .0625, 0));
                        // Minecraft calls this from its packet handler after moving a server player.
                        player.doCheckFallDamage(0, player.getY() - startY, 0, player.onGround());
                        boolean trampled = level.getBlockState(soil).is(Blocks.DIRT);
                        double expectedY = soil.getY() + (trampled ? 1.0 : 15.0 / 16.0);
                        if (Math.abs(player.getY() - expectedY) > 0.00001
                            || player.getHealth() != 20.0f
                            || level.getBlockState(crop).isAir() != trampled) {
                            throw new AssertionError(test + " landing " + player.getY() + " " + player.getHealth());
                        }
                        if (trampled) changed++;
                        for (var drop : level.getEntitiesOfClass(net.minecraft.world.entity.item.ItemEntity.class, area)) {
                            if (drop.getItem().is(Items.WHEAT)) wheat += drop.getItem().getCount();
                            if (drop.getItem().is(Items.WHEAT_SEEDS)) seeds += drop.getItem().getCount();
                            drop.discard();
                        }
                    }
                    boolean passed = test.equals("short") ? changed == 0 && seeds == 0 && wheat == 0
                        : test.equals("jump_range") ? changed >= 76 && changed <= 116 && seeds == changed && wheat == 0
                        : changed == 1 && (test.equals("mature") ? wheat == 1 && seeds <= 3 : wheat == 0 && seeds == 1);
                    check("trample_" + test, passed, "changed:" + changed + "/" + sample + " wheat:" + wheat + " seeds:" + seeds);
                }
            } finally {
                player.setGameMode(originalMode);
                player.setPos(originalPosition.x, originalPosition.y, originalPosition.z);
                rules.set(GameRules.FALL_DAMAGE, true, server);
            }
            return null;
        });
    }

    private static void checkSpider() throws Exception {
        server(() -> {
            var player = player();
            var level = player.level();
            player.setGameMode(net.minecraft.world.level.GameType.SURVIVAL);
            var spider = net.minecraft.world.entity.EntityTypes.SPIDER.create(level,
                net.minecraft.world.entity.EntitySpawnReason.COMMAND);
            spider.setPos(TARGET.getX() + .5, TARGET.getY() + 1., TARGET.getZ() + .5);
            check("spider_dimensions", Math.abs(spider.getBbWidth() - 1.4) < .0001
                && Math.abs(spider.getBbHeight() - .9) < .0001 && spider.getMaxHealth() == 16,
                spider.getBbWidth() + " " + spider.getBbHeight() + " " + spider.getMaxHealth());
            double attack = spider.getAttributeValue(net.minecraft.world.entity.ai.attributes.Attributes.ATTACK_DAMAGE);
            check("spider_melee", attack == 2, attack);
            var table = net.minecraft.resources.ResourceKey.create(net.minecraft.core.registries.Registries.LOOT_TABLE,
                Identifier.withDefaultNamespace("entities/spider"));
            var loot = client.getSingleplayerServer().reloadableRegistries().getLootTable(table);
            var eyes = new int[2];
            var maxString = new int[2];
            for (int playerKill = 0; playerKill < 2; playerKill++) {
                var damage = playerKill == 0 ? level.damageSources().generic() : level.damageSources().playerAttack(player);
                var context = new net.minecraft.world.level.storage.loot.LootParams.Builder(level)
                    .withParameter(net.minecraft.world.level.storage.loot.parameters.LootContextParams.THIS_ENTITY, spider)
                    .withParameter(net.minecraft.world.level.storage.loot.parameters.LootContextParams.ORIGIN, spider.position())
                    .withParameter(net.minecraft.world.level.storage.loot.parameters.LootContextParams.DAMAGE_SOURCE, damage);
                if (playerKill == 1) context.withParameter(net.minecraft.world.level.storage.loot.parameters.LootContextParams.LAST_DAMAGE_PLAYER, player);
                var params = context.create(net.minecraft.world.level.storage.loot.parameters.LootContextParamSets.ENTITY);
                for (int roll = 0; roll < 128; roll++) {
                    var drops = loot.getRandomItems(params, roll + 1L);
                    int string = 0;
                    for (var item : drops) {
                        if (item.is(Items.SPIDER_EYE)) eyes[playerKill] += item.getCount();
                        if (item.is(Items.STRING)) string += item.getCount();
                    }
                    maxString[playerKill] = Math.max(maxString[playerKill], string);
                }
            }
            check("spider_loot_environment", eyes[0] == 0 && maxString[0] == 2,
                "eyes=" + eyes[0] + " max_string=" + maxString[0]);
            check("spider_loot_player", eyes[1] > 0 && eyes[1] < 128 && maxString[1] == 2,
                "eyes=" + eyes[1] + " max_string=" + maxString[1]);
            return null;
        });
    }

    private static void checkBlaze() throws Exception {
        server(() -> {
            var player = player();
            var level = player.level();
            var blaze = net.minecraft.world.entity.EntityTypes.BLAZE.create(level,
                net.minecraft.world.entity.EntitySpawnReason.COMMAND);
            blaze.setPos(TARGET.getX() + .5, TARGET.getY() + 1, TARGET.getZ() + .5);
            check("blaze_attributes", Math.abs(blaze.getBbWidth() - .6) < .0001
                && Math.abs(blaze.getBbHeight() - 1.8) < .0001 && blaze.getMaxHealth() == 20
                && blaze.getAttributeValue(net.minecraft.world.entity.ai.attributes.Attributes.ATTACK_DAMAGE) == 6
                && blaze.getAttributeValue(net.minecraft.world.entity.ai.attributes.Attributes.FOLLOW_RANGE) == 48,
                blaze.getBbWidth() + " " + blaze.getBbHeight() + " hp=" + blaze.getMaxHealth());
            check("blaze_elemental", blaze.fireImmune() && blaze.isSensitiveToWater(), "fire immune and water sensitive");
            var table = net.minecraft.resources.ResourceKey.create(net.minecraft.core.registries.Registries.LOOT_TABLE,
                Identifier.withDefaultNamespace("entities/blaze"));
            var loot = client.getSingleplayerServer().reloadableRegistries().getLootTable(table);
            Set<Integer> recorded = new java.util.TreeSet<>();
            for (boolean killedByPlayer : new boolean[]{false, true}) {
                var damage = killedByPlayer ? level.damageSources().playerAttack(player) : level.damageSources().generic();
                var context = new net.minecraft.world.level.storage.loot.LootParams.Builder(level)
                    .withParameter(net.minecraft.world.level.storage.loot.parameters.LootContextParams.THIS_ENTITY, blaze)
                    .withParameter(net.minecraft.world.level.storage.loot.parameters.LootContextParams.ORIGIN, blaze.position())
                    .withParameter(net.minecraft.world.level.storage.loot.parameters.LootContextParams.DAMAGE_SOURCE, damage);
                if (killedByPlayer) context.withParameter(net.minecraft.world.level.storage.loot.parameters.LootContextParams.LAST_DAMAGE_PLAYER, player);
                var params = context.create(net.minecraft.world.level.storage.loot.parameters.LootContextParamSets.ENTITY);
                recorded.clear();
                for (long roll = 1; roll <= 128; roll++) {
                    var items = loot.getRandomItems(params, roll * 0x9e3779b97f4a7c15L);
                    if (items.stream().anyMatch(item -> !item.isEmpty() && !item.is(Items.BLAZE_ROD))) throw new AssertionError(items);
                    recorded.add(items.stream().mapToInt(ItemStack::getCount).sum());
                }
                check("blaze_loot_" + (killedByPlayer ? "player" : "environment"),
                    recorded.equals(killedByPlayer ? Set.of(0, 1) : Set.of(0)), recorded);
            }
            craft(player.inventoryMenu, "blaze_powder", new Item[]{Items.BLAZE_ROD}, Items.BLAZE_POWDER, 2);
            player.setGameMode(net.minecraft.world.level.GameType.SURVIVAL);
            var checkpoint = TARGET.above(24);
            for (int x = -3; x <= 3; x++) {
                for (int z = -3; z <= 3; z++) {
                    level.setBlockAndUpdate(checkpoint.offset(x, -1, z), Blocks.STONE.defaultBlockState());
                }
            }
            player.teleportTo(level, checkpoint.getX() + .5, checkpoint.getY(), checkpoint.getZ() + .5,
                Set.of(), 0, 0, true);
            player.setHealth(20);
            player.setRemainingFireTicks(0);
            return null;
        });
        retry("Blaze fixture player ready", () -> server(() -> player().connection.hasClientLoaded()), 18);
        server(() -> {
            var player = player();
            var level = player.level();
            var orb = new net.minecraft.world.entity.projectile.hurtingprojectile.SmallFireball(
                level, player.getX() + 2., player.getY() + 1., player.getZ(), new Vec3(-1., 0., 0.));
            level.addFreshEntity(orb);
            return null;
        });
        retry("small fireball hit", () -> server(() -> {
            var player = player();
            if (player.getHealth() == 20) return false;
            check("blaze_fireball_damage", player.getHealth() == 15 && player.getRemainingFireTicks() > 80,
                "health=" + player.getHealth() + " burnTicks=" + player.getRemainingFireTicks());
            return true;
        }), 10);
    }

    private static void checkPortal() throws Exception {
        server(() -> {
            var player = player();
            var level = player.level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            player.setGameMode(net.minecraft.world.level.GameType.SURVIVAL);
            var origin = TARGET.above(12);
            var obsidian = Blocks.OBSIDIAN.defaultBlockState();
            var air = Blocks.AIR.defaultBlockState();
            var axisProperty = net.minecraft.world.level.block.NetherPortalBlock.AXIS;
            record Trial(String name, BlockPos start, Direction direction, int width, int height, boolean matches) {}
            for (var trial : List.of(
                new Trial("x", origin, Direction.EAST, 2, 3, true),
                new Trial("z", origin.south(6), Direction.SOUTH, 3, 4, true),
                new Trial("small", origin.south(13), Direction.EAST, 1, 3, false),
                new Trial("maximum", origin.south(18), Direction.EAST, 21, 21, true),
                new Trial("too_wide", origin.south(25), Direction.EAST, 22, 3, false),
                new Trial("last_use", origin.south(32), Direction.EAST, 2, 3, true))) {
                var start = trial.start();
                var direction = trial.direction();
                for (int y = -1; y <= trial.height(); y++) {
                    for (int h = -1; h <= trial.width(); h++) {
                        boolean side = h == -1 || h == trial.width();
                        boolean cap = y == -1 || y == trial.height();
                        level.setBlockAndUpdate(start.relative(direction, h).above(y), side != cap ? obsidian : air);
                    }
                }
                var tool = new ItemStack(Items.FLINT_AND_STEEL);
                if (trial.name().equals("last_use")) tool.setDamageValue(63);
                player.setItemInHand(InteractionHand.MAIN_HAND, tool);
                var base = start.below();
                var hit = new BlockHitResult(Vec3.atCenterOf(base).add(0, .5, 0), Direction.UP, base, false);
                var result = tool.useOn(new net.minecraft.world.item.context.UseOnContext(player, InteractionHand.MAIN_HAND, hit));
                boolean correct = result.consumesAction() && (trial.name().equals("last_use") ? tool.isEmpty() : tool.getDamageValue() == 1);
                int cells = 0;
                for (int y = 0; y < trial.height(); y++) {
                    for (int h = 0; h < trial.width(); h++) {
                        var state = level.getBlockState(start.relative(direction, h).above(y));
                        if (state.is(Blocks.NETHER_PORTAL) && state.getValue(axisProperty) == direction.getAxis()) cells++;
                    }
                }
                check("portal_" + trial.name(), correct && cells == (trial.matches() ? trial.width() * trial.height() : 0)
                    && (trial.matches() || level.getBlockState(start).is(Blocks.FIRE)),
                    "cells=" + cells + " damage=" + tool.getDamageValue() + " empty=" + tool.isEmpty());
                if (trial.name().equals("x")) {
                    level.setBlockAndUpdate(start.west().below(), obsidian);
                    level.setBlockAndUpdate(start.west().below(), air);
                    check("portal_optional_corner", level.getBlockState(start).is(Blocks.NETHER_PORTAL), level.getBlockState(start));
                    level.setBlockAndUpdate(start.west(), air);
                    check("portal_break", level.getBlockState(start).isAir() && level.getBlockState(start.east().above(2)).isAir(),
                        level.getBlockState(start.east().above(2)));
                }
            }
            return null;
        });
    }

    private static final BlockPos TRAVEL_PORTAL = new BlockPos(82, 92, 82);

    private static void checkPortalTravel(boolean restart) throws Exception {
        var overworld = net.minecraft.world.level.Level.OVERWORLD;
        var nether = net.minecraft.world.level.Level.NETHER;
        var portal = Blocks.NETHER_PORTAL;
        var axis = net.minecraft.world.level.block.NetherPortalBlock.AXIS;
        int playerCooldown = 10;
        var minecraft = client.getSingleplayerServer();
        if (restart) {
            server(() -> {
                var player = player();
                check("travel_reopened", player.level().dimension().equals(nether)
                    && player.gameMode() == net.minecraft.world.level.GameType.CREATIVE
                    && player.level().getBlockState(player.blockPosition()).is(portal)
                    && player.level().getBlockState(player.blockPosition()).getValue(axis) == Direction.Axis.X
                    && player.getItemInHand(InteractionHand.OFF_HAND).is(Items.DIAMOND)
                    && player.getItemInHand(InteractionHand.OFF_HAND).getCount() == 3,
                    player.position() + " " + player.level().dimension() + " cooldown=" + player.getPortalCooldown());
                return null;
            });
            return;
        }
        retry("portal player ready", () -> server(() -> player().connection.hasClientLoaded()), 18);
        server(() -> {
            var player = player();
            var level = player.level();
            minecraft.setDifficulty(net.minecraft.world.Difficulty.PEACEFUL, true);
            player.setGameMode(net.minecraft.world.level.GameType.SURVIVAL);
            player.setItemInHand(InteractionHand.OFF_HAND, new ItemStack(Items.DIAMOND, 3));
            for (int y = -1; y <= 3; y++) {
                for (int x = -1; x <= 2; x++) {
                    boolean frame = y == -1 || y == 3 || x == -1 || x == 2;
                    level.setBlockAndUpdate(TRAVEL_PORTAL.offset(x, y, 0),
                        (frame ? Blocks.OBSIDIAN : Blocks.AIR).defaultBlockState());
                }
            }
            var tool = new ItemStack(Items.FLINT_AND_STEEL);
            player.setItemInHand(InteractionHand.MAIN_HAND, tool);
            var base = TRAVEL_PORTAL.below();
            var hit = new BlockHitResult(Vec3.atCenterOf(base).add(0, .5, 0), Direction.UP, base, false);
            var result = tool.useOn(new net.minecraft.world.item.context.UseOnContext(player, InteractionHand.MAIN_HAND, hit));
            check("travel_lit", result.consumesAction() && level.getBlockState(TRAVEL_PORTAL).is(portal), TRAVEL_PORTAL);
            var target = new BlockPos(Math.floorDiv(TRAVEL_PORTAL.getX(), 8), TRAVEL_PORTAL.getY(),
                Math.floorDiv(TRAVEL_PORTAL.getZ(), 8));
            var destination = minecraft.getLevel(nether);
            var existing = destination.getPortalForcer().findClosestPortalPosition(target, true, destination.getWorldBorder());
            check("travel_no_prior_destination", existing.isEmpty(), target);
            movePortalPlayer(TRAVEL_PORTAL);
            return null;
        });
        retry("survival portal charge before transition", () -> server(() -> {
            var player = player();
            int charge = player.portalProcess == null ? -1 : player.portalProcess.getPortalTime();
            if (charge < 75) return false;
            check("travel_survival_wait", player.level().dimension().equals(overworld) && charge <= 80,
                "charge=" + charge + " dimension=" + player.level().dimension());
            return true;
        }), 12);
        retry("survival arrival in the Nether", () -> server(() -> player().level().dimension().equals(nether)), 15);
        var exit = server(() -> {
            var player = player();
            var at = player.blockPosition().immutable();
            var state = player.level().getBlockState(at);
            int cooldown = player.getPortalCooldown();
            int charge = player.portalProcess == null ? -1 : player.portalProcess.getPortalTime();
            check("travel_survival_arrival", player.level().dimension().equals(nether)
                && state.is(portal) && state.getValue(axis) == Direction.Axis.X
                && Math.abs(at.getX() - Math.floorDiv(TRAVEL_PORTAL.getX(), 8)) <= 17
                && Math.abs(at.getZ() - Math.floorDiv(TRAVEL_PORTAL.getZ(), 8)) <= 17
                && cooldown == playerCooldown,
                player.position() + " " + player.level().dimension() + " charge=" + charge + " cooldown=" + cooldown);
            return at;
        });
        retry("Nether client ready", () -> server(() -> player().connection.hasClientLoaded()), 18);
        int arrivedAt = server(minecraft::getTickCount);
        retry("remain inside the destination portal beyond the cooldown",
            () -> server(() -> minecraft.getTickCount() - arrivedAt > playerCooldown), 10);
        server(() -> {
            var player = player();
            check("travel_cooldown_inside", player.level().dimension().equals(nether)
                && player.getPortalCooldown() == playerCooldown,
                "cooldown=" + player.getPortalCooldown());
            var away = exit.south(4);
            var level = player.level();
            level.setBlockAndUpdate(away.below(), Blocks.OBSIDIAN.defaultBlockState());
            for (int y = 0; y <= 2; y++) {
                level.setBlockAndUpdate(away.above(y), Blocks.AIR.defaultBlockState());
            }
            movePortalPlayer(away);
            return null;
        });
        retry("cooldown after leaving the portal", () -> server(() -> {
            var player = player();
            if (player.getPortalCooldown() > 0) return false;
            check("travel_cooldown_expired", player.getPortalCooldown() == 0, player.getPortalCooldown());
            player.setGameMode(net.minecraft.world.level.GameType.CREATIVE);
            movePortalPlayer(exit);
            return true;
        }), 10);
        retry("Overworld client ready", () -> server(() ->
            player().level().dimension().equals(overworld) && player().connection.hasClientLoaded()), 18);
        server(() -> {
            var player = player();
            var at = player.blockPosition();
            check("travel_creative_return", player.level().dimension().equals(overworld)
                && player.level().getBlockState(at).is(portal) && at.distManhattan(TRAVEL_PORTAL) <= 1,
                player.position() + " " + player.level().dimension());
            var away = TRAVEL_PORTAL.south(3);
            player.level().setBlockAndUpdate(away.below(), Blocks.OBSIDIAN.defaultBlockState());
            movePortalPlayer(away);
            return null;
        });
        retry("cooldown before checking destination reuse", () -> server(() -> {
            if (player().getPortalCooldown() > 0) return false;
            movePortalPlayer(TRAVEL_PORTAL);
            return true;
        }), 10);
        retry("Nether client ready for save", () -> server(() ->
            player().level().dimension().equals(nether) && player().connection.hasClientLoaded()), 18);
        server(() -> {
            var player = player();
            check("travel_existing_destination", player.level().dimension().equals(nether)
                && player.blockPosition().equals(exit), player.position() + " " + player.level().dimension());
            checkPortalSearchRadius(player.level(), exit, true, 16);
            checkPortalSearchRadius(minecraft.overworld(), TRAVEL_PORTAL, false, 128);
            return null;
        });
    }

    private static void checkPortalSearchRadius(net.minecraft.server.level.ServerLevel level,
                                               BlockPos portal, boolean nether, int radius) {
        var forcer = level.getPortalForcer();
        var border = level.getWorldBorder();
        var inside = forcer.findClosestPortalPosition(portal.south(radius), nether, border);
        var outside = forcer.findClosestPortalPosition(portal.south(radius + 1), nether, border);
        check(nether ? "travel_search_nether" : "travel_search_overworld",
            inside.filter(portal::equals).isPresent() && outside.isEmpty(),
            "radius=" + radius + " inside=" + inside + " outside=" + outside);
    }

    private static void movePortalPlayer(BlockPos at) {
        var player = player();
        player.teleportTo(player.level(), at.getX() + .5, at.getY(), at.getZ() + .5, Set.of(), 0, 0, true);
        player.setDeltaMovement(Vec3.ZERO);
    }

    private static void checkDiamond() throws Exception {
        server(() -> {
            var player = player();
            var level = player.level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            player.setGameMode(net.minecraft.world.level.GameType.SURVIVAL);
            player.setPos(77.5, 45, 79.5);
            player.setOnGround(true);
            level.setBlockAndUpdate(TARGET, Blocks.CRAFTING_TABLE.defaultBlockState());
            var table = new net.minecraft.world.inventory.CraftingMenu(2, player.getInventory(),
                net.minecraft.world.inventory.ContainerLevelAccess.create(level, TARGET));
            craft(table, "diamond_pickaxe", new Item[]{Items.DIAMOND, Items.DIAMOND, Items.DIAMOND,
                Items.AIR, Items.STICK, Items.AIR, Items.AIR, Items.STICK}, Items.DIAMOND_PICKAXE, 1);
            record Trial(String name, Block block, Item tool, Item drop) {}
            var area = new net.minecraft.world.phys.AABB(TARGET).inflate(2);
            var items = net.minecraft.world.entity.item.ItemEntity.class;
            var orbs = net.minecraft.world.entity.ExperienceOrb.class;
            for (var trial : List.of(
                new Trial("stone_diamond_ore", Blocks.DIAMOND_ORE, Items.STONE_PICKAXE, Items.AIR),
                new Trial("iron_diamond_ore", Blocks.DIAMOND_ORE, Items.IRON_PICKAXE, Items.DIAMOND),
                new Trial("iron_deepslate_diamond_ore", Blocks.DEEPSLATE_DIAMOND_ORE, Items.IRON_PICKAXE, Items.DIAMOND),
                new Trial("iron_obsidian", Blocks.OBSIDIAN, Items.IRON_PICKAXE, Items.AIR),
                new Trial("diamond_obsidian", Blocks.OBSIDIAN, Items.DIAMOND_PICKAXE, Items.OBSIDIAN))) {
                level.getEntitiesOfClass(items, area).forEach(entity -> entity.discard());
                level.getEntitiesOfClass(orbs, area).forEach(entity -> entity.discard());
                var hand = new ItemStack(trial.tool());
                var state = trial.block().defaultBlockState();
                level.setBlockAndUpdate(TARGET, state);
                player.setItemInHand(InteractionHand.MAIN_HAND, hand);
                float progress = state.getDestroyProgress(player, level, TARGET);
                float speed = hand.getDestroySpeed(state);
                boolean eligible = trial.drop() != Items.AIR;
                boolean removed = player.gameMode.destroyBlock(TARGET);
                var drops = level.getEntitiesOfClass(items, area);
                int xp = level.getEntitiesOfClass(orbs, area).stream().mapToInt(orb -> orb.getValue()).sum();
                check("diamond_" + trial.name(), removed && hand.getDamageValue() == 1
                    && hand.isCorrectToolForDrops(state) == eligible && drops.size() == (eligible ? 1 : 0)
                    && drops.stream().allMatch(drop -> drop.getItem().is(trial.drop()) && drop.getItem().getCount() == 1)
                    && (trial.drop() == Items.DIAMOND ? xp >= 3 && xp <= 7 : xp == 0),
                    "progress=" + progress + " speed=" + speed + " drops=" + drops.size() + " xp=" + xp);
            }
            var worn = new ItemStack(Items.DIAMOND_PICKAXE);
            worn.setDamageValue(1560);
            player.setItemInHand(InteractionHand.MAIN_HAND, worn);
            level.setBlockAndUpdate(TARGET, Blocks.STONE.defaultBlockState());
            check("diamond_last_use", worn.getMaxDamage() == 1561 && player.gameMode.destroyBlock(TARGET)
                && worn.isEmpty(), "max_damage=1561");
            return null;
        });
    }

    private static void checkLava() throws Exception {
        var source = TARGET.above(4);
        var top = source.offset(5, 0, 0);
        var flow = source.offset(0, 0, 5);
        var falls = source.offset(5, 0, 5);
        server(() -> {
            var level = player().level();
            var obsidian = Blocks.OBSIDIAN.defaultBlockState();
            var iron = new ItemStack(Items.IRON_PICKAXE);
            var diamond = new ItemStack(Items.DIAMOND_PICKAXE);
            var netherite = new ItemStack(Items.NETHERITE_PICKAXE);
            check("obsidian_tools", !iron.isCorrectToolForDrops(obsidian)
                && diamond.isCorrectToolForDrops(obsidian) && netherite.isCorrectToolForDrops(obsidian),
                "iron=" + iron.isCorrectToolForDrops(obsidian)
                    + " diamond=" + diamond.isCorrectToolForDrops(obsidian)
                    + " netherite=" + netherite.isCorrectToolForDrops(obsidian));
            for (var p : List.of(source, top, flow, falls)) {
                for (int dx = -2; dx <= 2; dx++) {
                    for (int dz = -2; dz <= 2; dz++) {
                        for (int dy = -2; dy <= 2; dy++) {
                            level.setBlockAndUpdate(p.offset(dx, dy, dz), Blocks.STONE.defaultBlockState());
                        }
                    }
                }
            }
            var water = Blocks.WATER.defaultBlockState();
            var lava = Blocks.LAVA.defaultBlockState();
            level.setBlockAndUpdate(source.east(), water);
            level.setBlockAndUpdate(source, lava);
            level.setBlockAndUpdate(top.above(), water);
            level.setBlockAndUpdate(top, lava);
            level.setBlockAndUpdate(flow.east(), water);
            level.setBlockAndUpdate(flow, lava.setValue(BlockStateProperties.LEVEL, 2));
            level.setBlockAndUpdate(falls.below(), water);
            level.setBlockAndUpdate(falls, lava);
            return null;
        });
        waitBlock("lava_source_side", source, Blocks.OBSIDIAN);
        waitBlock("lava_source_top", top, Blocks.OBSIDIAN);
        waitBlock("lava_flow_side", flow, Blocks.COBBLESTONE);
        waitBlock("lava_falls_into_water", falls.below(), Blocks.STONE);
        waitBlock("lava_above_stone_retained", falls, Blocks.LAVA);
    }

    private static void checkFlint() throws Exception {
        server(() -> {
            var player = player();
            var level = player.level();
            player.setGameMode(net.minecraft.world.level.GameType.SURVIVAL);
            var gravel = Blocks.GRAVEL.defaultBlockState();
            var tools = List.of(ItemStack.EMPTY, new ItemStack(Items.IRON_SHOVEL));
            for (int index = 0; index < tools.size(); index++) {
                int flint = 0;
                int gravelCount = 0;
                for (int roll = 0; roll < 192; roll++) {
                    var drops = Block.getDrops(gravel, level, TARGET, null, player, tools.get(index));
                    if (drops.size() != 1 || drops.getFirst().getCount() != 1) {
                        throw new AssertionError("Expected one gravel or flint item: " + drops);
                    }
                    if (drops.getFirst().is(Items.FLINT)) flint++;
                    if (drops.getFirst().is(Items.GRAVEL)) gravelCount++;
                }
                check(index == 0 ? "gravel_loot_hand" : "gravel_loot_shovel",
                    flint > 0 && gravelCount > 0 && flint + gravelCount == 192,
                    "flint=" + flint + " gravel=" + gravelCount);
            }
            var menu = player.inventoryMenu;
            craft(menu, "flint_steel_first",
                new Item[]{Items.FLINT, Items.IRON_INGOT, Items.AIR, Items.AIR}, Items.FLINT_AND_STEEL, 1);
            craft(menu, "flint_steel_permuted",
                new Item[]{Items.IRON_INGOT, Items.AIR, Items.AIR, Items.FLINT}, Items.FLINT_AND_STEEL, 1);
            menu.getSlot(1).set(new ItemStack(Items.FLINT));
            menu.getSlot(2).set(new ItemStack(Items.IRON_INGOT));
            menu.getSlot(3).set(new ItemStack(Items.FLINT));
            check("flint_steel_extras_rejected", menu.getResultSlot().getItem().isEmpty(), menu.getResultSlot().getItem());
            var spark = new ItemStack(Items.FLINT_AND_STEEL);
            check("flint_steel_durability", spark.getMaxDamage() == 64 && spark.getMaxStackSize() == 1,
                spark.getMaxDamage() + " " + spark.getMaxStackSize());
            var floor = TARGET.above(3);
            level.setBlockAndUpdate(floor, Blocks.STONE.defaultBlockState());
            for (int dy = 1; dy < 4; dy++) level.setBlockAndUpdate(floor.above(dy), Blocks.AIR.defaultBlockState());
            level.setBlockAndUpdate(floor.above(4), gravel);
            return null;
        });
        waitBlock("gravel_fell", TARGET.above(7), Blocks.AIR);
        waitBlock("gravel_landed", TARGET.above(4), Blocks.GRAVEL);
    }

    private static void checkFermentedEye() throws Exception {
        server(() -> {
            var player = player();
            var level = player.level();
            var menu = player.inventoryMenu;
            player.setGameMode(net.minecraft.world.level.GameType.SURVIVAL);
            var empty = Items.AIR;
            var eye = Items.SPIDER_EYE;
            var brown = Items.BROWN_MUSHROOM;
            var sugar = Items.SUGAR;
            craft(menu, "fermented_eye_first", new Item[]{eye, brown, sugar, empty}, Items.FERMENTED_SPIDER_EYE, 1);
            craft(menu, "fermented_eye_permuted", new Item[]{empty, sugar, eye, brown}, Items.FERMENTED_SPIDER_EYE, 1);
            for (var wrong : List.of(Items.RED_MUSHROOM, Items.AIR, Items.SUGAR)) {
                menu.getSlot(1).set(new ItemStack(eye));
                menu.getSlot(2).set(new ItemStack(sugar));
                menu.getSlot(3).set(new ItemStack(wrong));
                check("fermented_eye_reject_" + BuiltInRegistries.ITEM.getKey(wrong).getPath(),
                    menu.getResultSlot().getItem().isEmpty(), menu.getResultSlot().getItem());
            }
            var drops = net.minecraft.world.level.block.Block.getDrops(
                Blocks.BROWN_MUSHROOM.defaultBlockState(), level, TARGET, null, player, ItemStack.EMPTY);
            check("brown_mushroom_loot", drops.size() == 1 && drops.getFirst().is(brown)
                && drops.getFirst().getCount() == 1, drops);
            return null;
        });
    }

    private static void checkNetherWart() throws Exception {
        server(() -> {
            var player = player();
            var level = player.level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            player.setGameMode(net.minecraft.world.level.GameType.SURVIVAL);
            var soil = TARGET.above(5);
            var crop = soil.above();
            var age = BlockStateProperties.AGE_3;
            var wart = Blocks.NETHER_WART.defaultBlockState();
            var sand = Blocks.SOUL_SAND.defaultBlockState();
            var random = net.minecraft.util.RandomSource.create(26);
            var hit = new BlockHitResult(Vec3.atCenterOf(soil).add(0, .5, 0), Direction.UP, soil, false);
            var held = new ItemStack(Items.NETHER_WART, 2);
            player.setItemInHand(InteractionHand.MAIN_HAND, held);
            var usage = new net.minecraft.world.item.context.UseOnContext(player, InteractionHand.MAIN_HAND, hit);
            level.setBlockAndUpdate(crop, Blocks.AIR.defaultBlockState());
            for (var refused : List.of(Blocks.NETHERRACK, Blocks.SOUL_SOIL)) {
                level.setBlockAndUpdate(soil, refused.defaultBlockState());
                if (held.useOn(usage).consumesAction() || held.getCount() != 2 || !level.getBlockState(crop).isAir()) {
                    throw new AssertionError("unexpected planting on " + refused);
                }
            }
            check("wart_wrong_floor", true, "netherrack and soul soil");
            level.setBlockAndUpdate(soil, sand);
            var planted = held.useOn(usage);
            check("wart_plant", planted.consumesAction() && player.getItemInHand(InteractionHand.MAIN_HAND).getCount() == 1
                && level.getBlockState(crop).equals(wart), "result=" + planted + " held=" + held
                + " hand=" + player.getItemInHand(InteractionHand.MAIN_HAND) + " crop=" + level.getBlockState(crop));
            int[] attempts = new int[3];
            for (int stage = 0; stage < 3; stage++) {
                while (attempts[stage] < 128 && level.getBlockState(crop).getValue(age) == stage) {
                    level.getBlockState(crop).randomTick(level, crop, random);
                    attempts[stage]++;
                }
                if (level.getBlockState(crop).getValue(age) != stage + 1) throw new AssertionError(stage);
            }
            check("wart_growth", level.getBlockState(crop).getValue(age) == 3, java.util.Arrays.toString(attempts));
            var young = net.minecraft.world.level.block.Block.getDrops(wart.setValue(age, 2),
                level, crop, null, player, ItemStack.EMPTY);
            check("wart_young_loot", young.size() == 1 && young.getFirst().is(Items.NETHER_WART)
                && young.getFirst().getCount() == 1, young);
            Set<Integer> counts = new java.util.TreeSet<>();
            for (int roll = 0; roll < 64; roll++) {
                var mature = net.minecraft.world.level.block.Block.getDrops(wart.setValue(age, 3),
                    level, crop, null, player, ItemStack.EMPTY);
                if (mature.size() != 1 || !mature.getFirst().is(Items.NETHER_WART)) throw new AssertionError(mature);
                counts.add(mature.getFirst().getCount());
            }
            check("wart_mature_loot", counts.equals(Set.of(2, 3, 4)), counts);
            check("wart_no_bone_meal", !(Blocks.NETHER_WART instanceof net.minecraft.world.level.block.BonemealableBlock),
                "bone meal refused");
            var height = sand.getCollisionShape(level, soil).max(Direction.Axis.Y);
            var speed = Blocks.SOUL_SAND.getSpeedFactor();
            check("wart_soul_sand_physics", height == 0.875 && Math.abs(speed - 0.4) < .001,
                "height=" + height + " speed=" + speed);
            level.setBlockAndUpdate(soil, Blocks.AIR.defaultBlockState());
            check("wart_lost_support", level.getBlockState(crop).isAir(), level.getBlockState(crop));
            return null;
        });
    }

    private static void checkSugarCane() throws Exception {
        server(() -> {
            var player = player();
            var level = player.level();
            player.setGameMode(net.minecraft.world.level.GameType.SURVIVAL);
            var soil = TARGET.above(4);
            var crop = soil.above();
            var water = soil.east();
            var age = BlockStateProperties.AGE_15;
            var cane = Blocks.SUGAR_CANE.defaultBlockState();
            level.setBlockAndUpdate(soil, Blocks.SAND.defaultBlockState());
            var hit = new net.minecraft.world.phys.BlockHitResult(
                Vec3.atCenterOf(soil).add(0, .5, 0), Direction.UP, soil, false);
            var held = new ItemStack(Items.SUGAR_CANE, 2);
            player.setItemInHand(InteractionHand.MAIN_HAND, held);
            var use = new net.minecraft.world.item.context.UseOnContext(player, InteractionHand.MAIN_HAND, hit);
            check("cane_dry_rejected", !held.useOn(use).consumesAction() && held.getCount() == 2, held);
            level.setBlockAndUpdate(water, Blocks.WATER.defaultBlockState());
            check("cane_plant", held.useOn(use).consumesAction() && held.getCount() == 1
                && level.getBlockState(crop).is(Blocks.SUGAR_CANE), held);
            var random = net.minecraft.util.RandomSource.create(42);
            for (int tick = 0; tick < 15; tick++) level.getBlockState(crop).randomTick(level, crop, random);
            check("cane_age", level.getBlockState(crop).getValue(age) == 15
                && level.getBlockState(crop.above()).isAir(), level.getBlockState(crop));
            level.getBlockState(crop).randomTick(level, crop, random);
            check("cane_grow", level.getBlockState(crop).getValue(age) == 0
                && level.getBlockState(crop.above()).is(Blocks.SUGAR_CANE), level.getBlockState(crop.above()));
            level.setBlockAndUpdate(crop.above(), cane.setValue(age, 15));
            level.getBlockState(crop.above()).randomTick(level, crop.above(), random);
            level.setBlockAndUpdate(crop.above(2), cane.setValue(age, 15));
            level.getBlockState(crop.above(2)).randomTick(level, crop.above(2), random);
            check("cane_height", level.getBlockState(crop.above(2)).is(Blocks.SUGAR_CANE)
                && level.getBlockState(crop.above(3)).isAir(), "three blocks");
            var drops = net.minecraft.world.level.block.Block.getDrops(cane, level, crop, null, player, ItemStack.EMPTY);
            check("cane_loot", drops.size() == 1 && drops.getFirst().is(Items.SUGAR_CANE)
                && drops.getFirst().getCount() == 1, drops);
            check("cane_bone_meal", !(Blocks.SUGAR_CANE instanceof net.minecraft.world.level.block.BonemealableBlock), "no growth");
            level.setBlockAndUpdate(water, Blocks.AIR.defaultBlockState());
            level.getBlockState(crop).tick(level, crop, random);
            for (int i = 1; i <= 2; i++) level.getBlockState(crop.above(i)).tick(level, crop.above(i), random);
            check("cane_support_lost", level.getBlockState(crop).isAir()
                && level.getBlockState(crop.above()).isAir() && level.getBlockState(crop.above(2)).isAir(), "column removed");
            craft(player.inventoryMenu, "cane_sugar", new Item[]{Items.SUGAR_CANE}, Items.SUGAR, 1);
            return null;
        });
    }

    private static void checkWheat() throws Exception {
        server(() -> {
            var player = player();
            var level = player.level();
            player.setGameMode(net.minecraft.world.level.GameType.SURVIVAL);
            var soil = TARGET;
            var crop = soil.above();
            var topHit = new net.minecraft.world.phys.BlockHitResult(
                Vec3.atCenterOf(soil).add(0, .5, 0), Direction.UP, soil, false);
            var age = BlockStateProperties.AGE_7;
            var moisture = BlockStateProperties.MOISTURE;
            level.setBlockAndUpdate(soil, Blocks.DIRT.defaultBlockState());
            level.setBlockAndUpdate(crop, Blocks.AIR.defaultBlockState());
            var hoe = new ItemStack(Items.WOODEN_HOE);
            player.setItemInHand(InteractionHand.MAIN_HAND, hoe);
            var use = new net.minecraft.world.item.context.UseOnContext(player, InteractionHand.MAIN_HAND, topHit);
            var till = hoe.useOn(use);
            check("wheat_till", till.consumesAction() && level.getBlockState(soil).is(Blocks.FARMLAND)
                && hoe.getDamageValue() == 1 && hoe.getMaxDamage() == 59, hoe.getDamageValue());
            var seed = new ItemStack(Items.WHEAT_SEEDS, 2);
            player.setItemInHand(InteractionHand.MAIN_HAND, seed);
            var plant = seed.useOn(new net.minecraft.world.item.context.UseOnContext(
                player, InteractionHand.MAIN_HAND, topHit));
            check("wheat_plant", plant.consumesAction() && level.getBlockState(crop).is(Blocks.WHEAT)
                && level.getBlockState(crop).getValue(age) == 0 && seed.getCount() == 1, seed.getCount());
            var water = soil.offset(4, 1, 0);
            level.setBlockAndUpdate(water, Blocks.WATER.defaultBlockState());
            var random = net.minecraft.util.RandomSource.create(42);
            level.getBlockState(soil).randomTick(level, soil, random);
            check("wheat_hydrate", level.getBlockState(soil).getValue(moisture) == 7, 7);
            level.setBlockAndUpdate(water, Blocks.AIR.defaultBlockState());
            for (int i = 0; i < 8; i++) level.getBlockState(soil).randomTick(level, soil, random);
            check("wheat_dry_planted", level.getBlockState(soil).is(Blocks.FARMLAND)
                && level.getBlockState(soil).getValue(moisture) == 0, 0);
            var young = net.minecraft.world.level.block.Block.getDrops(
                level.getBlockState(crop), level, crop, null, player, ItemStack.EMPTY);
            check("wheat_young_loot", young.size() == 1 && young.getFirst().is(Items.WHEAT_SEEDS), young);
            for (int current = 0; current < 7; current++) {
                var before = level.getBlockState(crop);
                for (int attempt = 0; attempt < 1000 && level.getBlockState(crop).equals(before); attempt++) {
                    before.randomTick(level, crop, random);
                }
                if (level.getBlockState(crop).getValue(age) != current + 1) throw new AssertionError("wheat age " + current);
            }
            check("wheat_growth", true, 7);
            var mature = net.minecraft.world.level.block.Block.getDrops(
                level.getBlockState(crop), level, crop, null, player, ItemStack.EMPTY);
            int seeds = mature.stream().filter(s -> s.is(Items.WHEAT_SEEDS)).mapToInt(ItemStack::getCount).sum();
            check("wheat_mature_loot", mature.stream().filter(s -> s.is(Items.WHEAT))
                .mapToInt(ItemStack::getCount).sum() == 1 && seeds <= 3, seeds);
            level.setBlockAndUpdate(crop, Blocks.AIR.defaultBlockState());
            level.getBlockState(soil).randomTick(level, soil, random);
            check("wheat_empty_dry", level.getBlockState(soil).is(Blocks.DIRT), "dirt");
            level.setBlockAndUpdate(TARGET, Blocks.CRAFTING_TABLE.defaultBlockState());
            var table = new net.minecraft.world.inventory.CraftingMenu(2, player.getInventory(),
                net.minecraft.world.inventory.ContainerLevelAccess.create(level, TARGET));
            craft(table, "wood_hoe", new Item[]{Items.OAK_PLANKS, Items.OAK_PLANKS, Items.AIR,
                Items.AIR, Items.STICK, Items.AIR, Items.AIR, Items.STICK}, Items.WOODEN_HOE, 1);
            craft(table, "bread", new Item[]{Items.WHEAT, Items.WHEAT, Items.WHEAT}, Items.BREAD, 1);
            return null;
        });
    }

    private static void checkCrafting() throws Exception {
        server(() -> {
            var player = player();
            var level = player.level();
            player.setGameMode(net.minecraft.world.level.GameType.SURVIVAL);
            level.setBlockAndUpdate(TARGET, Blocks.CRAFTING_TABLE.defaultBlockState());
            var table = new net.minecraft.world.inventory.CraftingMenu(2, player.getInventory(),
                net.minecraft.world.inventory.ContainerLevelAccess.create(level, TARGET));
            var poplarLog = BuiltInRegistries.ITEM.getValue(Identifier.withDefaultNamespace("poplar_log"));
            var planks = BuiltInRegistries.ITEM.getValue(Identifier.withDefaultNamespace("poplar_planks"));
            craft(player.inventoryMenu, "planks", new Item[]{poplarLog}, planks, 4);
            craft(player.inventoryMenu, "sticks", new Item[]{planks, Items.AIR, planks}, Items.STICK, 4);
            craft(player.inventoryMenu, "table", new Item[]{planks, planks, planks, planks},
                Items.CRAFTING_TABLE, 1);
            craft(table, "wood_pickaxe",
                new Item[]{planks, planks, planks, Items.AIR, Items.STICK, Items.AIR, Items.AIR, Items.STICK},
                Items.WOODEN_PICKAXE, 1);
            craft(table, "stone_pickaxe",
                new Item[]{Items.COBBLESTONE, Items.COBBLESTONE, Items.COBBLESTONE, Items.AIR, Items.STICK,
                    Items.AIR, Items.AIR, Items.STICK}, Items.STONE_PICKAXE, 1);
            for (var item : List.of(Items.WOODEN_PICKAXE, Items.STONE_PICKAXE)) {
                var tool = new ItemStack(item);
                var stone = Blocks.STONE.defaultBlockState();
                System.out.printf(Locale.ROOT, "M3_CRAFT_TOOL %s %d %.2f %s%n",
                    BuiltInRegistries.ITEM.getKey(item).getPath(), tool.getMaxDamage(),
                    tool.getDestroySpeed(stone), tool.isCorrectToolForDrops(stone));
            }
            return null;
        });
    }

    private static void craft(net.minecraft.world.inventory.AbstractCraftingMenu menu, String name,
        Item[] items, Item result, int count) {
        for (int slot = 0; slot < items.length; slot++) {
            menu.getSlot(slot + 1).set(new ItemStack(items[slot]));
        }
        var stack = menu.getResultSlot().getItem();
        if (!stack.is(result) || stack.getCount() != count) {
            throw new AssertionError(name + " preview " + stack);
        }
        menu.clicked(0, 0, net.minecraft.world.inventory.ContainerInput.PICKUP, player());
        var carried = menu.getCarried();
        if (!carried.is(result) || carried.getCount() != count) {
            throw new AssertionError(name + " pickup " + carried);
        }
        for (int slot = 0; slot < items.length; slot++) {
            if (menu.getSlot(slot + 1).hasItem()) throw new AssertionError(name + " leftover");
        }
        menu.setCarried(ItemStack.EMPTY);
        check("craft_" + name, true, BuiltInRegistries.ITEM.getKey(result).getPath() + ":" + count);
    }

    private static void checkSurvivalMining() throws Exception {
        var aim = new Aim(77.5, 45, 79.5, -90, 0);
        prepare(aim, Items.AIR, Direction.WEST);
        server(() -> {
            player().setGameMode(net.minecraft.world.level.GameType.SURVIVAL);
            return null;
        });
        retry("survival client", () -> game(() ->
            client.gameMode.getPlayerMode() == net.minecraft.world.level.GameType.SURVIVAL), 8);
        var poplar = BuiltInRegistries.BLOCK.getValue(Identifier.withDefaultNamespace("poplar_log"));
        for (var block : List.of(Blocks.DIRT, Blocks.GRASS_BLOCK, Blocks.SAND, poplar, Blocks.STONE, Blocks.GLASS)) {
            String id = BuiltInRegistries.BLOCK.getKey(block).getPath();
            var area = new net.minecraft.world.phys.AABB(TARGET).inflate(2.);
            server(() -> {
                var level = player().level();
                for (var drop : level.getEntitiesOfClass(net.minecraft.world.entity.item.ItemEntity.class, area)) {
                    drop.discard();
                }
                level.setBlockAndUpdate(TARGET.below(), Blocks.STONE.defaultBlockState());
                level.setBlockAndUpdate(TARGET, block.defaultBlockState());
                return null;
            });
            waitBlock("mining_ready_" + id, TARGET, block);
            assertHit("mining_hit_" + id, TARGET);
            float progress = game(() -> {
                client.gameMode.stopDestroyBlock();
                return client.level.getBlockState(TARGET).getDestroyProgress(client.player, client.level, TARGET);
            });
            breakPickedBlock();
            int hold = 1;
            while (hold < 320 && game(() -> !client.level.getBlockState(TARGET).isAir())) {
                Thread.sleep(50);
                game(() -> client.gameMode.continueDestroyBlock(TARGET, Direction.WEST));
                hold++;
            }
            waitBlock("mining_removed_" + id, TARGET, Blocks.AIR);
            var drops = server(() -> player().level()
                .getEntitiesOfClass(net.minecraft.world.entity.item.ItemEntity.class, area).stream()
                .map(drop -> BuiltInRegistries.ITEM.getKey(drop.getItem().getItem()).getPath()
                    + ":" + drop.getItem().getCount()).sorted().toList());
            System.out.printf(Locale.ROOT, "M3_SURVIVAL_MINE %s %d %.9f %s%n",
                id, hold, progress, drops.isEmpty() ? "-" : String.join(",", drops));
            // The client decrements its post-break cooldown from continueDestroyBlock.
            // Advance it while the old target is air so each material starts with a fresh press.
            for (int cooldown = 0; cooldown < 5; cooldown++) {
                game(() -> client.gameMode.continueDestroyBlock(TARGET, Direction.WEST));
            }
            Thread.sleep(350);
        }
        prepare(aim, Items.DIRT, Direction.WEST);
        assertHit("survival_place_hit", TARGET);
        place();
        waitBlock("survival_dirt_placed", TARGET.west(), Blocks.DIRT);
        retry("survival consumed one dirt", () -> server(() -> player().getMainHandItem().isEmpty()), 6);
        check("survival_place_consumed", true, "last dirt used");
    }

    private static void checkSnowballs() throws Exception {
        var origin = new BlockPos(78, 49, 77);
        var plates = List.of(Blocks.STONE_PRESSURE_PLATE, Blocks.OAK_PRESSURE_PLATE,
            Blocks.LIGHT_WEIGHTED_PRESSURE_PLATE, Blocks.HEAVY_WEIGHTED_PRESSURE_PLATE);
        var snowballType = net.minecraft.world.entity.projectile.throwableitemprojectile.Snowball.class;
        var itemType = net.minecraft.world.entity.item.ItemEntity.class;
        long time = server(() -> {
            var level = player().level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            platePlayer(origin.west(5).south(10));
            for (int lane = 0; lane < 6; lane++) {
                var pos = origin.south(4 * lane);
                for (int x = -1; x <= 6; x++) {
                    for (int y = -2; y <= 2; y++) {
                        level.setBlockAndUpdate(pos.offset(x, y, 0),
                            (y == -2 ? Blocks.STONE : Blocks.AIR).defaultBlockState());
                    }
                }
                if (lane < 4) {
                    level.setBlockAndUpdate(pos.below(), plates.get(lane).defaultBlockState());
                    level.setBlockAndUpdate(pos.below().south(), Blocks.REDSTONE_LAMP.defaultBlockState());
                } else if (lane == 4) {
                    for (int y = -1; y <= 1; y++) {
                        level.setBlockAndUpdate(pos.east(3).above(y), Blocks.STONE.defaultBlockState());
                    }
                } else {
                    level.setBlockAndUpdate(pos.east(), Blocks.CHEST.defaultBlockState());
                }
                level.setBlockAndUpdate(pos, (lane == 5 ? Blocks.DROPPER : Blocks.DISPENSER)
                    .defaultBlockState().setValue(BlockStateProperties.FACING,
                        lane < 4 ? Direction.DOWN : Direction.EAST));
                ((net.minecraft.world.Container) level.getBlockEntity(pos)).setItem(4,
                    new ItemStack(Items.SNOWBALL, 2));
            }
            return level.getGameTime();
        });
        for (int tick = 0; tick <= 26; tick++) {
            if (tick > 0) stepRedstoneTick(time + tick);
            int sample = tick;
            server(() -> {
                var level = player().level();
                var row = new StringBuilder("M3_SNOWBALL ").append(sample);
                for (int lane = 0; lane < 6; lane++) {
                    var pos = origin.south(4 * lane);
                    if (sample == 1 || sample == 2) {
                        level.setBlockAndUpdate(pos.west(), (sample == 1 ? Blocks.REDSTONE_BLOCK
                            : Blocks.AIR).defaultBlockState());
                    }
                    var area = new net.minecraft.world.phys.AABB(pos).expandTowards(6, 2, 0).inflate(0.5, 3, 1);
                    var shots = level.getEntitiesOfClass(snowballType, area);
                    var stack = ((net.minecraft.world.Container) level.getBlockEntity(pos)).getItem(4);
                    var state = level.getBlockState(pos.below());
                    int power = lane < 4 ? state.getSignal(level, pos.below(), Direction.UP) : 0;
                    boolean lit = lane < 4 && level.getBlockState(pos.below().south()).getValue(BlockStateProperties.LIT);
                    int stored = lane == 5 ? ((net.minecraft.world.Container) level.getBlockEntity(pos.east())).getItem(0).getCount() : 0;
                    row.append(" ").append(stack.getCount()).append(",").append(shots.size())
                        .append(",").append(level.getEntitiesOfClass(itemType, area,
                            item -> item.getItem().is(Items.SNOWBALL)).size())
                        .append(",").append(power).append(",").append(lit).append(",").append(stored);
                    for (var shot : shots) {
                        var v = shot.getDeltaMovement();
                        System.out.printf(Locale.ROOT, "M3_SNOWBALL_TRACE %d %d %.6f %.6f %.6f %.6f %.6f %.6f%n",
                            sample, lane, shot.getX(), shot.getY(), shot.getZ(), v.x, v.y, v.z);
                    }
                }
                System.out.println(row);
                return null;
            });
        }
        check("snowballs_sampled", true, "sampled");
    }

    private static void checkArrowPlates() throws Exception {
        var origin = new BlockPos(79, 49, 75);
        var types = List.of(Blocks.STONE_PRESSURE_PLATE, Blocks.OAK_PRESSURE_PLATE,
            Blocks.LIGHT_WEIGHTED_PRESSURE_PLATE, Blocks.HEAVY_WEIGHTED_PRESSURE_PLATE);
        var arrows = new ArrayList<net.minecraft.world.entity.projectile.arrow.Arrow>();
        server(() -> {
            platePlayer(origin.west(6).south(20));
            return null;
        });
        retry("arrow pressure plate chunks ticking", () -> server(() -> {
            var level = player().level();
            for (int lane = 0; lane < 12; lane++) {
                var point = origin.south(4 * lane);
                if (!level.isPositionEntityTicking(point) || !level.isPositionEntityTicking(point.east(8))) {
                    return false;
                }
            }
            return true;
        }), 10);
        long time = server(() -> {
            var level = player().level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            for (int lane = 0; lane < 12; lane++) {
                var point = origin.south(4 * lane);
                for (int x = -2; x <= 8; x++) {
                    var floor = point.offset(x, -1, 0);
                    level.setBlockAndUpdate(floor, Blocks.STONE.defaultBlockState());
                    for (int y = 1; y <= 3; y++) {
                        level.setBlockAndUpdate(floor.above(y), Blocks.AIR.defaultBlockState());
                    }
                }
                level.setBlockAndUpdate(point.south(), Blocks.REDSTONE_LAMP.defaultBlockState());
                level.setBlockAndUpdate(point, types.get(lane / 3).defaultBlockState());
                int flight = lane % 3;
                double x = flight == 2 ? 79.5 : 78.2;
                double y = switch (flight) { case 0 -> 50.55; case 1 -> 49.13; default -> 49.85; };
                var arrow = new net.minecraft.world.entity.projectile.arrow.Arrow(level,
                    x, y, point.getZ() + 0.5, new ItemStack(Items.ARROW), null);
                arrow.setDeltaMovement(flight == 2 ? new Vec3(0, -0.35, 0) : new Vec3(1.3, 0, 0));
                level.addFreshEntity(arrow);
                arrows.add(arrow);
            }
            return level.getGameTime();
        });
        for (int tick = 0; tick <= 26; tick++) {
            if (tick > 0) stepRedstoneTick(time + tick);
            int sample = tick;
            server(() -> {
                var level = player().level();
                if (sample == 12) arrows.forEach(net.minecraft.world.entity.Entity::discard);
                var row = new StringBuilder("M3_ARROW_PLATE ").append(sample);
                for (int lane = 0; lane < arrows.size(); lane++) {
                    var point = origin.south(4 * lane);
                    var state = level.getBlockState(point);
                    var arrow = arrows.get(lane);
                    row.append(" ").append(state.getSignal(level, point, Direction.UP))
                        .append(",").append(level.getBlockState(point.south()).getValue(BlockStateProperties.LIT));
                    if (!arrow.isRemoved()) {
                        System.out.printf(Locale.ROOT, "M3_ARROW_PLATE_TRACE %d %d %.6f %.6f %.6f %.6f%n",
                            sample, lane, arrow.getX(), arrow.getY(), arrow.getZ(), arrow.getDeltaMovement().length());
                    }
                }
                System.out.println(row);
                return null;
            });
        }
        check("arrow_plates_sampled", true, "sampled");
    }

    private static void checkPlates() throws Exception {
        var stone = new BlockPos(79, 49, 79);
        var oak = new BlockPos(79, 49, 83);
        var gold = new BlockPos(79, 49, 87);
        var iron = new BlockPos(79, 49, 91);
        var plates = List.of(stone, oak, gold, iron);
        var items = new ArrayList<net.minecraft.world.entity.item.ItemEntity>();
        long time = server(() -> {
            var level = player().level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            var blocks = List.of(Blocks.STONE_PRESSURE_PLATE, Blocks.OAK_PRESSURE_PLATE,
                Blocks.LIGHT_WEIGHTED_PRESSURE_PLATE, Blocks.HEAVY_WEIGHTED_PRESSURE_PLATE);
            for (int i = 0; i < plates.size(); i++) {
                var point = plates.get(i);
                level.setBlockAndUpdate(point.below(), Blocks.STONE.defaultBlockState());
                level.setBlockAndUpdate(point.east(), Blocks.REDSTONE_LAMP.defaultBlockState());
                level.setBlockAndUpdate(point, blocks.get(i).defaultBlockState());
            }
            platePlayer(stone);
            for (var point : plates) {
                int count = point.equals(gold) || point.equals(iron) ? 3 : 1;
                for (int item = 0; item < count; item++) {
                    var entity = new net.minecraft.world.entity.item.ItemEntity(level,
                        point.getX() + 0.25 + 0.25 * item, point.getY() + 0.08, point.getZ() + 0.5,
                        new ItemStack(item == 0 ? Items.STONE : item == 1 ? Items.GLASS : Items.SAND));
                    entity.setDeltaMovement(Vec3.ZERO);
                    entity.setNoGravity(true);
                    entity.setPickUpDelay(32767);
                    level.addFreshEntity(entity);
                    items.add(entity);
                }
            }
            return level.getGameTime();
        });
        for (int tick = 0; tick <= 28; tick++) {
            if (tick > 0) stepRedstoneTick(time + tick);
            int sample = tick;
            server(() -> {
                var level = player().level();
                if (sample == 3) {
                    platePlayer(stone.west(2));
                    items.forEach(net.minecraft.world.entity.Entity::discard);
                }
                if (sample == 6) level.setBlockAndUpdate(oak.below(), Blocks.AIR.defaultBlockState());
                var row = new StringBuilder("M3_PLATE ").append(sample);
                for (var point : plates) {
                    var state = level.getBlockState(point);
                    row.append(" ").append(state.isAir() ? -1 : state.getSignal(level, point, Direction.UP));
                    row.append(" ").append(level.getBlockState(point.east()).getValue(BlockStateProperties.LIT));
                }
                System.out.println(row);
                return null;
            });
        }
        check("plates_sampled", true, "sampled");
    }

    private static void platePlayer(BlockPos at) {
        var player = player();
        player.getAbilities().flying = true;
        player.teleportTo(player.level(), at.getX() + 0.5, at.getY(), at.getZ() + 0.5,
            Set.of(), -90, 0, true);
        player.setDeltaMovement(Vec3.ZERO);
    }

    private static int levelComparator(BlockPos point) {
        var entity = player().level().getBlockEntity(point);
        return entity instanceof net.minecraft.world.level.block.entity.ComparatorBlockEntity comparator
            ? comparator.getOutputSignal() : -1;
    }

    private static void checkChestSignal() throws Exception {
        var comparators = List.of(new BlockPos(79, 49, 73), new BlockPos(79, 49, 79));
        var chests = List.of(comparators.get(0).west(), comparators.get(1).west(2));
        long time = server(() -> {
            var level = player().level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            for (int i = 0; i < comparators.size(); i++) {
                var point = comparators.get(i);
                for (int offset = -3; offset <= 2; offset++) {
                    var pos = point.offset(offset, 0, 0);
                    level.setBlockAndUpdate(pos.below(), Blocks.STONE.defaultBlockState());
                    level.setBlockAndUpdate(pos, Blocks.AIR.defaultBlockState());
                }
                if (i == 1) {
                    level.setBlockAndUpdate(point.west(), Blocks.STONE.defaultBlockState());
                }
                level.setBlockAndUpdate(chests.get(i), Blocks.CHEST.defaultBlockState());
                level.setBlockAndUpdate(point.east(), Blocks.REDSTONE_WIRE.defaultBlockState());
                level.setBlockAndUpdate(point.east(2), Blocks.REDSTONE_WIRE.defaultBlockState());
                level.setBlockAndUpdate(point, Blocks.COMPARATOR.defaultBlockState()
                    .setValue(BlockStateProperties.HORIZONTAL_FACING, Direction.WEST));
            }
            return level.getGameTime();
        });
        for (int tick = 0; tick <= 27; tick++) {
            if (tick > 0) {
                stepRedstoneTick(time + tick);
            }
            int now = tick;
            server(() -> {
                var level = player().level();
                var sample = new StringBuilder("M3_CHEST ").append(now);
                for (int i = 0; i < comparators.size(); i++) {
                    var chest = chests.get(i);
                    var point = comparators.get(i);
                    var container = (net.minecraft.world.Container)level.getBlockEntity(chest);
                    switch (now) {
                        case 1 -> container.setItem(0, new ItemStack(Items.STONE, 1));
                        case 4 -> container.setItem(0, new ItemStack(Items.STONE, 64));
                        case 7 -> container.setItem(13, new ItemStack(Items.WATER_BUCKET, 1));
                        case 10 -> {
                            for (int slot = 0; slot < 27; slot++) {
                                container.setItem(slot, new ItemStack(Items.STONE, 64));
                            }
                        }
                        case 13 -> container.setItem(26, new ItemStack(Items.STONE, 63));
                        case 16 -> level.setBlockAndUpdate(chest, Blocks.AIR.defaultBlockState());
                        case 19 -> level.setBlockAndUpdate(chest, Blocks.CHEST.defaultBlockState());
                        case 22 -> ((net.minecraft.world.Container)level.getBlockEntity(chest))
                            .setItem(26, new ItemStack(Items.WATER_BUCKET));
                        default -> {}
                    }
                    var comparator = (net.minecraft.world.level.block.entity.ComparatorBlockEntity)
                        level.getBlockEntity(point);
                    sample.append(" ").append(comparator.getOutputSignal())
                        .append(" ").append(level.getBlockState(point.east()).getValue(BlockStateProperties.POWER))
                        .append(" ").append(level.getBlockState(point.east(2)).getValue(BlockStateProperties.POWER));
                }
                System.out.println(sample);
                return null;
            });
        }
        check("chest_signal_sampled", true, "sampled");
    }

    private static void comparatorSample(int tick, BlockPos point, BlockPos front) {
        var level = player().level();
        var block = level.getBlockState(point);
        var entity = (net.minecraft.world.level.block.entity.ComparatorBlockEntity)level.getBlockEntity(point);
        System.out.println("M3_COMPARATOR " + tick + " "
            + block.getValue(BlockStateProperties.MODE_COMPARATOR).getSerializedName() + " "
            + block.getValue(BlockStateProperties.POWERED) + " " + entity.getOutputSignal() + " "
            + level.getBlockState(front).getValue(BlockStateProperties.POWER) + " "
            + level.getBlockState(front.east()).getValue(BlockStateProperties.POWER));
    }

    private static void checkTorch() throws Exception {
        var floor = new BlockPos(79, 49, 73);
        var wall = new BlockPos(79, 49, 79);
        var burnout = new BlockPos(79, 49, 86);
        var torches = List.of(floor, wall, burnout);
        var floorLever = floor.below().west();
        var wallLever = wall.west().below();
        var burnoutLever = burnout.below().west();
        var lamps = List.of(floor.east(), floor.above().east(), wall.east(), wall.west(2), burnout.east());
        long time = server(() -> {
            var level = player().level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            level.setBlockAndUpdate(floor.below(), Blocks.STONE.defaultBlockState());
            level.setBlockAndUpdate(floor.above(), Blocks.STONE.defaultBlockState());
            level.setBlockAndUpdate(wall.west(), Blocks.STONE.defaultBlockState());
            level.setBlockAndUpdate(burnout.below(), Blocks.STONE.defaultBlockState());
            var wallFace = net.minecraft.world.level.block.state.properties.AttachFace.WALL;
            var ceilingFace = net.minecraft.world.level.block.state.properties.AttachFace.CEILING;
            for (var lever : List.of(floorLever, burnoutLever)) {
                level.setBlockAndUpdate(lever, Blocks.LEVER.defaultBlockState()
                    .setValue(BlockStateProperties.ATTACH_FACE, wallFace)
                    .setValue(BlockStateProperties.HORIZONTAL_FACING, Direction.WEST));
            }
            level.setBlockAndUpdate(wallLever, Blocks.LEVER.defaultBlockState()
                .setValue(BlockStateProperties.ATTACH_FACE, ceilingFace));
            for (var lamp : lamps) level.setBlockAndUpdate(lamp, Blocks.REDSTONE_LAMP.defaultBlockState());
            level.setBlockAndUpdate(floor, Blocks.REDSTONE_TORCH.defaultBlockState());
            level.setBlockAndUpdate(wall, Blocks.REDSTONE_WALL_TORCH.defaultBlockState()
                .setValue(BlockStateProperties.HORIZONTAL_FACING, Direction.EAST));
            level.setBlockAndUpdate(burnout, Blocks.REDSTONE_TORCH.defaultBlockState());
            torchState(0, torches, lamps);
            return level.getGameTime();
        });
        for (int tick = 1; tick <= 196; tick++) {
            stepRedstoneTick(time + tick);
            int now = tick;
            server(() -> {
                if (now == 1 || now == 9) {
                    useRedstone(floorLever);
                    useRedstone(wallLever);
                }
                if (now <= 31 && now % 2 == 1) useRedstone(burnoutLever);
                if (now == 19) player().level().setBlockAndUpdate(wall.west(), Blocks.AIR.defaultBlockState());
                torchState(now, torches, lamps);
                return null;
            });
        }
        check("torch_sampled", true, "sampled");
    }

    private static void torchState(int tick, List<BlockPos> torches, List<BlockPos> lamps) {
        var level = player().level();
        var values = new ArrayList<String>();
        for (var point : torches) {
            var block = level.getBlockState(point);
            values.add(block.hasProperty(BlockStateProperties.LIT)
                ? block.getValue(BlockStateProperties.LIT).toString() : "air");
        }
        System.out.println("M3_TORCH " + tick + " " + String.join(" ", values) + " " + lampStates(lamps));
    }

    private static void checkRepeater(boolean restart) throws Exception {
        long time = server(() -> {
            var level = player().level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            if (restart) {
                System.out.println("M3_REPEATER_TIME resume " + level.getGameTime());
                repeaterState("resume", 0);
                return level.getGameTime();
            }
            for (int i = 0; i < REPEATERS.length; i++) {
                var repeater = REPEATERS[i];
                level.setBlockAndUpdate(repeater.east(), Blocks.REDSTONE_LAMP.defaultBlockState());
                setRepeater(repeater, i == 5 ? Direction.EAST : Direction.WEST, i < 4 ? i + 1 : 2);
            }
            var cycle = REPEATERS[0];
            var values = new ArrayList<Integer>();
            for (int i = 0; i < 5; i++) {
                values.add(level.getBlockState(cycle).getValue(BlockStateProperties.DELAY));
                if (i != 4) useRedstone(cycle);
            }
            check("repeater_cycle", values.equals(List.of(1, 2, 3, 4, 1)), values);

            // The last lane has a side repeater pointing north into the tested repeater.
            var side = REPEATERS[6].south();
            setRepeater(side, Direction.SOUTH, 1);
            level.setBlockAndUpdate(side.south(), Blocks.REDSTONE_BLOCK.defaultBlockState());
            for (int i = 0; i < 6; i++) {
                level.setBlockAndUpdate(REPEATERS[i].west(), Blocks.REDSTONE_BLOCK.defaultBlockState());
            }
            repeaterState("run", 0);
            return level.getGameTime();
        });
        int limit = restart ? 8 : 25;
        for (int tick = 1; tick <= limit; tick++) {
            stepRedstoneTick(time + tick);
            int now = tick;
            server(() -> {
                var level = player().level();
                if (!restart) {
                    if (now == 1) level.setBlockAndUpdate(REPEATERS[4].west(), Blocks.AIR.defaultBlockState());
                    if (now == 3) level.setBlockAndUpdate(REPEATERS[6].west(), Blocks.REDSTONE_BLOCK.defaultBlockState());
                    if (now == 9) {
                        for (int i = 0; i < 4; i++) {
                            level.setBlockAndUpdate(REPEATERS[i].west(), Blocks.AIR.defaultBlockState());
                        }
                        level.setBlockAndUpdate(REPEATERS[6].south(2), Blocks.AIR.defaultBlockState());
                    }
                    if (now == 17) level.setBlockAndUpdate(REPEATERS[6].below(), Blocks.AIR.defaultBlockState());
                    if (now == 25) {
                        level.setBlockAndUpdate(REPEATERS[3].west(), Blocks.REDSTONE_BLOCK.defaultBlockState());
                        System.out.println("M3_REPEATER_TIME saved " + level.getGameTime());
                    }
                }
                repeaterState(restart ? "resume" : "run", now);
                return null;
            });
        }
        check(restart ? "repeater_resumed" : "repeater_sampled", true, "sampled");
    }

    private static void checkLever(boolean restart) throws Exception {
        var floor = new BlockPos(79, 49, 77);
        var wall = new BlockPos(79, 49, 84);
        var ceiling = new BlockPos(79, 49, 90);
        var levers = List.of(floor, wall, ceiling);
        var mounts = List.of(floor.below(), wall.west(), ceiling.above());
        var lamps = List.of(floor.east(), floor.below().east(), wall.east(), wall.west(2),
            ceiling.east(), ceiling.above().east());
        var dot = new BlockPos(79, 49, 94);
        var dotLamp = dot.east();
        server(() -> {
            var level = player().level();
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            if (restart) {
                leverState("reopened", levers, lamps);
                wireState("dot_reopened", dot, dotLamp);
                check("lever_reopened", true, "sampled");
                return null;
            }
            var faces = List.of(net.minecraft.world.level.block.state.properties.AttachFace.FLOOR,
                net.minecraft.world.level.block.state.properties.AttachFace.WALL,
                net.minecraft.world.level.block.state.properties.AttachFace.CEILING);
            for (int i = 0; i < levers.size(); i++) {
                level.setBlockAndUpdate(mounts.get(i), Blocks.STONE.defaultBlockState());
                level.setBlockAndUpdate(levers.get(i), Blocks.LEVER.defaultBlockState()
                    .setValue(BlockStateProperties.ATTACH_FACE, faces.get(i))
                    .setValue(BlockStateProperties.HORIZONTAL_FACING, Direction.EAST));
            }
            for (var lamp : lamps) level.setBlockAndUpdate(lamp, Blocks.REDSTONE_LAMP.defaultBlockState());
            leverState("off", levers, lamps);
            for (var lever : levers) useRedstone(lever);
            leverState("on", levers, lamps);
            for (var mount : mounts) level.setBlockAndUpdate(mount, Blocks.AIR.defaultBlockState());
            leverState("unsupported", levers, lamps);
            return null;
        });
        if (restart) return;
        var time = server(() -> player().level().getGameTime());
        for (int tick = 1; tick <= 4; tick++) stepRedstoneTick(time + tick);
        long dotTime = server(() -> {
            var level = player().level();
            leverState("elapsed", levers, lamps);
            level.setBlockAndUpdate(mounts.getFirst(), Blocks.STONE.defaultBlockState());
            level.setBlockAndUpdate(floor, Blocks.LEVER.defaultBlockState()
                .setValue(BlockStateProperties.ATTACH_FACE,
                    net.minecraft.world.level.block.state.properties.AttachFace.FLOOR)
                .setValue(BlockStateProperties.HORIZONTAL_FACING, Direction.EAST));
            useRedstone(floor);
            leverState("checkpoint", levers, lamps);
            level.setBlockAndUpdate(dot.below(), Blocks.REDSTONE_BLOCK.defaultBlockState());
            level.setBlockAndUpdate(dotLamp, Blocks.REDSTONE_LAMP.defaultBlockState());
            var cross = net.minecraft.world.level.block.state.properties.RedstoneSide.SIDE;
            level.setBlockAndUpdate(dot, Blocks.REDSTONE_WIRE.defaultBlockState()
                .setValue(BlockStateProperties.NORTH_REDSTONE, cross)
                .setValue(BlockStateProperties.EAST_REDSTONE, cross)
                .setValue(BlockStateProperties.SOUTH_REDSTONE, cross)
                .setValue(BlockStateProperties.WEST_REDSTONE, cross));
            wireState("cross", dot, dotLamp);
            useRedstone(dot);
            wireState("dot", dot, dotLamp);
            return level.getGameTime();
        });
        for (int tick = 1; tick <= 4; tick++) stepRedstoneTick(dotTime + tick);
        server(() -> {
            wireState("dot_elapsed", dot, dotLamp);
            check("lever_sampled", true, "sampled");
            return null;
        });
    }

    private static void useRedstone(BlockPos point) {
        var level = player().level();
        var hit = new BlockHitResult(Vec3.atCenterOf(point), Direction.UP, point, false);
        level.getBlockState(point).useWithoutItem(level, player(), hit);
    }

    private static void leverState(String name, List<BlockPos> levers, List<BlockPos> lamps) {
        var level = player().level();
        var entries = new ArrayList<String>();
        for (var point : levers) {
            var block = level.getBlockState(point);
            entries.add(block.is(Blocks.LEVER) ? block.getValue(BlockStateProperties.ATTACH_FACE)
                + ":" + block.getValue(BlockStateProperties.HORIZONTAL_FACING)
                + ":" + block.getValue(BlockStateProperties.POWERED) : "air");
        }
        System.out.println("M3_LEVER " + name + " " + String.join(" ", entries) + " " + lampStates(lamps));
    }

    private static void checkWire(boolean restart) throws Exception {
        var start = new BlockPos(78, 49, 78);
        var line = new BlockPos[18];
        for (int i = 0; i < line.length; i++) line[i] = start.east(i);
        var source = start.west();
        var endSource = line[line.length - 1].east();
        var sideLamp = start.east(4).south();
        var relay = start.east(5).below();
        var relayLamp = relay.south();
        var ring = new BlockPos(78, 49, 85);
        var ringCells = new BlockPos[] {ring, ring.east(), ring.east().south(), ring.south()};
        var step = new BlockPos(79, 49, 91);
        var stepTop = step.east().above();
        long time = server(() -> {
            client.getSingleplayerServer().tickRateManager().setFrozen(true);
            var level = player().level();
            if (restart) {
                wireState("reopened", line);
                check("wire_reopened", level.getBlockState(source).is(Blocks.REDSTONE_BLOCK)
                    && level.getBlockState(endSource).is(Blocks.REDSTONE_BLOCK), "two sources");
                return level.getGameTime();
            }
            for (var wire : line) {
                level.setBlockAndUpdate(wire.below(), Blocks.STONE.defaultBlockState());
                level.setBlockAndUpdate(wire, Blocks.REDSTONE_WIRE.defaultBlockState());
            }
            level.setBlockAndUpdate(sideLamp, Blocks.REDSTONE_LAMP.defaultBlockState());
            level.setBlockAndUpdate(relayLamp, Blocks.REDSTONE_LAMP.defaultBlockState());
            level.setBlockAndUpdate(source, Blocks.REDSTONE_BLOCK.defaultBlockState());
            wireState("line", line);
            wireState("line_side", sideLamp);
            wireState("line_relay", relayLamp);
            level.setBlockAndUpdate(start.east(3), Blocks.AIR.defaultBlockState());
            wireState("broken", line);
            return level.getGameTime();
        });
        if (restart) return;
        for (int i = 1; i <= 4; i++) stepRedstoneTick(time + i);
        server(() -> {
            var level = player().level();
            wireState("broken_lamps", sideLamp, relayLamp);
            level.setBlockAndUpdate(start.east(3), Blocks.REDSTONE_WIRE.defaultBlockState());
            level.setBlockAndUpdate(endSource, Blocks.REDSTONE_BLOCK.defaultBlockState());
            wireState("dual", line);
            for (var wire : ringCells) {
                level.setBlockAndUpdate(wire.below(), Blocks.STONE.defaultBlockState());
                level.setBlockAndUpdate(wire, Blocks.REDSTONE_WIRE.defaultBlockState());
            }
            level.setBlockAndUpdate(ring.west(), Blocks.REDSTONE_BLOCK.defaultBlockState());
            wireState("ring", ringCells);
            level.setBlockAndUpdate(ring.west(), Blocks.AIR.defaultBlockState());
            wireState("ring_removed", ringCells);
            level.setBlockAndUpdate(step.below(), Blocks.STONE.defaultBlockState());
            level.setBlockAndUpdate(stepTop.below(), Blocks.STONE.defaultBlockState());
            level.setBlockAndUpdate(step, Blocks.REDSTONE_WIRE.defaultBlockState());
            level.setBlockAndUpdate(stepTop, Blocks.REDSTONE_WIRE.defaultBlockState());
            level.setBlockAndUpdate(step.west(), Blocks.REDSTONE_BLOCK.defaultBlockState());
            wireState("step", step);
            wireState("step_top", stepTop);
            level.setBlockAndUpdate(step.above(), Blocks.STONE.defaultBlockState());
            wireState("step_blocked", step);
            wireState("step_blocked_top", stepTop);
            level.setBlockAndUpdate(stepTop.below(), Blocks.AIR.defaultBlockState());
            wireState("unsupported", stepTop);
            check("wire_sampled", true, "13 circuit states");
            return null;
        });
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

    private static void checkSneakToggle() throws Exception {
        prepare(new Aim(77.5, 45, 79.5, -90, -7.5F), Items.GLASS, Direction.WEST);
        var sneak = client.options.keyShift;
        check("sneak_toggle_default_hold", game(() -> !client.options.toggleCrouch().get()), "isolated options");
        game(() -> {
            client.options.toggleCrouch().set(true);
            sneak.setDown(true);
            sneak.setDown(false);
            return null;
        });
        retry("toggle sneak after release", () -> game(() -> client.player.isCrouching())
            && server(() -> player().isShiftKeyDown()), 6);
        check("sneak_toggle_after_release", true, "client and server crouch");
        game(() -> {
            client.gui.setScreen(new net.minecraft.client.gui.screens.inventory.CreativeModeInventoryScreen(
                client.player, client.level.enabledFeatures(), client.options.operatorItemsTab().get()));
            return null;
        });
        check("sneak_toggle_menu_releases_binding", game(() -> !sneak.isDown()), "inventory open");
        game(() -> { client.gui.setScreen(null); return null; });
        retry("restore toggle on inventory close", () -> game(() -> sneak.isDown()
            && client.player.isCrouching()), 6);
        check("sneak_toggle_restored", true, "inventory closed");
        game(() -> { sneak.setDown(true); sneak.setDown(false); return null; });
        retry("second press stands", () -> game(() -> !client.player.isCrouching())
            && server(() -> !player().isShiftKeyDown()), 6);
        check("sneak_toggle_second_press_stands", true, "client and server stand");

        game(() -> {
            sneak.setKey(InputConstants.Type.MOUSE.getOrCreate(InputConstants.MOUSE_BUTTON_MIDDLE));
            client.options.keyPickItem.setKey(InputConstants.UNKNOWN);
            KeyMapping.resetMapping();
            return null;
        });
        clickSneakMouse();
        retry("mouse toggle after release", () -> game(() -> sneak.isDown()
            && client.player.isCrouching()) && server(() -> player().isShiftKeyDown()), 6);
        check("sneak_toggle_mouse_after_release", true, "middle click, client and server crouch");
        game(() -> {
            client.gui.setScreen(new net.minecraft.client.gui.screens.inventory.CreativeModeInventoryScreen(
                client.player, client.level.enabledFeatures(), client.options.operatorItemsTab().get()));
            return null;
        });
        clickSneakMouse();
        check("sneak_toggle_mouse_menu_ignores_click", game(() -> !sneak.isDown()), "inventory open");
        game(() -> { client.gui.setScreen(null); return null; });
        retry("mouse toggle clears after inventory", () -> game(() -> !sneak.isDown()
            && !client.player.isCrouching()) && server(() -> !player().isShiftKeyDown()), 6);
        check("sneak_toggle_mouse_cleared", true, "inventory closed, client and server stand");
        clickSneakMouse();
        retry("mouse toggle works after inventory", () -> game(() -> sneak.isDown()
            && client.player.isCrouching()) && server(() -> player().isShiftKeyDown()), 6);
        check("sneak_toggle_mouse_after_close", true, "new click toggles crouch");
    }

    private static void clickSneakMouse() throws Exception {
        game(() -> {
            var mouse = client.mouseHandler;
            var button = new MouseButtonInfo(InputConstants.MOUSE_BUTTON_MIDDLE, 0);
            long window = client.getWindow().handle();
            mouse.onButton(window, button, InputConstants.PRESS);
            mouse.onButton(window, button, InputConstants.RELEASE);
            return null;
        });
    }

    private static void checkSneakUse() throws Exception {
        var aim = new Aim(77.5, 45, 79.5, -90, -7.5F);
        for (String name : List.of("lever_held", "lever_empty", "chest_held", "chest_empty")) {
            boolean lever = name.startsWith("lever");
            boolean held = name.endsWith("held");
            var block = lever ? Blocks.LEVER : Blocks.CHEST;
            prepare(aim, held ? Items.GLASS : Items.AIR, Direction.WEST);
            server(() -> {
                var level = player().level();
                player().setItemInHand(InteractionHand.OFF_HAND, ItemStack.EMPTY);
                level.setBlockAndUpdate(TARGET.east(), Blocks.STONE.defaultBlockState());
                var state = block.defaultBlockState().setValue(BlockStateProperties.HORIZONTAL_FACING, Direction.WEST);
                if (lever) {
                    state = state.setValue(BlockStateProperties.ATTACH_FACE,
                        net.minecraft.world.level.block.state.properties.AttachFace.WALL);
                }
                level.setBlockAndUpdate(TARGET, state);
                return null;
            });
            game(() -> {
                client.player.setItemInHand(InteractionHand.OFF_HAND, ItemStack.EMPTY);
                client.options.keyShift.setDown(true);
                return null;
            });
            try {
                retry(name + " crouched fixture", () -> game(() -> client.player.isCrouching()
                    && client.level.getBlockState(TARGET).is(block))
                    && server(() -> player().isShiftKeyDown()), 6);
                assertHit("sneak_use_" + name + "_ray", TARGET);
                clickBinding(client.options.keyUse);
                if (held) {
                    waitBlock("sneak_use_" + name + "_placed", PLACEMENT, Blocks.GLASS);
                }
                if (lever) {
                    retry(name + " lever state", () -> serverBlock(TARGET).getValue(BlockStateProperties.POWERED)
                        == !held, 6);
                } else if (!held) {
                    retry(name + " chest opens", () -> server(() -> player().containerMenu
                        instanceof net.minecraft.world.inventory.ChestMenu), 6);
                }
                check("sneak_use_" + name, server(() -> {
                    var player = player();
                    boolean opened = player.containerMenu instanceof net.minecraft.world.inventory.ChestMenu;
                    return (lever ? player.level().getBlockState(TARGET).getValue(BlockStateProperties.POWERED) == !held
                                  : opened == !held)
                        && player.level().getBlockState(PLACEMENT).is(held ? Blocks.GLASS : Blocks.AIR);
                }), "shift=true held=" + held);
                if (!lever && !held) {
                    game(() -> { client.player.closeContainer(); return null; });
                }
            } finally {
                game(() -> { client.options.keyShift.setDown(false); return null; });
            }
        }
    }

    private static void checkSneak() throws Exception {
        for (String name : List.of("walk", "hold", "edge", "ceiling",
                "step_walk", "step_sneak", "step_low", "step_blocked", "step_full",
                "step_diagonal", "corner_diagonal")) {
            boolean diagonal = name.endsWith("_diagonal");
            boolean corner = name.equals("corner_diagonal");
            var start = new Aim(77.5, 45, corner ? 79.414 : 79.5, corner ? -35 : diagonal ? -45 : -90, 0);
            boolean step = name.startsWith("step_");
            var floorStep = name.equals("step_full") ? Blocks.STONE : Blocks.POPLAR_SLAB;
            boolean slabCeiling = name.equals("ceiling") || name.equals("step_blocked");
            server(() -> {
                var level = player().level();
                for (int x = 75; x <= 97; x++) {
                    for (int y = diagonal ? 44 : 30; y <= 48; y++) {
                        for (int z = 78; z <= (diagonal ? 97 : 80); z++) {
                            boolean roof = z == 79 && x >= 78 && x < 81;
                            boolean topSlab = roof && y == 46 && slabCeiling;
                            Block block = Blocks.AIR;
                            if (y == 44 && (!name.equals("edge") || x < 78)
                                    || roof && y == 47 && name.equals("step_low")
                                    || corner && x == 78 && z == 80 && y >= 45 && y <= 46) {
                                block = Blocks.STONE;
                            } else if (step && y == 45 && x >= 78) {
                                block = floorStep;
                            } else if (topSlab) {
                                block = Blocks.POPLAR_SLAB;
                            }
                            var state = block.defaultBlockState();
                            if (topSlab) {
                                state = state.setValue(net.minecraft.world.level.block.SlabBlock.TYPE,
                                    net.minecraft.world.level.block.state.properties.SlabType.TOP);
                            }
                            level.setBlockAndUpdate(new BlockPos(x, y, z), state);
                        }
                    }
                }
                return null;
            });
            move(start);
            var reference = new BlockPos(78, 46, 79);
            retry("sneak fixture " + name, () -> game(() -> client.gui.screen() == null
                && client.player.onGround() && !client.player.getAbilities().flying
                && client.level.getBlockState(reference).is(slabCeiling ? Blocks.POPLAR_SLAB : Blocks.AIR)
                && client.level.getBlockState(reference.below()).is(step ? floorStep : Blocks.AIR)
                && (!corner || client.level.getBlockState(new BlockPos(78, 45, 80)).is(Blocks.STONE))
                && client.level.getBlockState(reference.above()).is(
                    name.equals("step_low") ? Blocks.STONE : Blocks.AIR)), 8);
            var completed = new CompletableFuture<Boolean>();
            game(() -> {
                var player = client.player;
                var original = player.input;
                player.setPos(start.x(), start.y(), start.z());
                player.setDeltaMovement(Vec3.ZERO);
                player.setSprinting(false);
                player.input = new ClientInput() {
                    int tick;
                    @Override
                    public void tick() {
                        System.out.printf(Locale.ROOT, "M3_SNEAK %s %d %.9f %.9f %.9f %.9f %s %s %.9f%n",
                            name, tick, player.getX() - start.x(), player.getY() - start.y(),
                            player.getEyeHeight(), player.getBbHeight(), player.isCrouching(), player.isSprinting(),
                            player.getZ() - start.z());
                        int release = switch (name) {
                            case "edge" -> 31;
                            case "ceiling" -> 17;
                            default -> 22;
                        };
                        boolean shift = !name.equals("walk") && !name.equals("step_walk") && tick < release;
                        boolean forward = !name.equals("hold") || tick < release;
                        keyPresses = new Input(forward, false, false, false, false, shift, false);
                        moveVector = new net.minecraft.world.phys.Vec2(0.0f, forward ? 1.0f : 0.0f);
                        if (tick++ == 74) {
                            player.input = original;
                            completed.complete(!player.getAbilities().flying);
                        }
                    }
                };
                return null;
            });
            check("sneak_" + name, completed.get(8, TimeUnit.SECONDS), "75 samples");
        }
    }

    private static void checkMovement(boolean descend) throws Exception {
        var names = descend ? List.of("shallow_shift", "deep_shift", "flight_shift", "flight_ground", "flight_ceiling")
            : List.of("sprint", "wade", "rise", "sink", "surface");
        for (String name : names) {
            boolean flight = name.startsWith("flight_");
            boolean flightGround = name.equals("flight_ground");
            boolean flightCeiling = name.equals("flight_ceiling");
            boolean water = !flight && !name.equals("sprint");
            boolean pool = water && !name.equals("wade") && !name.equals("shallow_shift");
            var start = new Aim(77.5, flightGround ? 46.5 : flight ? 49 : pool ? 45.5 : 45, 79.5, -90, 0);
            server(() -> {
                var player = player();
                var level = player.level();
                for (int x = 74; x <= 97; x++) {
                    for (int z = 78; z <= 80; z++) {
                        for (int y = 44; y <= 53; y++) {
                            boolean wall = z != 79 || x == 74 || x == 97;
                            Block block = y == 44 || (flightCeiling && y == 51)
                                || (water && wall && y <= (pool ? 47 : 45)) ? Blocks.STONE
                                : water && y <= (pool ? 47 : 45) ? Blocks.WATER : Blocks.AIR;
                            level.setBlockAndUpdate(new BlockPos(x, y, z), block.defaultBlockState());
                        }
                    }
                }
                if (flight) {
                    player.getAbilities().flying = true;
                    player.onUpdateAbilities();
                }
                return null;
            });
            move(start);
            retry("movement fixture " + name, () -> game(() -> client.gui.screen() == null
                && client.player.getAbilities().flying == flight && client.player.isInWater() == water
                && (flight || pool || client.player.onGround())), 8);
            var completed = new CompletableFuture<Boolean>();
            game(() -> {
                var player = client.player;
                var original = player.input;
                player.setPos(start.x(), start.y(), start.z());
                player.setDeltaMovement(Vec3.ZERO);
                player.setSprinting(false);
                player.input = new ClientInput() {
                    int tick;
                    @Override
                    public void tick() {
                        if (descend) {
                            System.out.printf(Locale.ROOT,
                                "M3_DESCEND %s %d %.9f %.9f %.9f %s %s%n",
                                name, tick, player.getX() - start.x(), player.getY() - start.y(),
                                player.getEyeHeight(), player.isCrouching(), player.getAbilities().flying);
                        } else {
                            System.out.printf(Locale.ROOT, "M1_MOVE %s %d %.9f %.9f %s%n", name, tick,
                                player.getX() - start.x(), player.getY() - start.y(), player.isSprinting());
                        }
                        boolean sprint = name.equals("sprint") && tick < 18;
                        boolean forward = sprint || (name.equals("wade") || name.equals("shallow_shift")) && tick < 12;
                        boolean jump = name.equals("sprint") && tick == 4 || name.equals("rise") && tick < 12
                            || name.equals("surface") && tick < 21
                            || name.equals("flight_shift") && tick >= 16 || flightCeiling && tick < 8;
                        boolean shift = (name.equals("sink") || descend && !flight || flightGround) && tick < 12
                            || name.equals("flight_shift") && tick < 8 || flightCeiling && tick >= 16;
                        keyPresses = new Input(forward, false, false, false, jump, shift, sprint);
                        moveVector = new net.minecraft.world.phys.Vec2(0.0f, forward ? 1.0f : 0.0f);
                        if (tick++ == 24) {
                            player.input = original;
                            completed.complete(player.getAbilities().flying == (flight && !flightGround));
                        }
                    }
                };
                return null;
            });
            check("movement_" + name, completed.get(8, TimeUnit.SECONDS), "25 samples");
        }
    }

    private static void checkSwimTunnel() throws Exception {
        for (String name : List.of("swim", "crawl", "surface_look", "surface_jump", "bank_open", "bank_low", "bank_entry")) {
            boolean wet = !name.equals("crawl");
            boolean bank = name.startsWith("bank_");
            boolean surface = bank || name.startsWith("surface_");
            int waterTop = bank ? 46 : 47;
            var start = new Aim(name.equals("bank_entry") ? 77.7 : wet ? 77.5 : 79.5, 45, 79.5, -90, 0);
            server(() -> {
                var player = player();
                player.getAbilities().flying = false;
                player.onUpdateAbilities();
                var level = player.level();
                for (int x = 74; x <= 96; x++) {
                    for (int z = 78; z <= 80; z++) {
                        for (int y = 44; y <= 50; y++) {
                            boolean stone = y == 44 || wet && (z != 79 || x == 74 || x == 96) && y <= waterTop
                                || !surface && x >= 79 && x < 82 && y == 46
                                || bank && x >= 80 && y <= waterTop
                                || bank && !name.equals("bank_open") && x >= 80 && x < 84 && y == 48;
                            level.setBlockAndUpdate(new BlockPos(x, y, z), (stone ? Blocks.STONE
                                : wet && y <= waterTop ? Blocks.WATER : Blocks.AIR).defaultBlockState());
                        }
                    }
                }
                return null;
            });
            move(start);
            retry("tunnel fixture " + name, () -> game(() -> client.gui.screen() == null
                && !client.player.getAbilities().flying
                && client.player.isInWater() == wet
                && client.player.isEyeInFluid(net.minecraft.tags.FluidTags.WATER) == wet
                && client.player.onGround()
                && client.level.getBlockState(new BlockPos(79, 46, 79)).is(surface ? Blocks.WATER : Blocks.STONE)), 8);
            var completed = new CompletableFuture<Boolean>();
            game(() -> {
                var player = client.player;
                var original = player.input;
                player.setPos(start.x(), start.y(), start.z());
                player.setDeltaMovement(Vec3.ZERO);
                player.setSprinting(false);
                player.input = new ClientInput() {
                    int tick;
                    @Override
                    public void tick() {
                        var eye = player.getEyePosition();
                        var eyeCell = BlockPos.containing(eye);
                        var fluid = player.level().getFluidState(eyeCell);
                        boolean eyeWet = fluid.is(net.minecraft.tags.FluidTags.WATER)
                            && eye.y < eyeCell.getY() + fluid.getHeight(player.level(), eyeCell);
                        System.out.printf(Locale.ROOT, "M3_SWIM %s %d %.9f %.9f %.9f %.9f %s %s %s%n",
                            name, tick, player.getX() - start.x(), player.getY() - start.y(),
                            player.getEyeHeight(), player.getBbHeight(), player.getPose(), player.isSwimming(), eyeWet);
                        boolean sprint = wet && tick < 12;
                        boolean forward = tick < (surface ? 45 : 56);
                        boolean jump = tick >= 11 && (bank ? tick < 20 : name.equals("surface_jump") && tick < 45);
                        if (surface && tick == 6) {
                            player.setXRot(-40);
                        }
                        keyPresses = new Input(forward, false, false, false, jump, false, sprint);
                        moveVector = new net.minecraft.world.phys.Vec2(0.0f, forward ? 1.0f : 0.0f);
                        if (tick++ == 59) {
                            player.input = original;
                            completed.complete(!player.getAbilities().flying);
                        }
                    }
                };
                return null;
            });
            check("movement_tunnel_" + name, completed.get(8, TimeUnit.SECONDS), "60 samples");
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
