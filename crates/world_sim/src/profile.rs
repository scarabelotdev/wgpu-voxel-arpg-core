//! Persistência local de Heróis e Mundos (estilo Terraria: herói livre entre mundos) em formato RON.

use crate::blocks::{
    BlockId, BLOCK_AETHER_CRYSTAL, BLOCK_EMBER_TORCH, BLOCK_RUNIC_GOLD, BLOCK_STONE,
    BLOCK_VOID_OBSIDIAN, BLOCK_WOOD,
};
use crate::world_gen::WorldSize;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HeroClass {
    Warrior,
    Rogue,
    Mage,
    Summoner,
}

impl HeroClass {
    pub const ALL: [HeroClass; 4] = [
        HeroClass::Warrior,
        HeroClass::Rogue,
        HeroClass::Mage,
        HeroClass::Summoner,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            HeroClass::Warrior => "WARRIOR",
            HeroClass::Rogue => "ARCHER",
            HeroClass::Mage => "MAGE",
            HeroClass::Summoner => "SUMMONER",
        }
    }

    pub const fn subtitle(self) -> &'static str {
        match self {
            HeroClass::Warrior => "GREATSWORD / EMBER WAVE",
            HeroClass::Rogue => "RECURVE BOW / ARROWS",
            HeroClass::Mage => "ARCANE STAFF / BOLTS",
            HeroClass::Summoner => "SPIRIT / VOID WISPS",
        }
    }

    pub const fn accent_rgb(self) -> [f32; 3] {
        match self {
            HeroClass::Warrior => [0.90, 0.34, 0.28],  // Carmesim/Brasa
            HeroClass::Rogue => [0.24, 0.85, 0.72],    // Esmeralda Sombria
            HeroClass::Mage => [0.32, 0.74, 1.00],     // Ciano Arcano
            HeroClass::Summoner => [0.76, 0.44, 0.98], // Violeta do Vazio
        }
    }

    /// (power, range, mobility) normalizado 0..1 para o card de estatísticas na criação de herói.
    pub const fn stats(self) -> (f32, f32, f32) {
        match self {
            HeroClass::Warrior => (0.92, 0.42, 0.70),
            HeroClass::Rogue => (0.76, 0.94, 0.92),
            HeroClass::Mage => (0.90, 0.96, 0.68),
            HeroClass::Summoner => (0.82, 0.86, 0.78),
        }
    }

    pub const fn skill_desc(self) -> &'static str {
        match self {
            HeroClass::Warrior => "LMB: 3-HIT COMBO + EMBER SLASH",
            HeroClass::Rogue => "LMB: RECURVE BOW + STICKING ARROWS",
            HeroClass::Mage => "LMB: ARCANE BOLT + MAGIC BURST",
            HeroClass::Summoner => "LMB: TWIN SPIRALING VOID WISPS",
        }
    }
}

/// Especialização (Subclasse) desbloqueada a partir do Level 3 — 2 por classe!
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum HeroSubclass {
    #[default]
    None,
    // Warrior
    Berserker,
    Paladin,
    // Rogue (Archer)
    RangerSniper,
    Windstrider,
    // Mage
    Pyromancer,
    Cryomancer,
    // Summoner
    NecroVoid,
    SpiritHealer,
}

impl HeroSubclass {
    pub const fn options_for(class: HeroClass) -> [HeroSubclass; 2] {
        match class {
            HeroClass::Warrior => [HeroSubclass::Berserker, HeroSubclass::Paladin],
            HeroClass::Rogue => [HeroSubclass::RangerSniper, HeroSubclass::Windstrider],
            HeroClass::Mage => [HeroSubclass::Pyromancer, HeroSubclass::Cryomancer],
            HeroClass::Summoner => [HeroSubclass::NecroVoid, HeroSubclass::SpiritHealer],
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            HeroSubclass::None => "ADVENTURER",
            HeroSubclass::Berserker => "BERSERKER",
            HeroSubclass::Paladin => "PALADIN",
            HeroSubclass::RangerSniper => "RANGER SNIPER",
            HeroSubclass::Windstrider => "WINDSTRIDER",
            HeroSubclass::Pyromancer => "PYROMANCER",
            HeroSubclass::Cryomancer => "CRYOMANCER",
            HeroSubclass::NecroVoid => "NECRO-VOID",
            HeroSubclass::SpiritHealer => "SPIRIT HEALER",
        }
    }

    pub const fn desc(self) -> &'static str {
        match self {
            HeroSubclass::None => "UNLOCK AT LV.3",
            HeroSubclass::Berserker => "WIDER WHIRLWIND + LIFESTEAL ON HIT",
            HeroSubclass::Paladin => "LIGHT SHIELD + CO-OP AOE HEAL ON [E]",
            HeroSubclass::RangerSniper => "HIGH-CRIT PIERCING POWER ARROWS",
            HeroSubclass::Windstrider => "5-ARROW VOLLEY + GLIDER & MOVE BOOST",
            HeroSubclass::Pyromancer => "EXPLOSIVE FIREBALLS & BLAZING NOVA",
            HeroSubclass::Cryomancer => "ICE SHARDS & FROST NOVA SLOWING FOES",
            HeroSubclass::NecroVoid => "EXTRA SHADOW WISPS + DARK VORTEX",
            HeroSubclass::SpiritHealer => "HEALING PULSE RESTORES HERO + CO-OP ALLY",
        }
    }
}

/// Raridade ARPG de Equipamentos (Cube World / Diablo style!)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum GearRarity {
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
}

impl GearRarity {
    pub const fn name(self) -> &'static str {
        match self {
            GearRarity::Common => "COMMON",
            GearRarity::Uncommon => "UNCOMMON",
            GearRarity::Rare => "RARE",
            GearRarity::Epic => "EPIC",
            GearRarity::Legendary => "LEGENDARY",
        }
    }

    pub const fn color_rgba(self) -> [f32; 4] {
        match self {
            GearRarity::Common => [0.84, 0.86, 0.90, 1.0],
            GearRarity::Uncommon => [0.34, 0.92, 0.52, 1.0],
            GearRarity::Rare => [0.30, 0.78, 1.00, 1.0],
            GearRarity::Epic => [0.82, 0.42, 1.00, 1.0],
            GearRarity::Legendary => [1.00, 0.76, 0.22, 1.0],
        }
    }

    pub const fn color_rgb(self) -> [f32; 3] {
        let c = self.color_rgba();
        [c[0], c[1], c[2]]
    }

    pub const fn stat_mult(self) -> f32 {
        match self {
            GearRarity::Common => 1.0,
            GearRarity::Uncommon => 1.25,
            GearRarity::Rare => 1.55,
            GearRarity::Epic => 1.95,
            GearRarity::Legendary => 2.50,
        }
    }

    pub const fn visual_tier(self) -> u8 {
        match self {
            GearRarity::Common => 0,
            GearRarity::Uncommon => 1,
            GearRarity::Rare => 2,
            GearRarity::Epic => 3,
            GearRarity::Legendary => 4,
        }
    }

    pub const fn salvage_gold(self) -> u32 {
        match self {
            GearRarity::Common => 8,
            GearRarity::Uncommon => 16,
            GearRarity::Rare => 30,
            GearRarity::Epic => 55,
            GearRarity::Legendary => 110,
        }
    }
}

/// Os 6 slots de equipamento reais visíveis no Paperdoll e no Boneco 3D!
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GearSlot {
    Weapon,
    Helm,
    Chest,
    Accessory,
    Wings,
    Pickaxe,
}

impl GearSlot {
    pub const ALL: [GearSlot; 6] = [
        GearSlot::Weapon,
        GearSlot::Helm,
        GearSlot::Chest,
        GearSlot::Accessory,
        GearSlot::Wings,
        GearSlot::Pickaxe,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            GearSlot::Weapon => "WEAPON",
            GearSlot::Helm => "HELM",
            GearSlot::Chest => "CHEST",
            GearSlot::Accessory => "ACCESSORY",
            GearSlot::Wings => "WINGS",
            GearSlot::Pickaxe => "PICKAXE",
        }
    }
}

/// Efeitos únicos de combate e exploração em equipamentos (Rare+ e Lendários!).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ItemEffect {
    #[default]
    None,
    /// Cura 10% do dano causado em ataques (mínimo +2 HP)
    Vampiric,
    /// 28% de chance ao acertar de disparar raio em cadeia (55% DMG) no inimigo próximo
    ChainLightning,
    /// Aplica Slow gelado (2.5s) ao acertar — ativa combo Shatter!
    Frostbite,
    /// Acertos críticos disparam explosão de fogo AoE (45% DMG em 4.8m)
    EmberNova,
    /// +8% velocidade de movimento e -14% cooldown de ataque básico
    Swiftwind,
    /// Ao sofrer dano, dispara onda de espinhos dourados (25% poder) repelindo inimigos
    AegisWard,
}

