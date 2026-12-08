use macroquad::math::IVec3;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

mod arrow;
mod blaze;
mod brewing;
mod button;
mod chest;
mod comparator;
mod composter;
mod cow;
mod drops;
mod ejector;
mod experience;
mod farming;
mod furnace;
mod hopper;
mod leaves;
mod lever;
mod light;
mod observer;
mod piston;
mod plate;
mod portal;
mod redstone;
mod repeater;
mod snowball;
mod spider;
mod stream;
mod terrain;
mod torch;
mod trees;
mod updates;

pub use arrow::{Arrow, MAX_ARROWS};
pub use blaze::{Blaze, BlazeFireball, MAX_BLAZES, MAX_BLAZE_FIREBALLS};
pub use brewing::{BREW_FUEL_USES, BREW_SLOTS, BREW_TICKS, BrewingStand, brewing_boxes};
pub use button::{ButtonState, ButtonTick};
pub use chest::{CHEST_SLOTS, ChestContents, ChestSide, ItemStack, chest_box};
pub use comparator::{ComparatorOutput, ComparatorState, cauldron_boxes};
pub use composter::{CompostTick, composter_boxes};
pub use cow::{Cow, MAX_COWS};
pub use spider::{Spider, MAX_SPIDERS};
pub use drops::DroppedItem;
pub use ejector::{EJECTOR_DELAY, EJECTOR_SLOTS, EjectorContents, EjectorState, EjectorTick};
pub use experience::ExperienceOrb;
pub use furnace::{
    FURNACE_COOK_TIME, FURNACE_FUEL, FURNACE_INPUT, FURNACE_OUTPUT, FURNACE_SLOTS, FurnaceContents,
    FurnaceKind,
};
pub use hopper::{HOPPER_SLOTS, HopperContents, hopper_boxes, hopper_parts, hopper_point};
pub use leaves::LeafWork;
pub use lever::{LeverFace, LeverState};
pub use observer::{OBSERVER_DELAY, ObserverState, ObserverTick};
use piston::Pistons;
pub use piston::{PistonMotion, PistonState, valid_piston_save};
pub use plate::{PlateState, PlateTick};
pub use portal::valid_portal_save;
use redstone::Redstone;
pub use redstone::{LampTick, WireSide};
pub use repeater::{RepeaterState, RepeaterTick};
pub use snowball::{MAX_SNOWBALLS, Snowball};
pub use stream::{ChunkStream, StreamUpdate};
use terrain::Terrain;
pub use torch::{TorchState, TorchWork};
use updates::BlockUpdates;
pub use updates::{FallingSand, WaterWork};

pub const EDGE: i32 = 160;
pub const HEIGHT: i32 = 56;
pub const OVERWORLD_MIN_Y: i32 = -64;
pub const OVERWORLD_MAX_Y: i32 = 320;
pub const CHUNK: i32 = 16;
pub const SEA: i32 = 15;
pub const MID: i32 = EDGE / 2;
pub const COLUMNS: i32 = (EDGE + CHUNK - 1) / CHUNK;
// The current player and renderer use f32 block coordinates.
pub const HORIZONTAL_LIMIT: i32 = 262_144;
pub const GENERATOR_VERSION: u32 = 1;
pub const FARM_GENERATOR_VERSION: u32 = 2;
pub const OAK_GENERATOR_VERSION: u32 = 3;
pub const IRON_GENERATOR_VERSION: u32 = 4;
pub const REDSTONE_ORE_GENERATOR_VERSION: u32 = 5;
pub const DEEP_GENERATOR_VERSION: u32 = 6;
pub const SUGAR_CANE_GENERATOR_VERSION: u32 = 7;
pub const MUSHROOM_GENERATOR_VERSION: u32 = 8;
pub const GRAVEL_GENERATOR_VERSION: u32 = 9;
pub const LAVA_GENERATOR_VERSION: u32 = 10;
pub const DIAMOND_GENERATOR_VERSION: u32 = 11;
pub const NETHER_GARDEN_GENERATOR_VERSION: u32 = 12;
pub const SUGAR_CANE_ITEM_TILE: usize = 225;
pub const SUGAR_CANE_BLOCK_TILE: usize = 226;
pub const BROWN_MUSHROOM_TILE: usize = 227;
pub const SPIDER_EYE_TILE: usize = 228;
pub const STRING_TILE: usize = 229;
pub const GRAVEL_TILE: usize = 230;
pub const FLINT_TILE: usize = 231;
pub const FLINT_AND_STEEL_TILE: usize = 232;
pub const LAVA_TILE: usize = 233;
pub const LAVA_BUCKET_TILE: usize = 234;
pub const OBSIDIAN_TILE: usize = 235;
pub const DIAMOND_ORE_TILE: usize = 236;
pub const DEEPSLATE_DIAMOND_ORE_TILE: usize = 237;
pub const DIAMOND_TILE: usize = 238;
pub const DIAMOND_PICKAXE_TILE: usize = 239;
pub const NETHERRACK_TILE: usize = 240;
pub const SOUL_SAND_TILE: usize = 241;
pub const NETHER_BRICKS_TILE: usize = 242;
pub const NETHER_WART_STAGE_TILE: usize = 243;
pub const MUNDANE_POTION_TILE: usize = 310;
pub const STRENGTH_POTION_TILE: usize = MUNDANE_POTION_TILE + 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Dimension {
    #[default]
    Overworld,
    Nether,
}

impl Dimension {
    pub fn other(self) -> Self {
        match self {
            Self::Overworld => Self::Nether,
            Self::Nether => Self::Overworld,
        }
    }

    pub fn vertical_range(self, generator: u32) -> std::ops::Range<i32> {
        match self {
            Self::Overworld => vertical_range(generator),
            Self::Nether => 0..256,
        }
    }
}

