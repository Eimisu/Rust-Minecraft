use rustcraft::world::Block;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Tab {
    #[default]
    Building,
    Equipment,
    Items,
    Nature,
    Search,
}

impl Tab {
    pub const ALL: [Self; 5] = [
        Self::Building,
        Self::Equipment,
        Self::Items,
        Self::Nature,
        Self::Search,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Building => "建筑",
            Self::Equipment => "装备",
            Self::Items => "物品",
            Self::Nature => "自然",
            Self::Search => "搜索",
        }
    }

    pub fn icon(self) -> Option<Block> {
        match self {
            Self::Building => Some(Block::Brick),
            Self::Equipment => Some(Block::IronPickaxe),
            Self::Items => Some(Block::CraftingTable),
            Self::Nature => Some(Block::Grass),
            Self::Search => None,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Entry {
    pub item: Block,
    pub id: &'static str,
    tab: Tab,
}

impl Entry {
    fn vanilla(self) -> bool {
        self.id.starts_with("minecraft:")
    }

    fn matches(self, terms: &str) -> bool {
        terms
            .split_whitespace()
            .all(|term| self.id.contains(term) || self.item.name().contains(term))
    }
}

macro_rules! vanilla_items {
    ($($tab:ident { $($item:ident => $id:literal),* $(,)? })*) => {
        pub const ITEMS: &[Entry] = &[$($(Entry {
            item: Block::$item,
            id: concat!("minecraft:", $id),
            tab: Tab::$tab,
        },)*)*];
    };
}

vanilla_items! {
    Building {
        Deepslate => "deepslate", CobbledDeepslate => "cobbled_deepslate",
        Stone => "stone", SmoothStone => "smooth_stone", Cobble => "cobblestone", Gravel => "gravel", Obsidian => "obsidian", Netherrack => "netherrack", PoplarPlanks => "poplar_planks",
        OakPlanks => "oak_planks", PoplarSlab => "poplar_slab", Brick => "bricks", NetherBricks => "nether_bricks",
        Glass => "glass", Wool => "cyan_wool", AmberConcrete => "orange_concrete", Light => "sea_lantern",
    }
    Equipment {
        WoodenPickaxe => "wooden_pickaxe", StonePickaxe => "stone_pickaxe", IronPickaxe => "iron_pickaxe",
        DiamondPickaxe => "diamond_pickaxe",
        WoodenHoe => "wooden_hoe", Shears => "shears", EmptyBucket => "bucket", Water => "water_bucket",
        MilkBucket => "milk_bucket", Lava => "lava_bucket",
        FlintAndSteel => "flint_and_steel",
        SwiftnessPotion => "potion", SlownessPotion => "potion", WaterBottle => "potion", AwkwardPotion => "potion",
        MundanePotion => "potion", StrengthPotion => "potion",
        Arrow => "arrow", Snowball => "snowball", Apple => "apple", Bread => "bread", SpiderEye => "spider_eye",
    }
    Items {
        GlassBottle => "glass_bottle",
        BrewingStand => "brewing_stand", NetherWart => "nether_wart", Sugar => "sugar",
        FermentedSpiderEye => "fermented_spider_eye", BlazePowder => "blaze_powder", BlazeRod => "blaze_rod",
        CraftingTable => "crafting_table", Furnace => "furnace", BlastFurnace => "blast_furnace", Chest => "chest", Hopper => "hopper",
        Cauldron => "cauldron", Composter => "composter", Stick => "stick", Charcoal => "charcoal",
        Bone => "bone", BoneMeal => "bone_meal", StringItem => "string", RawIron => "raw_iron", IronIngot => "iron_ingot",
        IronNugget => "iron_nugget", Flint => "flint", Diamond => "diamond",
        Wheat => "wheat", RedstoneDust => "redstone", RedstoneBlock => "redstone_block",
        RedstoneLamp => "redstone_lamp", RedstoneTorch => "redstone_torch", LeverFloorNorth => "lever",
        RepeaterNorth1 => "repeater", ComparatorNorth => "comparator", StoneButtonFloorNorth => "stone_button",
        OakButtonFloorNorth => "oak_button", StonePressurePlate => "stone_pressure_plate",
        OakPressurePlate => "oak_pressure_plate", LightWeightedPressurePlate => "light_weighted_pressure_plate",
        HeavyWeightedPressurePlate => "heavy_weighted_pressure_plate", ObserverNorth => "observer",
        PistonNorth => "piston", StickyPistonNorth => "sticky_piston", SlimeBlock => "slime_block",
        HoneyBlock => "honey_block", DispenserNorth => "dispenser", DropperNorth => "dropper",
    }
    Nature {
        SoulSand => "soul_sand",
        Grass => "grass_block", Soil => "dirt", Sand => "sand", IronOre => "iron_ore", RedstoneOre => "redstone_ore",
        DeepslateIronOre => "deepslate_iron_ore", DeepslateRedstoneOre => "deepslate_redstone_ore",
        DiamondOre => "diamond_ore", DeepslateDiamondOre => "deepslate_diamond_ore",
        OakLog => "oak_log", PoplarLog => "poplar_log", OakLeaves => "oak_leaves",
        PoplarLeaves => "yellow_poplar_leaves", OrangePoplarLeaves => "orange_poplar_leaves",
        RedPoplarLeaves => "red_poplar_leaves", OakSapling => "oak_sapling", PoplarSapling => "poplar_sapling",
        RedShrub => "red_shrub", ShelfMushroom => "shelf_mushroom", ShortGrass => "short_grass",
        BrownMushroom => "brown_mushroom",
        WheatSeeds => "wheat_seeds", SugarCane => "sugar_cane", Dandelion => "dandelion", Poppy => "poppy", AzureBluet => "azure_bluet",
    }
}

pub fn filtered(entries: &[Entry], tab: Tab, query: &str, output: &mut Vec<Entry>) {
    output.clear();
    if tab == Tab::Search {
        let query = query.to_lowercase();
        // Keep extension entries after the vanilla results, even when their names match.
        for vanilla in [true, false] {
            output.extend(entries.iter().copied().filter(|entry| {
                entry.vanilla() == vanilla && (query.trim().is_empty() || entry.matches(&query))
            }));
        }
    } else {
        output.extend(
            entries
                .iter()
                .copied()
                .filter(|entry| entry.vanilla() && entry.tab == tab),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustcraft::world::PALETTE;
    use std::collections::BTreeSet;

    #[test]
    fn catalog_covers_each_builtin_item_exactly_once() {
        let classified: BTreeSet<_> = ITEMS.iter().map(|entry| entry.item as u16).collect();
        assert_eq!(classified.len(), ITEMS.len());
        assert_eq!(
            classified,
            PALETTE.into_iter().map(|block| block as u16).collect()
        );
    }

    #[test]
    fn extension_items_are_search_only_and_follow_vanilla_matches() {
        let entries = [
            Entry {
                item: Block::IronPickaxe,
                id: "example:iron_pickaxe",
                tab: Tab::Equipment,
            },
            Entry {
                item: Block::IronPickaxe,
                id: "minecraft:iron_pickaxe",
                tab: Tab::Equipment,
            },
            Entry {
                item: Block::IronIngot,
                id: "minecraft:iron_ingot",
                tab: Tab::Items,
            },
        ];
        let mut found = Vec::new();
        filtered(&entries, Tab::Equipment, "", &mut found);
        assert_eq!(
            found.iter().map(|entry| entry.id).collect::<Vec<_>>(),
            ["minecraft:iron_pickaxe"]
        );
        for query in ["铁镐", "IRON PIck", "iron_pickaxe"] {
            filtered(&entries, Tab::Search, query, &mut found);
            assert_eq!(
                found.iter().map(|entry| entry.id).collect::<Vec<_>>(),
                ["minecraft:iron_pickaxe", "example:iron_pickaxe"]
            );
        }
    }
}
