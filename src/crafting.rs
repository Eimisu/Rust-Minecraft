use crate::world::{Block, ItemStack};

pub const GRID_SIZE: usize = 9;
pub const BACKPACK_CELLS: [usize; 4] = [0, 1, 3, 4];

pub fn backpack_recipe(output: Block) -> Option<[Block; 4]> {
    use Block::*;
    Some(match output {
        PoplarPlanks => [PoplarLog, Air, Air, Air],
        OakPlanks => [OakLog, Air, Air, Air],
        BoneMeal => [Bone, Air, Air, Air],
        BlazePowder => [BlazeRod, Air, Air, Air],
        Sugar => [SugarCane, Air, Air, Air],
        FermentedSpiderEye => [SpiderEye, BrownMushroom, Sugar, Air],
        FlintAndSteel => [Flint, IronIngot, Air, Air],
        IronNugget => [IronIngot, Air, Air, Air],
        Stick => [PoplarPlanks, Air, PoplarPlanks, Air],
        CraftingTable => [PoplarPlanks; 4],
        Shears => [Air, IronIngot, IronIngot, Air],
        _ => return None,
    })
}

pub fn requires_workbench(output: Block) -> bool {
    use Block::*;
    matches!(
        output,
        Bread
            | PoplarSlab
            | WoodenHoe
            | Composter
            | Furnace
            | BlastFurnace
            | IronIngot
            | WoodenPickaxe
            | StonePickaxe
            | IronPickaxe
            | DiamondPickaxe
            | GlassBottle
            | BrewingStand
    )
}

pub fn backpack_recipe_output(pattern: [Block; 4]) -> Option<ItemStack> {
    let mut grid = [None; GRID_SIZE];
    for (cell, item) in BACKPACK_CELLS.into_iter().zip(pattern) {
        grid[cell] = (item != Block::Air).then(|| ItemStack::new(item, 1));
    }
    result(&grid, 2)
}