pub fn vertical_range(generator: u32) -> std::ops::Range<i32> {
    if generator >= DEEP_GENERATOR_VERSION {
        OVERWORLD_MIN_Y..OVERWORLD_MAX_Y
    } else {
        0..HEIGHT
    }
}
type ColumnKey = (i32, i32);
const SECTIONS: usize = ((OVERWORLD_MAX_Y - OVERWORLD_MIN_Y) / CHUNK) as usize;
const SECTION_VOLUME: usize = (CHUNK * CHUNK * CHUNK) as usize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Block {
    #[default]
    Air,
    Grass,
    Soil,
    Stone,
    Sand,
    Water,
    PoplarLog,
    PoplarLeaves,
    RedShrub,
    ShelfMushroom,
    PoplarPlanks,
    Cobble,
    Wool,
    AmberConcrete,
    Brick,
    Glass,
    Light,
    Bedrock,
    PoplarLogX,
    PoplarLogZ,
    ShelfMushroomNorth,
    ShelfMushroomEast,
    ShelfMushroomSouth,
    ShelfMushroomWest,
    Water1,
    Water2,
    Water3,
    Water4,
    Water5,
    Water6,
    Water7,
    FallingWater,
    RedstoneBlock,
    RedstoneLamp,
    LitRedstoneLamp,
    RedstoneDust,
    RedstoneDust1,
    RedstoneDust2,
    RedstoneDust3,
    RedstoneDust4,
    RedstoneDust5,
    RedstoneDust6,
    RedstoneDust7,
    RedstoneDust8,
    RedstoneDust9,
    RedstoneDust10,
    RedstoneDust11,
    RedstoneDust12,
    RedstoneDust13,
    RedstoneDust14,
    RedstoneDust15,
    RedstoneDot,
    RedstoneDot1,
    RedstoneDot2,
    RedstoneDot3,
    RedstoneDot4,
    RedstoneDot5,
    RedstoneDot6,
    RedstoneDot7,
    RedstoneDot8,
    RedstoneDot9,
    RedstoneDot10,
    RedstoneDot11,
    RedstoneDot12,
    RedstoneDot13,
    RedstoneDot14,
    RedstoneDot15,
    LeverFloorNorth,
    LeverFloorEast,
    LeverFloorSouth,
    LeverFloorWest,
    LeverWallNorth,
    LeverWallEast,
    LeverWallSouth,
    LeverWallWest,
    LeverCeilingNorth,
    LeverCeilingEast,
    LeverCeilingSouth,
    LeverCeilingWest,
    LeverFloorNorthOn,
    LeverFloorEastOn,
    LeverFloorSouthOn,
    LeverFloorWestOn,
    LeverWallNorthOn,
    LeverWallEastOn,
    LeverWallSouthOn,
    LeverWallWestOn,
    LeverCeilingNorthOn,
    LeverCeilingEastOn,
    LeverCeilingSouthOn,
    LeverCeilingWestOn,
    RepeaterNorth1,
    RepeaterNorth2,
    RepeaterNorth3,
    RepeaterNorth4,
    RepeaterEast1,
    RepeaterEast2,
    RepeaterEast3,
    RepeaterEast4,
    RepeaterSouth1,
    RepeaterSouth2,
    RepeaterSouth3,
    RepeaterSouth4,
    RepeaterWest1,
    RepeaterWest2,
    RepeaterWest3,
    RepeaterWest4,
    RepeaterNorth1On,
    RepeaterNorth2On,
    RepeaterNorth3On,
    RepeaterNorth4On,
    RepeaterEast1On,
    RepeaterEast2On,
    RepeaterEast3On,
    RepeaterEast4On,
    RepeaterSouth1On,
    RepeaterSouth2On,
    RepeaterSouth3On,
    RepeaterSouth4On,
    RepeaterWest1On,
    RepeaterWest2On,
    RepeaterWest3On,
    RepeaterWest4On,
    RedstoneTorch,
    RedstoneWallTorchNorth,
    RedstoneWallTorchEast,
    RedstoneWallTorchSouth,
    RedstoneWallTorchWest,
    RedstoneTorchOff,
    RedstoneWallTorchNorthOff,
    RedstoneWallTorchEastOff,
    RedstoneWallTorchSouthOff,
    RedstoneWallTorchWestOff,
    ComparatorNorth,
    ComparatorNorthSubtract,
    ComparatorNorthOn,
    ComparatorNorthSubtractOn,
    ComparatorEast,
    ComparatorEastSubtract,
    ComparatorEastOn,
    ComparatorEastSubtractOn,
    ComparatorSouth,
    ComparatorSouthSubtract,
    ComparatorSouthOn,
    ComparatorSouthSubtractOn,
    ComparatorWest,
    ComparatorWestSubtract,
    ComparatorWestOn,
    ComparatorWestSubtractOn,
    Cauldron,
    WaterCauldron1,
    WaterCauldron2,
    WaterCauldron3,
    Chest,
    ChestEast,
    ChestSouth,
    ChestWest,
    ChestNorthLeft,
    ChestEastLeft,
    ChestSouthLeft,
    ChestWestLeft,
    ChestNorthRight,
    ChestEastRight,
    ChestSouthRight,
    ChestWestRight,
    Hopper,
    HopperNorth,
    HopperEast,
    HopperSouth,
    HopperWest,
    StoneButtonFloorNorth,
    StoneButtonFloorEast,
    StoneButtonFloorSouth,
    StoneButtonFloorWest,
    StoneButtonWallNorth,
    StoneButtonWallEast,
    StoneButtonWallSouth,
    StoneButtonWallWest,
    StoneButtonCeilingNorth,
    StoneButtonCeilingEast,
    StoneButtonCeilingSouth,
    StoneButtonCeilingWest,
    StoneButtonFloorNorthOn,
    StoneButtonFloorEastOn,
    StoneButtonFloorSouthOn,
    StoneButtonFloorWestOn,
    StoneButtonWallNorthOn,
    StoneButtonWallEastOn,
    StoneButtonWallSouthOn,
    StoneButtonWallWestOn,
    StoneButtonCeilingNorthOn,
    StoneButtonCeilingEastOn,
    StoneButtonCeilingSouthOn,
    StoneButtonCeilingWestOn,
    OakButtonFloorNorth,
    OakButtonFloorEast,
    OakButtonFloorSouth,
    OakButtonFloorWest,
    OakButtonWallNorth,
    OakButtonWallEast,
    OakButtonWallSouth,
    OakButtonWallWest,
    OakButtonCeilingNorth,
    OakButtonCeilingEast,
    OakButtonCeilingSouth,
    OakButtonCeilingWest,
    OakButtonFloorNorthOn,
    OakButtonFloorEastOn,
    OakButtonFloorSouthOn,
    OakButtonFloorWestOn,
    OakButtonWallNorthOn,
    OakButtonWallEastOn,
    OakButtonWallSouthOn,
    OakButtonWallWestOn,
    OakButtonCeilingNorthOn,
    OakButtonCeilingEastOn,
    OakButtonCeilingSouthOn,
    OakButtonCeilingWestOn,
    StonePressurePlate,
    StonePressurePlateOn,
    OakPressurePlate,
    OakPressurePlateOn,
    LightWeightedPressurePlate,
    LightWeightedPressurePlate1,
    LightWeightedPressurePlate2,
    LightWeightedPressurePlate3,
    LightWeightedPressurePlate4,
    LightWeightedPressurePlate5,
    LightWeightedPressurePlate6,
    LightWeightedPressurePlate7,
    LightWeightedPressurePlate8,
    LightWeightedPressurePlate9,
    LightWeightedPressurePlate10,
    LightWeightedPressurePlate11,
    LightWeightedPressurePlate12,
    LightWeightedPressurePlate13,
    LightWeightedPressurePlate14,
    LightWeightedPressurePlate15,
    HeavyWeightedPressurePlate,
    HeavyWeightedPressurePlate1,
    HeavyWeightedPressurePlate2,
    HeavyWeightedPressurePlate3,
    HeavyWeightedPressurePlate4,
    HeavyWeightedPressurePlate5,
    HeavyWeightedPressurePlate6,
    HeavyWeightedPressurePlate7,
    HeavyWeightedPressurePlate8,
    HeavyWeightedPressurePlate9,
    HeavyWeightedPressurePlate10,
    HeavyWeightedPressurePlate11,
    HeavyWeightedPressurePlate12,
    HeavyWeightedPressurePlate13,
    HeavyWeightedPressurePlate14,
    HeavyWeightedPressurePlate15,
    ObserverNorth,
    ObserverEast,
    ObserverSouth,
    ObserverWest,
    ObserverUp,
    ObserverDown,
    ObserverNorthOn,
    ObserverEastOn,
    ObserverSouthOn,
    ObserverWestOn,
    ObserverUpOn,
    ObserverDownOn,
    PistonNorth,
    PistonEast,
    PistonSouth,
    PistonWest,
    PistonUp,
    PistonDown,
    StickyPistonNorth,
    StickyPistonEast,
    StickyPistonSouth,
    StickyPistonWest,
    StickyPistonUp,
    StickyPistonDown,
    PistonNorthExtended,
    PistonEastExtended,
    PistonSouthExtended,
    PistonWestExtended,
    PistonUpExtended,
    PistonDownExtended,
    StickyPistonNorthExtended,
    StickyPistonEastExtended,
    StickyPistonSouthExtended,
    StickyPistonWestExtended,
    StickyPistonUpExtended,
    StickyPistonDownExtended,
    PistonHeadNorth,
    PistonHeadEast,
    PistonHeadSouth,
    PistonHeadWest,
    PistonHeadUp,
    PistonHeadDown,
    StickyPistonHeadNorth,
    StickyPistonHeadEast,
    StickyPistonHeadSouth,
    StickyPistonHeadWest,
    StickyPistonHeadUp,
    StickyPistonHeadDown,
    MovingPiston,
    SlimeBlock,
    HoneyBlock,
    DispenserNorth,
    DispenserEast,
    DispenserSouth,
    DispenserWest,
    DispenserUp,
    DispenserDown,
    DropperNorth,
    DropperEast,
    DropperSouth,
    DropperWest,
    DropperUp,
    DropperDown,
    DispenserNorthTriggered,
    DispenserEastTriggered,
    DispenserSouthTriggered,
    DispenserWestTriggered,
    DispenserUpTriggered,
    DispenserDownTriggered,
    DropperNorthTriggered,
    DropperEastTriggered,
    DropperSouthTriggered,
    DropperWestTriggered,
    DropperUpTriggered,
    DropperDownTriggered,
    EmptyBucket,
    WaterloggedChest,
    WaterloggedChestEast,
    WaterloggedChestSouth,
    WaterloggedChestWest,
    WaterloggedChestNorthLeft,
    WaterloggedChestEastLeft,
    WaterloggedChestSouthLeft,
    WaterloggedChestWestLeft,
    WaterloggedChestNorthRight,
    WaterloggedChestEastRight,
    WaterloggedChestSouthRight,
    WaterloggedChestWestRight,
    Arrow,
    Snowball,
    CraftingTable,
    Stick,
    WoodenPickaxe,
    StonePickaxe,
    Furnace,
    FurnaceEast,
    FurnaceSouth,
    FurnaceWest,
    LitFurnaceNorth,
    LitFurnaceEast,
    LitFurnaceSouth,
    LitFurnaceWest,
    Charcoal,
    Apple,
    Bread,
    Wheat,
    ShortGrass,
    WheatSeeds,
    WoodenHoe,
    Farmland0,
    Farmland1,
    Farmland2,
    Farmland3,
    Farmland4,
    Farmland5,
    Farmland6,
    Farmland7,
    WheatCrop0,
    WheatCrop1,
    WheatCrop2,
    WheatCrop3,
    WheatCrop4,
    WheatCrop5,
    WheatCrop6,
    WheatCrop7,
    Bone,
    BoneMeal,
    PoplarSlab,
    PoplarSlabTop,
    PoplarSlabDouble,
    Composter,
    Composter1,
    Composter2,
    Composter3,
    Composter4,
    Composter5,
    Composter6,
    Composter7,
    Composter8,
    TallGrassLower,
    TallGrassUpper,
    Dandelion,
    Poppy,
    AzureBluet,
    OakLog,
    OakLogX,
    OakLogZ,
    OakLeaves,
    OakPlanks,
    OakSapling,
    OakSaplingReady,
    PlacedOakLeaves,
    PlacedPoplarLeaves,
    WaterloggedOakLeaves,
    WaterloggedPoplarLeaves,
    WaterloggedPlacedOakLeaves,
    WaterloggedPlacedPoplarLeaves,
    PoplarSapling,
    PoplarSaplingReady,
    OrangePoplarLeaves,
    PlacedOrangePoplarLeaves,
    WaterloggedOrangePoplarLeaves,
    WaterloggedPlacedOrangePoplarLeaves,
    RedPoplarLeaves,
    PlacedRedPoplarLeaves,
    WaterloggedRedPoplarLeaves,
    WaterloggedPlacedRedPoplarLeaves,
    IronOre,
    RawIron,
    IronIngot,
    Shears,
    IronPickaxe,
    RedstoneOre,
    LitRedstoneOre,
    BlastFurnace,
    BlastFurnaceEast,
    BlastFurnaceSouth,
    BlastFurnaceWest,
    LitBlastFurnaceNorth,
    LitBlastFurnaceEast,
    LitBlastFurnaceSouth,
    LitBlastFurnaceWest,
    SmoothStone,
    IronNugget,
    Deepslate,
    CobbledDeepslate,
    DeepslateIronOre,
    DeepslateRedstoneOre,
    LitDeepslateRedstoneOre,
    DeepslateX,
    DeepslateZ,
    MilkBucket,
    GlassBottle,
    SwiftnessPotion,
    SlownessPotion,
    WaterBottle,
    BrewingStand,
    AwkwardPotion,
    NetherWart,
    Sugar,
    FermentedSpiderEye,
    BlazePowder,
    BlazeRod,
    SugarCane,
    SugarCane1,
    SugarCane2,
    SugarCane3,
    SugarCane4,
    SugarCane5,
    SugarCane6,
    SugarCane7,
    SugarCane8,
    SugarCane9,
    SugarCane10,
    SugarCane11,
    SugarCane12,
    SugarCane13,
    SugarCane14,
    SugarCane15,
    BrownMushroom,
    SpiderEye,
    StringItem,
    Gravel,
    Flint,
    FlintAndSteel,
    Lava,
    Lava1,
    Lava2,
    Lava3,
    FallingLava,
    Obsidian,
    DiamondOre,
    DeepslateDiamondOre,
    Diamond,
    DiamondPickaxe,
    Fire,
    PortalX,
    PortalZ,
    Netherrack,
    SoulSand,
    NetherBricks,
    NetherWartCrop0,
    NetherWartCrop1,
    NetherWartCrop2,
    NetherWartCrop3,
    MundanePotion,
    StrengthPotion,
}

pub const PALETTE: [Block; 111] = [
    Block::Grass,
    Block::Stone,
    Block::PoplarPlanks,
    Block::PoplarLog,
    Block::PoplarLeaves,
    Block::RedShrub,
    Block::ShelfMushroom,
    Block::Glass,
    Block::Light,
    Block::Soil,
    Block::Sand,
    Block::Cobble,
    Block::Wool,
    Block::AmberConcrete,
    Block::Brick,
    Block::Water,
    Block::RedstoneBlock,
    Block::RedstoneLamp,
    Block::RedstoneDust,
    Block::LeverFloorNorth,
    Block::RepeaterNorth1,
    Block::RedstoneTorch,
    Block::ComparatorNorth,
    Block::Cauldron,
    Block::Chest,
    Block::Hopper,
    Block::StoneButtonFloorNorth,
    Block::OakButtonFloorNorth,
    Block::StonePressurePlate,
    Block::OakPressurePlate,
    Block::LightWeightedPressurePlate,
    Block::HeavyWeightedPressurePlate,
    Block::ObserverNorth,
    Block::PistonNorth,
    Block::StickyPistonNorth,
    Block::SlimeBlock,
    Block::HoneyBlock,
    Block::DispenserNorth,
    Block::DropperNorth,
    Block::EmptyBucket,
    Block::Arrow,
    Block::Snowball,
    Block::CraftingTable,
    Block::Stick,
    Block::WoodenPickaxe,
    Block::StonePickaxe,
    Block::Furnace,
    Block::BlastFurnace,
    Block::SmoothStone,
    Block::IronNugget,
    Block::Deepslate,
    Block::CobbledDeepslate,
    Block::DeepslateIronOre,
    Block::DeepslateRedstoneOre,
    Block::Charcoal,
    Block::Apple,
    Block::Bread,
    Block::Wheat,
    Block::ShortGrass,
    Block::WheatSeeds,
    Block::WoodenHoe,
    Block::PoplarSlab,
    Block::Composter,
    Block::Bone,
    Block::BoneMeal,
    Block::Dandelion,
    Block::Poppy,
    Block::AzureBluet,
    Block::OakLog,
    Block::OakLeaves,
    Block::OakPlanks,
    Block::OakSapling,
    Block::PoplarSapling,
    Block::OrangePoplarLeaves,
    Block::RedPoplarLeaves,
    Block::IronOre,
    Block::RawIron,
    Block::IronIngot,
    Block::Shears,
    Block::IronPickaxe,
    Block::RedstoneOre,
    Block::MilkBucket,
    Block::GlassBottle,
    Block::SwiftnessPotion,
    Block::SlownessPotion,
    Block::WaterBottle,
    Block::BrewingStand,
    Block::AwkwardPotion,
    Block::MundanePotion,
    Block::StrengthPotion,
    Block::NetherWart,
    Block::Sugar,
    Block::FermentedSpiderEye,
    Block::BlazePowder,
    Block::BlazeRod,
    Block::SugarCane,
    Block::BrownMushroom,
    Block::SpiderEye,
    Block::StringItem,
    Block::Gravel,
    Block::Flint,
    Block::FlintAndSteel,
    Block::Lava,
    Block::Obsidian,
    Block::Netherrack,
    Block::SoulSand,
    Block::NetherBricks,
    Block::DiamondOre,
    Block::DeepslateDiamondOre,
    Block::Diamond,
    Block::DiamondPickaxe,
];

impl Block {
    const WATER_LEVELS: [Self; 9] = [
        Self::Water,
        Self::Water1,
        Self::Water2,
        Self::Water3,
        Self::Water4,
        Self::Water5,
        Self::Water6,
        Self::Water7,
        Self::FallingWater,
    ];

    pub fn water_level(self) -> Option<u8> {
        match self {
            Self::Water => Some(0),
            Self::Water1 => Some(1),
            Self::Water2 => Some(2),
            Self::Water3 => Some(3),
            Self::Water4 => Some(4),
            Self::Water5 => Some(5),
            Self::Water6 => Some(6),
            Self::Water7 => Some(7),
            Self::FallingWater => Some(8),
            _ => None,
        }
    }

    pub fn fluid_level(self) -> Option<u8> {
        if self.is_waterlogged() {
            Some(0)
        } else {
            self.water_level()
        }
    }

