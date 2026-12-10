//! Sistema de Combate ARPG Zero-GC — Voxel ARPG Core (Sprint 1):
//! - Inimigos micro-voxel por bioma (Slimes, Goblins, Esqueletos de Ruína, Golems de Pedra)
//! - IA com patrulha, perseguição, ataque telegrafado (pisca vermelho antes de bater -> desvie com Dash!), knockback e flash branco
//! - Drops físicos brilhantes com feixe de raridade (Common / Rare / Epic / Legendary) + magnetismo até o herói
//! - Textos flutuantes 3D->2D (números de dano, críticos dourados, cura, XP, Level Up)
//! - HP, Mana, Poções [R], Skills [Q]/[E] por classe e Respawn na Fogueira [F]!

use glam::Vec3;
use world_sim::blocks::{
    BLOCK_AETHER_CRYSTAL, BLOCK_EMBER_TORCH, BLOCK_RUNIC_GOLD, BLOCK_STONE, BLOCK_WOOD,
};
use world_sim::profile::{
    skill_tree_for, EquippedGear, GearItem, GearRarity, GearSlot, HeroClass, HeroInventory,
    HeroRace, HeroSaveData, HeroSubclass, ItemKind, SKILL_TREE_NODES, MAT_AETHER, MAT_COPPER,
    MAT_ESSENCE, MAT_IRON, MAT_RUNIC_GOLD,
};

const MAX_ENEMIES: usize = 22;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]

pub enum EnemyKind {
    Slime,
    Goblin,
    Skeleton,
    Golem,
    GoblinArcher,
    SkeletonMage,
    MummyScorpion,
    BogWraith,
    MagmaElemental,
    FrostYeti,
    CorruptedSamurai,
    CrystalSentinel,
}

impl EnemyKind {
    pub const fn to_u8(self) -> u8 {
        match self {
            EnemyKind::Slime => 0,
            EnemyKind::Goblin => 1,
            EnemyKind::Skeleton => 2,
            EnemyKind::Golem => 3,
            EnemyKind::GoblinArcher => 4,
            EnemyKind::SkeletonMage => 5,
            EnemyKind::MummyScorpion => 6,
            EnemyKind::BogWraith => 7,
            EnemyKind::MagmaElemental => 8,
            EnemyKind::FrostYeti => 9,
            EnemyKind::CorruptedSamurai => 10,
            EnemyKind::CrystalSentinel => 11,
        }
    }

    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => EnemyKind::Goblin,
            2 => EnemyKind::Skeleton,
            3 => EnemyKind::Golem,
            4 => EnemyKind::GoblinArcher,
            5 => EnemyKind::SkeletonMage,
            6 => EnemyKind::MummyScorpion,
            7 => EnemyKind::BogWraith,
            8 => EnemyKind::MagmaElemental,
            9 => EnemyKind::FrostYeti,
            10 => EnemyKind::CorruptedSamurai,
            11 => EnemyKind::CrystalSentinel,
            _ => EnemyKind::Slime,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            EnemyKind::Slime => "SLIME",
            EnemyKind::Goblin => "GOBLIN",
            EnemyKind::Skeleton => "SKELETON",
            EnemyKind::Golem => "GOLEM",
            EnemyKind::GoblinArcher => "ARCHER",
            EnemyKind::SkeletonMage => "NECROMAGE",
            EnemyKind::MummyScorpion => "SCORPION",
            EnemyKind::BogWraith => "WRAITH",
            EnemyKind::MagmaElemental => "MAGMA",
            EnemyKind::FrostYeti => "YETI",
            EnemyKind::CorruptedSamurai => "SAMURAI",
            EnemyKind::CrystalSentinel => "SENTINEL",
        }
    }

    pub const fn is_ranged(self) -> bool {
        matches!(
            self,
            EnemyKind::GoblinArcher
                | EnemyKind::SkeletonMage
                | EnemyKind::BogWraith
                | EnemyKind::MagmaElemental
                | EnemyKind::CrystalSentinel
        )
    }

    pub const fn max_hp(self) -> f32 {
        match self {
            EnemyKind::Slime => 45.0,
            EnemyKind::Goblin => 65.0,
            EnemyKind::GoblinArcher => 58.0,
            EnemyKind::Skeleton => 85.0,
            EnemyKind::SkeletonMage => 78.0,
            EnemyKind::MummyScorpion => 105.0,
            EnemyKind::BogWraith => 92.0,
            EnemyKind::CorruptedSamurai => 125.0,
            EnemyKind::MagmaElemental => 135.0,
            EnemyKind::CrystalSentinel => 150.0,
            EnemyKind::FrostYeti => 185.0,
            EnemyKind::Golem => 165.0,
        }
    }

    pub const fn damage(self) -> f32 {
        match self {
            EnemyKind::Slime => 9.0,
            EnemyKind::Goblin => 13.0,
            EnemyKind::GoblinArcher => 14.0,
            EnemyKind::Skeleton => 16.0,
            EnemyKind::SkeletonMage => 18.0,
            EnemyKind::MummyScorpion => 19.0,
            EnemyKind::BogWraith => 20.0,
            EnemyKind::CorruptedSamurai => 24.0,
            EnemyKind::MagmaElemental => 25.0,
            EnemyKind::CrystalSentinel => 24.0,
            EnemyKind::FrostYeti => 28.0,
            EnemyKind::Golem => 26.0,
        }
    }

    pub const fn xp_reward(self) -> u32 {
        match self {
            EnemyKind::Slime => 22,
            EnemyKind::Goblin => 35,
            EnemyKind::GoblinArcher => 42,
            EnemyKind::Skeleton => 48,
            EnemyKind::SkeletonMage => 58,
            EnemyKind::MummyScorpion => 64,
            EnemyKind::BogWraith => 68,
            EnemyKind::CorruptedSamurai => 82,
            EnemyKind::MagmaElemental => 90,
            EnemyKind::CrystalSentinel => 92,
            EnemyKind::FrostYeti => 110,
            EnemyKind::Golem => 95,
        }
    }

    pub const fn hit_radius(self) -> f32 {
        match self {
            EnemyKind::Slime => 1.05,
            EnemyKind::Goblin | EnemyKind::GoblinArcher => 1.10,
            EnemyKind::Skeleton
            | EnemyKind::SkeletonMage
            | EnemyKind::BogWraith
            | EnemyKind::CorruptedSamurai => 1.24,
            EnemyKind::MummyScorpion | EnemyKind::MagmaElemental | EnemyKind::CrystalSentinel => 1.44,
            EnemyKind::Golem | EnemyKind::FrostYeti => 1.86,
        }
    }

    pub const fn height(self) -> f32 {
        match self {
            EnemyKind::Slime => 1.25,
            EnemyKind::Goblin | EnemyKind::GoblinArcher => 2.02,
            EnemyKind::Skeleton | EnemyKind::SkeletonMage | EnemyKind::MummyScorpion => 2.75,
            EnemyKind::BogWraith | EnemyKind::MagmaElemental | EnemyKind::CrystalSentinel => 3.00,
            EnemyKind::CorruptedSamurai => 2.90,
            EnemyKind::Golem | EnemyKind::FrostYeti => 3.68,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Enemy {
    pub active: bool,
    pub kind: EnemyKind,
    pub pos: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub hit_flash: f32,
    pub anim_phase: f32,
    pub attack_cd: f32,
    pub windup_timer: f32, // > 0 significa ataque telegrafado prestes a acertar!
    pub slow_timer: f32,   // > 0 congelado/desacelerado pelo Cryomancer ou Frost/Blink!
    pub stun_timer: f32,   // > 0 atordoado por Perfect Parry do Warrior!
    pub idle_timer: f32,
    pub zone_level: u32,
    pub is_elite: bool, // Mini-Boss / Elite com Coroa Dourada + Aura!
    pub camp_id: u64,   // > 0 quando guarda o Baú Selado de um Acampamento!
    pub color: [f32; 3],
}

impl Default for Enemy {
    fn default() -> Self {
        Self {
            active: false,
            kind: EnemyKind::Slime,
            pos: Vec3::ZERO,
            vel: Vec3::ZERO,
            yaw: 0.0,
            hp: 50.0,
            max_hp: 50.0,
            hit_flash: 0.0,
            anim_phase: 0.0,
            attack_cd: 0.0,
            windup_timer: 0.0,
            slow_timer: 0.0,
            stun_timer: 0.0,
            idle_timer: 1.0,
            zone_level: 1,
            is_elite: false,
            camp_id: 0,
            color: [0.34, 0.86, 0.42],
        }
    }
}

/// Arco 3D luminoso de golpe (espada, cleave, whirlwind, finisher) desenhado em micro-voxels!
#[derive(Clone, Copy)]
pub struct SlashArc {
    pub pos: Vec3,
    pub yaw: f32,
    pub radius: f32,
    pub tilt: f32,
    pub color: [f32; 3],
    pub life: f32,
    pub max_life: f32,
    pub full_ring: bool,
}

/// Missão de Caça / Tesouro oferecida pelo Guild Scout nas Vilas!
#[derive(Clone, Copy, Default)]
pub struct ActiveQuest {
    pub active: bool,
    pub kind: u8, // 0=Slay 5 Foes, 1=Open Chest/Camp, 2=Slay 8 Foes, 3=Defeat Any Boss
    pub progress: u32,
    pub goal: u32,
    pub quest_seq: u32,
}

impl ActiveQuest {
    pub fn title(self) -> &'static str {
        match self.kind {
            0 => "GUILD HUNT: SLAY 5 FOES",
            1 => "TREASURE SEEKER: OPEN 1 CHEST",
            2 => "FRONTIER SWEEP: SLAY 8 FOES",
            _ => "BOSS BOUNTY: DEFEAT A BOSS",
        }
    }

    pub fn reward_hint(self) -> &'static str {
        match self.kind {
            0 => "+180 XP | +65G | RARE GEAR",
            1 => "+220 XP | +80G | +2 AETHER",
            2 => "+280 XP | +110G | EPIC GEAR",
            _ => "+450 XP | +180G | LEGENDARY!",
        }
    }
}