impl ItemEffect {
    pub const fn name(self) -> &'static str {
        match self {
            ItemEffect::None => "",
            ItemEffect::Vampiric => "VAMPIRIC LEECH",
            ItemEffect::ChainLightning => "STORM ARC",
            ItemEffect::Frostbite => "FROSTBITE EDGE",
            ItemEffect::EmberNova => "EMBER NOVA",
            ItemEffect::Swiftwind => "SWIFTWIND",
            ItemEffect::AegisWard => "AEGIS THORNS",
        }
    }

    pub const fn desc(self) -> &'static str {
        match self {
            ItemEffect::None => "",
            ItemEffect::Vampiric => "Heals 10% of hit damage",
            ItemEffect::ChainLightning => "28% chance on hit to zap nearby foe",
            ItemEffect::Frostbite => "Chills foes for 2.5s (Shatter combo)",
            ItemEffect::EmberNova => "Crits erupt in a 4.8m fire blast",
            ItemEffect::Swiftwind => "+8% move speed & -14% attack cooldown",
            ItemEffect::AegisWard => "Reflects golden shockwave when struck",
        }
    }

    pub const fn color_rgba(self) -> [f32; 4] {
        match self {
            ItemEffect::None => [0.70, 0.70, 0.74, 1.0],
            ItemEffect::Vampiric => [0.96, 0.34, 0.44, 1.0],
            ItemEffect::ChainLightning => [0.40, 0.88, 1.00, 1.0],
            ItemEffect::Frostbite => [0.56, 0.90, 1.00, 1.0],
            ItemEffect::EmberNova => [1.00, 0.56, 0.22, 1.0],
            ItemEffect::Swiftwind => [0.46, 0.96, 0.68, 1.0],
            ItemEffect::AegisWard => [1.00, 0.84, 0.36, 1.0],
        }
    }

    pub fn roll(slot: GearSlot, rarity: GearRarity, seed: u64) -> Self {
        let qualifies = match rarity {
            GearRarity::Common => false,
            GearRarity::Uncommon => (seed % 3) == 0 && matches!(slot, GearSlot::Weapon | GearSlot::Accessory | GearSlot::Chest),
            GearRarity::Rare | GearRarity::Epic | GearRarity::Legendary => true,
        };
        if !qualifies {
            return ItemEffect::None;
        }
        let h = ((seed >> 5) ^ (seed.wrapping_mul(0x9E37_79B9))) as usize;
        match slot {
            GearSlot::Weapon => match h % 4 {
                0 => ItemEffect::Vampiric,
                1 => ItemEffect::ChainLightning,
                2 => ItemEffect::Frostbite,
                _ => ItemEffect::EmberNova,
            },
            GearSlot::Chest | GearSlot::Helm => match h % 3 {
                0 => ItemEffect::AegisWard,
                1 => ItemEffect::Vampiric,
                _ => ItemEffect::Swiftwind,
            },
            GearSlot::Accessory => match h % 5 {
                0 => ItemEffect::Swiftwind,
                1 => ItemEffect::ChainLightning,
                2 => ItemEffect::EmberNova,
                3 => ItemEffect::Vampiric,
                _ => ItemEffect::AegisWard,
            },
            GearSlot::Wings => ItemEffect::Swiftwind,
            GearSlot::Pickaxe => ItemEffect::None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct GearItem {
    pub slot: GearSlot,
    pub rarity: GearRarity,
    pub power_level: u16,
    pub visual_style: u8, // 0..=4 paleta/tier visual 3D
    pub name: String,
    pub atk_bonus: i16,
    pub hp_bonus: i16,
    pub def_pct: u8,
    pub crit_pct: u8,
    pub spd_pct: u8,
    #[serde(default)]
    pub effect: ItemEffect,
}

impl Default for GearItem {
    fn default() -> Self {
        Self {
            slot: GearSlot::Weapon,
            rarity: GearRarity::Common,
            power_level: 10,
            visual_style: 0,
            name: "STARTER BLADE".to_string(),
            atk_bonus: 4,
            hp_bonus: 0,
            def_pct: 0,
            crit_pct: 0,
            spd_pct: 0,
            effect: ItemEffect::None,
        }
    }
}

impl GearItem {
    pub fn total_score(&self) -> u32 {
        let atk = self.atk_bonus.max(0) as u32 * 3;
        let hp = self.hp_bonus.max(0) as u32;
        let def = self.def_pct as u32 * 4;
        let crit = self.crit_pct as u32 * 4;
        let spd = self.spd_pct as u32 * 3;
        (self.power_level as u32) + atk + hp / 2 + def + crit + spd
    }

    pub fn stat_summary(&self) -> String {
        let mut parts = Vec::new();
        if self.atk_bonus > 0 {
            parts.push(format!("+{} ATK", self.atk_bonus));
        }
        if self.hp_bonus > 0 {
            parts.push(format!("+{} HP", self.hp_bonus));
        }
        if self.def_pct > 0 {
            parts.push(format!("+{}% DEF", self.def_pct));
        }
        if self.crit_pct > 0 {
            parts.push(format!("+{}% CRIT", self.crit_pct));
        }
        if self.spd_pct > 0 {
            parts.push(format!("+{}% SPD", self.spd_pct));
        }
        if parts.is_empty() {
            format!("PWR {}", self.power_level)
        } else {
            parts.join("  |  ")
        }
    }

    pub fn from_forged_tier(slot: GearSlot, tier: u8, class: HeroClass) -> Self {
        let t = tier.min(4);
        let rarity = match t {
            0 => GearRarity::Common,
            1 => GearRarity::Uncommon,
            2 => GearRarity::Rare,
            3 => GearRarity::Epic,
            _ => GearRarity::Legendary,
        };
        let mat = match t {
            1 => "COPPER",
            2 => "IRON",
            3 => "AETHER",
            4 => "RUNIC GOLD",
            _ => "STARTER",
        };
        match slot {
            GearSlot::Weapon => {
                let w = match class {
                    HeroClass::Warrior => "GREATSWORD",
                    HeroClass::Rogue => "RECURVE BOW",
                    HeroClass::Mage => "ARCANE STAFF",
                    HeroClass::Summoner => "ASTRAL SCEPTER",
                };
                let atk = [6, 14, 24, 38, 56][t as usize];
                let crit = [2, 4, 6, 9, 14][t as usize];
                Self {
                    slot,
                    rarity,
                    power_level: (10 + t as u16 * 18),
                    visual_style: t,
                    name: format!("{mat} {w}"),
                    atk_bonus: atk,
                    hp_bonus: 0,
                    def_pct: 0,
                    crit_pct: crit,
                    spd_pct: 0,
                    effect: if t >= 3 {
                        match class {
                            HeroClass::Warrior => ItemEffect::EmberNova,
                            HeroClass::Rogue => ItemEffect::ChainLightning,
                            HeroClass::Mage => ItemEffect::Frostbite,
                            HeroClass::Summoner => ItemEffect::Vampiric,
                        }
                    } else {
                        ItemEffect::None
                    },
                }
            }
            GearSlot::Helm => {
                let h = match class {
                    HeroClass::Warrior => "GREATHELM",
                    HeroClass::Rogue => "RANGER HOOD",
                    HeroClass::Mage => "ARCANE HAT",
                    HeroClass::Summoner => "VOID CROWN",
                };
                Self {
                    slot,
                    rarity,
                    power_level: (8 + t as u16 * 15),
                    visual_style: t,
                    name: format!("{mat} {h}"),
                    atk_bonus: (t as i16) * 2,
                    hp_bonus: [12, 24, 42, 65, 95][t as usize],
                    def_pct: [2, 4, 6, 9, 12][t as usize],
                    crit_pct: [0, 1, 2, 4, 6][t as usize],
                    spd_pct: 0,
                    effect: if t >= 4 { ItemEffect::AegisWard } else { ItemEffect::None },
                }
            }
            GearSlot::Chest => Self {
                slot,
                rarity,
                power_level: (10 + t as u16 * 18),
                visual_style: t,
                name: format!("{mat} CUIRASS"),
                atk_bonus: 0,
                hp_bonus: [20, 42, 70, 105, 150][t as usize],
                def_pct: [3, 6, 10, 14, 19][t as usize],
                crit_pct: 0,
                spd_pct: 0,
                effect: if t >= 3 { ItemEffect::AegisWard } else { ItemEffect::None },
            },
            GearSlot::Accessory => Self {
                slot,
                rarity,
                power_level: (8 + t as u16 * 15),
                visual_style: t,
                name: format!("{mat} SIGNET"),
                atk_bonus: [3, 7, 12, 18, 28][t as usize],
                hp_bonus: [10, 20, 32, 48, 70][t as usize],
                def_pct: 0,
                crit_pct: [3, 5, 8, 12, 16][t as usize],
                spd_pct: [2, 4, 6, 9, 12][t as usize],
                effect: if t >= 3 { ItemEffect::Swiftwind } else { ItemEffect::None },
            },
            GearSlot::Wings => {
                let wname = match t {
                    1 => "LEAF MEADOW WINGS",
                    2 => "SKY FEATHER WINGS",
                    3 => "AETHER CRYSTAL WINGS",
                    4 => "PHOENIX VOID WINGS",
                    _ => "ADVENTURER GLIDER",
                };
                Self {
                    slot,
                    rarity,
                    power_level: (8 + t as u16 * 16),
                    visual_style: t,
                    name: wname.to_string(),
                    atk_bonus: 0,
                    hp_bonus: (t as i16) * 12,
                    def_pct: 0,
                    crit_pct: 0,
                    spd_pct: [0, 6, 12, 18, 26][t as usize],
                    effect: if t >= 3 { ItemEffect::Swiftwind } else { ItemEffect::None },
                }
            }
            GearSlot::Pickaxe => Self {
                slot,
                rarity,
                power_level: (8 + t as u16 * 14),
                visual_style: t,
                name: format!("{mat} PICKAXE"),
                atk_bonus: [2, 5, 9, 14, 22][t as usize],
                hp_bonus: 0,
                def_pct: 0,
                crit_pct: 0,
                spd_pct: 0,
                effect: ItemEffect::None,
            },
        }
    }

    /// Gera um drop ARPG temático real para inimigos, elites, baús e World Bosses!
    pub fn generate_drop(
        slot: GearSlot,
        rarity: GearRarity,
        zone_lv: u32,
        class: HeroClass,
        seed: u64,
    ) -> Self {
        let prefixes = [
            "VERDANT", "SUNFORGED", "SHADOW", "FROSTBORN", "EMBER", "AETHER", "RUNIC", "CELESTIAL",
            "VOLCANIC", "EMERALD", "PHARAOH", "VOID",
        ];
        let pfx = prefixes[(seed as usize) % prefixes.len()];
        let mult = rarity.stat_mult();
        let lv = zone_lv.max(1) as f32;
        let pwr = ((10.0 + lv * 4.5) * mult).round() as u16;
        let style = rarity.visual_tier();

        match slot {
            GearSlot::Weapon => {
                let nouns = match class {
                    HeroClass::Warrior => ["GREATSWORD", "CLAYMORE", "RUNEBLADE", "WARAXE"],
                    HeroClass::Rogue => ["RECURVE BOW", "LONGBOW", "WINDBOW", "HUNTER BOW"],
                    HeroClass::Mage => ["ARCANE STAFF", "FROST STAFF", "STARROD", "SOLAR STAFF"],
                    HeroClass::Summoner => ["VOID SCEPTER", "SOUL CROZIER", "ASTRAL ORB", "REAPER ROD"],
                };
                let noun = nouns[((seed >> 6) as usize) % nouns.len()];
                let atk = ((7.0 + lv * 2.4) * mult).round() as i16;
                let crit = ((2.0 + lv * 0.35) * mult).round().min(28.0) as u8;
                Self {
                    slot,
                    rarity,
                    power_level: pwr,
                    visual_style: style,
                    name: format!("{pfx} {noun}"),
                    atk_bonus: atk,
                    hp_bonus: if rarity >= GearRarity::Epic { (lv * 3.0) as i16 } else { 0 },
                    def_pct: 0,
                    crit_pct: crit,
                    spd_pct: if rarity == GearRarity::Legendary { 6 } else { 0 },
                    effect: ItemEffect::roll(slot, rarity, seed),
                }
            }
            GearSlot::Helm => {
                let nouns = match class {
                    HeroClass::Warrior => ["GREATHELM", "VANGUARD HELM", "PALADIN VISOR"],
                    HeroClass::Rogue => ["RANGER HOOD", "SHADOW COWL", "FALCON CAP"],
                    HeroClass::Mage => ["WIZARD HAT", "STARLIT HAT", "SAGE CIRCLET"],
                    HeroClass::Summoner => ["VOID CROWN", "SPIRIT HALO", "LICH DIADEM"],
                };
                let noun = nouns[((seed >> 8) as usize) % nouns.len()];
                Self {
                    slot,
                    rarity,
                    power_level: pwr,
                    visual_style: style,
                    name: format!("{pfx} {noun}"),
                    atk_bonus: if rarity >= GearRarity::Rare { ((2.0 + lv * 0.6) * mult) as i16 } else { 0 },
                    hp_bonus: ((16.0 + lv * 4.5) * mult).round() as i16,
                    def_pct: ((2.5 + lv * 0.35) * mult).round().min(18.0) as u8,
                    crit_pct: if rarity >= GearRarity::Uncommon { (2.0 * mult) as u8 } else { 0 },
                    spd_pct: 0,
                    effect: ItemEffect::roll(slot, rarity, seed),
                }
            }
            GearSlot::Chest => {
                let nouns = ["CUIRASS", "BREASTPLATE", "BATTLE TUNIC", "WARMANTLE"];
                let noun = nouns[((seed >> 10) as usize) % nouns.len()];
                Self {
                    slot,
                    rarity,
                    power_level: pwr,
                    visual_style: style,
                    name: format!("{pfx} {noun}"),
                    atk_bonus: 0,
                    hp_bonus: ((26.0 + lv * 6.5) * mult).round() as i16,
                    def_pct: ((4.0 + lv * 0.45) * mult).round().min(26.0) as u8,
                    crit_pct: 0,
                    spd_pct: if rarity >= GearRarity::Epic { 4 } else { 0 },
                    effect: ItemEffect::roll(slot, rarity, seed),
                }
            }
            GearSlot::Accessory => {
                let nouns = ["RING", "AMULET", "TALISMAN", "SIGNET", "CHARM"];
                let noun = nouns[((seed >> 12) as usize) % nouns.len()];
                Self {
                    slot,
                    rarity,
                    power_level: pwr,
                    visual_style: style,
                    name: format!("{pfx} {noun}"),
                    atk_bonus: ((3.5 + lv * 1.1) * mult).round() as i16,
                    hp_bonus: ((10.0 + lv * 2.5) * mult).round() as i16,
                    def_pct: 0,
                    crit_pct: ((3.0 + lv * 0.35) * mult).round().min(22.0) as u8,
                    spd_pct: ((2.5 + lv * 0.25) * mult).round().min(18.0) as u8,
                    effect: ItemEffect::roll(slot, rarity, seed),
                }
            }
            GearSlot::Wings => Self::from_forged_tier(GearSlot::Wings, style.max(1), class),
            GearSlot::Pickaxe => Self::from_forged_tier(GearSlot::Pickaxe, style, class),
        }
    }
}

/// Os 6 slots equipados do Herói (persistidos em `saves/heroes.ron` com migração automática de saves antigos!).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct EquippedGear {
    pub weapon: GearItem,
    pub helm: Option<GearItem>,
    pub chest: Option<GearItem>,
    pub accessory: Option<GearItem>,
    pub wings: Option<GearItem>,
    pub pickaxe: GearItem,
}

impl Default for EquippedGear {
    fn default() -> Self {
        Self::starter_for(HeroClass::Warrior, 0, 0, 0, 0)
    }
}

impl EquippedGear {
    pub fn starter_for(
        class: HeroClass,
        weapon_tier: u8,
        pickaxe_tier: u8,
        armor_tier: u8,
        wings_tier: u8,
    ) -> Self {
        Self {
            weapon: GearItem::from_forged_tier(GearSlot::Weapon, weapon_tier, class),
            helm: if armor_tier > 0 {
                Some(GearItem::from_forged_tier(GearSlot::Helm, armor_tier, class))
            } else {
                None
            },
            chest: if armor_tier > 0 {
                Some(GearItem::from_forged_tier(GearSlot::Chest, armor_tier, class))
            } else {
                None
            },
            accessory: None,
            wings: if wings_tier > 0 {
                Some(GearItem::from_forged_tier(GearSlot::Wings, wings_tier, class))
            } else {
                None
            },
            pickaxe: GearItem::from_forged_tier(GearSlot::Pickaxe, pickaxe_tier, class),
        }
    }

    /// Conjunto Endgame Lendário completo (Tier 4 Runic Gold + Phoenix Void Wings) para preview na Forja de Heróis!
    pub fn endgame_preview_for(class: HeroClass) -> Self {
        Self {
            weapon: GearItem::from_forged_tier(GearSlot::Weapon, 4, class),
            helm: Some(GearItem::from_forged_tier(GearSlot::Helm, 4, class)),
            chest: Some(GearItem::from_forged_tier(GearSlot::Chest, 4, class)),
            accessory: Some(GearItem::from_forged_tier(GearSlot::Accessory, 4, class)),
            wings: Some(GearItem::from_forged_tier(GearSlot::Wings, 4, class)),
            pickaxe: GearItem::from_forged_tier(GearSlot::Pickaxe, 4, class),
        }
    }

    pub fn get_slot(&self, slot: GearSlot) -> Option<&GearItem> {
        match slot {
            GearSlot::Weapon => Some(&self.weapon),
            GearSlot::Helm => self.helm.as_ref(),
            GearSlot::Chest => self.chest.as_ref(),
            GearSlot::Accessory => self.accessory.as_ref(),
            GearSlot::Wings => self.wings.as_ref(),
            GearSlot::Pickaxe => Some(&self.pickaxe),
        }
    }

    /// Equipa um item no slot correspondente e devolve o item anterior (se houver) para a mochila!
    pub fn equip(&mut self, item: GearItem) -> Option<GearItem> {
        match item.slot {
            GearSlot::Weapon => Some(std::mem::replace(&mut self.weapon, item)),
            GearSlot::Helm => self.helm.replace(item),
            GearSlot::Chest => self.chest.replace(item),
            GearSlot::Accessory => self.accessory.replace(item),
            GearSlot::Wings => self.wings.replace(item),
            GearSlot::Pickaxe => Some(std::mem::replace(&mut self.pickaxe, item)),
        }
    }

    pub fn all_equipped(&self) -> impl Iterator<Item = &GearItem> {
        [
            Some(&self.weapon),
            self.helm.as_ref(),
            self.chest.as_ref(),
            self.accessory.as_ref(),
            self.wings.as_ref(),
            Some(&self.pickaxe),
        ]
        .into_iter()
        .flatten()
    }

    pub fn bonus_atk(&self) -> f32 {
        self.all_equipped().map(|g| g.atk_bonus.max(0) as f32).sum()
    }

    pub fn bonus_hp(&self) -> f32 {
        self.all_equipped().map(|g| g.hp_bonus.max(0) as f32).sum()
    }

    pub fn bonus_def_pct(&self) -> f32 {
        (self.all_equipped().map(|g| g.def_pct as f32).sum::<f32>() / 100.0).min(0.65)
    }

    pub fn bonus_crit_pct(&self) -> f32 {
        self.all_equipped().map(|g| g.crit_pct as f32).sum::<f32>() / 100.0
    }

    pub fn has_effect(&self, effect: ItemEffect) -> bool {
        effect != ItemEffect::None && self.all_equipped().any(|g| g.effect == effect)
    }

    pub fn bonus_spd_pct(&self) -> f32 {
        let base = self.all_equipped().map(|g| g.spd_pct as f32).sum::<f32>() / 100.0;
        base + if self.has_effect(ItemEffect::Swiftwind) { 0.08 } else { 0.0 }
    }

    pub fn total_power(&self) -> u32 {
        self.all_equipped().map(|g| g.total_score()).sum()
    }
}

/// Progresso completo do Herói persistido em `saves/heroes.ron` (estilo Terraria: viaja entre mundos Solo e Co-op!).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HeroSaveData {
    pub level: u32,
    pub xp: u32,
    pub xp_to_next: u32,
    pub gold: u32,
    pub potions: u32,
    pub essences: u32,
    pub wood: u32,
    pub stone: u32,
    pub copper: u32,
    pub iron: u32,
    pub aether: u32,
    pub runic_gold: u32,
    pub weapon_tier: u8,
    pub pickaxe_tier: u8,
    pub armor_tier: u8,
    #[serde(default)]
    pub wings_tier: u8, // 0=Glider, 1=Leaf Wings, 2=Sky Feather, 3=Aether Wings, 4=Phoenix Void
    pub boss_relics: u32,
    pub has_fox_pet: bool,
    pub subclass: HeroSubclass,
    pub talent_points: u32,
    pub talent_ranks: [u8; 3], // [Power, Vitality, Agility] (legado + compatibilidade)
    #[serde(default)]
    pub skill_nodes: [u8; 10], // Árvore de Habilidades exclusiva de 10 nós por classe!
    pub inventory: Option<HeroInventory>,
    #[serde(default)]
    pub equipped: Option<EquippedGear>,
    #[serde(default)]
    pub gear_bag: Vec<GearItem>,
    #[serde(default)]
    pub base_stations_mask: u8, // bit 0=Hearth (Aldric), bit 1=Forge (Borin), bit 2=Arcane Table (Lyra)
    #[serde(default)]
    pub boss_seals_mask: u8, // bits 0..5 = os 6 World Bosses conquistados (Marcos Permanentes de Relíquia!)
}