    pub fn lava_level(self) -> Option<u8> {
        match self {
            Self::Lava => Some(0),
            Self::Lava1 => Some(1),
            Self::Lava2 => Some(2),
            Self::Lava3 => Some(3),
            Self::FallingLava => Some(4),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Air => "空气",
            Self::Grass => "草方块",
            Self::Soil => "泥土",
            Self::Stone => "石头",
            Self::Sand => "沙子",
            Self::Water => "水桶",
            Self::EmptyBucket => "桶",
            Self::MilkBucket => "奶桶",
            Self::GlassBottle => "玻璃瓶",
            Self::SwiftnessPotion => "迅捷药水",
            Self::SlownessPotion => "迟缓药水",
            Self::WaterBottle => "水瓶",
            Self::BrewingStand => "酿造台",
            Self::AwkwardPotion => "粗制的药水",
            Self::MundanePotion => "平凡的药水",
            Self::StrengthPotion => "力量药水",
            Self::NetherWart => "下界疣",
            Self::Sugar => "糖",
            Self::FermentedSpiderEye => "发酵蛛眼",
            Self::BlazePowder => "烈焰粉",
            Self::BlazeRod => "烈焰棒",
            Self::BrownMushroom => "棕色蘑菇",
            Self::SpiderEye => "蜘蛛眼",
            Self::StringItem => "线",
            Self::Gravel => "沙砾",
            Self::Flint => "燧石",
            Self::FlintAndSteel => "打火石",
            Self::Lava | Self::Lava1 | Self::Lava2 | Self::Lava3 | Self::FallingLava => "岩浆桶",
            Self::Obsidian => "黑曜石",
            Self::Netherrack => "下界岩",
            Self::SoulSand => "灵魂沙",
            Self::NetherBricks => "下界砖块",
            Self::NetherWartCrop0 | Self::NetherWartCrop1 | Self::NetherWartCrop2 | Self::NetherWartCrop3 => "下界疣",
            Self::DiamondOre => "钻石矿石",
            Self::DeepslateDiamondOre => "深层钻石矿石",
            Self::Diamond => "钻石",
            Self::DiamondPickaxe => "钻石镐",
            Self::Fire => "火",
            Self::PortalX | Self::PortalZ => "下界传送门",
            Self::SugarCane
            | Self::SugarCane1
            | Self::SugarCane2
            | Self::SugarCane3
            | Self::SugarCane4
            | Self::SugarCane5
            | Self::SugarCane6
            | Self::SugarCane7
            | Self::SugarCane8
            | Self::SugarCane9
            | Self::SugarCane10
            | Self::SugarCane11
            | Self::SugarCane12
            | Self::SugarCane13
            | Self::SugarCane14
            | Self::SugarCane15 => "甘蔗",
            Self::Arrow => "箭",
            Self::Snowball => "雪球",
            Self::CraftingTable => "工作台",
            Self::Stick => "木棍",
            Self::WoodenPickaxe => "木镐",
            Self::StonePickaxe => "石镐",
            Self::IronPickaxe => "铁镐",
            Self::Furnace
            | Self::FurnaceEast
            | Self::FurnaceSouth
            | Self::FurnaceWest
            | Self::LitFurnaceNorth
            | Self::LitFurnaceEast
            | Self::LitFurnaceSouth
            | Self::LitFurnaceWest => "熔炉",
            Self::BlastFurnace
            | Self::BlastFurnaceEast
            | Self::BlastFurnaceSouth
            | Self::BlastFurnaceWest
            | Self::LitBlastFurnaceNorth
            | Self::LitBlastFurnaceEast
            | Self::LitBlastFurnaceSouth
            | Self::LitBlastFurnaceWest => "高炉",
            Self::SmoothStone => "平滑石头",
            Self::Deepslate | Self::DeepslateX | Self::DeepslateZ => "深板岩",
            Self::CobbledDeepslate => "深板岩圆石",
            Self::DeepslateIronOre => "深层铁矿石",
            Self::DeepslateRedstoneOre | Self::LitDeepslateRedstoneOre => "深层红石矿石",
            Self::IronNugget => "铁粒",
            Self::Charcoal => "木炭",
            Self::Apple => "苹果",
            Self::Bread => "面包",
            Self::Wheat => "小麦",
            Self::ShortGrass => "矮草",
            Self::WheatSeeds => "小麦种子",
            Self::WoodenHoe => "木锄",
            Self::TallGrassLower | Self::TallGrassUpper => "高草丛",
            Self::Dandelion => "蒲公英",
            Self::Poppy => "虞美人",
            Self::AzureBluet => "茜草花",
            Self::OakLog | Self::OakLogX | Self::OakLogZ => "橡木原木",
            Self::OakLeaves
            | Self::PlacedOakLeaves
            | Self::WaterloggedOakLeaves
            | Self::WaterloggedPlacedOakLeaves => "橡树树叶",
            Self::OakPlanks => "橡木木板",
            Self::OakSapling | Self::OakSaplingReady => "橡树树苗",
            Self::PoplarSapling | Self::PoplarSaplingReady => "杨树树苗",
            Self::Bone => "骨头",
            Self::BoneMeal => "骨粉",
            Self::IronOre => "铁矿石",
            Self::RedstoneOre | Self::LitRedstoneOre => "红石矿石",
            Self::RawIron => "粗铁",
            Self::IronIngot => "铁锭",
            Self::Shears => "剪刀",
            Self::PoplarSlab | Self::PoplarSlabTop | Self::PoplarSlabDouble => "杨木台阶",
            Self::Composter
            | Self::Composter1
            | Self::Composter2
            | Self::Composter3
            | Self::Composter4
            | Self::Composter5
            | Self::Composter6
            | Self::Composter7
            | Self::Composter8 => "堆肥桶",
            Self::Farmland0
            | Self::Farmland1
            | Self::Farmland2
            | Self::Farmland3
            | Self::Farmland4
            | Self::Farmland5
            | Self::Farmland6
            | Self::Farmland7 => "耕地",
            Self::WheatCrop0
            | Self::WheatCrop1
            | Self::WheatCrop2
            | Self::WheatCrop3
            | Self::WheatCrop4
            | Self::WheatCrop5
            | Self::WheatCrop6
            | Self::WheatCrop7 => "小麦",
            Self::Water1
            | Self::Water2
            | Self::Water3
            | Self::Water4
            | Self::Water5
            | Self::Water6
            | Self::Water7
            | Self::FallingWater => "流水",
            Self::PoplarLog | Self::PoplarLogX | Self::PoplarLogZ => "杨木原木",
            Self::PoplarLeaves
            | Self::PlacedPoplarLeaves
            | Self::WaterloggedPoplarLeaves
            | Self::WaterloggedPlacedPoplarLeaves => "黄色杨树树叶",
            Self::OrangePoplarLeaves
            | Self::PlacedOrangePoplarLeaves
            | Self::WaterloggedOrangePoplarLeaves
            | Self::WaterloggedPlacedOrangePoplarLeaves => "橙色杨树树叶",
            Self::RedPoplarLeaves
            | Self::PlacedRedPoplarLeaves
            | Self::WaterloggedRedPoplarLeaves
            | Self::WaterloggedPlacedRedPoplarLeaves => "红色杨树树叶",
            Self::RedShrub => "红色灌木",
            Self::ShelfMushroom
            | Self::ShelfMushroomNorth
            | Self::ShelfMushroomEast
            | Self::ShelfMushroomSouth
            | Self::ShelfMushroomWest => "层架蘑菇",
            Self::PoplarPlanks => "杨木木板",
            Self::Cobble => "圆石",
            Self::Wool => "苔青羊毛",
            Self::AmberConcrete => "琥珀混凝土",
            Self::Brick => "红砖",
            Self::Glass => "玻璃",
            Self::Light => "灯砖",
            Self::Bedrock => "基岩",
            Self::RedstoneBlock => "红石块",
            Self::RedstoneLamp | Self::LitRedstoneLamp => "红石灯",
            Self::RedstoneDust
            | Self::RedstoneDust1
            | Self::RedstoneDust2
            | Self::RedstoneDust3
            | Self::RedstoneDust4
            | Self::RedstoneDust5
            | Self::RedstoneDust6
            | Self::RedstoneDust7
            | Self::RedstoneDust8
            | Self::RedstoneDust9
            | Self::RedstoneDust10
            | Self::RedstoneDust11
            | Self::RedstoneDust12
            | Self::RedstoneDust13
            | Self::RedstoneDust14
            | Self::RedstoneDust15
            | Self::RedstoneDot
            | Self::RedstoneDot1
            | Self::RedstoneDot2
            | Self::RedstoneDot3
            | Self::RedstoneDot4
            | Self::RedstoneDot5
            | Self::RedstoneDot6
            | Self::RedstoneDot7
            | Self::RedstoneDot8
            | Self::RedstoneDot9
            | Self::RedstoneDot10
            | Self::RedstoneDot11
            | Self::RedstoneDot12
            | Self::RedstoneDot13
            | Self::RedstoneDot14
            | Self::RedstoneDot15 => "红石粉",
            Self::LeverFloorNorth
            | Self::LeverFloorEast
            | Self::LeverFloorSouth
            | Self::LeverFloorWest
            | Self::LeverWallNorth
            | Self::LeverWallEast
            | Self::LeverWallSouth
            | Self::LeverWallWest
            | Self::LeverCeilingNorth
            | Self::LeverCeilingEast
            | Self::LeverCeilingSouth
            | Self::LeverCeilingWest
            | Self::LeverFloorNorthOn
            | Self::LeverFloorEastOn
            | Self::LeverFloorSouthOn
            | Self::LeverFloorWestOn
            | Self::LeverWallNorthOn
            | Self::LeverWallEastOn
            | Self::LeverWallSouthOn
            | Self::LeverWallWestOn
            | Self::LeverCeilingNorthOn
            | Self::LeverCeilingEastOn
            | Self::LeverCeilingSouthOn
            | Self::LeverCeilingWestOn => "拉杆",
            Self::RepeaterNorth1
            | Self::RepeaterNorth2
            | Self::RepeaterNorth3
            | Self::RepeaterNorth4
            | Self::RepeaterEast1
            | Self::RepeaterEast2
            | Self::RepeaterEast3
            | Self::RepeaterEast4
            | Self::RepeaterSouth1
            | Self::RepeaterSouth2
            | Self::RepeaterSouth3
            | Self::RepeaterSouth4
            | Self::RepeaterWest1
            | Self::RepeaterWest2
            | Self::RepeaterWest3
            | Self::RepeaterWest4
            | Self::RepeaterNorth1On
            | Self::RepeaterNorth2On
            | Self::RepeaterNorth3On
            | Self::RepeaterNorth4On
            | Self::RepeaterEast1On
            | Self::RepeaterEast2On
            | Self::RepeaterEast3On
            | Self::RepeaterEast4On
            | Self::RepeaterSouth1On
            | Self::RepeaterSouth2On
            | Self::RepeaterSouth3On
            | Self::RepeaterSouth4On
            | Self::RepeaterWest1On
            | Self::RepeaterWest2On
            | Self::RepeaterWest3On
            | Self::RepeaterWest4On => "红石中继器",
            Self::RedstoneTorch
            | Self::RedstoneWallTorchNorth
            | Self::RedstoneWallTorchEast
            | Self::RedstoneWallTorchSouth
            | Self::RedstoneWallTorchWest
            | Self::RedstoneTorchOff
            | Self::RedstoneWallTorchNorthOff
            | Self::RedstoneWallTorchEastOff
            | Self::RedstoneWallTorchSouthOff
            | Self::RedstoneWallTorchWestOff => "红石火把",
            Self::ComparatorNorth
            | Self::ComparatorNorthSubtract
            | Self::ComparatorNorthOn
            | Self::ComparatorNorthSubtractOn
            | Self::ComparatorEast
            | Self::ComparatorEastSubtract
            | Self::ComparatorEastOn
            | Self::ComparatorEastSubtractOn
            | Self::ComparatorSouth
            | Self::ComparatorSouthSubtract
            | Self::ComparatorSouthOn
            | Self::ComparatorSouthSubtractOn
            | Self::ComparatorWest
            | Self::ComparatorWestSubtract
            | Self::ComparatorWestOn
            | Self::ComparatorWestSubtractOn => "红石比较器",
            Self::Cauldron | Self::WaterCauldron1 | Self::WaterCauldron2 | Self::WaterCauldron3 => {
                "炼药锅"
            }
            Self::Chest
            | Self::ChestEast
            | Self::ChestSouth
            | Self::ChestWest
            | Self::ChestNorthLeft
            | Self::ChestEastLeft
            | Self::ChestSouthLeft
            | Self::ChestWestLeft
            | Self::ChestNorthRight
            | Self::ChestEastRight
            | Self::ChestSouthRight
            | Self::ChestWestRight
            | Self::WaterloggedChest
            | Self::WaterloggedChestEast
            | Self::WaterloggedChestSouth
            | Self::WaterloggedChestWest
            | Self::WaterloggedChestNorthLeft
            | Self::WaterloggedChestEastLeft
            | Self::WaterloggedChestSouthLeft
            | Self::WaterloggedChestWestLeft
            | Self::WaterloggedChestNorthRight
            | Self::WaterloggedChestEastRight
            | Self::WaterloggedChestSouthRight
            | Self::WaterloggedChestWestRight => "箱子",
            Self::Hopper
            | Self::HopperNorth
            | Self::HopperEast
            | Self::HopperSouth
            | Self::HopperWest => "漏斗",
            Self::StoneButtonFloorNorth
            | Self::StoneButtonFloorEast
            | Self::StoneButtonFloorSouth
            | Self::StoneButtonFloorWest
            | Self::StoneButtonWallNorth
            | Self::StoneButtonWallEast
            | Self::StoneButtonWallSouth
            | Self::StoneButtonWallWest
            | Self::StoneButtonCeilingNorth
            | Self::StoneButtonCeilingEast
            | Self::StoneButtonCeilingSouth
            | Self::StoneButtonCeilingWest
            | Self::StoneButtonFloorNorthOn
            | Self::StoneButtonFloorEastOn
            | Self::StoneButtonFloorSouthOn
            | Self::StoneButtonFloorWestOn
            | Self::StoneButtonWallNorthOn
            | Self::StoneButtonWallEastOn
            | Self::StoneButtonWallSouthOn
            | Self::StoneButtonWallWestOn
            | Self::StoneButtonCeilingNorthOn
            | Self::StoneButtonCeilingEastOn
            | Self::StoneButtonCeilingSouthOn
            | Self::StoneButtonCeilingWestOn => "石头按钮",
            Self::OakButtonFloorNorth
            | Self::OakButtonFloorEast
            | Self::OakButtonFloorSouth
            | Self::OakButtonFloorWest
            | Self::OakButtonWallNorth
            | Self::OakButtonWallEast
            | Self::OakButtonWallSouth
            | Self::OakButtonWallWest
            | Self::OakButtonCeilingNorth
            | Self::OakButtonCeilingEast
            | Self::OakButtonCeilingSouth
            | Self::OakButtonCeilingWest
            | Self::OakButtonFloorNorthOn
            | Self::OakButtonFloorEastOn
            | Self::OakButtonFloorSouthOn
            | Self::OakButtonFloorWestOn
            | Self::OakButtonWallNorthOn
            | Self::OakButtonWallEastOn
            | Self::OakButtonWallSouthOn
            | Self::OakButtonWallWestOn
            | Self::OakButtonCeilingNorthOn
            | Self::OakButtonCeilingEastOn
            | Self::OakButtonCeilingSouthOn
            | Self::OakButtonCeilingWestOn => "橡木按钮",
            Self::StonePressurePlate | Self::StonePressurePlateOn => "石头压力板",
            Self::OakPressurePlate | Self::OakPressurePlateOn => "橡木压力板",
            Self::LightWeightedPressurePlate
            | Self::LightWeightedPressurePlate1
            | Self::LightWeightedPressurePlate2
            | Self::LightWeightedPressurePlate3
            | Self::LightWeightedPressurePlate4
            | Self::LightWeightedPressurePlate5
            | Self::LightWeightedPressurePlate6
            | Self::LightWeightedPressurePlate7
            | Self::LightWeightedPressurePlate8
            | Self::LightWeightedPressurePlate9
            | Self::LightWeightedPressurePlate10
            | Self::LightWeightedPressurePlate11
            | Self::LightWeightedPressurePlate12
            | Self::LightWeightedPressurePlate13
            | Self::LightWeightedPressurePlate14
            | Self::LightWeightedPressurePlate15 => "轻质测重压力板",
            Self::HeavyWeightedPressurePlate
            | Self::HeavyWeightedPressurePlate1
            | Self::HeavyWeightedPressurePlate2
            | Self::HeavyWeightedPressurePlate3
            | Self::HeavyWeightedPressurePlate4
            | Self::HeavyWeightedPressurePlate5
            | Self::HeavyWeightedPressurePlate6
            | Self::HeavyWeightedPressurePlate7
            | Self::HeavyWeightedPressurePlate8
            | Self::HeavyWeightedPressurePlate9
            | Self::HeavyWeightedPressurePlate10
            | Self::HeavyWeightedPressurePlate11
            | Self::HeavyWeightedPressurePlate12
            | Self::HeavyWeightedPressurePlate13
            | Self::HeavyWeightedPressurePlate14
            | Self::HeavyWeightedPressurePlate15 => "重质测重压力板",
            Self::ObserverNorth
            | Self::ObserverEast
            | Self::ObserverSouth
            | Self::ObserverWest
            | Self::ObserverUp
            | Self::ObserverDown
            | Self::ObserverNorthOn
            | Self::ObserverEastOn
            | Self::ObserverSouthOn
            | Self::ObserverWestOn
            | Self::ObserverUpOn
            | Self::ObserverDownOn => "侦测器",
            Self::MovingPiston => "移动中的活塞",
            Self::SlimeBlock => "黏液块",
            Self::HoneyBlock => "蜂蜜块",
            Self::DispenserNorth
            | Self::DispenserEast
            | Self::DispenserSouth
            | Self::DispenserWest
            | Self::DispenserUp
            | Self::DispenserDown
            | Self::DispenserNorthTriggered
            | Self::DispenserEastTriggered
            | Self::DispenserSouthTriggered
            | Self::DispenserWestTriggered
            | Self::DispenserUpTriggered
            | Self::DispenserDownTriggered => "发射器",
            Self::DropperNorth
            | Self::DropperEast
            | Self::DropperSouth
            | Self::DropperWest
            | Self::DropperUp
            | Self::DropperDown
            | Self::DropperNorthTriggered
            | Self::DropperEastTriggered
            | Self::DropperSouthTriggered
            | Self::DropperWestTriggered
            | Self::DropperUpTriggered
            | Self::DropperDownTriggered => "投掷器",
            Self::PistonNorth
            | Self::PistonEast
            | Self::PistonSouth
            | Self::PistonWest
            | Self::PistonUp
            | Self::PistonDown
            | Self::PistonNorthExtended
            | Self::PistonEastExtended
            | Self::PistonSouthExtended
            | Self::PistonWestExtended
            | Self::PistonUpExtended
            | Self::PistonDownExtended => "活塞",
            Self::StickyPistonNorth
            | Self::StickyPistonEast
            | Self::StickyPistonSouth
            | Self::StickyPistonWest
            | Self::StickyPistonUp
            | Self::StickyPistonDown
            | Self::StickyPistonNorthExtended
            | Self::StickyPistonEastExtended
            | Self::StickyPistonSouthExtended
            | Self::StickyPistonWestExtended
            | Self::StickyPistonUpExtended
            | Self::StickyPistonDownExtended => "黏性活塞",
            Self::PistonHeadNorth
            | Self::PistonHeadEast
            | Self::PistonHeadSouth
            | Self::PistonHeadWest
            | Self::PistonHeadUp
            | Self::PistonHeadDown
            | Self::StickyPistonHeadNorth
            | Self::StickyPistonHeadEast
            | Self::StickyPistonHeadSouth
            | Self::StickyPistonHeadWest
            | Self::StickyPistonHeadUp
            | Self::StickyPistonHeadDown => "活塞头",
        }
    }