pub fn result(grid: &[Option<ItemStack>; GRID_SIZE], size: usize) -> Option<ItemStack> {
    let mut left = 3;
    let mut top = 3;
    let mut right = 0;
    let mut bottom = 0;
    for (slot, stack) in grid.iter().enumerate() {
        if stack.is_some() {
            let (x, y) = (slot % 3, slot / 3);
            if x >= size || y >= size {
                return None;
            }
            left = left.min(x);
            top = top.min(y);
            right = right.max(x + 1);
            bottom = bottom.max(y + 1);
        }
    }
    if right == 0 {
        return None;
    }
    let item =
        |x: usize, y: usize| grid[(top + y) * 3 + left + x].map_or(Block::Air, |stack| stack.item);
    use Block::*;
    let mut ingredients = grid.iter().flatten().map(|stack| stack.item);
    if matches!((ingredients.next(), ingredients.next(), ingredients.next()),
        (Some(Flint), Some(IronIngot), None) | (Some(IronIngot), Some(Flint), None))
    {
        return Some(ItemStack::new(FlintAndSteel, 1));
    }
    let mut eye_ingredients = [false; 3];
    let fermented_eye = grid.iter().flatten().all(|stack| {
        let index = match stack.item {
            SpiderEye => 0,
            BrownMushroom => 1,
            Sugar => 2,
            _ => return false,
        };
        !std::mem::replace(&mut eye_ingredients[index], true)
    });
    if fermented_eye && eye_ingredients.into_iter().all(|present| present) {
        return Some(ItemStack::new(FermentedSpiderEye, 1));
    }
    let stone_material = |block| matches!(block, Cobble | CobbledDeepslate);
    let output = match (right - left, bottom - top) {
        (1, 1) if item(0, 0) == PoplarLog => ItemStack::new(PoplarPlanks, 4),
        (1, 1) if item(0, 0) == OakLog => ItemStack::new(OakPlanks, 4),
        (1, 1) if item(0, 0) == Bone => ItemStack::new(BoneMeal, 3),
        (1, 1) if item(0, 0) == BlazeRod => ItemStack::new(BlazePowder, 2),
        (1, 1) if item(0, 0) == SugarCane => ItemStack::new(Sugar, 1),
        (1, 1) if item(0, 0) == IronIngot => ItemStack::new(IronNugget, 9),
        (1, 2)
            if [0, 1]
                .into_iter()
                .all(|y| matches!(item(0, y), PoplarPlanks | OakPlanks)) =>
        {
            ItemStack::new(Stick, 4)
        }
        (3, 1) if (0..3).all(|x| item(x, 0) == Wheat) => ItemStack::new(Bread, 1),
        (3, 1) if (0..3).all(|x| item(x, 0) == PoplarPlanks) => ItemStack::new(PoplarSlab, 6),
        (3, 2) if item(1, 0) == BlazeRod && item(0, 0) == Air && item(2, 0) == Air
            && (0..3).all(|x| stone_material(item(x, 1))) => ItemStack::new(BrewingStand, 1),
        (3, 2) if item(0, 0) == Glass && item(2, 0) == Glass && item(1, 1) == Glass
            && item(1, 0) == Air && item(0, 1) == Air && item(2, 1) == Air =>
        {
            ItemStack::new(GlassBottle, 3)
        }
        (2, 3) if item(0, 0) == PoplarPlanks && item(1, 0) == PoplarPlanks => {
            let handle = usize::from(item(1, 1) == Stick);
            if (1..=2).any(|row| item(handle, row) != Stick || item(1 - handle, row) != Air) {
                return None;
            }
            ItemStack::new(WoodenHoe, 1)
        }
        (2, 2)
            if (0..4).all(|cell| matches!(item(cell % 2, cell / 2), PoplarPlanks | OakPlanks)) =>
        {
            ItemStack::new(CraftingTable, 1)
        }
        (2, 2)
            if [0, 1].into_iter().any(|diagonal| {
                item(diagonal, 0) == IronIngot
                    && item(1 - diagonal, 1) == IronIngot
                    && item(1 - diagonal, 0) == Air
                    && item(diagonal, 1) == Air
            }) =>
        {
            ItemStack::new(Shears, 1)
        }
        (3, 3)
            if [1, 4]
                .into_iter()
                .all(|slot| item(slot % 3, slot / 3) == Air)
                && [0, 2, 3, 5, 6, 7, 8]
                    .into_iter()
                    .all(|slot| item(slot % 3, slot / 3) == PoplarSlab) =>
        {
            ItemStack::new(Composter, 1)
        }
        (3, 3)
            if item(1, 1) == Air
                && (0..9)
                    .filter(|&slot| slot != 4)
                    .all(|slot| stone_material(item(slot % 3, slot / 3))) =>
        {
            ItemStack::new(Furnace, 1)
        }
        (3, 3)
            if item(1, 1) == Furnace
                && [0, 1, 2, 3, 5].into_iter().all(|slot| item(slot % 3, slot / 3) == IronIngot)
                && (0..3).all(|x| item(x, 2) == SmoothStone) =>
        {
            ItemStack::new(BlastFurnace, 1)
        }
        (3, 3) if (0..9).all(|slot| item(slot % 3, slot / 3) == IronNugget) => {
            ItemStack::new(IronIngot, 1)
        }
        (3, 3) if (1..3).all(|y| item(0, y) == Air && item(1, y) == Stick && item(2, y) == Air) => {
            let materials = [item(0, 0), item(1, 0), item(2, 0)];
            let pickaxe = match materials {
                [PoplarPlanks, PoplarPlanks, PoplarPlanks] => WoodenPickaxe,
                [IronIngot, IronIngot, IronIngot] => IronPickaxe,
                [Diamond, Diamond, Diamond] => DiamondPickaxe,
                blocks if blocks.into_iter().all(stone_material) => StonePickaxe,
                _ => return None,
            };
            ItemStack::new(pickaxe, 1)
        }
        _ => return None,
    };
    Some(output)
}

pub fn consume(grid: &mut [Option<ItemStack>; GRID_SIZE]) {
    for cell in grid {
        if let Some(mut stack) = *cell {
            stack.count -= 1;
            *cell = (stack.count > 0).then_some(stack);
        }
    }
}