pub const SKILL_TREE_NODES: usize = 10;

/// Definição de um Nó na Árvore de Habilidades exclusiva de cada classe (10 nós conectados!).
#[derive(Debug, Clone, Copy)]
pub struct SkillNodeDef {
    pub id: usize,
    pub col: i8,            // -1 (Ramo Esq), 0 (Centro / Raiz / Ultimate), 1 (Ramo Dir)
    pub row: u8,            // 0 (Raiz) .. 4 (Ultimate)
    pub parent: Option<usize>,
    pub parent2: Option<usize>,
    pub max_rank: u8,
    pub name: &'static str,
    pub code: &'static str, // Sigla 4-5 chars no ícone do nó
    pub desc: &'static str,
}

pub fn skill_tree_for(class: HeroClass) -> &'static [SkillNodeDef; SKILL_TREE_NODES] {
    static WARRIOR_TREE: [SkillNodeDef; 10] = [
        SkillNodeDef { id: 0, col: 0, row: 0, parent: None, parent2: None, max_rank: 2, name: "IRON WILL", code: "WILL", desc: "+12% ATK & +25 MAX HP PER RANK" },
        SkillNodeDef { id: 1, col: -1, row: 1, parent: Some(0), parent2: None, max_rank: 2, name: "BLOOD EDGE", code: "CRIT", desc: "+8% CRIT CHANCE & HEAVIER FINISHER" },
        SkillNodeDef { id: 2, col: -1, row: 2, parent: Some(1), parent2: None, max_rank: 2, name: "SKY BLADE WAVE", code: "WAVE", desc: "+18% WAVE & AERIAL SLASH DAMAGE" },
        SkillNodeDef { id: 3, col: -1, row: 3, parent: Some(2), parent2: None, max_rank: 1, name: "BERSERKER FURY", code: "FURY", desc: "UNLOCKS BERSERKER: +35% [Q] RADIUS & LIFESTEAL" },
        SkillNodeDef { id: 4, col: 1, row: 1, parent: Some(0), parent2: None, max_rank: 2, name: "AEGIS GUARD", code: "AEGIS", desc: "+10% DEF & WIDER PERFECT PARRY WINDOW" },
        SkillNodeDef { id: 5, col: 1, row: 2, parent: Some(4), parent2: None, max_rank: 2, name: "SUNFORGED BODY", code: "VITAL", desc: "+45 MAX HP & PASSIVE HP REGEN PER RANK" },
        SkillNodeDef { id: 6, col: 1, row: 3, parent: Some(5), parent2: None, max_rank: 1, name: "PALADIN OATH", code: "OATH", desc: "UNLOCKS PALADIN: [E] HEALS YOU & CO-OP ALLIES" },
        SkillNodeDef { id: 7, col: 0, row: 1, parent: Some(0), parent2: None, max_rank: 2, name: "TITAN GRIP", code: "MIGHT", desc: "+16% WEAPON POWER PER RANK" },
        SkillNodeDef { id: 8, col: 0, row: 2, parent: Some(7), parent2: None, max_rank: 2, name: "WARHORN HASTE", code: "HASTE", desc: "-12% SKILL COOLDOWNS & +8% MOVE/WING SPD" },
        SkillNodeDef { id: 9, col: 0, row: 4, parent: Some(3), parent2: Some(6), max_rank: 1, name: "AVATAR OF EMBER", code: "EMBER", desc: "ULTIMATE: +35% ALL DMG, +15% CRIT & +60 HP" },
    ];
    static ARCHER_TREE: [SkillNodeDef; 10] = [
        SkillNodeDef { id: 0, col: 0, row: 0, parent: None, parent2: None, max_rank: 2, name: "EAGLE EYE", code: "EAGLE", desc: "+8% CRIT & +12% BOW POWER PER RANK" },
        SkillNodeDef { id: 1, col: -1, row: 1, parent: Some(0), parent2: None, max_rank: 2, name: "HEARTSEEKER", code: "SNIPE", desc: "+16% BOW POWER & FASTER RMB CHARGE" },
        SkillNodeDef { id: 2, col: -1, row: 2, parent: Some(1), parent2: None, max_rank: 2, name: "PIERCING GALE", code: "PIERC", desc: "+22% CHARGED SHOT & BOSS DAMAGE" },
        SkillNodeDef { id: 3, col: -1, row: 3, parent: Some(2), parent2: None, max_rank: 1, name: "RANGER SNIPER", code: "MARK", desc: "UNLOCKS RANGER SNIPER: HIGH-CRIT POWER ARROWS" },
        SkillNodeDef { id: 4, col: 1, row: 1, parent: Some(0), parent2: None, max_rank: 2, name: "FEATHERSTEP", code: "WIND", desc: "+10% MOVE & WINGS SPEED PER RANK" },
        SkillNodeDef { id: 5, col: 1, row: 2, parent: Some(4), parent2: None, max_rank: 2, name: "GALE QUIVER", code: "VOLY", desc: "-14% SKILL COOLDOWNS & +30 MAX HP" },
        SkillNodeDef { id: 6, col: 1, row: 3, parent: Some(5), parent2: None, max_rank: 1, name: "WINDSTRIDER", code: "GALE", desc: "UNLOCKS WINDSTRIDER: 5-ARROW VOLLEY & FLIGHT BOOST" },
        SkillNodeDef { id: 7, col: 0, row: 1, parent: Some(0), parent2: None, max_rank: 2, name: "SKY HUNTER", code: "SKY", desc: "+15% DAMAGE & +10% CRIT IN COMBAT" },
        SkillNodeDef { id: 8, col: 0, row: 2, parent: Some(7), parent2: None, max_rank: 2, name: "FOREST VIGOR", code: "VIGOR", desc: "+35 MAX HP & PASSIVE REGEN PER RANK" },
        SkillNodeDef { id: 9, col: 0, row: 4, parent: Some(3), parent2: Some(6), max_rank: 1, name: "TEMPEST SOVEREIGN", code: "STORM", desc: "ULTIMATE: +35% BOW DMG, +18% CRIT & +15% SPEED" },
    ];
    static MAGE_TREE: [SkillNodeDef; 10] = [
        SkillNodeDef { id: 0, col: 0, row: 0, parent: None, parent2: None, max_rank: 2, name: "ARCANE FONT", code: "FONT", desc: "+30 MAX MANA & +25% MANA REGEN PER RANK" },
        SkillNodeDef { id: 1, col: -1, row: 1, parent: Some(0), parent2: None, max_rank: 2, name: "SEARING FLAME", code: "PYRO", desc: "+16% SPELL POWER PER RANK" },
        SkillNodeDef { id: 2, col: -1, row: 2, parent: Some(1), parent2: None, max_rank: 2, name: "STARFALL METEOR", code: "STAR", desc: "+22% [E] METEOR & FIREBALL BURST DMG" },
        SkillNodeDef { id: 3, col: -1, row: 3, parent: Some(2), parent2: None, max_rank: 1, name: "PYROMANCER", code: "BLAZE", desc: "UNLOCKS PYROMANCER: EXPLOSIVE FIRE & BLAZING NOVA" },
        SkillNodeDef { id: 4, col: 1, row: 1, parent: Some(0), parent2: None, max_rank: 2, name: "PERMAFROST", code: "FROST", desc: "+30 MAX HP & LONGER FROST FREEZE" },
        SkillNodeDef { id: 5, col: 1, row: 2, parent: Some(4), parent2: None, max_rank: 2, name: "SHATTER MASTERY", code: "SHATR", desc: "FROST-FIRE SHATTER BONUS UP TO +95% DMG!" },
        SkillNodeDef { id: 6, col: 1, row: 3, parent: Some(5), parent2: None, max_rank: 1, name: "CRYOMANCER", code: "CRYO", desc: "UNLOCKS CRYOMANCER: ICE SHARDS & FROST NOVA" },
        SkillNodeDef { id: 7, col: 0, row: 1, parent: Some(0), parent2: None, max_rank: 2, name: "BLINK STEP", code: "BLINK", desc: "-15% SKILL/RMB COOLDOWN & +8% MOVE SPD" },
        SkillNodeDef { id: 8, col: 0, row: 2, parent: Some(7), parent2: None, max_rank: 2, name: "AETHER SURGE", code: "CRIT", desc: "+10% SPELL CRIT & +12% SPELL POWER" },
        SkillNodeDef { id: 9, col: 0, row: 4, parent: Some(3), parent2: Some(6), max_rank: 1, name: "ARCHMAGE ASCENDANT", code: "APEX", desc: "ULTIMATE: +40% SPELL DMG & +60% MANA REGEN" },
    ];
    static SUMMONER_TREE: [SkillNodeDef; 10] = [
        SkillNodeDef { id: 0, col: 0, row: 0, parent: None, parent2: None, max_rank: 2, name: "SOUL TETHER", code: "SOUL", desc: "+18% MINION & WISP DAMAGE PER RANK" },
        SkillNodeDef { id: 1, col: -1, row: 1, parent: Some(0), parent2: None, max_rank: 2, name: "SHADOW LEGION", code: "VOID", desc: "+22% SHADOW KNIGHT MINION POWER" },
        SkillNodeDef { id: 2, col: -1, row: 2, parent: Some(1), parent2: None, max_rank: 2, name: "ABYSSAL VORTEX", code: "VORTX", desc: "+16% SPELL POWER & +10% CRIT PER RANK" },
        SkillNodeDef { id: 3, col: -1, row: 3, parent: Some(2), parent2: None, max_rank: 1, name: "NECRO-VOID", code: "NECRO", desc: "UNLOCKS NECRO-VOID: EXTRA WISPS & DARK VORTEX" },
        SkillNodeDef { id: 4, col: 1, row: 1, parent: Some(0), parent2: None, max_rank: 2, name: "ASTRAL AEGIS", code: "AEGIS", desc: "+40 MAX HP & PASSIVE HP REGEN PER RANK" },
        SkillNodeDef { id: 5, col: 1, row: 2, parent: Some(4), parent2: None, max_rank: 2, name: "MENDING LIGHT", code: "MEND", desc: "+35 MAX MANA & STRONGER SPIRIT HEALS" },
        SkillNodeDef { id: 6, col: 1, row: 3, parent: Some(5), parent2: None, max_rank: 1, name: "SPIRIT HEALER", code: "HEAL", desc: "UNLOCKS SPIRIT HEALER: CO-OP AOE HEAL PULSE" },
        SkillNodeDef { id: 7, col: 0, row: 1, parent: Some(0), parent2: None, max_rank: 2, name: "TWIN WISPS", code: "WISP", desc: "+15% WISP POWER & +8% MOVE/WING SPD" },
        SkillNodeDef { id: 8, col: 0, row: 2, parent: Some(7), parent2: None, max_rank: 2, name: "ETERNAL BOND", code: "BOND", desc: "-14% ALL SKILL & COMMAND COOLDOWNS" },
        SkillNodeDef { id: 9, col: 0, row: 4, parent: Some(3), parent2: Some(6), max_rank: 1, name: "SOVEREIGN OF SOULS", code: "LORD", desc: "ULTIMATE: +40% ALL DMG, +18% CRIT & +60 HP" },
    ];
    match class {
        HeroClass::Warrior => &WARRIOR_TREE,
        HeroClass::Rogue => &ARCHER_TREE,
        HeroClass::Mage => &MAGE_TREE,
        HeroClass::Summoner => &SUMMONER_TREE,
    }
}