    pub fn plant(self) -> bool {
        if self.grass_plant() || self.sugar_cane_age().is_some() || self.nether_wart_age().is_some() {
            return true;
        }
        matches!(
            self,
            Self::RedShrub | Self::ShelfMushroom | Self::ShortGrass | Self::BrownMushroom
        ) || self.shelf_facing().is_some()
            || self.wheat_age().is_some()
    }

    pub fn solid(self) -> bool {
        self != Self::Air
            && !self.item_only()
            && self.water_level().is_none()
            && self.lava_level().is_none()
            && self != Self::Fire
            && self.portal_axis().is_none()
            && !self.plant()
            && self.wire_power().is_none()
            && self.lever_state().is_none()
            && self.button_state().is_none()
            && self.plate_state().is_none()
            && self.repeater_state().is_none()
            && self.torch_state().is_none()
            && self.comparator_state().is_none()
    }

    pub fn food(self) -> Option<(u8, f32)> {
        match self {
            Self::Apple => Some((4, 2.4)),
            Self::Bread => Some((5, 6.)),
            _ => None,
        }
    }

    pub fn is_potion(self) -> bool {
        matches!(self, Self::SwiftnessPotion | Self::SlownessPotion | Self::WaterBottle
            | Self::AwkwardPotion | Self::MundanePotion | Self::StrengthPotion)
    }

    pub fn is_drink(self) -> bool {
        self == Self::MilkBucket || self.is_potion()
    }

    pub fn item_only(self) -> bool {
        self.is_potion() || matches!(
            self,
            Self::EmptyBucket
                | Self::MilkBucket
                | Self::GlassBottle
                | Self::NetherWart
                | Self::Sugar
                | Self::FermentedSpiderEye
                | Self::SpiderEye
                | Self::StringItem
                | Self::Flint
                | Self::FlintAndSteel
                | Self::BlazePowder
                | Self::BlazeRod
                | Self::Arrow
                | Self::Snowball
                | Self::Stick
                | Self::WoodenPickaxe
                | Self::StonePickaxe
                | Self::IronPickaxe
                | Self::DiamondPickaxe
                | Self::Diamond
                | Self::Charcoal
                | Self::Apple
                | Self::Bread
                | Self::Wheat
                | Self::WheatSeeds
                | Self::WoodenHoe
                | Self::Bone
                | Self::BoneMeal
                | Self::RawIron
                | Self::IronIngot
                | Self::IronNugget
                | Self::Shears
        )
    }

    pub fn opaque(self) -> bool {
        self.solid()
            && !matches!(self, Self::PoplarSlab | Self::PoplarSlabTop)
            && self.compost_level().is_none()
            && self.farmland_moisture().is_none()
            && self != Self::Glass
            && self != Self::BrewingStand
            && self.leaf_item().is_none()
            && !self.piston_adhesive()
            && self.chest_facing().is_none()
            && self.cauldron_level().is_none()
            && self.hopper_output().is_none()
            && self.piston_head().is_none()
            && self != Self::MovingPiston
            && !self.piston_state().is_some_and(|state| state.extended)
    }

    fn supports_shrub(self) -> bool {
        matches!(self, Self::Grass | Self::Soil)
    }

    fn supports_shelf(self) -> bool {
        self.solid() && self.leaf_item().is_none()
    }

    pub fn log_axis(self) -> Option<usize> {
        match self {
            Self::PoplarLogX => Some(0),
            Self::PoplarLog => Some(1),
            Self::PoplarLogZ => Some(2),
            Self::OakLogX => Some(0),
            Self::OakLog => Some(1),
            Self::OakLogZ => Some(2),
            _ => None,
        }
    }

    pub fn pillar_axis(self) -> Option<usize> {
        match self {
            Self::DeepslateX => Some(0),
            Self::Deepslate => Some(1),
            Self::DeepslateZ => Some(2),
            _ => self.log_axis(),
        }
    }

    pub fn shelf_facing(self) -> Option<IVec3> {
        match self {
            Self::ShelfMushroomNorth => Some(IVec3::NEG_Z),
            Self::ShelfMushroomEast => Some(IVec3::X),
            Self::ShelfMushroomSouth => Some(IVec3::Z),
            Self::ShelfMushroomWest => Some(IVec3::NEG_X),
            _ => None,
        }
    }

    pub fn shelf_mushroom(facing: IVec3) -> Option<Self> {
        match facing {
            IVec3::NEG_Z => Some(Self::ShelfMushroomNorth),
            IVec3::X => Some(Self::ShelfMushroomEast),
            IVec3::Z => Some(Self::ShelfMushroomSouth),
            IVec3::NEG_X => Some(Self::ShelfMushroomWest),
            _ => None,
        }
    }

    pub fn item(self) -> Self {
        match self {
            Self::Lava1 | Self::Lava2 | Self::Lava3 | Self::FallingLava => Self::Lava,
            block if block.sugar_cane_age().is_some() => Self::SugarCane,
            block if block.nether_wart_age().is_some() => Self::NetherWart,
            block if let Some(item) = block.leaf_item() => item,
            Self::TallGrassLower | Self::TallGrassUpper => Self::ShortGrass,
            Self::LitRedstoneOre => Self::RedstoneOre,
            Self::LitDeepslateRedstoneOre => Self::DeepslateRedstoneOre,
            Self::DeepslateX | Self::DeepslateZ => Self::Deepslate,
            Self::PoplarSlabTop | Self::PoplarSlabDouble => Self::PoplarSlab,
            block if block.compost_level().is_some() => Self::Composter,
            block if block.wire_power().is_some() => Self::RedstoneDust,
            block if block.lever_state().is_some() => Self::LeverFloorNorth,
            block if let Some(button) = block.button_state() => button.item(),
            block if let Some(plate) = block.plate_state() => plate.item(),
            block if block.observer_state().is_some() => Self::ObserverNorth,
            block if let Some(state) = block.ejector_state() => {
                if state.dropper {
                    Self::DropperNorth
                } else {
                    Self::DispenserNorth
                }
            }
            block if block.piston_head().is_some() || block == Self::MovingPiston => Self::Air,
            block if let Some(piston) = block.piston_state() => {
                if piston.sticky {
                    Self::StickyPistonNorth
                } else {
                    Self::PistonNorth
                }
            }
            block if block.repeater_state().is_some() => Self::RepeaterNorth1,
            block if block.torch_state().is_some() => Self::RedstoneTorch,
            block if block.comparator_state().is_some() => Self::ComparatorNorth,
            block if block.cauldron_level().is_some() => Self::Cauldron,
            block if block.chest_facing().is_some() => Self::Chest,
            Self::HopperNorth | Self::HopperEast | Self::HopperSouth | Self::HopperWest => {
                Self::Hopper
            }
            Self::LitRedstoneLamp => Self::RedstoneLamp,
            block if let Some(kind) = block.furnace_kind() => kind.block(IVec3::NEG_Z, false),
            Self::PoplarLogX | Self::PoplarLogZ => Self::PoplarLog,
            Self::OakLogX | Self::OakLogZ => Self::OakLog,
            Self::OakSaplingReady => Self::OakSapling,
            Self::PoplarSaplingReady => Self::PoplarSapling,
            Self::ShelfMushroomNorth
            | Self::ShelfMushroomEast
            | Self::ShelfMushroomSouth
            | Self::ShelfMushroomWest => Self::ShelfMushroom,
            _ => self,
        }
    }

