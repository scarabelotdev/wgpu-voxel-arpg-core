use serde::Deserialize;
use std::path::Path;

pub type BlockId = u16;

pub const BLOCK_AIR: BlockId = 0;
pub const BLOCK_GRASS: BlockId = 1;
pub const BLOCK_DIRT: BlockId = 2;
pub const BLOCK_STONE: BlockId = 3;
pub const BLOCK_DEEP_SLATE: BlockId = 4;
pub const BLOCK_SAND: BlockId = 5;
pub const BLOCK_SNOW: BlockId = 6;
pub const BLOCK_WOOD: BlockId = 7;
pub const BLOCK_LEAVES: BlockId = 8;
pub const BLOCK_COPPER_ORE: BlockId = 9;
pub const BLOCK_IRON_ORE: BlockId = 10;
pub const BLOCK_VOID_OBSIDIAN: BlockId = 11;
pub const BLOCK_RUNIC_GOLD: BlockId = 12;
pub const BLOCK_EMBER_TORCH: BlockId = 13;
pub const BLOCK_AETHER_CRYSTAL: BlockId = 14;
pub const BLOCK_CRIMSON_BREACH: BlockId = 15;
pub const BLOCK_LIFE_CRYSTAL: BlockId = 16;
pub const BLOCK_WATER: BlockId = 17;
pub const BLOCK_MAGMA: BlockId = 18;
pub const BLOCK_MOSSY_STONE: BlockId = 19;
pub const BLOCK_MUSHROOM_GRASS: BlockId = 20;
pub const BLOCK_MUSHROOM_STEM: BlockId = 21;
pub const BLOCK_MUSHROOM_CAP: BlockId = 22;
pub const BLOCK_MUSHROOM_GILLS: BlockId = 23;
pub const BLOCK_BLOSSOM_LEAVES: BlockId = 24;
pub const BLOCK_AUTUMN_GRASS: BlockId = 25;
pub const BLOCK_AUTUMN_LEAVES: BlockId = 26;
pub const BLOCK_BAMBOO: BlockId = 27;
pub const BLOCK_TORII_RED: BlockId = 28;
pub const BLOCK_PAPER_LANTERN: BlockId = 29;
pub const BLOCK_CAMPFIRE_EMBER: BlockId = 30;
pub const BLOCK_ROOF_THATCH: BlockId = 31;
pub const BLOCK_SWAMP_GRASS: BlockId = 32;
pub const BLOCK_JUNGLE_GRASS: BlockId = 33;
pub const BLOCK_TERRACOTTA: BlockId = 34;
pub const BLOCK_GLACIER_ICE: BlockId = 35;
pub const BLOCK_VOLCANIC_BASALT: BlockId = 36;
pub const BLOCK_CORAL_SAND: BlockId = 37;
pub const BLOCK_BOG_LANTERN: BlockId = 38;

const EMBEDDED_BLOCKS_RON: &str = include_str!("../../../data/blocks.ron");

#[derive(Debug, Clone, Deserialize)]
pub struct BlockDatabase {
    pub blocks: Vec<BlockDef>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BlockDef {
    pub id: BlockId,
    pub name: String,
    pub color: (u8, u8, u8),
    pub solid: bool,
    pub opaque: bool,
    pub pickaxe_tier: u8,
    pub emission: (u8, u8, u8),
}

#[derive(Debug, Clone)]
pub struct BlockInfo {
    pub id: BlockId,
    pub name: String,
    pub color: [u8; 3],
    pub color_rgb565: u16,
    pub solid: bool,
    pub opaque: bool,
    pub pickaxe_tier: u8,
    pub emission: [u8; 3],
    pub is_emissive: bool,
}

#[derive(Debug, Clone)]
pub struct BlockRegistry {
    table: Vec<BlockInfo>,
}

impl BlockRegistry {
    pub fn load_or_embedded<P: AsRef<Path>>(path: P) -> Self {
        let ron_text = std::fs::read_to_string(path).unwrap_or_else(|_| EMBEDDED_BLOCKS_RON.to_string());
        Self::from_ron_str(&ron_text).unwrap_or_else(|_| {
            Self::from_ron_str(EMBEDDED_BLOCKS_RON).expect("embedded blocks.ron must be valid")
        })
    }

    pub fn from_ron_str(src: &str) -> Result<Self, ron::error::SpannedError> {
        let db: BlockDatabase = ron::from_str(src)?;
        let max_id = db.blocks.iter().map(|b| b.id as usize).max().unwrap_or(0);
        let default_air = BlockInfo {
            id: 0,
            name: "Air".to_string(),
            color: [0, 0, 0],
            color_rgb565: 0,
            solid: false,
            opaque: false,
            pickaxe_tier: 0,
            emission: [0, 0, 0],
            is_emissive: false,
        };
        let mut table = vec![default_air; max_id + 1];
        for b in db.blocks {
            let em = [b.emission.0.min(15), b.emission.1.min(15), b.emission.2.min(15)];
            let is_emissive = em[0] > 0 || em[1] > 0 || em[2] > 0;
            table[b.id as usize] = BlockInfo {
                id: b.id,
                name: b.name,
                color: [b.color.0, b.color.1, b.color.2],
                color_rgb565: rgb8_to_rgb565(b.color.0, b.color.1, b.color.2),
                solid: b.solid,
                opaque: b.opaque,
                pickaxe_tier: b.pickaxe_tier,
                emission: em,
                is_emissive,
            };
        }
        Ok(Self { table })
    }

    #[inline]
    pub fn get(&self, id: BlockId) -> &BlockInfo {
        self.table.get(id as usize).unwrap_or(&self.table[0])
    }

    #[inline]
    pub fn is_solid(&self, id: BlockId) -> bool {
        self.get(id).solid
    }

    #[inline]
    pub fn is_opaque(&self, id: BlockId) -> bool {
        self.get(id).opaque
    }

    pub fn len(&self) -> usize {
        self.table.len()
    }

    pub fn is_empty(&self) -> bool {
        self.table.is_empty()
    }
}

#[inline]
pub fn rgb8_to_rgb565(r: u8, g: u8, b: u8) -> u16 {
    let r5 = (r as u16) >> 3;
    let g6 = (g as u16) >> 2;
    let b5 = (b as u16) >> 3;
    (r5 << 11) | (g6 << 5) | b5
}