impl Default for HeroSaveData {
    fn default() -> Self {
        Self {
            level: 1,
            xp: 0,
            xp_to_next: 100,
            gold: 0,
            potions: 3,
            essences: 0,
            wood: 24,
            stone: 24,
            copper: 0,
            iron: 0,
            aether: 0,
            runic_gold: 0,
            weapon_tier: 0,
            pickaxe_tier: 0,
            armor_tier: 0,
            wings_tier: 0,
            boss_relics: 1,
            has_fox_pet: false,
            subclass: HeroSubclass::None,
            talent_points: 1,
            talent_ranks: [0, 0, 0],
            skill_nodes: [0; 10],
            inventory: None,
            equipped: None,
            gear_bag: Vec::new(),
            base_stations_mask: 0,
            boss_seals_mask: 0,
        }
    }
}

pub const SKIN_PALETTE: [[f32; 3]; 6] = [
    [0.98, 0.87, 0.78], // Porcelain
    [0.95, 0.80, 0.68], // Warm Peach (default)
    [0.86, 0.67, 0.52], // Golden Olive
    [0.72, 0.50, 0.36], // Bronze
    [0.48, 0.31, 0.22], // Deep Umber
    [0.84, 0.86, 0.96], // Moonlit Elf
];

pub const HAIR_PALETTE: [[f32; 3]; 8] = [
    [0.32, 0.20, 0.13], // Chestnut
    [0.14, 0.14, 0.19], // Raven Black
    [0.92, 0.76, 0.36], // Sun Blonde
    [0.78, 0.30, 0.18], // Copper Red
    [0.90, 0.88, 0.84], // Silver White
    [0.94, 0.56, 0.72], // Sakura Pink
    [0.24, 0.76, 0.78], // Ocean Teal
    [0.58, 0.34, 0.86], // Void Violet
];