    pub fn tile(self, vertical: i32) -> usize {
        match self {
            Self::Air | Self::Grass if vertical > 0 => 0,
            Self::Grass if vertical == 0 => 1,
            Self::Grass | Self::Soil | Self::Air => 2,
            Self::Stone => 3,
            Self::Sand => 4,
            Self::Gravel => GRAVEL_TILE,
            Self::Flint => FLINT_TILE,
            Self::FlintAndSteel => FLINT_AND_STEEL_TILE,
            Self::Lava | Self::Lava1 | Self::Lava2 | Self::Lava3 | Self::FallingLava => LAVA_TILE,
            Self::Obsidian => OBSIDIAN_TILE,
            Self::Netherrack => NETHERRACK_TILE,
            Self::SoulSand => SOUL_SAND_TILE,
            Self::NetherBricks => NETHER_BRICKS_TILE,
            Self::NetherWartCrop0 => NETHER_WART_STAGE_TILE,
            Self::NetherWartCrop1 | Self::NetherWartCrop2 => NETHER_WART_STAGE_TILE + 1,
            Self::NetherWartCrop3 => NETHER_WART_STAGE_TILE + 2,
            Self::Fire | Self::PortalX | Self::PortalZ => 0,
            Self::DiamondOre => DIAMOND_ORE_TILE,
            Self::DeepslateDiamondOre => DEEPSLATE_DIAMOND_ORE_TILE,
            Self::Diamond => DIAMOND_TILE,
            Self::DiamondPickaxe => DIAMOND_PICKAXE_TILE,
            Self::Water
            | Self::Water1
            | Self::Water2
            | Self::Water3
            | Self::Water4
            | Self::Water5
            | Self::Water6
            | Self::Water7
            | Self::FallingWater => 5,
            Self::PoplarLog if vertical == 0 => 6,
            Self::PoplarLog => 7,
            Self::PoplarLogX | Self::PoplarLogZ => 6,
            Self::PoplarLeaves
            | Self::PlacedPoplarLeaves
            | Self::WaterloggedPoplarLeaves
            | Self::WaterloggedPlacedPoplarLeaves => 8,
            Self::RedShrub => 9,
            Self::ShelfMushroom
            | Self::ShelfMushroomNorth
            | Self::ShelfMushroomEast
            | Self::ShelfMushroomSouth
            | Self::ShelfMushroomWest => 10,
            Self::PoplarPlanks => 11,
            Self::Cobble => 12,
            Self::Wool => 13,
            Self::AmberConcrete => 14,
            Self::Brick => 15,
            Self::Glass => 16,
            Self::Light => 17,
            Self::Bedrock => 18,
            Self::RedstoneBlock => 20,
            Self::RedstoneLamp => 21,
            Self::LitRedstoneLamp => 22,
            Self::RedstoneDust
            | Self::RedstoneDust1
            | Self::RedstoneDust2
            | Self::RedstoneDust3
            | Self::RedstoneDust4
            | Self::RedstoneDust5
            | Self::RedstoneDust6
            | Self::RedstoneDust7
            | Self::RedstoneDust8
            | Self::RedstoneDust9
            | Self::RedstoneDust10
            | Self::RedstoneDust11
            | Self::RedstoneDust12
            | Self::RedstoneDust13
            | Self::RedstoneDust14
            | Self::RedstoneDust15
            | Self::RedstoneDot
            | Self::RedstoneDot1
            | Self::RedstoneDot2
            | Self::RedstoneDot3
            | Self::RedstoneDot4
            | Self::RedstoneDot5
            | Self::RedstoneDot6
            | Self::RedstoneDot7
            | Self::RedstoneDot8
            | Self::RedstoneDot9
            | Self::RedstoneDot10
            | Self::RedstoneDot11
            | Self::RedstoneDot12
            | Self::RedstoneDot13
            | Self::RedstoneDot14
            | Self::RedstoneDot15 => 23,
            Self::LeverFloorNorth
            | Self::LeverFloorEast
            | Self::LeverFloorSouth
            | Self::LeverFloorWest
            | Self::LeverWallNorth
            | Self::LeverWallEast
            | Self::LeverWallSouth
            | Self::LeverWallWest
            | Self::LeverCeilingNorth
            | Self::LeverCeilingEast
            | Self::LeverCeilingSouth
            | Self::LeverCeilingWest
            | Self::LeverFloorNorthOn
            | Self::LeverFloorEastOn
            | Self::LeverFloorSouthOn
            | Self::LeverFloorWestOn
            | Self::LeverWallNorthOn
            | Self::LeverWallEastOn
            | Self::LeverWallSouthOn
            | Self::LeverWallWestOn
            | Self::LeverCeilingNorthOn
            | Self::LeverCeilingEastOn
            | Self::LeverCeilingSouthOn
            | Self::LeverCeilingWestOn => 26,
            Self::RepeaterNorth1
            | Self::RepeaterNorth2
            | Self::RepeaterNorth3
            | Self::RepeaterNorth4
            | Self::RepeaterEast1
            | Self::RepeaterEast2
            | Self::RepeaterEast3
            | Self::RepeaterEast4
            | Self::RepeaterSouth1
            | Self::RepeaterSouth2
            | Self::RepeaterSouth3
            | Self::RepeaterSouth4
            | Self::RepeaterWest1
            | Self::RepeaterWest2
            | Self::RepeaterWest3
            | Self::RepeaterWest4
            | Self::RepeaterNorth1On
            | Self::RepeaterNorth2On
            | Self::RepeaterNorth3On
            | Self::RepeaterNorth4On
            | Self::RepeaterEast1On
            | Self::RepeaterEast2On
            | Self::RepeaterEast3On
            | Self::RepeaterEast4On
            | Self::RepeaterSouth1On
            | Self::RepeaterSouth2On
            | Self::RepeaterSouth3On
            | Self::RepeaterSouth4On
            | Self::RepeaterWest1On
            | Self::RepeaterWest2On
            | Self::RepeaterWest3On
            | Self::RepeaterWest4On => 27,
            Self::RedstoneTorch
            | Self::RedstoneWallTorchNorth
            | Self::RedstoneWallTorchEast
            | Self::RedstoneWallTorchSouth
            | Self::RedstoneWallTorchWest
            | Self::RedstoneTorchOff
            | Self::RedstoneWallTorchNorthOff
            | Self::RedstoneWallTorchEastOff
            | Self::RedstoneWallTorchSouthOff
            | Self::RedstoneWallTorchWestOff => 32,
            Self::ComparatorNorth
            | Self::ComparatorNorthSubtract
            | Self::ComparatorNorthOn
            | Self::ComparatorNorthSubtractOn
            | Self::ComparatorEast
            | Self::ComparatorEastSubtract
            | Self::ComparatorEastOn
            | Self::ComparatorEastSubtractOn
            | Self::ComparatorSouth
            | Self::ComparatorSouthSubtract
            | Self::ComparatorSouthOn
            | Self::ComparatorSouthSubtractOn
            | Self::ComparatorWest
            | Self::ComparatorWestSubtract
            | Self::ComparatorWestOn
            | Self::ComparatorWestSubtractOn => 34,
            Self::Cauldron | Self::WaterCauldron1 | Self::WaterCauldron2 | Self::WaterCauldron3 => {
                37
            }
            Self::Chest
            | Self::ChestEast
            | Self::ChestSouth
            | Self::ChestWest
            | Self::ChestNorthLeft
            | Self::ChestEastLeft
            | Self::ChestSouthLeft
            | Self::ChestWestLeft
            | Self::ChestNorthRight
            | Self::ChestEastRight
            | Self::ChestSouthRight
            | Self::ChestWestRight
            | Self::WaterloggedChest
            | Self::WaterloggedChestEast
            | Self::WaterloggedChestSouth
            | Self::WaterloggedChestWest
            | Self::WaterloggedChestNorthLeft
            | Self::WaterloggedChestEastLeft
            | Self::WaterloggedChestSouthLeft
            | Self::WaterloggedChestWestLeft
            | Self::WaterloggedChestNorthRight
            | Self::WaterloggedChestEastRight
            | Self::WaterloggedChestSouthRight
            | Self::WaterloggedChestWestRight => 42,
            Self::Hopper
            | Self::HopperNorth
            | Self::HopperEast
            | Self::HopperSouth
            | Self::HopperWest => 49,
            Self::StoneButtonFloorNorth
            | Self::StoneButtonFloorEast
            | Self::StoneButtonFloorSouth
            | Self::StoneButtonFloorWest
            | Self::StoneButtonWallNorth
            | Self::StoneButtonWallEast
            | Self::StoneButtonWallSouth
            | Self::StoneButtonWallWest
            | Self::StoneButtonCeilingNorth
            | Self::StoneButtonCeilingEast
            | Self::StoneButtonCeilingSouth
            | Self::StoneButtonCeilingWest
            | Self::StoneButtonFloorNorthOn
            | Self::StoneButtonFloorEastOn
            | Self::StoneButtonFloorSouthOn
            | Self::StoneButtonFloorWestOn
            | Self::StoneButtonWallNorthOn
            | Self::StoneButtonWallEastOn
            | Self::StoneButtonWallSouthOn
            | Self::StoneButtonWallWestOn
            | Self::StoneButtonCeilingNorthOn
            | Self::StoneButtonCeilingEastOn
            | Self::StoneButtonCeilingSouthOn
            | Self::StoneButtonCeilingWestOn => 3,
            Self::OakButtonFloorNorth
            | Self::OakButtonFloorEast
            | Self::OakButtonFloorSouth
            | Self::OakButtonFloorWest
            | Self::OakButtonWallNorth
            | Self::OakButtonWallEast
            | Self::OakButtonWallSouth
            | Self::OakButtonWallWest
            | Self::OakButtonCeilingNorth
            | Self::OakButtonCeilingEast
            | Self::OakButtonCeilingSouth
            | Self::OakButtonCeilingWest
            | Self::OakButtonFloorNorthOn
            | Self::OakButtonFloorEastOn
            | Self::OakButtonFloorSouthOn
            | Self::OakButtonFloorWestOn
            | Self::OakButtonWallNorthOn
            | Self::OakButtonWallEastOn
            | Self::OakButtonWallSouthOn
            | Self::OakButtonWallWestOn
            | Self::OakButtonCeilingNorthOn
            | Self::OakButtonCeilingEastOn
            | Self::OakButtonCeilingSouthOn
            | Self::OakButtonCeilingWestOn => 50,
            Self::StonePressurePlate | Self::StonePressurePlateOn => 3,
            Self::OakPressurePlate | Self::OakPressurePlateOn => 50,
            Self::LightWeightedPressurePlate
            | Self::LightWeightedPressurePlate1
            | Self::LightWeightedPressurePlate2
            | Self::LightWeightedPressurePlate3
            | Self::LightWeightedPressurePlate4
            | Self::LightWeightedPressurePlate5
            | Self::LightWeightedPressurePlate6
            | Self::LightWeightedPressurePlate7
            | Self::LightWeightedPressurePlate8
            | Self::LightWeightedPressurePlate9
            | Self::LightWeightedPressurePlate10
            | Self::LightWeightedPressurePlate11
            | Self::LightWeightedPressurePlate12
            | Self::LightWeightedPressurePlate13
            | Self::LightWeightedPressurePlate14
            | Self::LightWeightedPressurePlate15 => 51,
            Self::HeavyWeightedPressurePlate
            | Self::HeavyWeightedPressurePlate1
            | Self::HeavyWeightedPressurePlate2
            | Self::HeavyWeightedPressurePlate3
            | Self::HeavyWeightedPressurePlate4
            | Self::HeavyWeightedPressurePlate5
            | Self::HeavyWeightedPressurePlate6
            | Self::HeavyWeightedPressurePlate7
            | Self::HeavyWeightedPressurePlate8
            | Self::HeavyWeightedPressurePlate9
            | Self::HeavyWeightedPressurePlate10
            | Self::HeavyWeightedPressurePlate11
            | Self::HeavyWeightedPressurePlate12
            | Self::HeavyWeightedPressurePlate13
            | Self::HeavyWeightedPressurePlate14
            | Self::HeavyWeightedPressurePlate15 => 52,
            Self::ObserverNorth
            | Self::ObserverEast
            | Self::ObserverSouth
            | Self::ObserverWest
            | Self::ObserverUp
            | Self::ObserverDown
            | Self::ObserverNorthOn
            | Self::ObserverEastOn
            | Self::ObserverSouthOn
            | Self::ObserverWestOn
            | Self::ObserverUpOn
            | Self::ObserverDownOn => 53,
            Self::PistonNorth
            | Self::PistonEast
            | Self::PistonSouth
            | Self::PistonWest
            | Self::PistonUp
            | Self::PistonDown
            | Self::StickyPistonNorth
            | Self::StickyPistonEast
            | Self::StickyPistonSouth
            | Self::StickyPistonWest
            | Self::StickyPistonUp
            | Self::StickyPistonDown
            | Self::PistonNorthExtended
            | Self::PistonEastExtended
            | Self::PistonSouthExtended
            | Self::PistonWestExtended
            | Self::PistonUpExtended
            | Self::PistonDownExtended
            | Self::StickyPistonNorthExtended
            | Self::StickyPistonEastExtended
            | Self::StickyPistonSouthExtended
            | Self::StickyPistonWestExtended
            | Self::StickyPistonUpExtended
            | Self::StickyPistonDownExtended
            | Self::PistonHeadNorth
            | Self::PistonHeadEast
            | Self::PistonHeadSouth
            | Self::PistonHeadWest
            | Self::PistonHeadUp
            | Self::PistonHeadDown
            | Self::StickyPistonHeadNorth
            | Self::StickyPistonHeadEast
            | Self::StickyPistonHeadSouth
            | Self::StickyPistonHeadWest
            | Self::StickyPistonHeadUp
            | Self::StickyPistonHeadDown
            | Self::MovingPiston => 58,
            Self::SlimeBlock => 63,
            Self::HoneyBlock => match vertical {
                -1 => 64,
                1 => 65,
                _ => 66,
            },
            Self::DispenserNorth
            | Self::DispenserEast
            | Self::DispenserSouth
            | Self::DispenserWest
            | Self::DispenserUp
            | Self::DispenserDown
            | Self::DropperNorth
            | Self::DropperEast
            | Self::DropperSouth
            | Self::DropperWest
            | Self::DropperUp
            | Self::DropperDown
            | Self::DispenserNorthTriggered
            | Self::DispenserEastTriggered
            | Self::DispenserSouthTriggered
            | Self::DispenserWestTriggered
            | Self::DispenserUpTriggered
            | Self::DispenserDownTriggered
            | Self::DropperNorthTriggered
            | Self::DropperEastTriggered
            | Self::DropperSouthTriggered
            | Self::DropperWestTriggered
            | Self::DropperUpTriggered
            | Self::DropperDownTriggered => 67,
            Self::EmptyBucket => 73,
            Self::MilkBucket => 211,
            Self::GlassBottle => 212,
            Self::SwiftnessPotion => 213,
            Self::SlownessPotion => 214,
            Self::WaterBottle => 215,
            Self::BrewingStand => 216,
            Self::AwkwardPotion => 217,
            Self::MundanePotion => MUNDANE_POTION_TILE,
            Self::StrengthPotion => STRENGTH_POTION_TILE,
            Self::NetherWart => 218,
            Self::Sugar => 219,
            Self::FermentedSpiderEye => 220,
            Self::BlazePowder => 221,
            Self::BlazeRod => 222,
            Self::BrownMushroom => BROWN_MUSHROOM_TILE,
            Self::SpiderEye => SPIDER_EYE_TILE,
            Self::StringItem => STRING_TILE,
            Self::SugarCane
            | Self::SugarCane1
            | Self::SugarCane2
            | Self::SugarCane3
            | Self::SugarCane4
            | Self::SugarCane5
            | Self::SugarCane6
            | Self::SugarCane7
            | Self::SugarCane8
            | Self::SugarCane9
            | Self::SugarCane10
            | Self::SugarCane11
            | Self::SugarCane12
            | Self::SugarCane13
            | Self::SugarCane14
            | Self::SugarCane15 => SUGAR_CANE_ITEM_TILE,
            Self::Arrow => 74,
            Self::Snowball => 76,
            Self::CraftingTable if vertical > 0 => 145,
            Self::CraftingTable if vertical < 0 => 151,
            Self::CraftingTable => 146,
            Self::Stick => 148,
            Self::WoodenPickaxe => 149,
            Self::StonePickaxe => 150,
            Self::Charcoal => 154,
            Self::Apple => 156,
            Self::Bread => 157,
            Self::Wheat => 158,
            Self::ShortGrass => 159,
            Self::WheatSeeds => 160,
            Self::WoodenHoe => 161,
            Self::Farmland0
            | Self::Farmland1
            | Self::Farmland2
            | Self::Farmland3
            | Self::Farmland4
            | Self::Farmland5
            | Self::Farmland6
            | Self::Farmland7 => {
                if vertical <= 0 {
                    2
                } else if self == Self::Farmland7 {
                    163
                } else {
                    162
                }
            }
            Self::WheatCrop0 => 164,
            Self::WheatCrop1 => 165,
            Self::WheatCrop2 => 166,
            Self::WheatCrop3 => 167,
            Self::WheatCrop4 => 168,
            Self::WheatCrop5 => 169,
            Self::WheatCrop6 => 170,
            Self::WheatCrop7 => 171,
            Self::TallGrassLower => 179,
            Self::TallGrassUpper => 180,
            Self::Dandelion => 181,
            Self::Poppy => 182,
            Self::AzureBluet => 183,
            Self::OakLog if vertical != 0 => 186,
            Self::OakLog | Self::OakLogX | Self::OakLogZ => 185,
            Self::OakLeaves
            | Self::PlacedOakLeaves
            | Self::WaterloggedOakLeaves
            | Self::WaterloggedPlacedOakLeaves => 187,
            Self::OakPlanks => 188,
            Self::OakSapling | Self::OakSaplingReady => 189,
            Self::PoplarSapling | Self::PoplarSaplingReady => 190,
            Self::OrangePoplarLeaves
            | Self::PlacedOrangePoplarLeaves
            | Self::WaterloggedOrangePoplarLeaves
            | Self::WaterloggedPlacedOrangePoplarLeaves => 191,
            Self::RedPoplarLeaves
            | Self::PlacedRedPoplarLeaves
            | Self::WaterloggedRedPoplarLeaves
            | Self::WaterloggedPlacedRedPoplarLeaves => 192,
            Self::IronOre => 193,
            Self::RawIron => 194,
            Self::IronIngot => 195,
            Self::Shears => 196,
            Self::IronPickaxe => 197,
            Self::RedstoneOre | Self::LitRedstoneOre => 198,
            Self::BlastFurnace
            | Self::BlastFurnaceEast
            | Self::BlastFurnaceSouth
            | Self::BlastFurnaceWest
            | Self::LitBlastFurnaceNorth
            | Self::LitBlastFurnaceEast
            | Self::LitBlastFurnaceSouth
            | Self::LitBlastFurnaceWest => if vertical == 0 { 202 } else { 203 },
            Self::SmoothStone => 204,
            Self::IronNugget => 205,
            Self::Deepslate => if vertical == 0 { 206 } else { 207 },
            Self::DeepslateX | Self::DeepslateZ => 206,
            Self::CobbledDeepslate => 208,
            Self::DeepslateIronOre => 209,
            Self::DeepslateRedstoneOre | Self::LitDeepslateRedstoneOre => 210,
            Self::Bone => 172,
            Self::BoneMeal => 173,
            Self::PoplarSlab | Self::PoplarSlabTop | Self::PoplarSlabDouble => 11,
            Self::Composter
            | Self::Composter1
            | Self::Composter2
            | Self::Composter3
            | Self::Composter4
            | Self::Composter5
            | Self::Composter6
            | Self::Composter7
            | Self::Composter8 => match vertical {
                1 => 175,
                -1 => 176,
                _ => 174,
            },
            Self::Furnace
            | Self::FurnaceEast
            | Self::FurnaceSouth
            | Self::FurnaceWest
            | Self::LitFurnaceNorth
            | Self::LitFurnaceEast
            | Self::LitFurnaceSouth
            | Self::LitFurnaceWest => {
                if vertical == 0 {
                    71
                } else {
                    72
                }
            }
        }
    }
}

