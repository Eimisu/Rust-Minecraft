use crate::world::Block;
use macroquad::math::IVec3;

#[derive(Clone, Copy)]
pub(super) struct Mining {
    point: IVec3,
    material: Block,
    tool: Block,
    progress: f32,
}

impl Mining {
    pub(super) fn targets(self, point: IVec3) -> bool {
        self.point == point
    }

    pub(super) fn advance(
        previous: &mut Option<Self>,
        point: IVec3,
        block: Block,
        tool: Block,
        slowdown: f32,
    ) -> bool {
        let material = block.item();
        let Some((hardness, _)) = properties(material) else {
            *previous = None;
            return false;
        };
        let increment = if hardness == 0. {
            1.
        } else {
            slowdown * tool_speed(tool, material)
                / hardness
                / if requires_tool(material) && !can_harvest(tool, material) {
                    100.
                } else {
                    30.
                }
        };
        if increment >= 1. {
            *previous = None;
            return true;
        }
        let progress = previous
            .filter(|target| {
                target.point == point && target.material == material && target.tool == tool
            })
            .map_or(0., |target| target.progress + increment);
        if progress >= 1. {
            *previous = None;
            true
        } else {
            *previous = Some(Self {
                point,
                material,
                tool,
                progress,
            });
            false
        }
    }

    pub(super) fn progress(self) -> f32 {
        self.progress
    }
}

fn requires_tool(block: Block) -> bool {
    matches!(
        block,
        Block::Stone
            | Block::IronOre
            | Block::RedstoneOre
            | Block::DeepslateRedstoneOre
            | Block::DeepslateIronOre
            | Block::Deepslate
            | Block::CobbledDeepslate
            | Block::Cobble
            | Block::Obsidian
            | Block::Netherrack
            | Block::NetherBricks
            | Block::DiamondOre
            | Block::DeepslateDiamondOre
            | Block::Brick
            | Block::AmberConcrete
            | Block::RedstoneBlock
            | Block::Cauldron
            | Block::Hopper
            | Block::Furnace
            | Block::BlastFurnace
            | Block::BrewingStand
            | Block::SmoothStone
            | Block::StonePressurePlate
            | Block::LightWeightedPressurePlate
            | Block::HeavyWeightedPressurePlate
    ) || block.ejector_state().is_some()
        || block.observer_state().is_some()
}

fn can_harvest(tool: Block, block: Block) -> bool {
    let required = match block {
        Block::Obsidian => 4,
        Block::DiamondOre | Block::DeepslateDiamondOre | Block::RedstoneOre | Block::DeepslateRedstoneOre => 3,
        Block::IronOre | Block::DeepslateIronOre => 2,
        _ => 1,
    };
    pickaxe_tier(tool) >= required
}

pub(super) fn pickaxe_tier(tool: Block) -> u8 {
    match tool {
        Block::WoodenPickaxe => 1,
        Block::StonePickaxe => 2,
        Block::IronPickaxe => 3,
        Block::DiamondPickaxe => 4,
        _ => 0,
    }
}

fn tool_speed(tool: Block, block: Block) -> f32 {
    if tool == Block::Shears {
        return if block.leaf_item().is_some() {
            15.
        } else if block == Block::Wool {
            5.
        } else {
            1.
        };
    }
    if !requires_tool(block) {
        return 1.;
    }
    f32::from((2 * pickaxe_tier(tool)).max(1))
}

pub(super) fn wears_tool(block: Block, tool: Block) -> bool {
    tool != Block::FlintAndSteel
        && properties(block.item()).is_some_and(|(hardness, _)| hardness > 0. || tool == Block::Shears)
}

pub(super) fn loot(block: Block, tool: Block) -> Option<Block> {
    let block = block.item();
    let (_, default) = properties(block)?;
    if tool == Block::Shears && block.leaf_item().is_some() {
        return Some(block);
    }
    if !requires_tool(block) {
        return (default != Block::Air).then_some(default);
    }
    if !can_harvest(tool, block) {
        return None;
    }
    Some(match block {
        Block::Stone => Block::Cobble,
        Block::IronOre | Block::DeepslateIronOre => Block::RawIron,
        Block::Deepslate => Block::CobbledDeepslate,
        Block::RedstoneOre | Block::DeepslateRedstoneOre => Block::RedstoneDust,
        Block::DiamondOre | Block::DeepslateDiamondOre => Block::Diamond,
        _ => block,
    })
}

fn properties(block: Block) -> Option<(f32, Block)> {
    let (hardness, drops) = match block {
        Block::Air | Block::Bedrock | Block::MovingPiston => return None,
        // Mining uses the item form for all four crop ages.
        Block::NetherWart => (0., Block::Air),
        block if block.water_level().is_some() || block.lava_level().is_some() || block.item_only() => return None,
        Block::Soil | Block::Sand => (0.5, block),
        Block::Gravel => (0.6, block),
        block if block.farmland_moisture().is_some() => (0.6, Block::Soil),
        block if block.grass_plant() || block.wheat_age().is_some() => (0., Block::Air),
        block if block.sugar_cane_age().is_some() => (0., Block::SugarCane),
        Block::BrownMushroom => (0., block),
        Block::Grass => (0.6, Block::Soil),
        Block::PoplarLog | Block::PoplarPlanks | Block::OakLog | Block::OakPlanks => (2., block),
        Block::PoplarSlab | Block::Composter => (2., block),
        block if block.leaf_item().is_some() => (0.2, Block::Air),
        Block::Glass => (0.3, Block::Air),
        Block::Stone => (1.5, Block::Air),
        Block::Netherrack => (0.4, block),
        Block::NetherBricks => (2., block),
        Block::SoulSand => (0.5, block),
        Block::SmoothStone => (2., Block::Air),
        Block::IronOre | Block::RedstoneOre | Block::DiamondOre | Block::Deepslate => (3., Block::Air),
        Block::DeepslateIronOre | Block::DeepslateRedstoneOre | Block::DeepslateDiamondOre => (4.5, Block::Air),
        Block::CobbledDeepslate => (3.5, Block::Air),
        Block::Cobble | Block::Brick => (2., Block::Air),
        Block::Obsidian => (50., Block::Air),
        Block::AmberConcrete => (1.8, Block::Air),
        Block::Wool => (0.8, block),
        Block::Light => (0.3, Block::Air),
        Block::RedstoneLamp => (0.3, block),
        Block::RedstoneBlock => (5., Block::Air),
        Block::Chest | Block::CraftingTable => (2.5, block),
        Block::BrewingStand => (0.5, block),
        Block::Cauldron | Block::Hopper => (2., Block::Air),
        Block::Furnace | Block::BlastFurnace => (3.5, Block::Air),
        block if block.ejector_state().is_some() => (3.5, Block::Air),
        block if block.observer_state().is_some() => (3., Block::Air),
        block if block.piston_state().is_some() => (1.5, block),
        block if block.button_state().is_some() => (0.5, block),
        Block::StonePressurePlate
        | Block::LightWeightedPressurePlate
        | Block::HeavyWeightedPressurePlate => (0.5, Block::Air),
        Block::OakPressurePlate => (0.5, block),
        Block::SlimeBlock
        | Block::HoneyBlock
        | Block::RedstoneDust
        | Block::RepeaterNorth1
        | Block::ComparatorNorth => (0., block),
        Block::LeverFloorNorth | Block::RedstoneTorch => (0.5, block),
        Block::RedShrub | Block::ShelfMushroom => (0., Block::Air),
        _ => return None,
    };
    Some((hardness, drops))
}