pub const HAIR_STYLE_NAMES: [&str; 5] = ["SPIKY", "LONG", "PONYTAIL", "SHORT", "CREST"];

/// 0 = Class Default, 1..=6 = Cores personalizadas de túnica/capa.
pub const OUTFIT_SWATCHES: [[f32; 3]; 7] = [
    [0.55, 0.52, 0.58], // 0: Auto / Class Default (preview neutral)
    [0.78, 0.24, 0.24], // 1: Crimson Ember
    [0.20, 0.56, 0.38], // 2: Forest Emerald
    [0.24, 0.44, 0.78], // 3: Royal Cobalt
    [0.56, 0.28, 0.72], // 4: Arcane Amethyst
    [0.86, 0.62, 0.22], // 5: Sunlit Amber
    [0.84, 0.82, 0.76], // 6: Ivory Knight
];

pub const EYE_PALETTE: [[f32; 3]; 6] = [
    [0.26, 0.84, 0.96], // Sky Cyan
    [0.28, 0.84, 0.48], // Forest Emerald
    [0.96, 0.76, 0.26], // Sunlit Amber
    [0.92, 0.30, 0.34], // Crimson Ruby
    [0.74, 0.40, 0.98], // Arcane Violet
    [0.24, 0.26, 0.34], // Deep Obsidian
];

pub const FACE_ACC_NAMES: [&str; 5] = ["NONE", "BEARD", "GLASSES", "SCAR", "MASK"];
pub const BACK_STYLE_NAMES: [&str; 4] = ["PACK+CAPE", "CAPE ONLY", "MINI WINGS", "LIGHT"];
pub const BODY_SCALE_NAMES: [&str; 3] = ["BALANCED", "CUBE COMPACT", "HYTALE TALL"];
pub const AURA_STYLE_NAMES: [&str; 5] = ["NONE", "EMBER", "ARCANE", "SAKURA", "FROST"];

/// 4 Raças RPG jogáveis com anatomia 3D real no boneco + bônus passivos de gameplay!
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum HeroRace {
    #[default]
    Human,
    WoodElf,
    ForgeDwarf,
    Dragonborn,
}

impl HeroRace {
    pub const ALL: [HeroRace; 4] = [
        HeroRace::Human,
        HeroRace::WoodElf,
        HeroRace::ForgeDwarf,
        HeroRace::Dragonborn,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            HeroRace::Human => "HUMAN",
            HeroRace::WoodElf => "WOOD ELF",
            HeroRace::ForgeDwarf => "FORGE DWARF",
            HeroRace::Dragonborn => "DRAGONBORN",
        }
    }

    pub const fn origin(self) -> &'static str {
        match self {
            HeroRace::Human => "SUNLIT HEARTLANDS",
            HeroRace::WoodElf => "VERDANT CANOPY",
            HeroRace::ForgeDwarf => "IRONROOT PEAKS",
            HeroRace::Dragonborn => "ASHEN CALDERA",
        }
    }

    pub const fn passive_desc(self) -> &'static str {
        match self {
            HeroRace::Human => "+12% XP GAIN & +5% ATK / HP",
            HeroRace::WoodElf => "+10% MOVE/WING SPD & +6% CRIT",
            HeroRace::ForgeDwarf => "+30 MAX HP & +8% DEFENSE",
            HeroRace::Dragonborn => "+12% WEAPON/SPELL ATK & +15 HP",
        }
    }

    pub const fn visual_trait(self) -> &'static str {
        match self {
            HeroRace::Human => "BALANCED HEROIC PROPORTIONS",
            HeroRace::WoodElf => "LITHE BUILD & POINTED ELVEN EARS",
            HeroRace::ForgeDwarf => "STOUT FRAME & BRAIDED GOLDEN BEARD",
            HeroRace::Dragonborn => "CURVED DRAGON HORNS & SWAYING TAIL",
        }
    }

    pub const fn accent_rgba(self) -> [f32; 4] {
        match self {
            HeroRace::Human => [0.96, 0.78, 0.34, 1.0],
            HeroRace::WoodElf => [0.34, 0.90, 0.56, 1.0],
            HeroRace::ForgeDwarf => [0.94, 0.58, 0.24, 1.0],
            HeroRace::Dragonborn => [0.96, 0.32, 0.28, 1.0],
        }
    }
}