struct Section {
    blocks: [Block; SECTION_VOLUME],
    non_air: u16,
}

struct ColumnBlocks {
    sections: [Option<Box<Section>>; SECTIONS],
    sky_ceiling: [i16; (CHUNK * CHUNK) as usize],
    natural_cane: bool,
}

impl Default for ColumnBlocks {
    fn default() -> Self {
        Self {
            sections: Default::default(),
            sky_ceiling: [OVERWORLD_MIN_Y as i16; (CHUNK * CHUNK) as usize],
            natural_cane: false,
        }
    }
}

impl ColumnBlocks {
    fn get(&self, section: usize, cell: usize) -> Block {
        self.sections[section]
            .as_ref()
            .map_or(Block::Air, |section| section.blocks[cell])
    }

    fn put(&mut self, [x, y, z]: [i32; 3], block: Block) {
        let (section, cell) = section_cell(x, y, z);
        let old = self.get(section, cell);
        let slot = &mut self.sections[section];
        if let Some(section) = slot {
            section.blocks[cell] = block;
            section.non_air =
                section.non_air + u16::from(block != Block::Air) - u16::from(old != Block::Air);
            if section.non_air == 0 {
                *slot = None;
            }
        } else if block != Block::Air {
            let mut section = Box::new(Section {
                blocks: [Block::Air; SECTION_VOLUME],
                non_air: 1,
            });
            section.blocks[cell] = block;
            *slot = Some(section);
        }
        let index = sky_shaft_index(x, z);
        let ceiling = i32::from(self.sky_ceiling[index]);
        let new_cutoff = block.sky_cutoff(y);
        if let Some(cutoff) = new_cutoff.filter(|&value| value >= ceiling) {
            self.sky_ceiling[index] = cutoff as i16;
        } else if old.sky_cutoff(y) == Some(ceiling) {
            self.sky_ceiling[index] = (OVERWORLD_MIN_Y..=(y + 1).min(OVERWORLD_MAX_Y - 1)).rev()
                .find_map(|below| {
                    let (section, cell) = section_cell(x, below, z);
                    self.get(section, cell).sky_cutoff(below)
                })
                .unwrap_or(OVERWORLD_MIN_Y) as i16;
        }
    }
}

#[derive(Default)]
struct Column {
    blocks: ColumnBlocks,
    neighborhood_revision: u64,
}

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ActionRandom {
    furnace_rounds: u64,
    snowball_throws: u64,
}

impl ActionRandom {
    pub fn is_empty(self) -> bool {
        self.furnace_rounds == 0 && self.snowball_throws == 0
    }
}

pub struct World {
    columns: BTreeMap<ColumnKey, Column>,
    edits: BTreeMap<ColumnKey, BTreeMap<[i32; 3], Block>>,
    revision: u64,
    light_sources: BTreeMap<ColumnKey, BTreeSet<[i32; 3]>>,
    updates: BlockUpdates,
    leaves: leaves::Leaves,
    redstone: Redstone,
    pistons: Pistons,
    chests: BTreeMap<[i32; 3], [Option<ItemStack>; CHEST_SLOTS]>,
    drops: Vec<DroppedItem>,
    cows: Vec<Cow>,
    spiders: Vec<Spider>,
    blazes: Vec<Blaze>,
    blaze_fireballs: Vec<BlazeFireball>,
    loot_sequence: u64,
    action_random: ActionRandom,
    arrows: Vec<Arrow>,
    experience_orbs: Vec<ExperienceOrb>,
    snowballs: Vec<Snowball>,
    snowball_impacts: Vec<macroquad::math::Vec3>,
    hoppers: BTreeMap<[i32; 3], HopperContents>,
    ejectors: BTreeMap<[i32; 3], EjectorContents>,
    furnaces: BTreeMap<[i32; 3], FurnaceContents>,
    active_furnaces: BTreeSet<[i32; 3]>,
    brewing_stands: BTreeMap<[i32; 3], BrewingStand>,
    active_brewing_stands: BTreeSet<[i32; 3]>,
    farm_sections: BTreeMap<[i32; 3], usize>,
    natural_cane_sections: BTreeSet<[i32; 3]>,
    farm_candidates: Vec<([i32; 3], u64)>,
    farm_tick: u64,
    terrain: Arc<Terrain>,
    seed: u64,
    pub spawn: [f32; 3],
}

impl World {
    pub fn generate(seed: u64) -> Self {
        Self::generate_version(seed, GENERATOR_VERSION)
    }

    pub fn generate_version(seed: u64, generator: u32) -> Self {
        Self::generate_dimension(seed, generator, Dimension::Overworld)
    }