/// Acampamento de inimigos com Baú Selado que só abre ao derrotar o bando inteiro!
#[derive(Clone, Copy)]
pub struct SealedCamp {
    pub id: u64,
    pub pos: Vec3,
    pub zone_level: u32,
    pub guards_alive: u8,
    pub unsealed: bool,
    pub looted: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LootRarity {
    Common,
    Rare,
    Epic,
    Legendary,
}

impl LootRarity {
    pub const fn color(self) -> [f32; 3] {
        match self {
            LootRarity::Common => [0.92, 0.92, 0.90],
            LootRarity::Rare => [0.32, 0.84, 1.0],
            LootRarity::Epic => [0.78, 0.38, 1.0],
            LootRarity::Legendary => [1.0, 0.78, 0.24],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceKind {
    Wood,
    Stone,
    Copper,
    Iron,
    Aether,
    RunicGold,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LootKind {
    Gold(u32),
    Potion,
    Essence(u32),
    Resource(ResourceKind, u32),
    Gear(GearItem),
}

#[derive(Clone)]
pub struct LootDrop {
    pub active: bool,
    pub pos: Vec3,
    pub vel: Vec3,
    pub kind: LootKind,
    pub rarity: LootRarity,
    pub age: f32,
}

impl Default for LootDrop {
    fn default() -> Self {
        Self {
            active: false,
            pos: Vec3::ZERO,
            vel: Vec3::ZERO,
            kind: LootKind::Gold(5),
            rarity: LootRarity::Common,
            age: 0.0,
        }
    }
}

#[derive(Clone)]
pub struct FloatingText {
    pub active: bool,
    pub pos: Vec3,
    pub vel_y: f32,
    pub text: String,
    pub color: [f32; 4],
    pub scale: f32,
    pub life: f32,
    pub max_life: f32,
}

impl Default for FloatingText {
    fn default() -> Self {
        Self {
            active: false,
            pos: Vec3::ZERO,
            vel_y: 1.4,
            text: String::new(),
            color: [1.0, 1.0, 1.0, 1.0],
            scale: 1.0,
            life: 0.0,
            max_life: 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BaseNpcKind {
    GuideAldric,
    BlacksmithBorin,
    AlchemistLyra,
}

impl BaseNpcKind {
    pub fn name(self) -> &'static str {
        match self {
            BaseNpcKind::GuideAldric => "Guide Aldric",
            BaseNpcKind::BlacksmithBorin => "Blacksmith Borin",
            BaseNpcKind::AlchemistLyra => "Alchemist Lyra",
        }
    }

    pub fn prompt(self) -> &'static str {
        match self {
            BaseNpcKind::GuideAldric => "[F] Talk & Heal",
            BaseNpcKind::BlacksmithBorin => "[F] Forge Rare Gear (65G)",
            BaseNpcKind::AlchemistLyra => "[F] Brew 3 Pots + Might (30G)",
        }
    }

    pub fn accent(self) -> [f32; 4] {
        match self {
            BaseNpcKind::GuideAldric => [0.38, 0.90, 0.56, 1.0],
            BaseNpcKind::BlacksmithBorin => [0.99, 0.78, 0.34, 1.0],
            BaseNpcKind::AlchemistLyra => [0.76, 0.50, 1.00, 1.0],
        }
    }
}

pub struct HeroCombatStats {
    pub hp: f32,
    pub max_hp: f32,
    pub mana: f32,
    pub max_mana: f32,
    pub level: u32,
    pub xp: u32,
    pub xp_to_next: u32,
    pub potions: u32,
    pub gold: u32,
    pub essences: u32,
    pub wood: u32,
    pub stone: u32,
    pub copper: u32,
    pub iron: u32,
    pub aether: u32,
    pub runic_gold: u32,
    pub weapon_tier: u8,  // 0=Starter, 1=Copper, 2=Iron, 3=Aether, 4=Runic Gold
    pub pickaxe_tier: u8, // 0..=4 (obrigatória para minerar/cavar!)
    pub armor_tier: u8,   // 0..=4
    pub wings_tier: u8,   // 0=Glider, 1=Leaf Wings, 2=Sky Feather, 3=Aether Wings, 4=Phoenix Void
    pub boss_relics: u32,
    pub hero_class: HeroClass,
    pub hero_race: HeroRace,
    pub inventory: HeroInventory,
    pub equipped: EquippedGear,
    pub gear_bag: Vec<GearItem>,
    pub subclass: HeroSubclass,
    pub talent_points: u32,
    pub talent_ranks: [u8; 3], // [Power, Vitality, Agility] (0..=5 legado)
    pub skill_nodes: [u8; SKILL_TREE_NODES], // Árvore de Habilidades exclusiva de 10 nós por classe!
    pub skill_q_cd: f32,
    pub skill_q_max: f32,
    pub skill_e_cd: f32,
    pub skill_e_max: f32,
    pub rmb_cd: f32,
    pub rmb_max_cd: f32,
    pub is_guarding: bool,
    pub parry_window: f32,
    pub fury_buff_timer: f32,
    pub bow_charge: f32,
    pub guard_pos: Vec3,
    pub guard_yaw: f32,
    pub invuln_timer: f32,
    pub hurt_flash: f32,
    pub level_up_timer: f32,
    pub combo_count: u32,
    pub combo_timer: f32,
    pub respawn_pos: Vec3,
    pub base_stations_mask: u8, // bit 0=Hearth, bit 1=Forge, bit 2=Arcane Table
    pub boss_seals_mask: u8,    // bits 0..5 = os 6 Selos Permanentes de World Boss!
    pub arcane_might_timer: f32,
}

impl HeroCombatStats {
    pub fn from_save(
        hero_class: HeroClass,
        save: &HeroSaveData,
        fallback_spawn: Vec3,
        saved_respawn: Option<[f32; 3]>,
    ) -> Self {
        let lvl = save.level.max(1);
        let equipped = save.equipped.clone().unwrap_or_else(|| {
            EquippedGear::starter_for(
                hero_class,
                save.weapon_tier.min(4),
                save.pickaxe_tier.min(4),
                save.armor_tier.min(4),
                save.wings_tier.min(4),
            )
        });
        let max_hp = 100.0
            + (lvl.saturating_sub(1) as f32) * 20.0
            + equipped.bonus_hp()
            + (save.talent_ranks[1].min(5) as f32) * 20.0;
        let max_mana = 100.0 + (lvl.saturating_sub(1) as f32) * 15.0;
        let respawn_pos = saved_respawn
            .map(|r| Vec3::new(r[0], r[1], r[2]))
            .unwrap_or(fallback_spawn);
        let mut inventory = if let Some(inv) = &save.inventory {
            let mut iv = inv.clone();
            iv.normalize();
            iv
        } else {
            let mut iv = HeroInventory::clean_adventure(save.weapon_tier.min(4), save.pickaxe_tier.min(4));
            if save.copper > 0 { iv.add_item(ItemKind::Material(MAT_COPPER), save.copper); }
            if save.iron > 0 { iv.add_item(ItemKind::Material(MAT_IRON), save.iron); }
            if save.aether > 0 { iv.add_item(ItemKind::Material(MAT_AETHER), save.aether); }
            if save.runic_gold > 0 { iv.add_item(ItemKind::Material(MAT_RUNIC_GOLD), save.runic_gold); }
            if save.essences > 0 { iv.add_item(ItemKind::Material(MAT_ESSENCE), save.essences); }
            iv
        };
        inventory.normalize();
        let w_tier = equipped.weapon.visual_style.max(save.weapon_tier).min(4);
        let p_tier = equipped.pickaxe.visual_style.max(save.pickaxe_tier).min(4);
        let wing_t = equipped
            .wings
            .as_ref()
            .map(|w| w.visual_style)
            .unwrap_or(save.wings_tier)
            .min(4);
        let mut s = Self {
            hp: max_hp,
            max_hp,
            mana: max_mana,
            max_mana,
            level: lvl,
            xp: save.xp,
            xp_to_next: save.xp_to_next.max(100 * lvl),
            potions: save.potions,
            gold: save.gold,
            essences: save.essences,
            wood: save.wood,
            stone: save.stone,
            copper: save.copper,
            iron: save.iron,
            aether: save.aether,
            runic_gold: save.runic_gold,
            weapon_tier: w_tier,
            pickaxe_tier: p_tier,
            armor_tier: save.armor_tier.min(4),
            wings_tier: wing_t,
            boss_relics: save.boss_relics,
            hero_class,
            hero_race: HeroRace::Human,
            inventory,
            equipped,
            gear_bag: save.gear_bag.clone(),
            subclass: save.subclass,
            talent_points: save.talent_points,
            talent_ranks: save.talent_ranks,
            skill_nodes: save.skill_nodes,
            skill_q_cd: 0.0,
            skill_q_max: 4.0,
            skill_e_cd: 0.0,
            skill_e_max: 7.0,
            rmb_cd: 0.0,
            rmb_max_cd: 3.5,
            is_guarding: false,
            parry_window: 0.0,
            fury_buff_timer: 0.0,
            bow_charge: 0.0,
            guard_pos: fallback_spawn,
            guard_yaw: 0.0,
            invuln_timer: 0.0,
            hurt_flash: 0.0,
            level_up_timer: 0.0,
            combo_count: 0,
            combo_timer: 0.0,
            respawn_pos,
            base_stations_mask: save.base_stations_mask,
            boss_seals_mask: save.boss_seals_mask,
            arcane_might_timer: 0.0,
        };
        s.sync_counts_from_inventory();
        s.recalc_derived_stats();
        s
    }

    pub fn skill_node_bonus_hp(&self) -> f32 {
        let n = self.skill_nodes;
        match self.hero_class {
            HeroClass::Warrior => n[0] as f32 * 25.0 + n[5] as f32 * 45.0 + n[9] as f32 * 60.0,
            HeroClass::Rogue => n[5] as f32 * 30.0 + n[8] as f32 * 35.0,
            HeroClass::Mage => n[4] as f32 * 30.0,
            HeroClass::Summoner => n[4] as f32 * 40.0 + n[9] as f32 * 60.0,
        }
    }

    pub fn skill_node_bonus_mana(&self) -> f32 {
        let n = self.skill_nodes;
        match self.hero_class {
            HeroClass::Mage => n[0] as f32 * 30.0,
            HeroClass::Summoner => n[5] as f32 * 35.0,
            _ => 0.0,
        }
    }

    pub fn skill_cooldown_mult(&self) -> f32 {
        let n = self.skill_nodes;
        let red = match self.hero_class {
            HeroClass::Warrior => n[8] as f32 * 0.12,
            HeroClass::Rogue => n[5] as f32 * 0.14,
            HeroClass::Mage => n[7] as f32 * 0.15,
            HeroClass::Summoner => n[8] as f32 * 0.14,
        };
        (1.0 - red).clamp(0.55, 1.0)
    }

    pub fn mana_regen_rate(&self) -> f32 {
        let n = self.skill_nodes;
        let mult = match self.hero_class {
            HeroClass::Mage => 1.0 + n[0] as f32 * 0.25 + n[9] as f32 * 0.60,
            HeroClass::Summoner => 1.0 + n[5] as f32 * 0.18,
            _ => 1.0,
        };
        12.5 * mult
    }

    pub fn passive_hp_regen(&self) -> f32 {
        let legacy = (self.talent_ranks[1].min(5) as f32) * 1.35;
        let n = self.skill_nodes;
        let tree = match self.hero_class {
            HeroClass::Warrior => n[5] as f32 * 2.2,
            HeroClass::Rogue => n[8] as f32 * 2.0,
            HeroClass::Summoner => n[4] as f32 * 2.2,
            HeroClass::Mage => 0.0,
        };
        let seal_regen = if (self.boss_seals_mask & (1 << 1)) != 0 { 2.5 } else { 0.0 }; // Spore Sovereign Seal
        legacy + tree + seal_regen
    }

    pub fn shatter_multiplier(&self) -> f32 {
        if self.hero_class == HeroClass::Mage {
            1.55 + (self.skill_nodes[5] as f32) * 0.20
        } else {
            1.55
        }
    }

    pub fn can_unlock_skill_node(&self, node_id: usize) -> bool {
        let tree = skill_tree_for(self.hero_class);
        let Some(def) = tree.get(node_id) else {
            return false;
        };
        if self.talent_points == 0 || self.skill_nodes[node_id] >= def.max_rank {
            return false;
        }
        let p1_ok = def.parent.map_or(true, |p| self.skill_nodes[p] > 0);
        let p2_ok = def.parent2.map_or(false, |p| self.skill_nodes[p] > 0);
        if def.parent2.is_some() {
            p1_ok || p2_ok
        } else {
            p1_ok
        }
    }

    pub fn unlock_skill_node(&mut self, node_id: usize) -> bool {
        if !self.can_unlock_skill_node(node_id) {
            return false;
        }
        self.talent_points -= 1;
        self.skill_nodes[node_id] += 1;
        // Nós de Subclasse (id 3 = Ramo Esq, id 6 = Ramo Dir) ativam a Subclasse automaticamente!
        let opts = HeroSubclass::options_for(self.hero_class);
        if node_id == 3 {
            self.subclass = opts[0];
        } else if node_id == 6 {
            self.subclass = opts[1];
        }
        self.recalc_derived_stats();
        true
    }

    pub fn respec_skill_tree(&mut self) -> u32 {
        let mut refunded: u32 = self.skill_nodes.iter().map(|&r| r as u32).sum();
        refunded += self.talent_ranks.iter().map(|&r| r as u32).sum::<u32>();
        if refunded == 0 {
            return 0;
        }
        self.skill_nodes = [0; SKILL_TREE_NODES];
        self.talent_ranks = [0; 3];
        self.subclass = HeroSubclass::None;
        self.talent_points += refunded;
        self.recalc_derived_stats();
        refunded
    }

    pub fn recalc_derived_stats(&mut self) {
        let race_hp = match self.hero_race {
            HeroRace::Human => 10.0,
            HeroRace::ForgeDwarf => 30.0,
            HeroRace::Dragonborn => 15.0,
            HeroRace::WoodElf => 0.0,
        };
        let seal_hp = if (self.boss_seals_mask & (1 << 0)) != 0 { 35.0 } else { 0.0 }; // Obsidian Guardian Seal
        let new_max = 100.0
            + (self.level.saturating_sub(1) as f32) * 20.0
            + self.equipped.bonus_hp()
            + (self.talent_ranks[1].min(5) as f32) * 20.0
            + self.skill_node_bonus_hp()
            + race_hp
            + seal_hp;
        let diff = new_max - self.max_hp;
        self.max_hp = new_max.max(80.0);
        if diff > 0.0 {
            self.hp = (self.hp + diff).min(self.max_hp);
        } else {
            self.hp = self.hp.min(self.max_hp);
        }
        let seal_mp = if (self.boss_seals_mask & (1 << 5)) != 0 { 40.0 } else { 0.0 }; // Bog Lich Seal
        let new_mana = 100.0
            + (self.level.saturating_sub(1) as f32) * 15.0
            + self.skill_node_bonus_mana()
            + seal_mp;
        let mdiff = new_mana - self.max_mana;
        self.max_mana = new_mana.max(80.0);
        if mdiff > 0.0 {
            self.mana = (self.mana + mdiff).min(self.max_mana);
        } else {
            self.mana = self.mana.min(self.max_mana);
        }
        let cd_m = self.skill_cooldown_mult();
        self.skill_q_max = 4.0 * cd_m;
        self.skill_e_max = 7.0 * cd_m;
        self.rmb_max_cd = 3.5 * cd_m;
        self.weapon_tier = self.equipped.weapon.visual_style.min(4);
        self.pickaxe_tier = self.equipped.pickaxe.visual_style.min(4);
        self.wings_tier = self.equipped.wings.as_ref().map(|w| w.visual_style.min(4)).unwrap_or(0);
        self.inventory.set_weapon_tier(self.weapon_tier);
        self.inventory.set_pickaxe_tier(self.pickaxe_tier);
    }

    /// Equipa um item da Mochila de Gear ARPG, devolve o antigo pra mochila e recalcula stats + visual 3D!
    pub fn equip_gear_from_bag(&mut self, bag_idx: usize) -> Option<GearSlot> {
        if bag_idx >= self.gear_bag.len() {
            return None;
        }
        let item = self.gear_bag.remove(bag_idx);
        let slot = item.slot;
        if let Some(old) = self.equipped.equip(item) {
            self.gear_bag.insert(bag_idx.min(self.gear_bag.len()), old);
        }
        self.recalc_derived_stats();
        Some(slot)
    }

    /// Desmonta um equipamento indesejado da mochila em Ouro + Essência!
    pub fn salvage_gear_from_bag(&mut self, bag_idx: usize) -> Option<(u32, u32)> {
        if bag_idx >= self.gear_bag.len() {
            return None;
        }
        let item = self.gear_bag.remove(bag_idx);
        let gold = item.rarity.salvage_gold();
        let ess = if item.rarity >= GearRarity::Rare { 1 } else { 0 };
        self.gold += gold;
        if ess > 0 {
            self.add_inv_item(ItemKind::Material(MAT_ESSENCE), ess);
        }
        Some((gold, ess))
    }

    /// Mantém os contadores rápidos sincronizados com a grade real 4x9 do Inventário!
    pub fn sync_counts_from_inventory(&mut self) {
        self.wood = self.inventory.count_of(ItemKind::Block(BLOCK_WOOD));
        self.stone = self.inventory.count_of(ItemKind::Block(BLOCK_STONE));
        self.copper = self.inventory.count_of(ItemKind::Material(MAT_COPPER));
        self.iron = self.inventory.count_of(ItemKind::Material(MAT_IRON));
        self.aether = self.inventory.count_of(ItemKind::Material(MAT_AETHER))
            + self.inventory.count_of(ItemKind::Block(BLOCK_AETHER_CRYSTAL));
        self.runic_gold = self.inventory.count_of(ItemKind::Material(MAT_RUNIC_GOLD))
            + self.inventory.count_of(ItemKind::Block(BLOCK_RUNIC_GOLD));
        self.essences = self.inventory.count_of(ItemKind::Material(MAT_ESSENCE));
        self.potions = self.inventory.count_of(ItemKind::Potion);
        self.boss_relics = self.inventory.count_of(ItemKind::BossRelic);
    }

    pub fn add_inv_item(&mut self, kind: ItemKind, qty: u32) {
        self.inventory.add_item(kind, qty);
        self.sync_counts_from_inventory();
    }

    pub fn consume_inv_item(&mut self, kind: ItemKind, qty: u32) -> bool {
        let ok = self.inventory.consume_item(kind, qty);
        if ok {
            self.sync_counts_from_inventory();
        }
        ok
    }

    pub fn to_save(&self, has_fox_pet: bool) -> HeroSaveData {
        HeroSaveData {
            level: self.level,
            xp: self.xp,
            xp_to_next: self.xp_to_next,
            gold: self.gold,
            potions: self.potions,
            essences: self.essences,
            wood: self.wood,
            stone: self.stone,
            copper: self.copper,
            iron: self.iron,
            aether: self.aether,
            runic_gold: self.runic_gold,
            weapon_tier: self.weapon_tier,
            pickaxe_tier: self.pickaxe_tier,
            armor_tier: self.armor_tier,
            wings_tier: self.wings_tier,
            boss_relics: self.boss_relics,
            has_fox_pet,
            subclass: self.subclass,
            talent_points: self.talent_points,
            talent_ranks: self.talent_ranks,
            skill_nodes: self.skill_nodes,
            inventory: Some(self.inventory.clone()),
            equipped: Some(self.equipped.clone()),
            gear_bag: self.gear_bag.clone(),
            base_stations_mask: self.base_stations_mask,
            boss_seals_mask: self.boss_seals_mask,
        }
    }

    pub fn boss_seals_count(&self) -> u32 {
        (self.boss_seals_mask & 0x3F).count_ones()
    }

    /// Trilha de Jornada Viva estilo Terraria (dá direção clara desde o Minuto 1 até os 6 Selos de Boss!).
    pub fn journey_status(&self) -> (String, String) {
        let seals = self.boss_seals_count();
        if !self.has_hearth() {
            (
                format!("JOURNEY  |  SEALS {}/6", seals),
                "CH.1: TALK TO ALDRIC [F] OR CRAFT HEARTH [I]".to_string(),
            )
        } else if self.level < 2 && seals == 0 {
            (
                format!("JOURNEY  |  SEALS {}/6", seals),
                "CH.2: CONQUER WATCHTOWER (-28,26) OR CAVE".to_string(),
            )
        } else if !self.has_forge() && seals == 0 {
            (
                format!("JOURNEY  |  SEALS {}/6", seals),
                "CH.3: CRAFT BASE FORGE [I] TO SUMMON BORIN".to_string(),
            )
        } else if seals < 6 {
            (
                format!("JOURNEY  |  SEALS {}/6", seals),
                "CH.4: DESCEND A MEGA-DUNGEON [M] FOR NEXT SEAL".to_string(),
            )
        } else {
            (
                "SOVEREIGN OF VoxelCore  |  6/6 SEALS".to_string(),
                "ALL 6 RELIC PASSIVES ACTIVE! MASTER CO-OP!".to_string(),
            )
        }
    }

    #[inline]
    pub fn has_hearth(&self) -> bool {
        (self.base_stations_mask & 1) != 0
    }

    #[inline]
    pub fn has_forge(&self) -> bool {
        (self.base_stations_mask & 2) != 0
    }

    #[inline]
    pub fn has_arcane_table(&self) -> bool {
        (self.base_stations_mask & 4) != 0
    }

    pub const fn tier_name(tier: u8) -> &'static str {
        match tier {
            1 => "COPPER",
            2 => "IRON",
            3 => "AETHER",
            4 => "RUNIC GOLD",
            _ => "STARTER",
        }
    }

    pub const fn wings_name(tier: u8) -> &'static str {
        match tier {
            1 => "LEAF WINGS",
            2 => "SKY FEATHER",
            3 => "AETHER WINGS",
            4 => "PHOENIX VOID",
            _ => "GLIDER",
        }
    }

    pub fn weapon_power(&self) -> f32 {
        let base = 14.0
            + self.equipped.bonus_atk()
            + (self.level.saturating_sub(1) as f32) * 4.5;
        let n = self.skill_nodes;
        let tree_bonus = match self.hero_class {
            HeroClass::Warrior => n[0] as f32 * 0.12 + n[2] as f32 * 0.18 + n[7] as f32 * 0.16 + n[9] as f32 * 0.35,
            HeroClass::Rogue => n[0] as f32 * 0.12 + n[1] as f32 * 0.16 + n[2] as f32 * 0.20 + n[7] as f32 * 0.15 + n[9] as f32 * 0.35,
            HeroClass::Mage => n[1] as f32 * 0.16 + n[2] as f32 * 0.20 + n[8] as f32 * 0.12 + n[9] as f32 * 0.40,
            HeroClass::Summoner => n[0] as f32 * 0.18 + n[1] as f32 * 0.18 + n[2] as f32 * 0.16 + n[7] as f32 * 0.15 + n[9] as f32 * 0.40,
        };
        let power_mult = 1.0
            + (self.talent_ranks[0].min(5) as f32) * 0.15
            + tree_bonus
            + if self.arcane_might_timer > 0.0 { 0.15 } else { 0.0 };
        let sub_mult = match self.subclass {
            HeroSubclass::Berserker | HeroSubclass::Pyromancer | HeroSubclass::RangerSniper => 1.12,
            _ => 1.0,
        };
        let race_atk = match self.hero_race {
            HeroRace::Human => 1.05,
            HeroRace::Dragonborn => 1.12,
            _ => 1.0,
        };
        let seal_atk = if (self.boss_seals_mask & (1 << 4)) != 0 { 1.14 } else { 1.0 }; // Magma Wyrm Seal
        base * power_mult * sub_mult * race_atk * seal_atk
    }

    pub fn crit_chance(&self) -> f32 {
        let n = self.skill_nodes;
        let tree_crit = match self.hero_class {
            HeroClass::Warrior => n[1] as f32 * 0.08 + n[9] as f32 * 0.15,
            HeroClass::Rogue => n[0] as f32 * 0.08 + n[7] as f32 * 0.10 + n[9] as f32 * 0.18,
            HeroClass::Mage => n[8] as f32 * 0.10,
            HeroClass::Summoner => n[2] as f32 * 0.10 + n[9] as f32 * 0.18,
        };
        let race_crit = if self.hero_race == HeroRace::WoodElf { 0.06 } else { 0.0 };
        let base = 0.18
            + self.equipped.bonus_crit_pct()
            + (self.talent_ranks[2].min(5) as f32) * 0.06
            + tree_crit
            + race_crit;
        let seal_crit = if (self.boss_seals_mask & (1 << 3)) != 0 { 0.10 } else { 0.0 }; // Sand Pharaoh Seal
        let bonus = if self.subclass == HeroSubclass::RangerSniper { 0.20 } else { 0.0 };
        (base + bonus + seal_crit).min(0.88)
    }

    pub fn speed_multiplier(&self) -> f32 {
        let n = self.skill_nodes;
        let tree_spd = match self.hero_class {
            HeroClass::Warrior => n[8] as f32 * 0.08,
            HeroClass::Rogue => n[4] as f32 * 0.10 + n[9] as f32 * 0.15,
            HeroClass::Mage => n[7] as f32 * 0.08,
            HeroClass::Summoner => n[7] as f32 * 0.08,
        };
        let race_spd = if self.hero_race == HeroRace::WoodElf { 0.10 } else { 0.0 };
        let seal_spd = if (self.boss_seals_mask & (1 << 5)) != 0 { 0.10 } else { 0.0 }; // Bog Lich Seal
        let base = 1.0
            + self.equipped.bonus_spd_pct()
            + (self.talent_ranks[2].min(5) as f32) * 0.04
            + tree_spd
            + race_spd
            + seal_spd;
        if self.subclass == HeroSubclass::Windstrider {
            base + 0.14
        } else {
            base
        }
    }

    #[allow(dead_code)]
    pub fn upgrade_talent(&mut self, idx: usize) -> bool {
        if idx >= 3 || self.talent_points == 0 || self.talent_ranks[idx] >= 5 {
            return false;
        }
        self.talent_points -= 1;
        self.talent_ranks[idx] += 1;
        if idx == 1 {
            self.max_hp += 20.0;
            self.hp = (self.hp + 20.0).min(self.max_hp);
        }
        true
    }

    #[allow(dead_code)]
    pub fn choose_subclass(&mut self, sub: HeroSubclass) -> bool {
        if self.level < 3 {
            return false;
        }
        self.subclass = sub;
        true
    }

    pub fn damage_reduction(&self) -> f32 {
        let base = self.equipped.bonus_def_pct();
        let paladin = if self.subclass == HeroSubclass::Paladin { 0.12 } else { 0.0 };
        let race_def = if self.hero_race == HeroRace::ForgeDwarf { 0.08 } else { 0.0 };
        let tree_def = if self.hero_class == HeroClass::Warrior {
            self.skill_nodes[4] as f32 * 0.10
        } else {
            0.0
        };
        let seal_def = if (self.boss_seals_mask & (1 << 2)) != 0 { 0.08 } else { 0.0 }; // Frost Titan Seal
        (base + paladin + race_def + tree_def + seal_def).min(0.78)
    }

    pub fn next_weapon_cost(&self) -> Option<(&'static str, &'static str)> {
        match self.weapon_tier {
            0 => Some(("FORGE COPPER WEAPON", "4 WOOD + 3 COPPER")),
            1 => Some(("FORGE IRON WEAPON", "4 WOOD + 4 IRON")),
            2 => Some(("FORGE AETHER WEAPON", "3 AETHER + 2 ESSENCE")),
            3 => Some(("FORGE RUNIC WEAPON", "3 RUNIC GOLD + 4 ESSENCE")),
            _ => None,
        }
    }

    pub fn can_forge_weapon(&self) -> bool {
        match self.weapon_tier {
            0 => self.wood >= 4 && self.copper >= 3,
            1 => self.wood >= 4 && self.iron >= 4,
            2 => self.aether >= 3 && self.essences >= 2,
            3 => self.runic_gold >= 3 && self.essences >= 4,
            _ => false,
        }
    }

    pub fn forge_next_weapon(&mut self) -> bool {
        if !self.can_forge_weapon() {
            return false;
        }
        match self.weapon_tier {
            0 => {
                self.inventory.consume_item(ItemKind::Block(BLOCK_WOOD), 4);
                self.inventory.consume_item(ItemKind::Material(MAT_COPPER), 3);
                self.weapon_tier = 1;
            }
            1 => {
                self.inventory.consume_item(ItemKind::Block(BLOCK_WOOD), 4);
                self.inventory.consume_item(ItemKind::Material(MAT_IRON), 4);
                self.weapon_tier = 2;
            }
            2 => {
                self.consume_aether(3);
                self.inventory.consume_item(ItemKind::Material(MAT_ESSENCE), 2);
                self.weapon_tier = 3;
            }
            3 => {
                self.consume_runic(3);
                self.inventory.consume_item(ItemKind::Material(MAT_ESSENCE), 4);
                self.weapon_tier = 4;
            }
            _ => return false,
        }
        self.equipped.weapon = GearItem::from_forged_tier(GearSlot::Weapon, self.weapon_tier, self.hero_class);
        self.recalc_derived_stats();
        self.sync_counts_from_inventory();
        true
    }

    fn consume_aether(&mut self, mut qty: u32) {
        let take_mat = self.inventory.count_of(ItemKind::Material(MAT_AETHER)).min(qty);
        if take_mat > 0 {
            self.inventory.consume_item(ItemKind::Material(MAT_AETHER), take_mat);
            qty -= take_mat;
        }
        if qty > 0 {
            self.inventory.consume_item(ItemKind::Block(BLOCK_AETHER_CRYSTAL), qty);
        }
    }

    fn consume_runic(&mut self, mut qty: u32) {
        let take_mat = self.inventory.count_of(ItemKind::Material(MAT_RUNIC_GOLD)).min(qty);
        if take_mat > 0 {
            self.inventory.consume_item(ItemKind::Material(MAT_RUNIC_GOLD), take_mat);
            qty -= take_mat;
        }
        if qty > 0 {
            self.inventory.consume_item(ItemKind::Block(BLOCK_RUNIC_GOLD), qty);
        }
    }

    pub fn next_pickaxe_cost(&self) -> Option<(&'static str, &'static str)> {
        match self.pickaxe_tier {
            0 => Some(("COPPER PICKAXE", "3 WOOD + 3 COPPER")),
            1 => Some(("IRON PICKAXE", "3 WOOD + 4 IRON")),
            2 => Some(("AETHER PICKAXE", "3 AETHER + 2 WOOD")),
            3 => Some(("RUNIC PICKAXE", "3 RUNIC GOLD + 2 ESSENCE")),
            _ => None,
        }
    }

    pub fn can_forge_pickaxe(&self) -> bool {
        match self.pickaxe_tier {
            0 => self.wood >= 3 && self.copper >= 3,
            1 => self.wood >= 3 && self.iron >= 4,
            2 => self.aether >= 3 && self.wood >= 2,
            3 => self.runic_gold >= 3 && self.essences >= 2,
            _ => false,
        }
    }

    pub fn forge_next_pickaxe(&mut self) -> bool {
        if !self.can_forge_pickaxe() {
            return false;
        }
        match self.pickaxe_tier {
            0 => {
                self.inventory.consume_item(ItemKind::Block(BLOCK_WOOD), 3);
                self.inventory.consume_item(ItemKind::Material(MAT_COPPER), 3);
                self.pickaxe_tier = 1;
            }
            1 => {
                self.inventory.consume_item(ItemKind::Block(BLOCK_WOOD), 3);
                self.inventory.consume_item(ItemKind::Material(MAT_IRON), 4);
                self.pickaxe_tier = 2;
            }
            2 => {
                self.consume_aether(3);
                self.inventory.consume_item(ItemKind::Block(BLOCK_WOOD), 2);
                self.pickaxe_tier = 3;
            }
            3 => {
                self.consume_runic(3);
                self.inventory.consume_item(ItemKind::Material(MAT_ESSENCE), 2);
                self.pickaxe_tier = 4;
            }
            _ => return false,
        }
        self.equipped.pickaxe = GearItem::from_forged_tier(GearSlot::Pickaxe, self.pickaxe_tier, self.hero_class);
        self.recalc_derived_stats();
        self.sync_counts_from_inventory();
        true
    }

    pub fn can_craft_torches(&self) -> bool {
        self.wood >= 1 && self.stone >= 1
    }

    pub fn craft_torches(&mut self) -> bool {
        if !self.can_craft_torches() {
            return false;
        }
        self.inventory.consume_item(ItemKind::Block(BLOCK_WOOD), 1);
        self.inventory.consume_item(ItemKind::Block(BLOCK_STONE), 1);
        self.inventory.add_item(ItemKind::Block(BLOCK_EMBER_TORCH), 8);
        self.sync_counts_from_inventory();
        true
    }

    pub fn next_armor_cost(&self) -> Option<(&'static str, &'static str)> {
        match self.armor_tier {
            0 => Some(("FORGE COPPER ARMOR", "4 STONE + 3 COPPER")),
            1 => Some(("FORGE IRON ARMOR", "5 STONE + 4 IRON")),
            2 => Some(("FORGE AETHER ARMOR", "3 AETHER + 3 ESSENCE")),
            3 => Some(("FORGE RUNIC ARMOR", "3 RUNIC GOLD + 4 ESSENCE")),
            _ => None,
        }
    }

    pub fn can_forge_armor(&self) -> bool {
        match self.armor_tier {
            0 => self.stone >= 4 && self.copper >= 3,
            1 => self.stone >= 5 && self.iron >= 4,
            2 => self.aether >= 3 && self.essences >= 3,
            3 => self.runic_gold >= 3 && self.essences >= 4,
            _ => false,
        }
    }

    pub fn forge_next_armor(&mut self) -> bool {
        if !self.can_forge_armor() {
            return false;
        }
        match self.armor_tier {
            0 => {
                self.inventory.consume_item(ItemKind::Block(BLOCK_STONE), 4);
                self.inventory.consume_item(ItemKind::Material(MAT_COPPER), 3);
                self.armor_tier = 1;
            }
            1 => {
                self.inventory.consume_item(ItemKind::Block(BLOCK_STONE), 5);
                self.inventory.consume_item(ItemKind::Material(MAT_IRON), 4);
                self.armor_tier = 2;
            }
            2 => {
                self.consume_aether(3);
                self.inventory.consume_item(ItemKind::Material(MAT_ESSENCE), 3);
                self.armor_tier = 3;
            }
            3 => {
                self.consume_runic(3);
                self.inventory.consume_item(ItemKind::Material(MAT_ESSENCE), 4);
                self.armor_tier = 4;
            }
            _ => return false,
        }
        self.equipped.chest = Some(GearItem::from_forged_tier(GearSlot::Chest, self.armor_tier, self.hero_class));
        self.equipped.helm = Some(GearItem::from_forged_tier(GearSlot::Helm, self.armor_tier, self.hero_class));
        self.recalc_derived_stats();
        self.sync_counts_from_inventory();
        true
    }

    pub fn next_wings_cost(&self) -> Option<(&'static str, &'static str)> {
        match self.wings_tier {
            0 => Some(("CRAFT LEAF WINGS", "4 WOOD + 3 COPPER")),
            1 => Some(("CRAFT SKY FEATHER", "4 IRON + 2 AETHER")),
            2 => Some(("CRAFT AETHER WINGS", "4 AETHER + 3 ESSENCE")),
            3 => Some(("CRAFT PHOENIX WINGS", "4 RUNIC GOLD + 5 ESSENCE")),
            _ => None,
        }
    }

    pub fn can_forge_wings(&self) -> bool {
        match self.wings_tier {
            0 => self.wood >= 4 && self.copper >= 3,
            1 => self.iron >= 4 && self.aether >= 2,
            2 => self.aether >= 4 && self.essences >= 3,
            3 => self.runic_gold >= 4 && self.essences >= 5,
            _ => false,
        }
    }

    pub fn forge_next_wings(&mut self) -> bool {
        if !self.can_forge_wings() {
            return false;
        }
        match self.wings_tier {
            0 => {
                self.inventory.consume_item(ItemKind::Block(BLOCK_WOOD), 4);
                self.inventory.consume_item(ItemKind::Material(MAT_COPPER), 3);
                self.wings_tier = 1;
            }
            1 => {
                self.inventory.consume_item(ItemKind::Material(MAT_IRON), 4);
                self.consume_aether(2);
                self.wings_tier = 2;
            }
            2 => {
                self.consume_aether(4);
                self.inventory.consume_item(ItemKind::Material(MAT_ESSENCE), 3);
                self.wings_tier = 3;
            }
            3 => {
                self.consume_runic(4);
                self.inventory.consume_item(ItemKind::Material(MAT_ESSENCE), 5);
                self.wings_tier = 4;
            }
            _ => return false,
        }
        self.equipped.wings = Some(GearItem::from_forged_tier(GearSlot::Wings, self.wings_tier, self.hero_class));
        self.recalc_derived_stats();
        self.hp = self.max_hp;
        self.sync_counts_from_inventory();
        true
    }

    pub fn can_craft_potion(&self) -> bool {
        self.gold >= 15 || (self.wood >= 2 && self.essences >= 1)
    }

    pub fn craft_potion(&mut self) -> bool {
        if self.wood >= 2 && self.essences >= 1 {
            self.inventory.consume_item(ItemKind::Block(BLOCK_WOOD), 2);
            self.inventory.consume_item(ItemKind::Material(MAT_ESSENCE), 1);
            self.inventory.add_item(ItemKind::Potion, 1);
            self.sync_counts_from_inventory();
            true
        } else if self.gold >= 15 {
            self.gold -= 15;
            self.inventory.add_item(ItemKind::Potion, 1);
            self.sync_counts_from_inventory();
            true
        } else {
            false
        }
    }

    pub fn can_craft_relic(&self) -> bool {
        self.stone >= 4 && self.essences >= 2
    }

    pub fn craft_relic(&mut self) -> bool {
        if self.can_craft_relic() {
            self.inventory.consume_item(ItemKind::Block(BLOCK_STONE), 4);
            self.inventory.consume_item(ItemKind::Material(MAT_ESSENCE), 2);
            self.inventory.add_item(ItemKind::BossRelic, 1);
            self.sync_counts_from_inventory();
            true
        } else {
            false
        }
    }

    pub fn skill_names(cls: HeroClass, sub: HeroSubclass) -> (&'static str, &'static str) {
        match (cls, sub) {
            (HeroClass::Warrior, HeroSubclass::Berserker) => ("RAGE SPIN", "BLOOD SLAM"),
            (HeroClass::Warrior, HeroSubclass::Paladin) => ("HOLY SPIN", "AEGIS HEAL"),
            (HeroClass::Rogue, HeroSubclass::RangerSniper) => ("SNIPER", "EAGLE LEAP"),
            (HeroClass::Rogue, HeroSubclass::Windstrider) => ("5-VOLLEY", "GALE SURGE"),
            (HeroClass::Mage, HeroSubclass::Pyromancer) => ("FIRE NOVA", "METEOR"),
            (HeroClass::Mage, HeroSubclass::Cryomancer) => ("FROST NOVA", "ICE LANCE"),
            (HeroClass::Summoner, HeroSubclass::NecroVoid) => ("SHADOWS", "DARK VOID"),
            (HeroClass::Summoner, HeroSubclass::SpiritHealer) => ("WISPS", "COOP HEAL"),
            (HeroClass::Warrior, _) => ("WHIRLWIND", "LEAP SLAM"),
            (HeroClass::Rogue, _) => ("VOLLEY", "WIND STEP"),
            (HeroClass::Mage, _) => ("NOVA", "METEOR"),
            (HeroClass::Summoner, _) => ("BARRAGE", "SOUL PULSE"),
        }
    }
}

pub struct CombatEvents {
    pub player_hurt: bool,
    pub player_died: bool,
    pub loot_picked: bool,
    pub rare_loot_picked: bool,
    pub leveled_up: bool,
    pub parried: bool,
    pub crit_landed: bool,
}

impl Default for CombatEvents {
    fn default() -> Self {
        Self {
            player_hurt: false,
            player_died: false,
            loot_picked: false,
            rare_loot_picked: false,
            leveled_up: false,
            parried: false,
            crit_landed: false,
        }
    }
}

/// Projétil 3D inimigo real e desviável (flechas, orbes necróticos, lanças de gelo, bolas de fogo de Boss!).
#[derive(Clone, Copy)]
pub struct EnemyProjectile {
    pub active: bool,
    pub pos: Vec3,
    pub vel: Vec3,
    pub dmg: f32,
    pub radius: f32,
    pub ttl: f32,
    pub homing: f32,
    pub color: [f32; 3],
}

impl Default for EnemyProjectile {
    fn default() -> Self {
        Self {
            active: false,
            pos: Vec3::ZERO,
            vel: Vec3::ZERO,
            dmg: 8.0,
            radius: 0.45,
            ttl: 0.0,
            homing: 0.0,
            color: [1.0, 0.4, 0.2],
        }
    }
}

/// Lacaio 3D autônomo do Summoner (3 Cavaleiros das Sombras reais que perseguem e atacam inimigos e bosses!)
#[derive(Clone, Copy)]
pub struct SummonMinion {
    pub active: bool,
    pub pos: Vec3,
    pub yaw: f32,
    pub attack_cd: f32,
    pub strike_flash: f32,
}

impl Default for SummonMinion {
    fn default() -> Self {
        Self {
            active: false,
            pos: Vec3::ZERO,
            yaw: 0.0,
            attack_cd: 0.0,
            strike_flash: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BossKind {
    ObsidianGuardian, // Nexus Monolith (Void & Ember)
    SporeSovereign,   // Luminous Mushroom Grove (Rei Cogumelo + mini-slimes!)
    FrostTitan,       // Alpine Peaks / Frozen Glacier (Guardião de Gelo)
    SandPharaoh,      // Sunlit Dunes / Crystal Badlands (Faraó de Areia)
    MagmaWyrm,        // Volcanic Caldera (Senhor da Caldeira)
    BogLich,          // Haunted Emerald Bog / Tropical Jungle (Lich do Pântano)
}

impl BossKind {
    pub const fn to_u8(self) -> u8 {
        match self {
            BossKind::ObsidianGuardian => 0,
            BossKind::SporeSovereign => 1,
            BossKind::FrostTitan => 2,
            BossKind::SandPharaoh => 3,
            BossKind::MagmaWyrm => 4,
            BossKind::BogLich => 5,
        }
    }

    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => BossKind::SporeSovereign,
            2 => BossKind::FrostTitan,
            3 => BossKind::SandPharaoh,
            4 => BossKind::MagmaWyrm,
            5 => BossKind::BogLich,
            _ => BossKind::ObsidianGuardian,
        }
    }

    pub const fn title(self, phase2: bool) -> &'static str {
        match (self, phase2) {
            (BossKind::ObsidianGuardian, false) => "OBSIDIAN GUARDIAN  -  WORLD BOSS",
            (BossKind::ObsidianGuardian, true) => "OBSIDIAN GUARDIAN  -  PHASE II ENRAGED",
            (BossKind::SporeSovereign, false) => "SPORE SOVEREIGN  -  MUSHROOM KING",
            (BossKind::SporeSovereign, true) => "SPORE SOVEREIGN  -  SPORE FRENZY",
            (BossKind::FrostTitan, false) => "FROST TITAN  -  GLACIAL COLOSSUS",
            (BossKind::FrostTitan, true) => "FROST TITAN  -  BLIZZARD WRATH",
            (BossKind::SandPharaoh, false) => "SAND PHARAOH  -  DUNE SOVEREIGN",
            (BossKind::SandPharaoh, true) => "SAND PHARAOH  -  SOLAR CURSE",
            (BossKind::MagmaWyrm, false) => "CALDERA MAGMA WYRM  -  SKY DRAGON BOSS",
            (BossKind::MagmaWyrm, true) => "CALDERA MAGMA WYRM  -  INFERNO FLIGHT",
            (BossKind::BogLich, false) => "HAUNTED BOG LICH  -  SPECTRAL KING",
            (BossKind::BogLich, true) => "HAUNTED BOG LICH  -  SOUL HARVEST",
        }
    }

    pub const fn max_hp(self) -> f32 {
        match self {
            BossKind::ObsidianGuardian => 850.0,
            BossKind::SporeSovereign => 920.0,
            BossKind::FrostTitan => 1050.0,
            BossKind::SandPharaoh => 1120.0,
            BossKind::BogLich => 1180.0,
            BossKind::MagmaWyrm => 1350.0,
        }
    }

    pub const fn bar_color(self, phase2: bool) -> [f32; 4] {
        if phase2 {
            return [0.92, 0.24, 0.30, 1.0];
        }
        match self {
            BossKind::ObsidianGuardian => [0.76, 0.44, 0.98, 1.0],
            BossKind::SporeSovereign => [0.90, 0.34, 0.72, 1.0],
            BossKind::FrostTitan => [0.34, 0.84, 1.0, 1.0],
            BossKind::SandPharaoh => [0.96, 0.76, 0.28, 1.0],
            BossKind::MagmaWyrm => [1.0, 0.44, 0.14, 1.0],
            BossKind::BogLich => [0.28, 0.94, 0.62, 1.0],
        }
    }
}

pub struct ObsidianBoss {
    pub active: bool,
    pub kind: BossKind,
    pub pos: Vec3,
    pub yaw: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub phase2: bool,
    pub hit_flash: f32,
    pub slam_timer: f32, // > 0 = anel crescendo no chão antes do Slam / Dragon Dive!
    pub slam_max_timer: f32,
    pub slam_radius: f32,
    pub slam_origin: Vec3,
    pub attack_cd: f32,
    pub pattern_step: u8,
    pub charge_timer: f32,
    pub charge_dir: Vec3,
    pub is_flying: bool,
    pub fly_altitude: f32,
    pub fly_timer: f32,
    pub orbit_angle: f32,
}

impl Default for ObsidianBoss {
    fn default() -> Self {
        Self {
            active: false,
            kind: BossKind::ObsidianGuardian,
            pos: Vec3::ZERO,
            yaw: 0.0,
            hp: 850.0,
            max_hp: 850.0,
            phase2: false,
            hit_flash: 0.0,
            slam_timer: 0.0,
            slam_max_timer: 1.15,
            slam_radius: 7.4,
            slam_origin: Vec3::ZERO,
            attack_cd: 1.5,
            pattern_step: 0,
            charge_timer: 0.0,
            charge_dir: Vec3::Z,
            is_flying: false,
            fly_altitude: 0.0,
            fly_timer: 6.0,
            orbit_angle: 0.0,
        }
    }
}

pub struct FoxPet {
    pub active: bool,
    pub pos: Vec3,
    pub yaw: f32,
    pub hop_phase: f32,
    pub bite_cd: f32,
}

impl Default for FoxPet {
    fn default() -> Self {
        Self {
            active: false,
            pos: Vec3::ZERO,
            yaw: 0.0,
            hop_phase: 0.0,
            bite_cd: 0.0,
        }
    }
}

pub struct LootToast {
    pub title: String,
    pub stats: String,
    pub delta: String,
    pub color: [f32; 4],
    pub is_upgrade: bool,
    pub timer: f32,
}

pub struct CombatSystem {
    pub hero: HeroCombatStats,
    pub boss: ObsidianBoss,
    pub pet: FoxPet,
    pub minions: [SummonMinion; 3],
    pub enemies: [Enemy; MAX_ENEMIES],
    pub drops: Vec<LootDrop>,
    pub loot_toasts: Vec<LootToast>,
    pub floaters: Vec<FloatingText>,
    pub slash_arcs: Vec<SlashArc>,
    pub enemy_projectiles: [EnemyProjectile; 36],
    pub camps: Vec<SealedCamp>,
    pub cleared_camps: Vec<u64>,
    pub quest: ActiveQuest,
    pub remote_client_mode: bool,
    pub peaceful_mode: bool,
    pub pending_client_hits: Vec<(u8, bool, f32, [f32; 3])>,
    pub pending_shared_rewards: Vec<(u32, u32, u32, bool, Vec3, String)>,
    pub recent_kills: u32,
    pub event_xp_bonus: bool, // 2x XP & Essências durante Lua de Sangue!
    pub is_night: bool,       // Noite realmente perigosa (+40% dano, +35% spd, 2x XP & mais drops Raros!)
    pub rested_timer: f32,    // Buff de Descansado na Base (+15% XP e regen extra de HP/MP)
    pub recall_cd: f32,       // Cooldown do retorno à Base [H]
    pub dungeon_floor_y: Option<f32>, // Piso ativo quando dentro de uma Mega-Dungeon subterrânea!
    pub pending_crit_sfx: bool,
    pub(super) spawn_timer: f32,
    pub(super) camp_scan_timer: f32,
    pub(super) drop_cursor: usize,
    pub(super) floater_cursor: usize,
    pub(super) rng: u32,
}