/// Arquétipos Cartográficos RPG na criação de mundo: (título, seed, nome sugerido, crônica)
pub const WORLD_ARCHETYPES: [(&str, &str, &str, &str); 4] = [
    (
        "CLASSIC REALM",
        "VoxelCore",
        "REALM OF VoxelCore",
        "BALANCED MEADOWS, VILLAGES & 12 BIOMES",
    ),
    (
        "SKY ARCHIPELAGO",
        "ARCHIPELAGO",
        "AETHER ISLANDS",
        "COASTAL ISLANDS, WIND OBELISKS & WING FLIGHT",
    ),
    (
        "VOLCANIC EMPIRE",
        "VOLCANO",
        "CALDERA THRONE",
        "MAGMA PEAKS, ANCIENT CITADELS & WYRM LAIRS",
    ),
    (
        "FROST FRONTIER",
        "FROSTLAND",
        "AURORA REACH",
        "ALPINE GLACIERS, YETI HUNTS & FROST TITANS",
    ),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HeroAppearance {
    pub race: HeroRace,
    pub skin_idx: u8,
    pub hair_style: u8,
    pub hair_color_idx: u8,
    pub outfit_idx: u8,
    pub eye_color_idx: u8,
    pub face_acc: u8,
    pub back_style: u8,
    pub body_scale: u8,
    pub aura_style: u8,
    pub hide_hat: bool,
}

impl Default for HeroAppearance {
    fn default() -> Self {
        Self {
            race: HeroRace::Human,
            skin_idx: 1,
            hair_style: 0,
            hair_color_idx: 0,
            outfit_idx: 0,
            eye_color_idx: 0,
            face_acc: 0,
            back_style: 0,
            body_scale: 0,
            aura_style: 0,
            hide_hat: false,
        }
    }
}

impl HeroAppearance {
    pub fn skin_rgb(self) -> [f32; 3] {
        SKIN_PALETTE[(self.skin_idx as usize) % SKIN_PALETTE.len()]
    }

    pub fn hair_rgb(self) -> [f32; 3] {
        HAIR_PALETTE[(self.hair_color_idx as usize) % HAIR_PALETTE.len()]
    }

    pub fn eye_rgb(self) -> [f32; 3] {
        EYE_PALETTE[(self.eye_color_idx as usize) % EYE_PALETTE.len()]
    }

    pub fn outfit_override(self) -> Option<[f32; 3]> {
        if self.outfit_idx == 0 {
            None
        } else {
            Some(OUTFIT_SWATCHES[(self.outfit_idx as usize) % OUTFIT_SWATCHES.len()])
        }
    }

    pub fn hair_style_name(self) -> &'static str {
        HAIR_STYLE_NAMES[(self.hair_style as usize) % HAIR_STYLE_NAMES.len()]
    }

    pub fn face_acc_name(self) -> &'static str {
        FACE_ACC_NAMES[(self.face_acc as usize) % FACE_ACC_NAMES.len()]
    }

    pub fn back_style_name(self) -> &'static str {
        BACK_STYLE_NAMES[(self.back_style as usize) % BACK_STYLE_NAMES.len()]
    }

    pub fn body_scale_name(self) -> &'static str {
        BODY_SCALE_NAMES[(self.body_scale as usize) % BODY_SCALE_NAMES.len()]
    }

    pub fn aura_style_name(self) -> &'static str {
        AURA_STYLE_NAMES[(self.aura_style as usize) % AURA_STYLE_NAMES.len()]
    }

    pub fn from_rng(seed: u64) -> Self {
        Self {
            race: HeroRace::ALL[((seed >> 2) as usize) % HeroRace::ALL.len()],
            skin_idx: (seed % SKIN_PALETTE.len() as u64) as u8,
            hair_style: ((seed >> 8) % HAIR_STYLE_NAMES.len() as u64) as u8,
            hair_color_idx: ((seed >> 16) % HAIR_PALETTE.len() as u64) as u8,
            outfit_idx: ((seed >> 24) % OUTFIT_SWATCHES.len() as u64) as u8,
            eye_color_idx: ((seed >> 32) % EYE_PALETTE.len() as u64) as u8,
            face_acc: ((seed >> 38) % FACE_ACC_NAMES.len() as u64) as u8,
            back_style: ((seed >> 44) % BACK_STYLE_NAMES.len() as u64) as u8,
            body_scale: ((seed >> 48) % BODY_SCALE_NAMES.len() as u64) as u8,
            aura_style: ((seed >> 52) % AURA_STYLE_NAMES.len() as u64) as u8,
            hide_hat: ((seed >> 58) & 1) == 1,
        }
    }
}

pub const INV_SLOTS: usize = 36; // 0..9 = Hotbar 1-9, 9..36 = Mochila 3x9 estilo Terraria/Minecraft!

pub const MAT_COPPER: u8 = 0;
pub const MAT_IRON: u8 = 1;
pub const MAT_AETHER: u8 = 2;
pub const MAT_RUNIC_GOLD: u8 = 3;
pub const MAT_ESSENCE: u8 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ItemKind {
    ClassWeapon(u8), // tier 0..=4
    Pickaxe(u8),     // tier 0..=4 (obrigatória para cavar/minerar!)
    Potion,
    BossRelic,
    Block(BlockId),
    Material(u8),
}

impl ItemKind {
    pub fn is_stackable(self) -> bool {
        !matches!(self, ItemKind::ClassWeapon(_) | ItemKind::Pickaxe(_))
    }