    pub fn generate_dimension(seed: u64, generator: u32, dimension: Dimension) -> Self {
        let terrain = Terrain::new(seed, generator, dimension);
        Self {
            columns: BTreeMap::new(),
            edits: BTreeMap::new(),
            revision: 0,
            light_sources: BTreeMap::new(),
            updates: BlockUpdates::default(),
            leaves: leaves::Leaves::default(),
            redstone: Redstone::default(),
            pistons: Pistons::default(),
            chests: BTreeMap::new(),
            drops: Vec::new(),
            cows: Vec::new(),
            spiders: Vec::new(),
            blazes: Vec::new(),
            blaze_fireballs: Vec::new(),
            loot_sequence: 0,
            action_random: ActionRandom::default(),
            arrows: Vec::new(),
            experience_orbs: Vec::new(),
            snowballs: Vec::new(),
            snowball_impacts: Vec::new(),
            hoppers: BTreeMap::new(),
            ejectors: BTreeMap::new(),
            furnaces: BTreeMap::new(),
            active_furnaces: BTreeSet::new(),
            brewing_stands: BTreeMap::new(),
            active_brewing_stands: BTreeSet::new(),
            farm_sections: BTreeMap::new(),
            natural_cane_sections: BTreeSet::new(),
            farm_candidates: Vec::new(),
            farm_tick: 0,
            seed,
            spawn: [
                MID as f32 + 0.5,
                (terrain.top(MID, MID) + 1) as f32,
                MID as f32 + 0.5,
            ],
            terrain: Arc::new(terrain),
        }
    }

    pub fn restore(seed: u64, edits: impl IntoIterator<Item = ([i32; 3], Block)>) -> Self {
        Self::restore_with_water(seed, edits, None)
    }

    pub fn restore_with_water(
        seed: u64,
        edits: impl IntoIterator<Item = ([i32; 3], Block)>,
        water: Option<WaterWork>,
    ) -> Self {
        Self::restore_version(seed, GENERATOR_VERSION, edits, water)
    }

    pub fn restore_version(
        seed: u64,
        generator: u32,
        edits: impl IntoIterator<Item = ([i32; 3], Block)>,
        water: Option<WaterWork>,
    ) -> Self {
        Self::restore_dimension(seed, generator, Dimension::Overworld, edits, water)
    }

    pub fn restore_dimension(
        seed: u64,
        generator: u32,
        dimension: Dimension,
        edits: impl IntoIterator<Item = ([i32; 3], Block)>,
        water: Option<WaterWork>,
    ) -> Self {
        let mut world = Self::generate_dimension(seed, generator, dimension);
        if let Some(work) = &water {
            world.updates.tick = work.tick;
        }
        let mut changed = Vec::new();
        for (point, block) in edits {
            if point[1] > world.vertical_range().start
                && block != Block::Bedrock
                && !block.item_only()
                && let Some((column, _, _)) = world.location(point)
            {
                // Preserve explicit edits even when their value matches generated terrain.
                let previous = world.edits.entry(column).or_default().insert(point, block);
                world.sync_composter(point, previous.unwrap_or(Block::Air), block);
                world.index_random_tick_edit(point, previous.unwrap_or(Block::Air), block);
                world.index_light_edit(point, previous.unwrap_or(Block::Air), block);
                world.sync_hopper(point, block);
                world.sync_ejector(point, previous.unwrap_or(Block::Air), block);
                world.sync_furnace(point, previous.unwrap_or(Block::Air), block);
                world.sync_brewing_stand(point, block);
                world.count_observers(previous.unwrap_or(Block::Air), block);
                world.pistons.count += usize::from(block.piston_state().is_some());
                world.pistons.count -=
                    usize::from(previous.and_then(Block::piston_state).is_some());
                world.redstone.plate_count += usize::from(block.plate_state().is_some());
                world.redstone.plate_count -=
                    usize::from(previous.and_then(Block::plate_state).is_some());
                world.redstone.count += usize::from(block.wire_power().is_some());
                world.redstone.torches.count += usize::from(block.torch_state().is_some());
                world.redstone.torches.count -=
                    usize::from(previous.and_then(Block::torch_state).is_some());
                world.redstone.diode_count += usize::from(block.diode_input().is_some());
                world.redstone.diode_count -=
                    usize::from(previous.and_then(Block::diode_input).is_some());
                world.redstone.count -=
                    usize::from(previous.is_some_and(|old| old.wire_power().is_some()));
                world.redstone.powered_switches +=
                    usize::from(block.switch_state().is_some_and(|lever| lever.powered));
                world.redstone.powered_switches -= usize::from(
                    previous
                        .and_then(Block::switch_state)
                        .is_some_and(|lever| lever.powered),
                );
                changed.push(point);
            }
        }
        for point in changed {
            world.schedule_neighbors(point);
        }
        if let Some(work) = water {
            world.replace_water_work(work);
        }
        world
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    pub fn action_random(&self) -> ActionRandom {
        self.action_random
    }

    pub fn restore_action_random(&mut self, random: ActionRandom) {
        self.action_random = random;
    }

    pub fn generator(&self) -> u32 {
        self.terrain.generator
    }

    pub fn vertical_range(&self) -> std::ops::Range<i32> {
        self.dimension().vertical_range(self.generator())
    }

    pub fn dimension(&self) -> Dimension {
        self.terrain.dimension
    }

    pub fn column_height_range(&self, cx: i32, cz: i32) -> std::ops::Range<i32> {
        let bounds = self.vertical_range();
        let Some(column) = self.columns.get(&(cx, cz)) else {
            return bounds;
        };
        let mut occupied = column.blocks.sections.iter().enumerate()
            .filter_map(|(index, section)| section.as_ref().map(|_| index as i32));
        let Some(first) = occupied.next() else { return 0..0 };
        let last = occupied.next_back().unwrap_or(first);
        (OVERWORLD_MIN_Y + first * CHUNK).max(bounds.start)
            ..(OVERWORLD_MIN_Y + (last + 1) * CHUNK).min(bounds.end)
    }

    fn location(&self, [x, y, z]: [i32; 3]) -> Option<(ColumnKey, usize, usize)> {
        if !horizontal_in_world(x, z) || !self.vertical_range().contains(&y) {
            return None;
        }
        let column = (x.div_euclid(CHUNK), z.div_euclid(CHUNK));
        let (section, cell) = section_cell(x, y, z);
        Some((column, section, cell))
    }

    pub fn get(&self, point: [i32; 3]) -> Block {
        let Some((index, section, cell)) = self.location(point) else {
            return Block::Air;
        };
        if let Some(column) = self.columns.get(&index) {
            return column.blocks.get(section, cell);
        }
        self.edits
            .get(&index)
            .and_then(|edits| edits.get(&point))
            .copied()
            .unwrap_or_else(|| self.terrain.block(point))
    }

    pub fn water_height(&self, point: [i32; 3]) -> f32 {
        let Some(level) = self.get(point).fluid_level() else {
            return 0.0;
        };
        let [x, y, z] = point;
        if self.get([x, y + 1, z]).fluid_level().is_some() {
            1.0
        } else {
            f32::from(8 - level % 8) / 9.0
        }
    }

    pub fn submerged(&self, point: macroquad::math::Vec3) -> bool {
        let cell = point.floor();
        point.y - cell.y < self.water_height(cell.as_ivec3().to_array())
    }

    pub fn lava_height(&self, point @ [x, y, z]: [i32; 3]) -> f32 {
        let Some(level) = self.get(point).lava_level() else {
            return 0.;
        };
        if self.get([x, y + 1, z]).lava_level().is_some() {
            1.
        } else {
            f32::from(8 - 2 * (level % 4)) / 9.
        }
    }

    pub(crate) fn has_red_shrub_support(&self, [x, y, z]: [i32; 3]) -> bool {
        self.get([x, y - 1, z]).supports_shrub()
    }

    pub(crate) fn has_tree_sapling_support(&self, [x, y, z]: [i32; 3]) -> bool {
        self.get([x, y - 1, z]).supports_tree_sapling()
    }

    pub(crate) fn has_shelf_support(&self, point: IVec3, facing: IVec3) -> bool {
        self.get((point - facing).to_array()).supports_shelf()
    }

    pub fn edit(&mut self, point: [i32; 3], block: Block) -> bool {
        self.edit_with_events(point, block, &mut |_, _| {})
            .is_some()
    }

    pub(crate) fn edit_with_events(
        &mut self,
        point: [i32; 3],
        block: Block,
        on_edit: &mut impl FnMut([i32; 3], Block),
    ) -> Option<Block> {
        if self.piston_is_moving(point)
            || block.piston_head().is_some()
            || block == Block::MovingPiston
        {
            return None;
        }
        if block.wire_power().is_some()
            || block.switch_state().is_some()
            || block.plate_state().is_some()
            || block.repeater_state().is_some()
            || block.comparator_state().is_some()
            || block.torch_state().is_some()
        {
            self.location(point)?;
            let supported = if let Some(lever) = block.switch_state() {
                self.lever_supported(IVec3::from_array(point), lever)
            } else if block.plate_state().is_some() {
                self.plate_supported(point)
            } else if block.diode_input().is_some() {
                self.repeater_supported(point)
            } else if let Some(torch) = block.torch_state() {
                self.torch_supported(point, torch)
            } else {
                self.wire_supported(point)
            };
            if !supported {
                return None;
            }
        }
        let previous = self.get(point);
        let block = if previous.is_waterlogged() && block == Block::Air {
            Block::Water
        } else if previous == Block::Water && block.chest_facing().is_some() {
            block.with_chest_water(true)
        } else {
            block
        };
        let old_partner = self.chest_partner(point);
        let new_partner = block.chest_connection(point).and_then(|(other, expected)| {
            let candidate = self.get(other);
            let single = Block::chest(expected.chest_facing()?);
            let dry = candidate.with_chest_water(false);
            (dry == single || (dry == expected && old_partner == Some(other)))
                .then_some((other, expected.with_chest_water(candidate.is_waterlogged())))
        });
        let block = if new_partner.is_none() && block.chest_side().is_some() {
            Block::chest(block.chest_facing()?).with_chest_water(block.is_waterlogged())
        } else {
            block
        };
        let previous = self.write_block(point, block)?;
        let mut chest_edit = None;
        if let Some(other) =
            old_partner.filter(|other| new_partner.is_none_or(|(next, _)| next != *other))
        {
            let state = self.get(other);
            let single =
                Block::chest(state.chest_facing()?).with_chest_water(state.is_waterlogged());
            self.write_block(other, single);
            chest_edit = Some((other, state, single));
        }
        let joined = new_partner.and_then(|(other, expected)| {
            self.write_block(other, expected)
                .map(|old| (other, old, expected))
        });
        on_edit(point, block);
        for (other, old, new) in chest_edit.into_iter().chain(joined) {
            on_edit(other, new);
            self.redstone_edited(other, old, new, on_edit);
        }
        if let Some(state) = previous.piston_state().filter(|state| state.extended) {
            let head = (IVec3::from_array(point) + state.facing).to_array();
            if self.get(head).piston_head() == Some(state) {
                self.edit_with_events(head, Block::Air, on_edit);
            }
        } else if let Some(state) = previous.piston_head() {
            let base = (IVec3::from_array(point) - state.facing).to_array();
            if self.get(base).piston_state() == Some(state) {
                self.edit_with_events(base, Block::Air, on_edit);
            }
        }
        self.after_edit(point, previous, block, on_edit);
        self.harden_lava_after_edit(point, block, on_edit);
        self.update_portal_after_edit(point, previous, on_edit);
        Some(previous)
    }

    fn after_edit(
        &mut self,
        point: [i32; 3],
        previous: Block,
        block: Block,
        on_edit: &mut impl FnMut([i32; 3], Block),
    ) {
        if let (Some(before), Some(after)) = (previous.comparator_state(), block.comparator_state())
            && before.input == after.input
            && before.subtract != after.subtract
        {
            self.refresh_comparator(point, after, on_edit);
            return;
        }
        let [x, y, z] = point;
        let above = [x, y + 1, z];
        let plant = self.get(above);
        if plant == Block::BrownMushroom && !block.opaque()
            && self.edit_with_events(above, Block::Air, on_edit).is_some()
        {
            self.spill_chest(above, [ItemStack::new(plant, 1)]);
        }
        if previous == Block::BrownMushroom && block.water_level().is_some() {
            self.spill_chest(point, [ItemStack::new(previous, 1)]);
        }
        if plant.sugar_cane_age().is_some() && block.sugar_cane_age().is_none() {
            self.check_sugar_cane_support(above, on_edit);
        }
        if previous.fluid_level().is_some() && block.fluid_level().is_none() {
            self.sugar_cane_water_changed(point, on_edit);
        }
        if previous.sugar_cane_age().is_some() && block.water_level().is_some() {
            self.spill_chest(point, [ItemStack::new(Block::SugarCane, 1)]);
        }
        if previous == Block::SoulSand && block != Block::SoulSand
            && plant.nether_wart_age().is_some()
            && self.edit_with_events(above, Block::Air, on_edit).is_some()
        {
            self.drop_farm_loot(above, plant);
        }
        if previous.nether_wart_age().is_some() && block.water_level().is_some() {
            self.drop_farm_loot(point, previous);
        }
        if let Some(other) = previous.tall_grass_partner(point)
            && previous != block
            && self.get(other).tall_grass_partner(other) == Some(point)
            && self.write_block(other, Block::Air).is_some()
        {
            on_edit(other, Block::Air);
        }
        if (previous.farmland_moisture().is_some()
            && block.farmland_moisture().is_none()
            && plant.wheat_age().is_some())
            || (plant.tree_sapling()
                && previous.supports_tree_sapling()
                && !block.supports_tree_sapling())
            || (plant.grass_plant()
                && !plant.tree_sapling()
                && previous.supports_shrub()
                && !block.supports_shrub())
        {
            if self.edit_with_events(above, Block::Air, on_edit).is_some() {
                self.drop_farm_loot(above, plant);
            }
        }
        if (previous.wheat_age().is_some() || previous.grass_plant())
            && block.water_level().is_some()
        {
            self.drop_farm_loot(point, previous);
        }
        if previous.supports_repeater()
            && !block.supports_repeater()
            && self.get(above).diode_input().is_some()
        {
            self.edit_with_events(above, Block::Air, on_edit);
        }
        // Both dependants are non-solid and cannot support other attachments.
        if previous.supports_shrub()
            && !block.supports_shrub()
            && self.get(above) == Block::RedShrub
            && self.write_block(above, Block::Air).is_some()
        {
            on_edit(above, Block::Air);
        }
        if previous.supports_shelf() && !block.supports_shelf() {
            let point = IVec3::from_array(point);
            for facing in [IVec3::NEG_Z, IVec3::X, IVec3::Z, IVec3::NEG_X] {
                let neighbor = (point + facing).to_array();
                if self.get(neighbor).shelf_facing() == Some(facing)
                    && self.write_block(neighbor, Block::Air).is_some()
                {
                    on_edit(neighbor, Block::Air);
                }
            }
        }
        if self.get(above).plate_state().is_some() && !self.plate_supported(above) {
            self.edit_with_events(above, Block::Air, on_edit);
        }
        if previous.supports_lever() && !block.supports_lever() {
            for mount in [
                IVec3::X,
                IVec3::NEG_X,
                IVec3::Y,
                IVec3::NEG_Y,
                IVec3::Z,
                IVec3::NEG_Z,
            ] {
                let neighbor = IVec3::from_array(point) + mount;
                let attached = self.get(neighbor.to_array());
                if attached
                    .switch_state()
                    .is_some_and(|lever| lever.normal() == mount)
                    || attached
                        .torch_state()
                        .is_some_and(|torch| torch.mount == mount)
                {
                    self.edit_with_events(neighbor.to_array(), Block::Air, on_edit);
                }
            }
        }
        self.redstone_edited(point, previous, block, on_edit);
        if previous.opaque() != block.opaque() {
            let below = [x, y - 1, z];
            if self.get(below).chest_facing().is_some() {
                self.chest_signal_changed(below);
                if let Some(other) = self.chest_partner(below) {
                    self.chest_signal_changed(other);
                }
            }
        }
    }

    fn write_block(&mut self, point: [i32; 3], block: Block) -> Option<Block> {
        let previous = self.store_block(point, block)?;
        self.after_block_write(point, previous, block);
        Some(previous)
    }

    fn store_block(&mut self, point: [i32; 3], block: Block) -> Option<Block> {
        let (index, _, _) = self.location(point)?;
        let [x, y, z] = point;
        if y == self.vertical_range().start || block == Block::Bedrock || block.item_only() {
            return None;
        }
        let previous = self.get(point);
        if previous == block || previous == Block::Bedrock {
            return None;
        }
        self.before_leaf_edit(point, previous, block);
        if previous.chest_facing().is_some() && block.chest_facing().is_none() {
            self.chests.remove(&point);
        }
        self.sync_hopper(point, block);
        self.sync_ejector(point, previous, block);
        if previous.furnace_kind().is_some() && previous.furnace_kind() != block.furnace_kind() {
            self.release_furnace_experience(
                point,
                IVec3::from_array(point).as_vec3() + macroquad::math::Vec3::splat(0.5),
            );
        }
        self.sync_furnace(point, previous, block);
        self.sync_brewing_stand(point, block);
        let old_edit = self.edits.entry(index).or_default().insert(point, block);
        self.index_random_tick_edit(point, old_edit.unwrap_or(Block::Air), block);
        if let Some(column) = self.columns.get_mut(&index) {
            column.blocks.put(point, block);
        }
        // Neighboring columns can read one extra cell for face visibility and corner lighting.
        let radius = Self::revision_radius_for_light(previous, block);
        self.index_light_edit(point, previous, block);
        self.revision += 1;
        for cz in (z - radius).div_euclid(CHUNK)..=(z + radius).div_euclid(CHUNK) {
            for cx in (x - radius).div_euclid(CHUNK)..=(x + radius).div_euclid(CHUNK) {
                if let Some(column) = self.columns.get_mut(&(cx, cz)) {
                    column.neighborhood_revision = self.revision;
                }
            }
        }
        Some(previous)
    }

    fn after_block_write(&mut self, point: [i32; 3], previous: Block, block: Block) {
        self.after_leaf_edit(point, previous, block);
        self.sync_composter(point, previous, block);
        self.schedule_neighbors(point);
        self.observer_block_changed(point, previous, block);
        self.piston_changed(point, previous, block);
    }

    pub fn edits(&self) -> Vec<([i32; 3], Block)> {
        let mut edits: Vec<_> = self
            .edits
            .values()
            .flat_map(|edits| edits.iter().map(|(&point, &block)| (point, block)))
            .collect();
        edits.sort_unstable_by_key(|&(point, _)| point);
        edits
    }

    pub fn neighborhood_revision(&self, x: i32, z: i32) -> Option<u64> {
        self.columns
            .get(&(x, z))
            .map(|column| column.neighborhood_revision)
    }

    pub fn is_column_resident(&self, x: i32, z: i32) -> bool {
        self.columns.contains_key(&(x, z))
    }

    pub fn resident_columns(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        self.columns.keys().copied()
    }

    pub fn release_columns(&mut self) {
        self.columns.clear();
        self.natural_cane_sections.clear();
    }

    fn install_column(&mut self, index: ColumnKey, mut blocks: ColumnBlocks) {
        if blocks.natural_cane {
            self.natural_cane_sections.insert([index.0, (SEA + 1) / CHUNK, index.1]);
        }
        if let Some(edits) = self.edits.get(&index) {
            for (&point, &block) in edits {
                blocks.put(point, block);
            }
        }
        self.columns.insert(
            index,
            Column {
                blocks,
                neighborhood_revision: self.revision,
            },
        );
    }
}

fn section_cell(x: i32, y: i32, z: i32) -> (usize, usize) {
    let section = ((y - OVERWORLD_MIN_Y) / CHUNK) as usize;
    let cell = ((z.rem_euclid(CHUNK) * CHUNK + y.rem_euclid(CHUNK)) * CHUNK + x.rem_euclid(CHUNK)) as usize;
    (section, cell)
}

fn sky_shaft_index(x: i32, z: i32) -> usize {
    (z.rem_euclid(CHUNK) * CHUNK + x.rem_euclid(CHUNK)) as usize
}

pub fn horizontal_in_world(x: i32, z: i32) -> bool {
    (-HORIZONTAL_LIMIT..HORIZONTAL_LIMIT).contains(&x)
        && (-HORIZONTAL_LIMIT..HORIZONTAL_LIMIT).contains(&z)
}

fn legacy_column_index(x: i32, z: i32) -> usize {
    (z * COLUMNS + x) as usize
}

pub fn hash(seed: u64, x: i32, y: i32, z: i32) -> u64 {
    let mut h = seed
        ^ (x as u64).wrapping_mul(0x9e3779b185ebca87)
        ^ (y as u64).wrapping_mul(0xc2b2ae3d27d4eb4f)
        ^ (z as u64).wrapping_mul(0x165667b19e3779f9);
    h = (h ^ (h >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94d049bb133111eb);
    h ^ (h >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terrain_and_spawn_match_pre_m1_worlds() {
        // Recorded from the flat-array implementation before changing storage.
        for (seed, expected) in [(0, 0x3afaee46), (42, 0x478334c7), (2_603_152, 0x9648cd71)] {
            let mut world = World::generate(seed);
            for z in 0..COLUMNS {
                for x in (z % 2..COLUMNS).step_by(2) {
                    world.install_column((x, z), world.terrain.generate_column((x, z)));
                }
            }
            let mut crc = crc32fast::Hasher::new();
            for z in 0..EDGE {
                for y in 0..HEIGHT {
                    let row: [u8; EDGE as usize] =
                        std::array::from_fn(|x| world.get([x as i32, y, z]) as u8);
                    crc.update(&row);
                }
            }
            assert_eq!(crc.finalize(), expected, "terrain changed for seed {seed}");
            assert_eq!(world.spawn, [80.5, 24.0, 80.5]);
        }
    }

    #[test]
    fn distinct_section_edges_do_not_alias_and_empty_sections_release() {
        let mut world = World::generate(42);
        let points = [[15, 47, 15], [16, 47, 15], [15, 48, 15], [15, 47, 16]];
        let blocks = [Block::Glass, Block::Wool, Block::Brick, Block::Light];
        let (column, section, _) = world.location(points[2]).unwrap();
        world.install_column(column, world.terrain.generate_column(column));
        assert!(world.columns[&column].blocks.sections[section].is_none());
        for (point, block) in points.into_iter().zip(blocks) {
            assert!(world.edit(point, block));
        }
        for (point, block) in points.into_iter().zip(blocks) {
            assert_eq!(world.get(point), block);
        }
        assert!(world.edit(points[2], Block::Air));
        assert_eq!(world.get(points[2]), Block::Air);
        assert!(world.columns[&column].blocks.sections[section].is_none());
        assert_eq!(world.get(points[0]), Block::Glass);

        for (point, expected) in [
            ([-HORIZONTAL_LIMIT - 1, 48, 15], Block::Air),
            ([HORIZONTAL_LIMIT, 48, 15], Block::Air),
            ([15, HEIGHT, 15], Block::Air),
            ([15, -1, 15], Block::Air),
            ([15, 0, 15], Block::Bedrock),
        ] {
            assert!(!world.edit(point, Block::Glass));
            assert_eq!(world.get(point), expected);
        }
    }

    #[test]
    fn mesh_invalidation_distinguishes_geometry_edits_from_skylight_edits() {
        let mut world = World::generate(42);
        for z in -2..=1 {
            for x in -2..=1 {
                world.install_column((x, z), world.terrain.generate_column((x, z)));
            }
        }
        let corner = [0, 48, 0];
        assert!(world.edit(corner, Block::Glass));
        assert!(!world.edit(corner, Block::Glass));
        for z in -2..=1 {
            for x in -2..=1 {
                let expected = u64::from((-1..=0).contains(&x) && (-1..=0).contains(&z));
                assert_eq!(world.neighborhood_revision(x, z), Some(expected));
            }
        }
        let interior = [2, 48, 2];
        assert!(world.edit(interior, Block::Glass));
        assert_eq!(world.neighborhood_revision(0, 0), Some(2));
        assert_eq!(world.neighborhood_revision(-1, 0), Some(1));
        assert_eq!(world.neighborhood_revision(0, -1), Some(1));
        assert_eq!(world.neighborhood_revision(-3, 0), None);
        assert!(world.edit(interior, Block::Wool));
        assert_eq!(world.neighborhood_revision(-1, 0), Some(3));
        assert_eq!(world.neighborhood_revision(0, -1), Some(3));
        assert_eq!(world.neighborhood_revision(-2, 0), Some(0));
    }

    #[test]
    fn exterior_terrain_matches_resident_columns_in_all_directions() {
        let mut world = World::generate(42);
        for key @ (cx, cz) in [(-1, 5), (10, 5), (5, -1), (5, 10), (-4, -3), (31, 18)] {
            let points: Vec<_> = (0..CHUNK)
                .flat_map(|z| {
                    (0..CHUNK).flat_map(move |x| {
                        (0..HEIGHT).map(move |y| [cx * CHUNK + x, y, cz * CHUNK + z])
                    })
                })
                .collect();
            let expected: Vec<_> = points.iter().map(|&point| world.get(point)).collect();
            assert!(expected.contains(&Block::Grass) || expected.contains(&Block::Water));
            world.install_column(key, world.terrain.generate_column(key));
            for (point, block) in points.into_iter().zip(expected) {
                assert_eq!(world.get(point), block, "{point:?}");
            }
        }
    }
}