    pub fn display_name(self, class: HeroClass) -> String {
        let tier_str = |t: u8| match t {
            1 => "COPPER",
            2 => "IRON",
            3 => "AETHER",
            4 => "RUNIC GOLD",
            _ => "STARTER",
        };
        match self {
            ItemKind::ClassWeapon(t) => {
                let w = match class {
                    HeroClass::Warrior => "GREATSWORD",
                    HeroClass::Rogue => "RECURVE BOW",
                    HeroClass::Mage => "ARCANE STAFF",
                    HeroClass::Summoner => "VOID SCEPTER",
                };
                format!("{} {}", tier_str(t), w)
            }
            ItemKind::Pickaxe(t) => format!("{} PICKAXE", tier_str(t)),
            ItemKind::Potion => "HEALTH POTION".to_string(),
            ItemKind::BossRelic => "BOSS RELIC".to_string(),
            ItemKind::Block(id) => match id {
                BLOCK_WOOD => "TIMBER WOOD".to_string(),
                BLOCK_STONE => "STONE BLOCK".to_string(),
                BLOCK_EMBER_TORCH => "EMBER TORCH".to_string(),
                BLOCK_VOID_OBSIDIAN => "VOID OBSIDIAN".to_string(),
                BLOCK_AETHER_CRYSTAL => "AETHER CRYSTAL".to_string(),
                BLOCK_RUNIC_GOLD => "RUNIC GOLD BLOCK".to_string(),
                _ => format!("BLOCK #{}", id),
            },
            ItemKind::Material(m) => match m {
                MAT_COPPER => "COPPER ORE".to_string(),
                MAT_IRON => "IRON ORE".to_string(),
                MAT_AETHER => "AETHER SHARD".to_string(),
                MAT_RUNIC_GOLD => "RUNIC GOLD".to_string(),
                _ => "VOID ESSENCE".to_string(),
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemStack {
    pub kind: ItemKind,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeroInventory {
    pub slots: Vec<Option<ItemStack>>,
}

impl Default for HeroInventory {
    fn default() -> Self {
        Self::starter(0, 0)
    }
}

impl HeroInventory {
    pub fn starter(weapon_tier: u8, pickaxe_tier: u8) -> Self {
        let mut slots = vec![None; INV_SLOTS];
        slots[0] = Some(ItemStack { kind: ItemKind::ClassWeapon(weapon_tier), count: 1 });
        slots[1] = Some(ItemStack { kind: ItemKind::Pickaxe(pickaxe_tier), count: 1 });
        slots[2] = Some(ItemStack { kind: ItemKind::Potion, count: 3 });
        slots[3] = Some(ItemStack { kind: ItemKind::Block(BLOCK_EMBER_TORCH), count: 16 });
        slots[4] = Some(ItemStack { kind: ItemKind::Block(BLOCK_WOOD), count: 24 });
        slots[5] = Some(ItemStack { kind: ItemKind::Block(BLOCK_STONE), count: 24 });
        slots[6] = Some(ItemStack { kind: ItemKind::BossRelic, count: 1 });
        Self { slots }
    }

    /// Hotbar inicial limpa de aventura: apenas Arma da Classe, Picareta e 2 Poções (zero blocos/relíquias grátis!).
    pub fn clean_adventure(weapon_tier: u8, pickaxe_tier: u8) -> Self {
        let mut slots = vec![None; INV_SLOTS];
        slots[0] = Some(ItemStack { kind: ItemKind::ClassWeapon(weapon_tier), count: 1 });
        slots[1] = Some(ItemStack { kind: ItemKind::Pickaxe(pickaxe_tier), count: 1 });
        slots[2] = Some(ItemStack { kind: ItemKind::Potion, count: 2 });
        Self { slots }
    }

    pub fn normalize(&mut self) {
        if self.slots.len() < INV_SLOTS {
            self.slots.resize(INV_SLOTS, None);
        } else if self.slots.len() > INV_SLOTS {
            self.slots.truncate(INV_SLOTS);
        }
        for s in &mut self.slots {
            if let Some(st) = s {
                if st.count == 0 {
                    *s = None;
                }
            }
        }
    }

    pub fn get(&self, idx: usize) -> Option<ItemStack> {
        self.slots.get(idx).copied().flatten()
    }

    pub fn count_of(&self, kind: ItemKind) -> u32 {
        self.slots
            .iter()
            .filter_map(|s| *s)
            .filter(|st| st.kind == kind)
            .map(|st| st.count)
            .sum()
    }

    pub fn add_item(&mut self, kind: ItemKind, mut qty: u32) -> bool {
        if qty == 0 {
            return true;
        }
        self.normalize();
        if kind.is_stackable() {
            for slot in &mut self.slots {
                if let Some(st) = slot {
                    if st.kind == kind && st.count < 999 {
                        let space = 999 - st.count;
                        let add = qty.min(space);
                        st.count += add;
                        qty -= add;
                        if qty == 0 {
                            return true;
                        }
                    }
                }
            }
        }
        for slot in &mut self.slots {
            if slot.is_none() {
                let put = if kind.is_stackable() { qty.min(999) } else { 1 };
                *slot = Some(ItemStack { kind, count: put });
                qty = qty.saturating_sub(put);
                if qty == 0 {
                    return true;
                }
            }
        }
        qty == 0
    }

    pub fn consume_from_slot(&mut self, idx: usize, qty: u32) -> bool {
        if let Some(Some(st)) = self.slots.get_mut(idx) {
            if st.count >= qty {
                st.count -= qty;
                if st.count == 0 {
                    self.slots[idx] = None;
                }
                return true;
            }
        }
        false
    }

    pub fn consume_item(&mut self, kind: ItemKind, mut qty: u32) -> bool {
        if self.count_of(kind) < qty {
            return false;
        }
        for slot in &mut self.slots {
            if let Some(st) = slot {
                if st.kind == kind {
                    let take = st.count.min(qty);
                    st.count -= take;
                    qty -= take;
                    if st.count == 0 {
                        *slot = None;
                    }
                    if qty == 0 {
                        return true;
                    }
                }
            }
        }
        true
    }

    pub fn swap_or_merge(&mut self, a: usize, b: usize) {
        self.normalize();
        if a >= INV_SLOTS || b >= INV_SLOTS || a == b {
            return;
        }
        if let (Some(sa), Some(sb)) = (self.slots[a], self.slots[b]) {
            if sa.kind == sb.kind && sa.kind.is_stackable() {
                let total = (sa.count + sb.count).min(999);
                let rem = (sa.count + sb.count).saturating_sub(999);
                self.slots[b] = Some(ItemStack { kind: sb.kind, count: total });
                self.slots[a] = if rem > 0 { Some(ItemStack { kind: sa.kind, count: rem }) } else { None };
                return;
            }
        }
        self.slots.swap(a, b);
    }

    pub fn set_weapon_tier(&mut self, new_tier: u8) {
        for slot in &mut self.slots {
            if let Some(st) = slot {
                if matches!(st.kind, ItemKind::ClassWeapon(_)) {
                    st.kind = ItemKind::ClassWeapon(new_tier);
                    return;
                }
            }
        }
        let _ = self.add_item(ItemKind::ClassWeapon(new_tier), 1);
    }

    pub fn set_pickaxe_tier(&mut self, new_tier: u8) {
        for slot in &mut self.slots {
            if let Some(st) = slot {
                if matches!(st.kind, ItemKind::Pickaxe(_)) {
                    st.kind = ItemKind::Pickaxe(new_tier);
                    return;
                }
            }
        }
        let _ = self.add_item(ItemKind::Pickaxe(new_tier), 1);
    }
}

pub const HERO_TITLES: [&str; 6] = [
    "THE WANDERER",
    "VOID SLAYER",
    "SKY KNIGHT",
    "RUNE SEEKER",
    "DRAGONBORN",
    "STAR WEAVER",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeroProfile {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub title: String,
    pub class: HeroClass,
    pub pickaxe_tier: u8,
    #[serde(default)]
    pub appearance: HeroAppearance,
    #[serde(default)]
    pub progress: HeroSaveData,
}

/// Estado persistido de um Mundo individual em `saves/world_<id>.ron` (blocos editados, baús abertos, fog-of-war e fogueira).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct WorldSaveData {
    pub world_id: u64,
    pub block_edits: Vec<(i32, i32, i32, BlockId)>,
    pub opened_chests: Vec<(i32, i32, i32)>,
    pub respawn_pos: Option<[f32; 3]>,
    pub explored_cells: Vec<u16>,
    pub day_time: Option<f32>,
}

impl WorldSaveData {
    pub fn file_path<P: AsRef<Path>>(dir: P, world_id: u64) -> std::path::PathBuf {
        dir.as_ref().join(format!("world_{world_id}.ron"))
    }

    pub fn load_or_default<P: AsRef<Path>>(dir: P, world_id: u64) -> Self {
        let p = Self::file_path(dir, world_id);
        std::fs::read_to_string(p)
            .ok()
            .and_then(|s| ron::from_str::<Self>(&s).ok())
            .map(|mut w| {
                w.world_id = world_id;
                w
            })
            .unwrap_or_else(|| Self {
                world_id,
                ..Default::default()
            })
    }

    pub fn save<P: AsRef<Path>>(&self, dir: P) {
        let dir = dir.as_ref();
        let _ = std::fs::create_dir_all(dir);
        let target = Self::file_path(dir, self.world_id);
        let tmp = dir.join(format!("world_{}.ron.tmp", self.world_id));
        if let Ok(text) = ron::to_string(self) {
            if std::fs::write(&tmp, &text).is_ok() {
                if std::fs::rename(&tmp, &target).is_err() {
                    let _ = std::fs::write(&target, text);
                    let _ = std::fs::remove_file(&tmp);
                }
            }
        }
    }

    pub fn delete_file<P: AsRef<Path>>(dir: P, world_id: u64) {
        let _ = std::fs::remove_file(Self::file_path(dir, world_id));
    }

    pub fn read_summary<P: AsRef<Path>>(
        dir: P,
        world_id: u64,
        total_map_cells: usize,
    ) -> WorldSaveSummary {
        let p = Self::file_path(dir, world_id);
        let Ok(raw) = std::fs::read_to_string(p) else {
            return WorldSaveSummary::default();
        };
        let Ok(save) = ron::from_str::<Self>(&raw) else {
            return WorldSaveSummary::default();
        };
        let denom = total_map_cells.max(1) as f32;
        WorldSaveSummary {
            has_save: true,
            explored_pct: ((save.explored_cells.len() as f32 / denom) * 100.0).clamp(0.0, 100.0),
            chests_opened: save.opened_chests.len(),
            blocks_edited: save.block_edits.len(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct WorldSaveSummary {
    pub has_save: bool,
    pub explored_pct: f32,
    pub chests_opened: usize,
    pub blocks_edited: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldProfile {
    pub id: u64,
    pub name: String,
    pub seed: u64,
    pub hardmode: bool,
    #[serde(default)]
    pub size: WorldSize,
    #[serde(default = "default_world_difficulty")]
    pub difficulty: u8, // 0=Peaceful, 1=Normal, 2=Hardmode
    #[serde(default = "default_event_freq")]
    pub event_freq: u8, // 0=Low, 1=Normal, 2=Chaos
}

fn default_world_difficulty() -> u8 {
    1
}
fn default_event_freq() -> u8 {
    1
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProfileStore {
    pub heroes: Vec<HeroProfile>,
    pub worlds: Vec<WorldProfile>,
    pub next_id: u64,
}

impl ProfileStore {
    pub fn load_or_default<P: AsRef<Path>>(dir: P) -> Self {
        let dir = dir.as_ref();
        let heroes_path = dir.join("heroes.ron");
        let worlds_path = dir.join("worlds.ron");

        let heroes: Vec<HeroProfile> = std::fs::read_to_string(&heroes_path)
            .ok()
            .and_then(|s| ron::from_str(&s).ok())
            .unwrap_or_default();

        let worlds: Vec<WorldProfile> = std::fs::read_to_string(&worlds_path)
            .ok()
            .and_then(|s| ron::from_str(&s).ok())
            .unwrap_or_default();

        let max_id = heroes
            .iter()
            .map(|h| h.id)
            .chain(worlds.iter().map(|w| w.id))
            .max()
            .unwrap_or(0);

        let mut store = Self {
            heroes,
            worlds,
            next_id: max_id + 1,
        };

        // Se ainda não existe nenhum herói/mundo salvo, cria um par inicial pronto pra entrar em 1 clique
        if store.heroes.is_empty() {
            store.create_hero("HERMETICO".to_string(), HeroClass::Warrior);
        }
        if store.worlds.is_empty() {
            store.create_world("ORIGIN REALM".to_string(), 0x6772_696E_6461_11A0);
        }
        store
    }

    pub fn save<P: AsRef<Path>>(&self, dir: P) {
        let dir = dir.as_ref();
        let _ = std::fs::create_dir_all(dir);
        let pretty = ron::ser::PrettyConfig::default();
        if let Ok(s) = ron::ser::to_string_pretty(&self.heroes, pretty.clone()) {
            let _ = std::fs::write(dir.join("heroes.ron"), s);
        }
        if let Ok(s) = ron::ser::to_string_pretty(&self.worlds, pretty) {
            let _ = std::fs::write(dir.join("worlds.ron"), s);
        }
    }

    pub fn create_hero(&mut self, name: String, class: HeroClass) -> usize {
        self.create_hero_custom(name, class, HeroAppearance::default())
    }

    pub fn create_hero_custom(
        &mut self,
        name: String,
        class: HeroClass,
        appearance: HeroAppearance,
    ) -> usize {
        self.create_hero_with_title(name, HERO_TITLES[0].to_string(), class, appearance)
    }

    pub fn create_hero_with_title(
        &mut self,
        name: String,
        title: String,
        class: HeroClass,
        appearance: HeroAppearance,
    ) -> usize {
        let clean = name.trim();
        let final_name = if clean.is_empty() {
            format!("HERO {}", self.next_id)
        } else {
            clean.to_uppercase()
        };
        let clean_title = if title.trim().is_empty() {
            HERO_TITLES[0].to_string()
        } else {
            title.trim().to_uppercase()
        };
        let id = self.next_id;
        self.next_id += 1;
        self.heroes.push(HeroProfile {
            id,
            name: final_name,
            title: clean_title,
            class,
            pickaxe_tier: 2,
            appearance,
            progress: HeroSaveData::default(),
        });
        self.heroes.len() - 1
    }

    pub fn delete_hero(&mut self, idx: usize) {
        if idx < self.heroes.len() {
            self.heroes.remove(idx);
        }
    }

    pub fn create_world(&mut self, name: String, seed: u64) -> usize {
        self.create_world_with_mode(name, seed, false)
    }

    pub fn create_world_with_mode(&mut self, name: String, seed: u64, hardmode: bool) -> usize {
        self.create_world_full(name, seed, hardmode, WorldSize::Medium)
    }

    pub fn create_world_full(
        &mut self,
        name: String,
        seed: u64,
        hardmode: bool,
        size: WorldSize,
    ) -> usize {
        self.create_world_custom(name, seed, size, if hardmode { 2 } else { 1 }, 1)
    }

    pub fn create_world_custom(
        &mut self,
        name: String,
        seed: u64,
        size: WorldSize,
        difficulty: u8,
        event_freq: u8,
    ) -> usize {
        let clean = name.trim();
        let final_name = if clean.is_empty() {
            format!("WORLD {}", self.next_id)
        } else {
            clean.to_uppercase()
        };
        let diff = difficulty.min(2);
        let evf = event_freq.min(2);
        let id = self.next_id;
        self.next_id += 1;
        self.worlds.push(WorldProfile {
            id,
            name: final_name,
            seed,
            hardmode: diff >= 2,
            size,
            difficulty: diff,
            event_freq: evf,
        });
        self.worlds.len() - 1
    }

    pub fn delete_world(&mut self, idx: usize) {
        if idx < self.worlds.len() {
            self.worlds.remove(idx);
        }
    }
}

/// Configurações do jogador persistidas em `saves/settings.ron`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UserSettings {
    pub view_distance: i32, // 3..=12 chunks
    pub shadows_enabled: bool,
    pub bloom_level: u8, // 0=OFF, 1=SUBTLE, 2=RICH
    pub audio_muted: bool,
    pub auto_day_cycle: bool,
    pub mouse_sens: f32,
    pub fov_deg: f32,        // 55..=95
    pub fullscreen: bool,    // Borderless Fullscreen toggle
    pub master_volume: f32,  // 0.0..=1.0
    pub music_volume: f32,   // 0.0..=1.0
    pub sfx_volume: f32,     // 0.0..=1.0
    pub show_fps: bool,      // Mostra FPS/RAM no canto superior
    pub gamepad_enabled: bool,
    pub last_hero_id: u64,
    pub last_world_id: u64,
}

impl Default for UserSettings {
    fn default() -> Self {
        Self {
            view_distance: 6,
            shadows_enabled: true,
            bloom_level: 1,
            audio_muted: false,
            auto_day_cycle: true,
            mouse_sens: 0.0026,
            fov_deg: 65.0,
            fullscreen: false,
            master_volume: 0.85,
            music_volume: 0.70,
            sfx_volume: 0.90,
            show_fps: true,
            gamepad_enabled: true,
            last_hero_id: 0,
            last_world_id: 0,
        }
    }
}

impl UserSettings {
    pub fn load_or_default<P: AsRef<Path>>(dir: P) -> Self {
        let p = dir.as_ref().join("settings.ron");
        std::fs::read_to_string(p)
            .ok()
            .and_then(|s| ron::from_str::<Self>(&s).ok())
            .map(|mut cfg| {
                cfg.view_distance = cfg.view_distance.clamp(3, 12);
                cfg.bloom_level = cfg.bloom_level.min(2);
                cfg.mouse_sens = cfg.mouse_sens.clamp(0.0008, 0.0080);
                cfg.fov_deg = cfg.fov_deg.clamp(55.0, 95.0);
                cfg.master_volume = cfg.master_volume.clamp(0.0, 1.0);
                cfg.music_volume = cfg.music_volume.clamp(0.0, 1.0);
                cfg.sfx_volume = cfg.sfx_volume.clamp(0.0, 1.0);
                cfg
            })
            .unwrap_or_default()
    }

    pub fn save<P: AsRef<Path>>(&self, dir: P) {
        let _ = std::fs::create_dir_all(dir.as_ref());
        let p = dir.as_ref().join("settings.ron");
        if let Ok(text) = ron::ser::to_string_pretty(self, ron::ser::PrettyConfig::default()) {
            let _ = std::fs::write(p, text);
        }
    }
}

/// Converte texto de Seed (número ou palavra) em u64 determinístico.
pub fn parse_seed_str(s: &str) -> u64 {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return 0x6772_696E_6461_11A0;
    }
    if let Ok(n) = trimmed.parse::<u64>() {
        return n;
    }
    // FNV-1a 64-bit hash pra seeds em texto (ex.: "VoxelCore", "GUEST")
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in trimmed.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_store_creates_and_parses_seeds() {
        let mut store = ProfileStore::default();
        let h_idx = store.create_hero("HOST".to_string(), HeroClass::Mage);
        let w_idx = store.create_world("Voidlands".to_string(), parse_seed_str("EXTROPIA"));
        assert_eq!(store.heroes[h_idx].name, "HOST");
        assert_eq!(store.heroes[h_idx].class, HeroClass::Mage);
        assert_eq!(store.worlds[w_idx].seed, parse_seed_str("EXTROPIA"));
        assert_eq!(parse_seed_str("12345"), 12345);
    }

    #[test]
    fn hero_and_world_persistence_roundtrip_and_backcompat() {
        // 1) Retrocompatibilidade: RON antigo sem `progress` carrega defaults intactos!
        let legacy_ron = r#"[(id: 1, name: "OLDHERO", class: Warrior, pickaxe_tier: 2)]"#;
        let parsed: Vec<HeroProfile> = ron::from_str(legacy_ron).expect("legacy hero RON must parse");
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].progress.level, 1);
        assert_eq!(parsed[0].progress.potions, 3);
        assert_eq!(parsed[0].progress.subclass, HeroSubclass::None);

        // 2) Round-trip completo em diretório temporário (herói + mundo com edições, baús e mapa!)
        let tmp_dir = std::env::temp_dir().join("VoxelCore_test_saves_sprint_a");
        let _ = std::fs::remove_dir_all(&tmp_dir);

        let mut store = ProfileStore::default();
        let hi = store.create_hero("GUEST".to_string(), HeroClass::Rogue);
        store.heroes[hi].progress.level = 5;
        store.heroes[hi].progress.gold = 340;
        store.heroes[hi].progress.weapon_tier = 3;
        store.heroes[hi].progress.has_fox_pet = true;
        store.heroes[hi].progress.subclass = HeroSubclass::Windstrider;
        store.heroes[hi].progress.talent_ranks = [2, 1, 2];
        let wi = store.create_world("CoopRealm".to_string(), 7777);
        let wid = store.worlds[wi].id;
        store.save(&tmp_dir);

        let wsave = WorldSaveData {
            world_id: wid,
            block_edits: vec![(10, 20, 30, 5), (-4, 15, 8, 0)],
            opened_chests: vec![(12, 14, 16)],
            respawn_pos: Some([12.5, 18.0, -4.5]),
            explored_cells: vec![100, 101, 4500],
            day_time: Some(0.42),
        };
        wsave.save(&tmp_dir);

        let loaded_store = ProfileStore::load_or_default(&tmp_dir);
        let lh = loaded_store.heroes.iter().find(|h| h.name == "GUEST").unwrap();
        assert_eq!(lh.progress.level, 5);
        assert_eq!(lh.progress.gold, 340);
        assert_eq!(lh.progress.weapon_tier, 3);
        assert!(lh.progress.has_fox_pet);
        assert_eq!(lh.progress.subclass, HeroSubclass::Windstrider);
        assert_eq!(lh.progress.talent_ranks, [2, 1, 2]);

        let loaded_world = WorldSaveData::load_or_default(&tmp_dir, wid);
        assert_eq!(loaded_world.block_edits, vec![(10, 20, 30, 5), (-4, 15, 8, 0)]);
        assert_eq!(loaded_world.opened_chests, vec![(12, 14, 16)]);
        assert_eq!(loaded_world.respawn_pos, Some([12.5, 18.0, -4.5]));
        assert_eq!(loaded_world.explored_cells, vec![100, 101, 4500]);
        assert_eq!(loaded_world.day_time, Some(0.42));

        let summary = WorldSaveData::read_summary(&tmp_dir, wid, 300);
        assert!(summary.has_save);
        assert_eq!(summary.chests_opened, 1);
        assert_eq!(summary.blocks_edited, 2);
        assert!((summary.explored_pct - 1.0).abs() < 0.01);

        let _ = std::fs::remove_dir_all(&tmp_dir);
    }

    #[test]
    fn hero_inventory_4x9_add_swap_merge_and_consume() {
        let mut inv = HeroInventory::starter(0, 0);
        assert_eq!(inv.slots.len(), INV_SLOTS);
        assert_eq!(inv.get(0).unwrap().kind, ItemKind::ClassWeapon(0));
        assert_eq!(inv.get(1).unwrap().kind, ItemKind::Pickaxe(0));
        assert_eq!(inv.count_of(ItemKind::Block(BLOCK_WOOD)), 24);
        assert!(inv.add_item(ItemKind::Block(BLOCK_WOOD), 10));
        assert_eq!(inv.count_of(ItemKind::Block(BLOCK_WOOD)), 34);
        inv.swap_or_merge(0, 1);
        assert_eq!(inv.get(0).unwrap().kind, ItemKind::Pickaxe(0));
        assert_eq!(inv.get(1).unwrap().kind, ItemKind::ClassWeapon(0));
        assert!(inv.consume_item(ItemKind::Block(BLOCK_WOOD), 34));
        assert_eq!(inv.count_of(ItemKind::Block(BLOCK_WOOD)), 0);
    }

    #[test]
    fn arpg_gear_drop_equip_and_stats_roundtrip() {
        let mut eq = EquippedGear::starter_for(HeroClass::Warrior, 0, 0, 0, 0);
        let base_pwr = eq.total_power();
        let drop = GearItem::generate_drop(GearSlot::Weapon, GearRarity::Epic, 5, HeroClass::Warrior, 12345);
        assert_eq!(drop.slot, GearSlot::Weapon);
        assert!(drop.atk_bonus > eq.weapon.atk_bonus);
        let old = eq.equip(drop.clone());
        assert!(old.is_some());
        assert!(eq.total_power() > base_pwr);
        let helm = GearItem::generate_drop(GearSlot::Helm, GearRarity::Rare, 4, HeroClass::Warrior, 99);
        assert!(eq.equip(helm).is_none());
        assert!(eq.bonus_hp() > 0.0);
        assert!(eq.bonus_def_pct() > 0.0);
    }

    #[test]
    fn hero_race_and_archetypes_roundtrip() {
        let mut app = HeroAppearance::default();
        assert_eq!(app.race, HeroRace::Human);
        app.race = HeroRace::Dragonborn;
        let ron_str = ron::to_string(&app).unwrap();
        let decoded: HeroAppearance = ron::from_str(&ron_str).unwrap();
        assert_eq!(decoded.race, HeroRace::Dragonborn);
        assert_eq!(WORLD_ARCHETYPES.len(), 4);
    }
}
