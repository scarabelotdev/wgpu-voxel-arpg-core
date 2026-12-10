mod atlas;
mod poi;
mod structures;

pub use atlas::*;
pub use poi::*;
use structures::*;

use crate::blocks::*;
use crate::chunk::{ChunkCoord, CubicChunk, PackedLight, CHUNK_SIZE, CHUNK_SIZE_I32};
use crate::noise::{fbm_2d, fbm_3d, hash_unit};
use serde::{Deserialize, Serialize};

pub const SEA_LEVEL: i32 = 5;

pub const BIOME_COUNT: usize = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Biome {
    VerdantForest,
    AlpinePeaks,
    SunlitDesert,
    VoidCorruption,
    MushroomGrove,
    AutumnForest,
    SakuraValley,
    HauntedBog,
    TropicalJungle,
    CrystalBadlands,
    FrozenGlacier,
    VolcanicCaldera,
}

impl Biome {
    pub const fn idx(self) -> usize {
        match self {
            Biome::VerdantForest => 0,
            Biome::AlpinePeaks => 1,
            Biome::SunlitDesert => 2,
            Biome::VoidCorruption => 3,
            Biome::MushroomGrove => 4,
            Biome::AutumnForest => 5,
            Biome::SakuraValley => 6,
            Biome::HauntedBog => 7,
            Biome::TropicalJungle => 8,
            Biome::CrystalBadlands => 9,
            Biome::FrozenGlacier => 10,
            Biome::VolcanicCaldera => 11,
        }
    }

    pub const fn from_idx(idx: usize) -> Self {
        match idx {
            0 => Biome::VerdantForest,
            1 => Biome::AlpinePeaks,
            2 => Biome::SunlitDesert,
            3 => Biome::VoidCorruption,
            4 => Biome::MushroomGrove,
            5 => Biome::AutumnForest,
            6 => Biome::SakuraValley,
            7 => Biome::HauntedBog,
            8 => Biome::TropicalJungle,
            9 => Biome::CrystalBadlands,
            10 => Biome::FrozenGlacier,
            _ => Biome::VolcanicCaldera,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Biome::VerdantForest => "Verdant Meadow",
            Biome::AlpinePeaks => "Alpine Peaks",
            Biome::SunlitDesert => "Sunlit Dunes",
            Biome::VoidCorruption => "Void & Ember Rift",
            Biome::MushroomGrove => "Luminous Mushroom Grove",
            Biome::AutumnForest => "Golden Autumn Woods",
            Biome::SakuraValley => "Sakura & Bamboo Valley",
            Biome::HauntedBog => "Haunted Emerald Bog",
            Biome::TropicalJungle => "Tropical Jungle & Coral",
            Biome::CrystalBadlands => "Crystal Terracotta Canyon",
            Biome::FrozenGlacier => "Frozen Glacier & Aurora",
            Biome::VolcanicCaldera => "Volcanic Caldera",
        }
    }

    pub const fn map_color(self) -> [f32; 4] {
        match self {
            Biome::VerdantForest => [0.36, 0.68, 0.34, 1.0],
            Biome::AlpinePeaks => [0.76, 0.80, 0.88, 1.0],
            Biome::SunlitDesert => [0.88, 0.74, 0.44, 1.0],
            Biome::VoidCorruption => [0.46, 0.24, 0.58, 1.0],
            Biome::MushroomGrove => [0.72, 0.36, 0.64, 1.0],
            Biome::AutumnForest => [0.88, 0.48, 0.18, 1.0],
            Biome::SakuraValley => [0.94, 0.58, 0.72, 1.0],
            Biome::HauntedBog => [0.22, 0.46, 0.34, 1.0],
            Biome::TropicalJungle => [0.16, 0.62, 0.28, 1.0],
            Biome::CrystalBadlands => [0.78, 0.38, 0.24, 1.0],
            Biome::FrozenGlacier => [0.54, 0.84, 0.98, 1.0],
            Biome::VolcanicCaldera => [0.34, 0.18, 0.18, 1.0],
        }
    }

    pub const fn danger_bonus(self) -> u32 {
        match self {
            Biome::VerdantForest | Biome::AutumnForest | Biome::SakuraValley => 0,
            Biome::MushroomGrove | Biome::SunlitDesert | Biome::TropicalJungle => 1,
            Biome::AlpinePeaks | Biome::HauntedBog | Biome::CrystalBadlands => 2,
            Biome::FrozenGlacier => 3,
            Biome::VolcanicCaldera | Biome::VoidCorruption => 4,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimatedLandmarkKind {
    Windmill,
    Campfire,
    SkySanctuary,
    TreasureChest,
    VillageNpc,
    WaterfallBase,
    WindObelisk,
}

#[derive(Debug, Clone, Copy)]
pub struct AnimatedLandmark {
    pub kind: AnimatedLandmarkKind,
    pub pos: glam::Vec3,
    pub seed_phase: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum WorldSize {
    Small,
    #[default]
    Medium,
    Large,
    Infinite,
}

impl WorldSize {
    pub const fn name(self) -> &'static str {
        match self {
            WorldSize::Small => "SMALL",
            WorldSize::Medium => "MEDIUM",
            WorldSize::Large => "LARGE",
            WorldSize::Infinite => "INFINITE",
        }
    }

    pub const fn label_km(self) -> &'static str {
        match self {
            WorldSize::Small => "SMALL (3.0 KM)",
            WorldSize::Medium => "MEDIUM (8.0 KM)",
            WorldSize::Large => "LARGE (16.0 KM)",
            WorldSize::Infinite => "INFINITE REALMS",
        }
    }

    pub const fn desc(self) -> &'static str {
        match self {
            WorldSize::Small => "3 KM CONTINENT - FAST CO-OP & ALL 12 BIOMES CLOSE",
            WorldSize::Medium => "8 KM EPIC CONTINENT - LONG WING EXPEDITIONS",
            WorldSize::Large => "16 KM COLOSSAL WORLD - MONTHS OF EXPLORATION",
            WorldSize::Infinite => "ENDLESS ARCHIPELAGOS & CONTINENTS FOREVER!",
        }
    }

    /// Raio do continente principal em blocos (no modo Infinite, é o raio do continente natal antes dos arquipélagos infinitos!).
    pub const fn continent_radius(self) -> f32 {
        match self {
            WorldSize::Small => 1380.0,
            WorldSize::Medium => 3680.0,
            WorldSize::Large => 7400.0,
            WorldSize::Infinite => 3800.0,
        }
    }

    /// Passo (blocos por célula) para o mapa continental 96x96 em jogo.
    pub const fn map_step_blocks(self) -> i32 {
        match self {
            WorldSize::Small => 32,
            WorldSize::Medium => 84,
            WorldSize::Large => 170,
            WorldSize::Infinite => 128,
        }
    }

    /// Passo (blocos por célula) para o Atlas 28x28 nas telas de World Select / Create.
    pub const fn preview_step_blocks(self) -> i32 {
        match self {
            WorldSize::Small => 116,
            WorldSize::Medium => 305,
            WorldSize::Large => 615,
            WorldSize::Infinite => 320,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldConfig {
    pub seed: u64,
    pub hardmode: bool,
    pub gravity_scale: f32,
    pub ore_multiplier: f32,
    #[serde(default)]
    pub size: WorldSize,
}

impl Default for WorldConfig {
    fn default() -> Self {
        Self {
            seed: 0x6772_696E_6461_11A0,
            hardmode: false,
            gravity_scale: 1.0,
            ore_multiplier: 1.0,
            size: WorldSize::Medium,
        }
    }
}

/// Escala de Perigo por distância do spawn + bioma (Lv.1 no vale inicial -> Lv.30+ nas fronteiras distantes!).
pub fn danger_level_at(wx: f32, wz: f32, cfg: &WorldConfig) -> u32 {
    let dist = (wx * wx + wz * wz).sqrt();
    let biome = sample_biome(wx.floor() as i32, wz.floor() as i32, cfg);
    let step_m = match cfg.size {
        WorldSize::Small => 95.0,
        WorldSize::Medium => 180.0,
        WorldSize::Large | WorldSize::Infinite => 260.0,
    };
    let dist_lv = ((dist - 80.0).max(0.0) / step_m).floor() as u32;
    let hard_bonus = if cfg.hardmode { 3 } else { 0 };
    (1 + dist_lv + biome.danger_bonus() + hard_bonus).min(50)
}

#[inline]
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn biome_from_idx(idx: usize) -> Biome {
    match idx {
        1 => Biome::AlpinePeaks,
        2 => Biome::SunlitDesert,
        3 => Biome::VoidCorruption,
        4 => Biome::MushroomGrove,
        5 => Biome::AutumnForest,
        6 => Biome::SakuraValley,
        7 => Biome::HauntedBog,
        8 => Biome::TropicalJungle,
        9 => Biome::CrystalBadlands,
        10 => Biome::FrozenGlacier,
        11 => Biome::VolcanicCaldera,
        _ => Biome::VerdantForest,
    }
}

struct BiomeAnchors {
    /// 11 âncoras continentais em 2 anéis (5 biomas no anel interno + 6 no anel externo = TODOS os 12 biomas garantidos!).
    pts: [(f32, f32, usize, f32, f32); 11], // (ax, az, biome_idx, r_inner, r_outer)
    radius: f32,
    nf: f32,
    warp_amp: f32,
    warp_f: f32,
}

impl BiomeAnchors {
    #[inline]
    fn new(cfg: &WorldConfig) -> Self {
        let radius = cfg.size.continent_radius();
        let freq_scale = (1400.0 / radius).clamp(0.28, 1.25);
        let base_a = hash_unit(11, 23, 37, cfg.seed ^ 0xB10E_0001) * std::f32::consts::TAU;
        let inner_biomes: [usize; 5] = [5, 6, 4, 7, 8]; // Autumn, Sakura, Mushroom, HauntedBog, TropicalJungle
        let outer_biomes: [usize; 6] = [1, 2, 9, 10, 11, 3]; // Peaks, Desert, Badlands, Glacier, Volcano, Void

        let mut pts = [(0.0f32, 0.0f32, 0usize, 100.0f32, 300.0f32); 11];
        for i in 0..5usize {
            let ja = (hash_unit(i as i32, 7, 19, cfg.seed ^ 0xB10E_0002) - 0.5) * 0.24;
            let jr = 0.92 + hash_unit(i as i32, 31, 43, cfg.seed ^ 0xB10E_0003) * 0.16;
            let ang = base_a + (i as f32) * (std::f32::consts::TAU / 5.0) + ja;
            let r = radius * 0.36 * jr;
            pts[i] = (ang.cos() * r, ang.sin() * r, inner_biomes[i], radius * 0.18, radius * 0.44);
        }
        for i in 0..6usize {
            let ja = (hash_unit(i as i32 + 10, 13, 29, cfg.seed ^ 0xB10E_0004) - 0.22) * 0.22;
            let jr = 0.92 + hash_unit(i as i32 + 10, 41, 53, cfg.seed ^ 0xB10E_0005) * 0.14;
            let ang = base_a + 0.52 + (i as f32) * (std::f32::consts::TAU / 6.0) + ja;
            let r = radius * 0.68 * jr;
            pts[5 + i] = (ang.cos() * r, ang.sin() * r, outer_biomes[i], radius * 0.22, radius * 0.50);
        }

        Self {
            pts,
            radius,
            nf: freq_scale.sqrt(),
            warp_amp: radius * 0.09,
            warp_f: 0.00085 * freq_scale,
        }
    }
}

/// Pesos contínuos dos 12 biomas com 2 anéis orgânicos garantidos + arquipélagos infinitos além do continente natal!
fn biome_weights_with_anchors(
    wx: i32,
    wz: i32,
    cfg: &WorldConfig,
    anc: &BiomeAnchors,
) -> ([f32; BIOME_COUNT], Biome, Biome, f32) {
    let fx = wx as f32;
    let fz = wz as f32;
    let dist = (fx * fx + fz * fz).sqrt();

    let spawn_safe = 1.0 - smoothstep(48.0, 88.0, dist);
    let not_spawn = 1.0 - spawn_safe;

    let mut raw_w = [0.0f32; BIOME_COUNT];

    if not_spawn > 0.001 {
        let wx_w = fx + fbm_2d(fx * anc.warp_f, fz * anc.warp_f, cfg.seed ^ 0x41D0_1111, 1) * anc.warp_amp;
        let wz_w = fz + fbm_2d(fx * anc.warp_f, fz * anc.warp_f, cfg.seed ^ 0x41D0_2222, 1) * anc.warp_amp;

        // 11 macro-âncoras garantidas no continente principal (Small 3km / Medium 8km / Large 16km / Home Continent de Infinite)
        for &(ax, az, b_idx, r_in, r_out) in &anc.pts {
            let dx = wx_w - ax;
            let dz = wz_w - az;
            let d2 = dx * dx + dz * dz;
            let r_out2 = r_out * r_out;
            if d2 < r_out2 {
                let inf = (1.0 - smoothstep(r_in, r_out, d2.sqrt())) * not_spawn;
                raw_w[b_idx] = raw_w[b_idx].max(inf * 1.35);
            }
        }

        // Modo INFINITE além do continente natal: super-células procedurais de 2400m gerando biomas épicos pra voar!
        if cfg.size == WorldSize::Infinite && dist > anc.radius * 0.85 {
            let cell = 2400.0f32;
            let gx = (wx_w / cell).floor() as i32;
            let gz = (wz_w / cell).floor() as i32;
            for dz_c in -1..=1 {
                for dx_c in -1..=1 {
                    let cx = gx + dx_c;
                    let cz = gz + dz_c;
                    let h_b = hash_unit(cx, 701, cz, cfg.seed ^ 0x1AF1_A17E);
                    let b_idx = ((h_b * BIOME_COUNT as f32) as usize).min(BIOME_COUNT - 1);
                    let px = (cx as f32 + 0.25 + hash_unit(cx, 11, cz, cfg.seed ^ 0x22) * 0.5) * cell;
                    let pz = (cz as f32 + 0.25 + hash_unit(cx, 33, cz, cfg.seed ^ 0x44) * 0.5) * cell;
                    let d_c = ((wx_w - px).powi(2) + (wz_w - pz).powi(2)).sqrt();
                    let w_c = 1.0 - smoothstep(cell * 0.22, cell * 0.78, d_c);
                    if w_c > 0.01 {
                        raw_w[b_idx] = raw_w[b_idx].max(w_c * 1.45);
                    }
                }
            }
        }
    }

    // Ruído orgânico multi-escala (biomas 2.5x-3x maiores para voos épicos com transições suaves!)
    let nf = anc.nf;
    let temp = fbm_2d(fx * 0.0011 * nf, fz * 0.0011 * nf, cfg.seed ^ 0xA11CE, 2);
    let humid = fbm_2d(fx * 0.0012 * nf, fz * 0.0012 * nf, cfg.seed ^ 0x5EED_CAFE, 2);
    let rugged = fbm_2d(fx * 0.0013 * nf, fz * 0.0013 * nf, cfg.seed ^ 0x7777, 2);
    let arcane = fbm_2d(fx * 0.0015 * nf, fz * 0.0015 * nf, cfg.seed ^ 0xFA1E_BEEF, 2);

    raw_w[1] += smoothstep(0.24, 0.52, rugged) * 0.45 * not_spawn;
    raw_w[2] += smoothstep(0.26, 0.54, temp - humid * 0.5) * 0.45 * not_spawn;
    let void_th = if cfg.hardmode { 0.22 } else { 0.38 };
    raw_w[3] += smoothstep(void_th, void_th + 0.22, arcane) * (if cfg.hardmode { 0.70 } else { 0.42 }) * not_spawn;
    raw_w[4] += smoothstep(0.24, 0.50, humid + arcane * 0.4) * 0.40 * not_spawn;
    raw_w[5] += smoothstep(0.22, 0.48, -temp * 0.4 + rugged * 0.5) * 0.42 * not_spawn;
    raw_w[6] += smoothstep(0.24, 0.50, humid * 0.6 - rugged * 0.3) * 0.40 * not_spawn;
    raw_w[7] += smoothstep(0.26, 0.54, humid - temp * 0.3) * 0.42 * not_spawn;
    raw_w[8] += smoothstep(0.26, 0.54, temp * 0.6 + humid * 0.6) * 0.42 * not_spawn;
    raw_w[9] += smoothstep(0.28, 0.56, temp * 0.5 + rugged * 0.5) * 0.42 * not_spawn;
    raw_w[10] += smoothstep(0.28, 0.56, -temp - arcane * 0.2) * 0.42 * not_spawn;
    raw_w[11] += smoothstep(0.32, 0.60, rugged * 0.6 + temp * 0.5) * 0.42 * not_spawn;

    // Mantém 3 bolsos cênicos icônicos próximos ao spawn (~68m) para horizonte rico desde o primeiro segundo!
    let mush_d2 = (fx + 68.0).powi(2) + (fz - 54.0).powi(2);
    if mush_d2 < 38.0 * 38.0 {
        raw_w[4] = raw_w[4].max((1.0 - smoothstep(16.0, 38.0, mush_d2.sqrt())) * 1.45);
    }
    let aut_d2 = (fx - 68.0).powi(2) + (fz + 18.0).powi(2);
    if aut_d2 < 40.0 * 40.0 {
        raw_w[5] = raw_w[5].max((1.0 - smoothstep(16.0, 40.0, aut_d2.sqrt())) * 1.45);
    }
    let sak_d2 = (fx + 44.0).powi(2) + (fz + 66.0).powi(2);
    if sak_d2 < 40.0 * 40.0 {
        raw_w[6] = raw_w[6].max((1.0 - smoothstep(16.0, 40.0, sak_d2.sqrt())) * 1.45);
    }

    let mut max_other = 0.0f32;
    for i in 1..BIOME_COUNT {
        if raw_w[i] > max_other {
            max_other = raw_w[i];
        }
    }
    raw_w[0] = (0.76 - max_other * 0.72).max(0.0) + spawn_safe * 2.1;

    let mut total = 0.0f32;
    for wv in raw_w {
        total += wv;
    }
    let inv_t = 1.0 / total.max(0.001);
    let mut weights = [0.0f32; BIOME_COUNT];
    let mut best_i = 0usize;
    let mut best_w = -1.0f32;
    let mut second_i = 0usize;
    let mut second_w = -1.0f32;
    for i in 0..BIOME_COUNT {
        let wn = raw_w[i] * inv_t;
        weights[i] = wn;
        if wn > best_w {
            second_i = best_i;
            second_w = best_w;
            best_i = i;
            best_w = wn;
        } else if wn > second_w {
            second_i = i;
            second_w = wn;
        }
    }

    (weights, biome_from_idx(best_i), biome_from_idx(second_i), (best_w - second_w).max(0.0))
}

fn biome_weights(wx: i32, wz: i32, cfg: &WorldConfig) -> ([f32; BIOME_COUNT], Biome, Biome, f32) {
    let anc = BiomeAnchors::new(cfg);
    biome_weights_with_anchors(wx, wz, cfg, &anc)
}

pub fn sample_biome(wx: i32, wz: i32, cfg: &WorldConfig) -> Biome {
    biome_weights(wx, wz, cfg).1
}

/// Distância de um ponto até um segmento 2D (para estradas rústicas conectando Spawn -> Vila -> Torres!).
#[inline]
fn dist_to_segment(px: f32, pz: f32, ax: f32, az: f32, bx: f32, bz: f32) -> f32 {
    let abx = bx - ax;
    let abz = bz - az;
    let apx = px - ax;
    let apz = pz - az;
    let denom = (abx * abx + abz * abz).max(0.0001);
    let t = ((apx * abx + apz * abz) / denom).clamp(0.0, 1.0);
    let cx = ax + abx * t;
    let cz = az + abz * t;
    ((px - cx).powi(2) + (pz - cz).powi(2)).sqrt()
}

/// Fator de estrada aconchegante (1.0 no centro da trilha de terra/pedra, 0.0 fora) ligando os marcos iniciais!
#[inline]
fn road_factor(wx: i32, wz: i32, cfg: &WorldConfig) -> f32 {
    if wx < -42 || wx > 58 || wz < -12 || wz > 42 {
        return 0.0;
    }
    let fx = wx as f32;
    let fz = wz as f32;
    // Leve sinuosidade orgânica para a estrada parecer natural e feita à mão
    let wobble = fbm_2d(fx * 0.075, fz * 0.075, cfg.seed ^ 0x20AD, 2) * 1.45;
    let px = fx + wobble;
    let pz = fz - wobble * 0.7;

    let mut d = f32::MAX;
    // Trilha Leste: Spawn (0,0) -> Monólito (12,12) -> Moinho (34,18) -> Vila (46,12) & (44,28)
    let east_pts: [(f32, f32); 5] = [(0.0, 0.0), (12.0, 12.0), (24.0, 15.0), (34.0, 18.0), (44.0, 17.0)];
    for s in 0..(east_pts.len() - 1) {
        d = d.min(dist_to_segment(px, pz, east_pts[s].0, east_pts[s].1, east_pts[s + 1].0, east_pts[s + 1].1));
    }
    d = d.min(dist_to_segment(px, pz, 44.0, 17.0, 44.0, 26.0));
    // Trilha Oeste: Spawn (0,0) -> Fogueira (-16,14) -> Torre de Vigia (-28,26)
    let west_pts: [(f32, f32); 3] = [(0.0, 0.0), (-16.0, 14.0), (-26.0, 24.0)];
    for s in 0..(west_pts.len() - 1) {
        d = d.min(dist_to_segment(px, pz, west_pts[s].0, west_pts[s].1, west_pts[s + 1].0, west_pts[s + 1].1));
    }
    1.0 - smoothstep(1.35, 2.75, d)
}

/// Amostra um Atlas continental determinístico de 12 biomas + rios + oceano/arquipélagos
/// (usado no World Select/Create e no Mapa Continental em jogo!).
fn river_factor(wx: i32, wz: i32, cfg: &WorldConfig) -> f32 {
    let fx = wx as f32;
    let fz = wz as f32;
    // Mantém o centro exato do spawn seco, mas deixa o rio passar bem pertinho (~26m+)!
    let d_spawn = (fx * fx + fz * fz).sqrt();
    if d_spawn < 20.0 {
        return 0.0;
    }
    let warp_x = fbm_2d(fx * 0.009, fz * 0.009, cfg.seed ^ 0x3141, 2) * 14.0;
    let warp_z = fbm_2d(fx * 0.009, fz * 0.009, cfg.seed ^ 0x2718, 2) * 14.0;
    let r = fbm_2d((fx + warp_x) * 0.0055, (fz + warp_z) * 0.0055, cfg.seed ^ 0xA1E7, 3).abs();
    let carve = 1.0 - smoothstep(0.022, 0.068, r);
    carve * smoothstep(20.0, 32.0, d_spawn)
}

/// Verifica se uma coordenada está num Oásis do Deserto (pequeno lago verdejante no meio das dunas).
#[inline]
fn desert_oasis_factor(wx: i32, wz: i32, cfg: &WorldConfig) -> f32 {
    let cell = 84i32;
    let cx = wx.div_euclid(cell);
    let cz = wz.div_euclid(cell);
    let h = hash_unit(cx, 77, cz, cfg.seed ^ 0x0A515);
    if h < 0.45 {
        return 0.0;
    }
    let ox = cx * cell + 20 + (hash_unit(cx, 12, cz, cfg.seed ^ 0x101) * 44.0) as i32;
    let oz = cz * cell + 20 + (hash_unit(cx, 34, cz, cfg.seed ^ 0x202) * 44.0) as i32;
    let d = (((wx - ox) as f32).powi(2) + ((wz - oz) as f32).powi(2)).sqrt();
    1.0 - smoothstep(4.5, 11.5, d)
}

/// Esculpe ravinas monumentais serpenteando pelo continente (largas o suficiente para planar e abrir bocas de caverna!).
fn ravine_factor(wx: i32, wz: i32, cfg: &WorldConfig) -> f32 {
    let fx = wx as f32;
    let fz = wz as f32;
    let d_spawn = (fx * fx + fz * fz).sqrt();
    if d_spawn < 52.0 {
        return 0.0;
    }
    let warp_x = fbm_2d(fx * 0.006, fz * 0.006, cfg.seed ^ 0x5A11, 2) * 22.0;
    let warp_z = fbm_2d(fx * 0.006, fz * 0.006, cfg.seed ^ 0x9E37, 2) * 22.0;
    let r = fbm_2d((fx + warp_x) * 0.0038, (fz + warp_z) * 0.0038, cfg.seed ^ 0x7A71_5E00, 3).abs();
    let mask = fbm_2d(fx * 0.0022, fz * 0.0022, cfg.seed ^ 0x4C1F_1234, 2);
    if mask < 0.16 {
        return 0.0;
    }
    let carve = 1.0 - smoothstep(0.012, 0.044, r);
    carve * smoothstep(52.0, 74.0, d_spawn) * smoothstep(0.16, 0.34, mask)
}

fn sample_surface_column_with_anchors(
    wx: i32,
    wz: i32,
    cfg: &WorldConfig,
    anc: &BiomeAnchors,
) -> (i32, Biome, Biome, f32) {
    let (w, biome, second_biome, best_w) = biome_weights_with_anchors(wx, wz, cfg, anc);
    let fx = wx as f32;
    let fz = wz as f32;

    let base = fbm_2d(fx * 0.0085, fz * 0.0085, cfg.seed, 4);
    let detail = fbm_2d(fx * 0.032, fz * 0.032, cfg.seed ^ 0x1337, 2);
    let ridge = 1.0 - fbm_2d(fx * 0.0068, fz * 0.0068, cfg.seed ^ 0x9999, 3).abs();
    // Escarpas e maciços monumentais de escala continental visíveis já no horizonte inicial!
    let macro_n = fbm_2d(fx * 0.0030, fz * 0.0030, cfg.seed ^ 0x4A1B_C010, 3);
    let dist_from_origin = (fx * fx + fz * fz).sqrt();
    let highland_lift = smoothstep(0.18, 0.62, macro_n) * 32.0 * smoothstep(64.0, 140.0, dist_from_origin);

    // Escala Colossal Monumental: picos alpinos/vulcânicos/glaciais alcançam 80-112 blocos!
    let h_forest = 12.0 + base * 12.0 + detail * 2.4 + highland_lift * 0.72;
    let h_mtn = 26.0 + base * 24.0 + (ridge * ridge) * 58.0 + detail * 3.8 + highland_lift * 0.65;
    let h_desert = 10.0 + base * 8.0 + (fx * 0.07 + fz * 0.045).sin() * 1.8 + detail * 1.6 + highland_lift * 0.35;
    let h_void = 14.0 + base * 14.0 + (ridge * ridge) * 26.0 + detail * 3.2 + highland_lift * 0.55;
    let h_mush = 11.5 + base * 9.0 + detail * 2.0 + highland_lift * 0.45;
    let h_autumn = 13.0 + base * 13.0 + detail * 2.4 + highland_lift * 0.75;
    let h_sakura = 12.5 + base * 11.0 + detail * 2.0 + highland_lift * 0.60;
    let h_bog = 6.2 + base * 3.8 + detail * 1.4;
    let h_jungle = 14.0 + base * 14.0 + detail * 3.0 + highland_lift * 0.70;
    let mesa_step = ((base * 3.4 + 1.6).clamp(0.0, 3.6) * 1.8).floor() * 6.5;
    let h_badlands = 12.0 + mesa_step + detail * 1.5 + highland_lift * 0.45; // Platôs escalonados colossais!
    let h_glacier = 20.0 + base * 16.0 + (ridge * ridge) * 44.0 + detail * 2.4 + highland_lift * 0.55; // Cristas glaciais colossais!
    let h_volcano = 22.0 + base * 18.0 + (ridge * ridge) * 48.0 + detail * 3.2 + highland_lift * 0.55; // Caldeiras monumentais!

    // Mistura suave de altura entre os 12 biomas (zero paredões artificiais!)
    let mut raw_h = w[0] * h_forest
        + w[1] * h_mtn
        + w[2] * h_desert
        + w[3] * h_void
        + w[4] * h_mush
        + w[5] * h_autumn
        + w[6] * h_sakura
        + w[7] * h_bog
        + w[8] * h_jungle
        + w[9] * h_badlands
        + w[10] * h_glacier
        + w[11] * h_volcano;

    // Esculpe rios serpenteando suavemente até o nível da água
    let rf = river_factor(wx, wz, cfg);
    if rf > 0.01 {
        let river_bed = (SEA_LEVEL - 3) as f32;
        raw_h = raw_h * (1.0 - rf) + river_bed * rf;
    } else if raw_h > (SEA_LEVEL + 6) as f32 {
        // Ravinas largas & dramáticas (10-18m largura) cortando planaltos e morros até perto das cavernas!
        let rv = ravine_factor(wx, wz, cfg);
        if rv > 0.02 {
            let cut = (raw_h - (SEA_LEVEL - 10) as f32).clamp(10.0, 34.0);
            raw_h -= rv * cut;
        }
    }

    // Oásis afunda suavemente no meio do deserto criando uma lagoa cristalina
    if biome == Biome::SunlitDesert {
        let oasis = desert_oasis_factor(wx, wz, cfg);
        if oasis > 0.02 {
            raw_h = raw_h * (1.0 - oasis) + (SEA_LEVEL - 2) as f32 * oasis;
        }
    }

    // Fenda Abissal dramática no bioma Void & Ember
    if biome == Biome::VoidCorruption && w[3] > 0.55 {
        let rift = fbm_2d(fx * 0.018, fz * 0.018, cfg.seed ^ 0xD00D, 2).abs();
        if rift < 0.055 {
            let cut = 1.0 - smoothstep(0.015, 0.055, rift);
            raw_h -= cut * 18.0;
        }
    }

    // Borda Continental Natural (ou Arquipélagos Infinitos no modo Infinite!)
    let dist = (fx * fx + fz * fz).sqrt();
    let radius = anc.radius;
    if cfg.size == WorldSize::Infinite {
        if dist > radius * 0.78 {
            let arch_n = fbm_2d(fx * 0.00055, fz * 0.00055, cfg.seed ^ 0x5EA5_1AF1, 2);
            let blend_out = smoothstep(radius * 0.78, radius * 1.15, dist);
            let sea_cut = smoothstep(0.02, -0.26, arch_n) * blend_out;
            if sea_cut > 0.001 {
                let ocean_bed = (SEA_LEVEL - 6) as f32 + detail * 1.4;
                raw_h = raw_h * (1.0 - sea_cut) + ocean_bed * sea_cut;
            }
        }
    } else if dist > radius * 0.68 {
        let coast_warp = fbm_2d(fx * 0.0018, fz * 0.0018, cfg.seed ^ 0xC0A57, 2) * (radius * 0.12);
        let coast_r = dist + coast_warp;
        let ocean_t = smoothstep(radius * 0.86, radius * 1.04, coast_r);
        if ocean_t > 0.001 {
            let ocean_bed = (SEA_LEVEL - 6) as f32 + detail * 1.4;
            raw_h = raw_h * (1.0 - ocean_t) + ocean_bed * ocean_t;
        }
    }

    // Suaviza a pequena clareira de spawn (0, 0)
    let h = if dist < 18.0 {
        let smooth = smoothstep(0.0, 18.0, dist);
        12.0 * (1.0 - smooth) + raw_h * smooth
    } else {
        raw_h
    };

    (h.round() as i32, biome, second_biome, best_w)
}

pub fn sample_surface_height(wx: i32, wz: i32, cfg: &WorldConfig) -> (i32, Biome) {
    let anc = BiomeAnchors::new(cfg);
    let (h, b, _, _) = sample_surface_column_with_anchors(wx, wz, cfg, &anc);
    (h, b)
}

#[derive(Clone, Copy)]
struct SkyIslandSpec {
    cx: i32,
    cy: i32,
    cz: i32,
    radius: i32,
    waterfall_dx: i32,
    waterfall_dz: i32,
}

/// Retorna a ilha flutuante determinística de uma super-célula 96x96 (ou a Ilha Inicial visível do spawn!).
fn sky_island_in_cell(gx: i32, gz: i32, cfg: &WorldConfig) -> Option<SkyIslandSpec> {
    if gx == 0 && gz == 0 {
        // Ilha Flutuante icônica bem à vista do spawn, com cachoeira caindo até o vale!
        return Some(SkyIslandSpec {
            cx: 32,
            cy: 42,
            cz: 38,
            radius: 10,
            waterfall_dx: -7,
            waterfall_dz: -4,
        });
    }
    let h = hash_unit(gx, 404, gz, cfg.seed ^ 0x5A1_151A);
    if h < 0.44 {
        return None;
    }
    let cell = 96i32;
    let cx = gx * cell + 24 + (hash_unit(gx, 11, gz, cfg.seed ^ 0xA11) * 48.0) as i32;
    let cz = gz * cell + 24 + (hash_unit(gx, 22, gz, cfg.seed ^ 0xB22) * 48.0) as i32;
    let cy = 58 + (hash_unit(gx, 33, gz, cfg.seed ^ 0xC33) * 20.0) as i32;
    let radius = 9 + (hash_unit(gx, 44, gz, cfg.seed ^ 0xD44) * 7.0) as i32;
    let wf_dx = if (gx + gz) & 1 == 0 { -(radius - 2) } else { radius - 2 };
    let wf_dz = 0;
    Some(SkyIslandSpec {
        cx,
        cy,
        cz,
        radius,
        waterfall_dx: wf_dx,
        waterfall_dz: wf_dz,
    })
}

/// Retorna a corrente térmica (updraft) mais próxima `(center_xyz, top_y, strength 0..1)`
/// — sincronizada com as Ilhas Flutuantes no céu para tu conseguir planar até TODAS elas!
pub fn sample_thermal_updraft(pos: glam::Vec3, cfg: &WorldConfig) -> Option<(glam::Vec3, f32, f32)> {
    let cell = 96i32;
    let gx = (pos.x.floor() as i32).div_euclid(cell);
    let gz = (pos.z.floor() as i32).div_euclid(cell);
    let mut best: Option<(glam::Vec3, f32, f32, f32)> = None;

    for dz in -1..=1 {
        for dx in -1..=1 {
            if let Some(isl) = sky_island_in_cell(gx + dx, gz + dz, cfg) {
                // Corrente térmica fica logo ao lado da cachoeira da ilha flutuante!
                let ux = (isl.cx + isl.waterfall_dx - 4) as f32 + 0.5;
                let uz = (isl.cz + isl.waterfall_dz - 5) as f32 + 0.5;
                let dist = glam::Vec2::new(pos.x - ux, pos.z - uz).length();
                if dist < 34.0 {
                    let (surf, _) = sample_surface_height(ux as i32, uz as i32, cfg);
                    let base_y = (surf + 1).max(SEA_LEVEL + 1) as f32;
                    let top_y = (isl.cy + 14) as f32;
                    let strength = if dist < 6.8 && pos.y >= base_y - 2.0 && pos.y <= top_y {
                        (1.0 - dist / 6.8).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    if best.map_or(true, |b| dist < b.3) {
                        best = Some((glam::Vec3::new(ux, base_y, uz), top_y, strength, dist));
                    }
                }
            }
        }
    }

    // Também checa Obeliscos de Vento próximos (corrente térmica ascendente ao redor de cada Obelisco!)
    let mut check_obelisk = |ox: i32, oz: i32| {
        let ux = ox as f32 + 0.5;
        let uz = oz as f32 + 0.5;
        let dist = glam::Vec2::new(pos.x - ux, pos.z - uz).length();
        if dist < 24.0 {
            let (surf, _) = sample_surface_height(ox, oz, cfg);
            if surf > SEA_LEVEL + 1 {
                let base_y = (surf + 1) as f32;
                let top_y = (surf + 56) as f32;
                let strength = if dist < 6.0 && pos.y >= base_y - 1.0 && pos.y <= top_y {
                    (1.0 - dist / 6.0).clamp(0.0, 1.0) * 1.35
                } else {
                    0.0
                };
                if best.map_or(true, |b| dist < b.3) {
                    best = Some((glam::Vec3::new(ux, base_y, uz), top_y, strength, dist));
                }
            }
        }
    };
    check_obelisk(0, -48);
    let ocell = 192i32;
    let ogx = (pos.x.floor() as i32).div_euclid(ocell);
    let ogz = (pos.z.floor() as i32).div_euclid(ocell);
    for dz in -1..=1 {
        for dx in -1..=1 {
            let cgx = ogx + dx;
            let cgz = ogz + dz;
            if cgx == 0 && cgz == 0 {
                continue;
            }
            if hash_unit(cgx, 909, cgz, cfg.seed ^ 0x0BE1) > 0.58 {
                let ox = cgx * ocell + 40 + (hash_unit(cgx, 17, cgz, cfg.seed ^ 0x0BE2) * 112.0) as i32;
                let oz = cgz * ocell + 40 + (hash_unit(cgx, 29, cgz, cfg.seed ^ 0x0BE3) * 112.0) as i32;
                check_obelisk(ox, oz);
            }
        }
    }

    best.map(|(c, top, s, _)| (c, top, s))
}

/// Gera deterministicamente um CubicChunk 32x32x32 com biomas suaves, rios, cavernas abertas,
/// ilhas flutuantes com cachoeiras, cogumelos gigantes luminosos, ruínas, torres e árvores ancestrais!
pub fn generate_chunk(coord: ChunkCoord, cfg: &WorldConfig) -> CubicChunk {
    let origin = coord.world_origin();
    let min_y = origin[1];
    let max_y = origin[1] + CHUNK_SIZE_I32 - 1;

    // Fast-path: acima de qualquer montanha ou ilha flutuante -> 100% Ar (2 bytes!)
    if min_y > 96 {
        return CubicChunk::new_uniform(coord, BLOCK_AIR, PackedLight::FULL_SKY);
    }

    let mut chunk = CubicChunk::new_uniform(coord, BLOCK_AIR, PackedLight::ZERO);

    let mut heights = [[0i32; CHUNK_SIZE]; CHUNK_SIZE];
    let mut biomes = [[Biome::VerdantForest; CHUNK_SIZE]; CHUNK_SIZE];
    let mut surface_biomes = [[Biome::VerdantForest; CHUNK_SIZE]; CHUNK_SIZE];
    let mut max_col_h = i32::MIN;

    let anc = BiomeAnchors::new(cfg);
    for lx in 0..CHUNK_SIZE {
        for lz in 0..CHUNK_SIZE {
            let wx = origin[0] + lx as i32;
            let wz = origin[2] + lz as i32;
            let (h, b, b2, margin) = sample_surface_column_with_anchors(wx, wz, cfg, &anc);
            heights[lx][lz] = h;
            biomes[lx][lz] = b;
            // Transição orgânica em manchas suaves APENAS na faixa estreita de fronteira (preserva Binary Greedy Meshing!)
            let surf_b = if margin < 0.075 {
                let patch = fbm_2d(wx as f32 * 0.14, wz as f32 * 0.14, cfg.seed ^ 0xD17E, 1) * 0.5 + 0.5;
                if patch > (0.50 + margin * 5.0) {
                    b2
                } else {
                    b
                }
            } else {
                b
            };
            surface_biomes[lx][lz] = surf_b;
            if h > max_col_h {
                max_col_h = h;
            }
        }
    }

    // 1) Terreno principal, rios, cavernas abertas na superfície e camadas subterrâneas
    if min_y <= max_col_h.max(SEA_LEVEL) + 2 {
        for lx in 0..CHUNK_SIZE {
            for lz in 0..CHUNK_SIZE {
                let wx = origin[0] + lx as i32;
                let wz = origin[2] + lz as i32;
                let surf_h = heights[lx][lz];
                let biome = surface_biomes[lx][lz];
                let road = road_factor(wx, wz, cfg);
                let oasis = if biome == Biome::SunlitDesert {
                    desert_oasis_factor(wx, wz, cfg)
                } else {
                    0.0
                };

                // Máscara de boca colossal de caverna nas encostas de montanhas e ravinas (surf_h >= 16)
                let cave_mouth_ok = surf_h >= 16
                    && fbm_2d(wx as f32 * 0.015, wz as f32 * 0.015, cfg.seed ^ 0x09E4, 2) > 0.24;
                // Bioma subterrâneo determinístico (Gruta Bioluminescente vs Abismo de Basalto & Minérios vs Magma Profundo)
                let ug_biome = fbm_2d(wx as f32 * 0.0085, wz as f32 * 0.0085, cfg.seed ^ 0x0B10_CA7E, 2);
                let strata_shift = fbm_2d(wx as f32 * 0.026, wz as f32 * 0.026, cfg.seed ^ 0x57A7, 2) * 5.0;

                for ly in 0..CHUNK_SIZE {
                    let wy = origin[1] + ly as i32;

                    if wy > surf_h {
                        if wy <= SEA_LEVEL {
                            chunk.set(lx, ly, lz, BLOCK_WATER);
                        }
                        continue;
                    }

                    let depth = surf_h - wy;
                    let allow_cave = (depth > 3 && wy > -60)
                        || (cave_mouth_ok && wy > SEA_LEVEL + 1 && wy <= surf_h);
                    if allow_cave {
                        // === CAVERNAS-CATEDRAL GIGANTES (12-22m de altura/largura — dá até pra planar lá dentro!) ===
                        let cave_a = fbm_3d(
                            wx as f32 * 0.0145,
                            wy as f32 * 0.0205,
                            wz as f32 * 0.0145,
                            cfg.seed ^ 0xCAFE_1,
                            2,
                        );
                        let cave_b = fbm_3d(
                            wx as f32 * 0.0155,
                            wy as f32 * 0.0195,
                            wz as f32 * 0.0155,
                            cfg.seed ^ 0xCAFE_2,
                            2,
                        );
                        let thresh_a = if cave_mouth_ok && depth <= 8 {
                            0.245
                        } else if wy <= -34 {
                            0.205 // Salões abissais mais vastos no fundo!
                        } else {
                            0.180
                        };
                        if cave_a.abs() < thresh_a && cave_b.abs() < 0.232 {
                            let pillar_h = hash_unit(wx, 42, wz, cfg.seed ^ 0xC115);
                            // Bioma Subterrâneo 3: Abismo de Magma (wy <= -38)
                            if wy <= -38 {
                                if wy <= -53 {
                                    chunk.set(lx, ly, lz, BLOCK_MAGMA);
                                } else if pillar_h < 0.014 && cave_a.abs() > thresh_a * 0.68 {
                                    chunk.set(lx, ly, lz, BLOCK_VOID_OBSIDIAN);
                                } else if pillar_h > 0.9988 && wy < -44 && cave_a.abs() > thresh_a * 0.78 {
                                    chunk.set(lx, ly, lz, BLOCK_RUNIC_GOLD);
                                }
                                continue;
                            }
                            // Bioma Subterrâneo 1: Gruta Bioluminescente de Cogumelos & Cristais (ug_biome >= 0.0)
                            if ug_biome >= 0.0 {
                                if wy <= -15 && wy >= -18 {
                                    chunk.set(lx, ly, lz, BLOCK_WATER);
                                    continue;
                                }
                                if pillar_h > 0.9984 && wy < -6 && cave_a.abs() > thresh_a * 0.74 {
                                    let blk = if pillar_h > 0.9993 {
                                        BLOCK_LIFE_CRYSTAL
                                    } else if pillar_h > 0.9989 {
                                        BLOCK_BOG_LANTERN
                                    } else {
                                        BLOCK_AETHER_CRYSTAL
                                    };
                                    chunk.set(lx, ly, lz, blk);
                                } else if pillar_h < 0.014 && wy < 4 && wy > -28 && cave_a.abs() > thresh_a * 0.70 {
                                    chunk.set(lx, ly, lz, BLOCK_MOSSY_STONE);
                                }
                                continue;
                            }
                            // Bioma Subterrâneo 2: Abismos de Basalto & Veios Ricos (ug_biome < 0.0)
                            if wy <= -24 && wy >= -26 {
                                chunk.set(lx, ly, lz, BLOCK_WATER);
                                continue;
                            }
                            if pillar_h < 0.016 && wy < 2 && wy > -36 && cave_a.abs() > thresh_a * 0.68 {
                                chunk.set(lx, ly, lz, BLOCK_VOLCANIC_BASALT);
                            } else if pillar_h > 0.9986 && wy < -14 && cave_a.abs() > thresh_a * 0.76 {
                                chunk.set(lx, ly, lz, if wy < -24 { BLOCK_AETHER_CRYSTAL } else { BLOCK_IRON_ORE });
                            }
                            continue;
                        }
                    }

                    if wy <= -54 {
                        let magma_n = fbm_3d(
                            wx as f32 * 0.085,
                            wy as f32 * 0.085,
                            wz as f32 * 0.085,
                            cfg.seed ^ 0x6666,
                            2,
                        );
                        let block = if magma_n > 0.34 {
                            BLOCK_MAGMA
                        } else if magma_n < -0.45 {
                            BLOCK_RUNIC_GOLD
                        } else {
                            BLOCK_VOID_OBSIDIAN
                        };
                        chunk.set(lx, ly, lz, block);
                        continue;
                    }

                    let strata = ((wy as f32 + strata_shift).floor() as i32).rem_euclid(10);
                    let block = if depth == 0 {
                        if road > 0.36 && wy > SEA_LEVEL + 1 {
                            // Trilha coesa de terra batida quente com raras pedras orgânicas agrupadas (ZERO xadrez!)
                            let cobble = fbm_2d(wx as f32 * 0.24, wz as f32 * 0.24, cfg.seed ^ 0x57E9, 2);
                            if cobble > 0.56 {
                                BLOCK_STONE
                            } else {
                                BLOCK_DIRT
                            }
                        } else if oasis > 0.20 && wy >= SEA_LEVEL {
                            BLOCK_GRASS
                        } else {
                            match biome {
                                Biome::VerdantForest | Biome::SakuraValley => {
                                    if wy <= SEA_LEVEL + 1 { BLOCK_SAND } else { BLOCK_GRASS }
                                }
                                Biome::AutumnForest => {
                                    if wy <= SEA_LEVEL + 1 { BLOCK_SAND } else { BLOCK_AUTUMN_GRASS }
                                }
                                Biome::SunlitDesert => BLOCK_SAND,
                                Biome::AlpinePeaks => {
                                    // Estratos reais de montanha colossal: neve no topo, gelo nas cristas, rocha estriada nas encostas!
                                    if wy > 74 {
                                        BLOCK_GLACIER_ICE
                                    } else if wy > 50 {
                                        BLOCK_SNOW
                                    } else if wy > 23 {
                                        match strata {
                                            0 | 1 | 5 => BLOCK_DEEP_SLATE,
                                            8 => BLOCK_MOSSY_STONE,
                                            _ => BLOCK_STONE,
                                        }
                                    } else {
                                        BLOCK_GRASS
                                    }
                                }
                                Biome::MushroomGrove => {
                                    if wy <= SEA_LEVEL { BLOCK_SAND } else { BLOCK_MUSHROOM_GRASS }
                                }
                                Biome::VoidCorruption => {
                                    let vein = hash_unit(wx, wy, wz, cfg.seed ^ 0xB13A);
                                    if vein > 0.982 {
                                        BLOCK_CRIMSON_BREACH
                                    } else if vein > 0.962 {
                                        BLOCK_RUNIC_GOLD
                                    } else {
                                        BLOCK_VOID_OBSIDIAN
                                    }
                                }
                                Biome::HauntedBog => {
                                    if wy <= SEA_LEVEL { BLOCK_DIRT } else { BLOCK_SWAMP_GRASS }
                                }
                                Biome::TropicalJungle => {
                                    if wy <= SEA_LEVEL + 1 { BLOCK_CORAL_SAND } else { BLOCK_JUNGLE_GRASS }
                                }
                                Biome::CrystalBadlands => {
                                    if wy <= SEA_LEVEL {
                                        BLOCK_SAND
                                    } else if strata == 2 || strata == 7 {
                                        BLOCK_DEEP_SLATE
                                    } else {
                                        BLOCK_TERRACOTTA
                                    }
                                }
                                Biome::FrozenGlacier => {
                                    if wy > 34 || hash_unit(wx / 3, 19, wz / 3, cfg.seed ^ 0x1CE) > 0.48 {
                                        BLOCK_GLACIER_ICE
                                    } else {
                                        BLOCK_SNOW
                                    }
                                }
                                Biome::VolcanicCaldera => {
                                    let lava_n = fbm_2d(wx as f32 * 0.042, wz as f32 * 0.042, cfg.seed ^ 0x7A7A, 2).abs();
                                    if lava_n < 0.065 && wy > SEA_LEVEL + 2 {
                                        BLOCK_MAGMA
                                    } else if strata == 0 || strata == 4 {
                                        BLOCK_VOID_OBSIDIAN
                                    } else {
                                        BLOCK_VOLCANIC_BASALT
                                    }
                                }
                            }
                        }
                    } else if depth <= 3 {
                        match biome {
                            Biome::SunlitDesert => BLOCK_SAND,
                            Biome::AlpinePeaks => {
                                if wy > 23 {
                                    if strata == 0 || strata == 1 || strata == 5 { BLOCK_DEEP_SLATE } else { BLOCK_STONE }
                                } else {
                                    BLOCK_DIRT
                                }
                            }
                            Biome::VoidCorruption => BLOCK_DEEP_SLATE,
                            Biome::CrystalBadlands => if strata == 2 || strata == 7 { BLOCK_DEEP_SLATE } else { BLOCK_TERRACOTTA },
                            Biome::FrozenGlacier => BLOCK_GLACIER_ICE,
                            Biome::VolcanicCaldera => BLOCK_VOLCANIC_BASALT,
                            Biome::VerdantForest
                            | Biome::MushroomGrove
                            | Biome::AutumnForest
                            | Biome::SakuraValley
                            | Biome::HauntedBog
                            | Biome::TropicalJungle => BLOCK_DIRT,
                        }
                    } else {
                        let ore_n = hash_unit(wx / 2, wy / 2, wz / 2, cfg.seed ^ 0x0FE5);
                        let ore_threshold =
                            (0.972 - 0.018 * (cfg.ore_multiplier - 1.0)).clamp(0.88, 0.984);
                        if ore_n > ore_threshold {
                            if wy <= -38 && ore_n > 0.986 {
                                BLOCK_RUNIC_GOLD
                            } else if wy < -24 && ore_n > 0.982 {
                                BLOCK_AETHER_CRYSTAL
                            } else if wy < -8 {
                                BLOCK_IRON_ORE
                            } else {
                                BLOCK_COPPER_ORE
                            }
                        } else if wy <= -38 {
                            if strata % 3 == 0 { BLOCK_VOID_OBSIDIAN } else { BLOCK_VOLCANIC_BASALT }
                        } else if wy < -14 {
                            if ug_biome < 0.0 && strata % 4 == 0 { BLOCK_VOLCANIC_BASALT } else { BLOCK_DEEP_SLATE }
                        } else if wy > 22 && (strata == 0 || strata == 5) {
                            BLOCK_DEEP_SLATE
                        } else {
                            BLOCK_STONE
                        }
                    };

                    chunk.set(lx, ly, lz, block);
                }
            }
        }
    }

    // 2) Árvores Colossais & Clareiras Abertas (18-34 blocos) + Cogumelos Gigantes + Palmeiras nos Oásis
    if max_y >= SEA_LEVEL && min_y <= 136 {
        place_trees_and_mushrooms(&mut chunk, origin, &heights, &biomes, cfg);
    }

    // 3) Ilhas Flutuantes no Céu + Cachoeiras caindo até o chão!
    if max_y >= SEA_LEVEL && min_y <= 128 {
        place_sky_islands_and_waterfalls(&mut chunk, origin, cfg);
    }

    // 4) Landmarks, Monumentos Colossais & Mega-Dungeons Subterrâneas Multi-Sala!
    if max_y >= -56 && min_y <= 124 {
        place_landmarks(&mut chunk, origin, cfg);
    }

    chunk.try_compact();
    chunk.dirty_mesh = !chunk.is_empty();
    chunk
}

#[inline]
fn set_world_block(chunk: &mut CubicChunk, origin: [i32; 3], wx: i32, wy: i32, wz: i32, id: BlockId) {
    let lx = wx - origin[0];
    let ly = wy - origin[1];
    let lz = wz - origin[2];
    if lx >= 0
        && lx < CHUNK_SIZE_I32
        && ly >= 0
        && ly < CHUNK_SIZE_I32
        && lz >= 0
        && lz < CHUNK_SIZE_I32
    {
        chunk.set(lx as usize, ly as usize, lz as usize, id);
    }
}

fn place_trees_and_mushrooms(
    chunk: &mut CubicChunk,
    origin: [i32; 3],
    heights: &[[i32; CHUNK_SIZE]; CHUNK_SIZE],
    biomes: &[[Biome; CHUNK_SIZE]; CHUNK_SIZE],
    cfg: &WorldConfig,
) {
    for lx in 3..(CHUNK_SIZE - 3) {
        for lz in 3..(CHUNK_SIZE - 3) {
            let biome = biomes[lx][lz];
            let wx = origin[0] + lx as i32;
            let wz = origin[2] + lz as i32;
            if wx.abs() < 16 && wz.abs() < 16 {
                continue;
            }
            if road_factor(wx, wz, cfg) > 0.12 {
                continue;
            }
            let surf_h = heights[lx][lz];
            if surf_h <= SEA_LEVEL + 1 {
                continue;
            }
            // Clareiras naturais abertas (~35% das florestas respiram com vistas longas para montanhas e monumentos!)
            let glade_n = fbm_2d(wx as f32 * 0.015, wz as f32 * 0.015, cfg.seed ^ 0xC1EA_7000, 2);
            let roll = hash_unit(wx, 17, wz, cfg.seed ^ 0x71EE);

            // Afloramentos naturais de pedregulhos musgosos (micro-relevo orgânico nos campos e morros!)
            if matches!(biome, Biome::VerdantForest | Biome::AutumnForest | Biome::AlpinePeaks)
                && roll > 0.968
                && roll < 0.973
            {
                let rock_id = if biome == Biome::AlpinePeaks { BLOCK_STONE } else { BLOCK_MOSSY_STONE };
                for dx in 0..=1i32 {
                    for dz in 0..=1i32 {
                        set_world_block(chunk, origin, wx + dx, surf_h + 1, wz + dz, rock_id);
                    }
                }
                set_world_block(chunk, origin, wx, surf_h + 2, wz, rock_id);
                continue;
            }

            match biome {
                Biome::VerdantForest => {
                    // Troncos caídos musgosos e pedregulhos naturais espalhados pela floresta!
                    if roll > 0.974 && roll < 0.980 {
                        let dir_x = if (wx + wz) % 2 == 0 { 1 } else { 0 };
                        let dir_z = 1 - dir_x;
                        for s in 0..4i32 {
                            set_world_block(chunk, origin, wx + dir_x * s, surf_h + 1, wz + dir_z * s, BLOCK_WOOD);
                        }
                        set_world_block_if_air(chunk, origin, wx + dir_x, surf_h + 2, wz + dir_z, BLOCK_LEAVES);
                        continue;
                    }
                    if glade_n < -0.02 || roll < 0.9958 {
                        continue;
                    }
                    // Floresta Monumental (Shadow of the Colossus x Cube World): troncos bem espaçados, copas colossais (16-34 blocos) para planar por baixo!
                    let is_blossom = hash_unit(wx, 31, wz, cfg.seed ^ 0xB105) > 0.86;
                    let leaf_id = if is_blossom { BLOCK_BLOSSOM_LEAVES } else { BLOCK_LEAVES };
                    let size_r = hash_unit(wx, 47, wz, cfg.seed ^ 0xA1E7);
                    let variant: u8 = if size_r > 0.62 { 2 } else if size_r > 0.22 { 1 } else { 0 };
                    let trunk_h = match variant {
                        2 => 26 + ((roll * 1000.0) as i32 % 8), // Colosso Ancião: 26-33 blocos!
                        1 => 20 + ((roll * 1000.0) as i32 % 6), // Árvore Imponente: 20-25 blocos!
                        _ => 15 + ((roll * 1000.0) as i32 % 5), // Árvore Alta: 15-19 blocos!
                    };
                    // Raízes monumentais abraçando o chão
                    for &(rx, rz) in &[(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                        if hash_unit(wx + rx, 9, wz + rz, cfg.seed) > 0.22 {
                            set_world_block(chunk, origin, wx + rx, surf_h + 1, wz + rz, BLOCK_WOOD);
                            set_world_block(chunk, origin, wx + rx, surf_h, wz + rz, BLOCK_WOOD);
                            set_world_block(chunk, origin, wx + rx, surf_h + 2, wz + rz, BLOCK_WOOD);
                            if variant >= 1 {
                                set_world_block(chunk, origin, wx + rx * 2, surf_h + 1, wz + rz * 2, BLOCK_WOOD);
                                set_world_block(chunk, origin, wx + rx * 2, surf_h, wz + rz * 2, BLOCK_WOOD);
                            }
                            if variant == 2 {
                                set_world_block(chunk, origin, wx + rx, surf_h + 3, wz + rz, BLOCK_WOOD);
                                set_world_block(chunk, origin, wx + rx * 3, surf_h + 1, wz + rz * 3, BLOCK_WOOD);
                            }
                        }
                    }
                    let lean_x = if (wx + wz) % 3 == 0 { 1 } else if (wx - wz) % 3 == 0 { -1 } else { 0 };
                    let lean_z = if (wx * 3 + wz) % 4 == 0 { 1 } else { 0 };
                    for dy in 1..=trunk_h {
                        let ox = if dy >= trunk_h - 5 { lean_x } else { 0 };
                        let oz = if dy >= trunk_h - 4 { lean_z } else { 0 };
                        set_world_block(chunk, origin, wx + ox, surf_h + dy, wz + oz, BLOCK_WOOD);
                        if variant >= 1 && dy <= trunk_h - 2 {
                            set_world_block(chunk, origin, wx + 1, surf_h + dy, wz, BLOCK_WOOD);
                            if dy <= trunk_h - 5 {
                                set_world_block(chunk, origin, wx, surf_h + dy, wz + 1, BLOCK_WOOD);
                                set_world_block(chunk, origin, wx + 1, surf_h + dy, wz + 1, BLOCK_WOOD);
                            }
                        }
                        if variant == 2 && dy <= trunk_h - 7 {
                            set_world_block(chunk, origin, wx - 1, surf_h + dy, wz, BLOCK_WOOD);
                            set_world_block(chunk, origin, wx, surf_h + dy, wz - 1, BLOCK_WOOD);
                        }
                    }
                    let top_x = wx + lean_x;
                    let top_z = wz + lean_z;
                    let top_y = surf_h + trunk_h;
                    let branch_reach = if variant == 2 { 3 } else { 2 };
                    for &(bx, bz) in &[(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                        for step in 1..=branch_reach {
                            set_world_block(chunk, origin, top_x + bx * step, top_y - 3 + step, top_z + bz * step, BLOCK_WOOD);
                        }
                    }
                    let max_r = match variant { 2 => 5i32, 1 => 4, _ => 3 };
                    for dy in -2i32..=4 {
                        let r: i32 = match dy {
                            4 => (max_r - 3).max(1),
                            3 => (max_r - 2).max(2),
                            2 => (max_r - 1).max(2),
                            1 | 0 => max_r,
                            -1 => (max_r - 1).max(2),
                            _ => (max_r - 2).max(1),
                        };
                        for dx in -r..=r {
                            for dz in -r..=r {
                                let d2 = dx * dx + dz * dz;
                                if d2 > r * r + 1 {
                                    continue;
                                }
                                set_world_block_if_air(chunk, origin, top_x + dx, top_y + dy, top_z + dz, leaf_id);
                            }
                        }
                    }
                }
                Biome::AutumnForest => {
                    if roll > 0.974 && roll < 0.979 {
                        for s in 0..4i32 {
                            set_world_block(chunk, origin, wx + s, surf_h + 1, wz, BLOCK_WOOD);
                        }
                        continue;
                    }
                    if glade_n < -0.02 || roll < 0.9952 {
                        continue;
                    }
                    let trunk_h = 19 + ((roll * 1000.0) as i32 % 9);
                    for &(rx, rz) in &[(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                        if hash_unit(wx + rx, 19, wz + rz, cfg.seed) > 0.30 {
                            set_world_block(chunk, origin, wx + rx, surf_h + 1, wz + rz, BLOCK_WOOD);
                            set_world_block(chunk, origin, wx + rx, surf_h, wz + rz, BLOCK_WOOD);
                            set_world_block(chunk, origin, wx + rx, surf_h + 2, wz + rz, BLOCK_WOOD);
                        }
                    }
                    for dy in 1..=trunk_h {
                        set_world_block(chunk, origin, wx, surf_h + dy, wz, BLOCK_WOOD);
                        if dy <= trunk_h - 4 {
                            set_world_block(chunk, origin, wx + 1, surf_h + dy, wz, BLOCK_WOOD);
                        }
                    }
                    let top_y = surf_h + trunk_h;
                    for dy in -2i32..=4 {
                        let r: i32 = match dy {
                            4 => 1,
                            3 => 2,
                            2 => 3,
                            1 | 0 => 4,
                            _ => 3,
                        };
                        for dx in -r..=r {
                            for dz in -r..=r {
                                if dx * dx + dz * dz <= r * r + 1 {
                                    set_world_block_if_air(chunk, origin, wx + dx, top_y + dy, wz + dz, BLOCK_AUTUMN_LEAVES);
                                }
                            }
                        }
                    }
                }
                Biome::SakuraValley => {
                    // Bosques agrupados de Bambu gigante (com amplas clareiras livres!) + Cerejeiras Colossais (19-28 blocos)!
                    let bamboo_grove = fbm_2d(wx as f32 * 0.026, wz as f32 * 0.026, cfg.seed ^ 0xBA4B, 2);
                    if bamboo_grove > 0.30 && roll > 0.976 && roll < 0.989 {
                        let bh = 16 + ((roll * 1000.0) as i32 % 10);
                        for dy in 1..=bh {
                            set_world_block(chunk, origin, wx, surf_h + dy, wz, BLOCK_BAMBOO);
                        }
                        set_world_block_if_air(chunk, origin, wx + 1, surf_h + bh, wz, BLOCK_LEAVES);
                        set_world_block_if_air(chunk, origin, wx, surf_h + bh + 1, wz, BLOCK_LEAVES);
                        continue;
                    }
                    if glade_n < -0.02 || roll < 0.9955 {
                        continue;
                    }
                    let trunk_h = 19 + ((roll * 1000.0) as i32 % 9);
                    for &(rx, rz) in &[(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                        set_world_block(chunk, origin, wx + rx, surf_h + 1, wz + rz, BLOCK_WOOD);
                        set_world_block(chunk, origin, wx + rx, surf_h, wz + rz, BLOCK_WOOD);
                    }
                    for dy in 1..=trunk_h {
                        let bend = if dy > trunk_h / 2 { 1 } else { 0 };
                        set_world_block(chunk, origin, wx + bend, surf_h + dy, wz, BLOCK_WOOD);
                        if dy <= trunk_h - 4 {
                            set_world_block(chunk, origin, wx + bend, surf_h + dy, wz + 1, BLOCK_WOOD);
                        }
                    }
                    let tx = wx + 1;
                    let top_y = surf_h + trunk_h;
                    for dy in -2i32..=3 {
                        let r: i32 = match dy {
                            3 => 2,
                            2 => 3,
                            1 | 0 => 4,
                            _ => 3,
                        };
                        for dx in -r..=r {
                            for dz in -r..=r {
                                if dx * dx + dz * dz <= r * r + 1 {
                                    set_world_block_if_air(chunk, origin, tx + dx, top_y + dy, wz + dz, BLOCK_BLOSSOM_LEAVES);
                                }
                            }
                        }
                    }
                    if hash_unit(wx, 88, wz, cfg.seed) > 0.45 {
                        set_world_block_if_air(chunk, origin, tx - 3, top_y - 3, wz, BLOCK_PAPER_LANTERN);
                    }
                }
                Biome::MushroomGrove => {
                    // Cogumelos Colossais Luminosos (16 a 26 blocos de altura, bem espaçados!)
                    if glade_n < -0.04 || roll < 0.9928 {
                        continue;
                    }
                    let stem_h = 16 + ((roll * 1000.0) as i32 % 11);
                    let cap_r = if stem_h >= 21 { 6 } else { 5 };
                    for dy in 1..=stem_h {
                        set_world_block(chunk, origin, wx, surf_h + dy, wz, BLOCK_MUSHROOM_STEM);
                        if stem_h >= 16 && dy <= stem_h - 2 {
                            set_world_block(chunk, origin, wx + 1, surf_h + dy, wz, BLOCK_MUSHROOM_STEM);
                            set_world_block(chunk, origin, wx, surf_h + dy, wz + 1, BLOCK_MUSHROOM_STEM);
                        }
                    }
                    let top_y = surf_h + stem_h;
                    for dx in -cap_r..=cap_r {
                        for dz in -cap_r..=cap_r {
                            let d2 = dx * dx + dz * dz;
                            if d2 <= cap_r * cap_r + 1 {
                                if d2 > 0 {
                                    set_world_block(chunk, origin, wx + dx, top_y, wz + dz, BLOCK_MUSHROOM_GILLS);
                                }
                                set_world_block(chunk, origin, wx + dx, top_y + 1, wz + dz, BLOCK_MUSHROOM_CAP);
                                if d2 <= (cap_r - 1) * (cap_r - 1) + 1 {
                                    set_world_block(chunk, origin, wx + dx, top_y + 2, wz + dz, BLOCK_MUSHROOM_CAP);
                                }
                            }
                        }
                    }
                }
                Biome::AlpinePeaks => {
                    if surf_h > 52 || glade_n < -0.04 || roll < 0.9952 {
                        continue;
                    }
                    // Pinheiros Alpinos Monumentais (20-29 blocos!)
                    let trunk_h = 20 + ((roll * 1000.0) as i32 % 10);
                    for dy in 1..=trunk_h {
                        set_world_block(chunk, origin, wx, surf_h + dy, wz, BLOCK_WOOD);
                        if dy <= trunk_h - 6 {
                            set_world_block(chunk, origin, wx + 1, surf_h + dy, wz, BLOCK_WOOD);
                        }
                    }
                    for layer in 0..9i32 {
                        let wy = surf_h + trunk_h - 7 + layer;
                        let r: i32 = match layer {
                            0 | 1 => 4,
                            2 | 3 => 3,
                            4 | 5 => 2,
                            6 | 7 => 1,
                            _ => 0,
                        };
                        let leaf_block = if layer >= 6 && surf_h > 22 { BLOCK_SNOW } else { BLOCK_LEAVES };
                        for dx in -r..=r {
                            for dz in -r..=r {
                                if dx.abs() + dz.abs() > r + 1 {
                                    continue;
                                }
                                set_world_block(chunk, origin, wx + dx, wy, wz + dz, leaf_block);
                            }
                        }
                    }
                }
                Biome::SunlitDesert => {
                    let oasis = desert_oasis_factor(wx, wz, cfg);
                    if oasis > 0.25 && roll > 0.945 {
                        // Palmeira alta e esbelta de Oásis (9-12 blocos)!
                        let h = 9 + ((roll * 1000.0) as i32 % 4);
                        for dy in 1..=h {
                            let bend = if dy > h / 2 { 1 } else { 0 };
                            set_world_block(chunk, origin, wx + bend, surf_h + dy, wz, BLOCK_WOOD);
                        }
                        let ty = surf_h + h;
                        for &(dx, dz) in &[(1i32, 0i32), (-1, 0), (0, 1), (0, -1), (2, 0), (-2, 0), (0, 2), (0, -2), (3, 0), (-3, 0), (0, 3), (0, -3)] {
                            let drop = if dx.abs() == 3 || dz.abs() == 3 { -1 } else if dx.abs() == 2 || dz.abs() == 2 { 0 } else { 1 };
                            set_world_block(chunk, origin, wx + 1 + dx, ty + drop, wz + dz, BLOCK_LEAVES);
                        }
                    } else if roll >= 0.992 {
                        let h = 3 + ((roll * 1000.0) as i32 % 3);
                        for dy in 1..=h {
                            set_world_block(chunk, origin, wx, surf_h + dy, wz, BLOCK_LEAVES);
                        }
                    }
                }
                Biome::VoidCorruption => {
                    if roll < 0.993 {
                        continue;
                    }
                    let h = 4 + ((roll * 1000.0) as i32 % 5);
                    for dy in 1..=h {
                        let blk = if dy == h { BLOCK_AETHER_CRYSTAL } else { BLOCK_VOID_OBSIDIAN };
                        set_world_block(chunk, origin, wx, surf_h + dy, wz, blk);
                    }
                }
                Biome::HauntedBog => {
                    // Pedregulhos musgosos & troncos caídos no pântano (FIM dos cubos brancos de lanterna jogados no chão!)
                    if roll > 0.968 && roll < 0.975 {
                        let dir_x = if (wx + wz) % 2 == 0 { 1 } else { 0 };
                        let dir_z = 1 - dir_x;
                        for s in 0..4i32 {
                            set_world_block(chunk, origin, wx + dir_x * s, surf_h + 1, wz + dir_z * s, BLOCK_WOOD);
                        }
                        set_world_block_if_air(chunk, origin, wx + dir_x, surf_h + 2, wz + dir_z, BLOCK_MOSSY_STONE);
                        continue;
                    }
                    if roll > 0.975 && roll < 0.980 {
                        for dx in -1i32..=1 {
                            for dz in -1i32..=1 {
                                if dx.abs() + dz.abs() <= 1 {
                                    set_world_block(chunk, origin, wx + dx, surf_h + 1, wz + dz, BLOCK_MOSSY_STONE);
                                }
                            }
                        }
                        set_world_block(chunk, origin, wx, surf_h + 2, wz, BLOCK_MOSSY_STONE);
                        continue;
                    }
                    if glade_n < -0.04 || roll < 0.9950 {
                        continue;
                    }
                    // Salgueiros Ancestrais Colossais no Pântano (17-25 blocos) com clareiras abertas!
                    let size_r = hash_unit(wx, 53, wz, cfg.seed ^ 0xB061);
                    let is_ancient = size_r > 0.56;
                    let is_small = size_r < 0.22;
                    let trunk_h = if is_ancient {
                        21 + ((roll * 1000.0) as i32 % 5)
                    } else if is_small {
                        15 + ((roll * 1000.0) as i32 % 3)
                    } else {
                        18 + ((roll * 1000.0) as i32 % 4)
                    };
                    // Raízes retorcidas agarrando o solo do pântano
                    for &(rx, rz) in &[(1i32, 0i32), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1)] {
                        if hash_unit(wx + rx * 3, 19, wz + rz * 3, cfg.seed) > 0.36 {
                            set_world_block(chunk, origin, wx + rx, surf_h + 1, wz + rz, BLOCK_WOOD);
                            set_world_block(chunk, origin, wx + rx, surf_h, wz + rz, BLOCK_WOOD);
                            if is_ancient {
                                set_world_block(chunk, origin, wx + rx, surf_h + 2, wz + rz, BLOCK_WOOD);
                            }
                        }
                    }
                    let lean_x = if (wx + wz) % 3 == 0 { 1 } else if (wx - wz) % 3 == 0 { -1 } else { 0 };
                    let lean_z = if (wx * 2 + wz) % 3 == 0 { 1 } else { 0 };
                    for dy in 1..=trunk_h {
                        let ox = if dy > trunk_h / 2 { lean_x } else { 0 };
                        let oz = if dy > (trunk_h * 2) / 3 { lean_z } else { 0 };
                        set_world_block(chunk, origin, wx + ox, surf_h + dy, wz + oz, BLOCK_WOOD);
                        if is_ancient && dy <= trunk_h - 3 {
                            set_world_block(chunk, origin, wx + ox + 1, surf_h + dy, wz + oz, BLOCK_WOOD);
                        }
                    }
                    let tx = wx + lean_x;
                    let tz = wz + lean_z;
                    let ty = surf_h + trunk_h;
                    // Galhos abertos sob a copa do salgueiro
                    for &(bx, bz) in &[(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                        set_world_block(chunk, origin, tx + bx, ty - 1, tz + bz, BLOCK_WOOD);
                        if is_ancient {
                            set_world_block(chunk, origin, tx + bx * 2, ty, tz + bz * 2, BLOCK_WOOD);
                        }
                    }
                    let cap_r = if is_ancient { 4i32 } else if is_small { 2 } else { 3 };
                    for dx in -cap_r..=cap_r {
                        for dz in -cap_r..=cap_r {
                            let d2 = dx * dx + dz * dz;
                            if d2 <= cap_r * cap_r + 1 {
                                set_world_block_if_air(chunk, origin, tx + dx, ty + 1, tz + dz, BLOCK_LEAVES);
                                if d2 <= (cap_r - 1) * (cap_r - 1) + 1 {
                                    set_world_block_if_air(chunk, origin, tx + dx, ty + 2, tz + dz, BLOCK_LEAVES);
                                }
                                if is_ancient && d2 <= 3 {
                                    set_world_block_if_air(chunk, origin, tx + dx, ty + 3, tz + dz, BLOCK_LEAVES);
                                }
                                // Cortinas orgânicas e irregulares de cipós pendentes nas bordas da copa!
                                if d2 >= (cap_r - 1) * (cap_r - 1) + 1 {
                                    let vh = hash_unit(tx + dx * 5, 71, tz + dz * 5, cfg.seed);
                                    if vh > 0.34 {
                                        let drop_len = 1 + ((vh * 10.0) as i32 % 4);
                                        for drop in 0..=drop_len {
                                            set_world_block_if_air(chunk, origin, tx + dx, ty - drop, tz + dz, BLOCK_LEAVES);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    // Lanterna mística pendurada alta apenas nos Salgueiros Anciões raros (toque mágico sem poluir!)
                    if is_ancient && hash_unit(wx, 61, wz, cfg.seed) > 0.68 {
                        set_world_block_if_air(chunk, origin, tx + 2, ty - 2, tz, BLOCK_BOG_LANTERN);
                    }
                }
                Biome::TropicalJungle => {
                    // Árvores tropicais monumentais em 3 portes com raízes tabulares, galhos e copa em 2 terraços!
                    if roll > 0.976 && roll < 0.981 {
                        for s in 0..4i32 {
                            set_world_block(chunk, origin, wx + s, surf_h + 1, wz, BLOCK_WOOD);
                        }
                        continue;
                    }
                    if glade_n < -0.06 || roll < 0.9925 {
                        continue;
                    }
                    let is_giant = hash_unit(wx, 67, wz, cfg.seed ^ 0x7209) > 0.48;
                    let trunk_h = if is_giant { 20 + ((roll * 1000.0) as i32 % 8) } else { 14 + ((roll * 1000.0) as i32 % 5) };
                    for &(rx, rz) in &[(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                        let rh = if is_giant { 3 } else { 2 };
                        for dy in 0..=rh {
                            set_world_block(chunk, origin, wx + rx, surf_h + dy, wz + rz, BLOCK_WOOD);
                        }
                    }
                    for dy in 1..=trunk_h {
                        set_world_block(chunk, origin, wx, surf_h + dy, wz, BLOCK_WOOD);
                        if is_giant && dy <= trunk_h - 3 {
                            set_world_block(chunk, origin, wx + 1, surf_h + dy, wz, BLOCK_WOOD);
                        }
                    }
                    let ty = surf_h + trunk_h;
                    for &(bx, bz) in &[(2i32, 0i32), (-2, 0), (0, 2), (0, -2)] {
                        set_world_block(chunk, origin, wx + bx / 2, ty - 1, wz + bz / 2, BLOCK_WOOD);
                        set_world_block(chunk, origin, wx + bx, ty, wz + bz, BLOCK_WOOD);
                    }
                    let max_r = if is_giant { 4i32 } else { 3 };
                    for dy in -1i32..=3 {
                        let r = if dy == 3 { 2 } else if dy == 2 { max_r - 1 } else { max_r };
                        for dx in -r..=r {
                            for dz in -r..=r {
                                let d2 = dx * dx + dz * dz;
                                if d2 <= r * r + 1 {
                                    set_world_block_if_air(chunk, origin, wx + dx, ty + dy, wz + dz, BLOCK_LEAVES);
                                    if dy == -1 && d2 >= (r - 1) * (r - 1) && hash_unit(wx + dx, 83, wz + dz, cfg.seed) > 0.72 {
                                        for drop in 1..=3 {
                                            set_world_block_if_air(chunk, origin, wx + dx, ty - 1 - drop, wz + dz, BLOCK_LEAVES);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                Biome::CrystalBadlands => {
                    // Espiras de cristal aether/life brotando do cânion de terracota!
                    if roll < 0.990 {
                        continue;
                    }
                    let h = 3 + ((roll * 1000.0) as i32 % 5);
                    let crys = if hash_unit(wx, 73, wz, cfg.seed) > 0.5 { BLOCK_AETHER_CRYSTAL } else { BLOCK_LIFE_CRYSTAL };
                    for dy in 1..=h {
                        set_world_block(chunk, origin, wx, surf_h + dy, wz, crys);
                    }
                }
                Biome::FrozenGlacier => {
                    // Agulhas de gelo azul glacial esculpidas pelo vento!
                    if roll < 0.991 {
                        continue;
                    }
                    let h = 5 + ((roll * 1000.0) as i32 % 6);
                    for dy in 1..=h {
                        set_world_block(chunk, origin, wx, surf_h + dy, wz, BLOCK_GLACIER_ICE);
                        if dy <= h / 2 {
                            set_world_block(chunk, origin, wx + 1, surf_h + dy, wz, BLOCK_GLACIER_ICE);
                            set_world_block(chunk, origin, wx, surf_h + dy, wz + 1, BLOCK_GLACIER_ICE);
                        }
                    }
                }
                Biome::VolcanicCaldera => {
                    // Chaminés vulcânicas de basalto com magma brilhando no topo!
                    if roll < 0.991 {
                        continue;
                    }
                    let h = 3 + ((roll * 1000.0) as i32 % 4);
                    for dy in 1..=h {
                        let blk = if dy == h { BLOCK_MAGMA } else { BLOCK_VOLCANIC_BASALT };
                        set_world_block(chunk, origin, wx, surf_h + dy, wz, blk);
                    }
                }
            }
        }
    }
}

/// Gera Ilhas Flutuantes no céu com árvores de cerejeira, cristais e cachoeiras caindo até o chão!
fn place_sky_islands_and_waterfalls(chunk: &mut CubicChunk, origin: [i32; 3], cfg: &WorldConfig) {
    let cell = 96i32;
    let min_gx = (origin[0] - 20).div_euclid(cell);
    let max_gx = (origin[0] + CHUNK_SIZE_I32 + 20).div_euclid(cell);
    let min_gz = (origin[2] - 20).div_euclid(cell);
    let max_gz = (origin[2] + CHUNK_SIZE_I32 + 20).div_euclid(cell);

    for gx in min_gx..=max_gx {
        for gz in min_gz..=max_gz {
            let Some(isl) = sky_island_in_cell(gx, gz, cfg) else {
                continue;
            };
            let r = isl.radius;
            let r_f = r as f32;

            // Corpo cônico flutuante (topo gramado + base rochosa pontuda)
            if origin[1] <= isl.cy + 14 && origin[1] + CHUNK_SIZE_I32 >= isl.cy - r - 4 {
                for dx in -r..=r {
                    for dz in -r..=r {
                        let d = ((dx * dx + dz * dz) as f32).sqrt();
                        let jitter = fbm_2d(
                            (isl.cx + dx) as f32 * 0.18,
                            (isl.cz + dz) as f32 * 0.18,
                            cfg.seed ^ 0x151A,
                            2,
                        ) * 1.8;
                        if d > r_f + jitter {
                            continue;
                        }
                        let norm = (1.0 - (d / (r_f + 1.5)).clamp(0.0, 1.0)).powf(1.35);
                        let depth_below = (norm * (r_f * 1.15)).round() as i32;
                        let wx = isl.cx + dx;
                        let wz = isl.cz + dz;

                        for dy in -depth_below..=0 {
                            let wy = isl.cy + dy;
                            let blk = if dy == 0 {
                                // Pequena nascente cristalina no topo levando até a borda da cachoeira
                                let to_wf = ((dx - isl.waterfall_dx).abs() <= 1 && (dz - isl.waterfall_dz).abs() <= 1)
                                    || (d < 2.6);
                                if to_wf {
                                    BLOCK_WATER
                                } else {
                                    BLOCK_GRASS
                                }
                            } else if dy >= -2 {
                                BLOCK_DIRT
                            } else if dy == -depth_below && d < 2.2 {
                                BLOCK_AETHER_CRYSTAL
                            } else {
                                BLOCK_STONE
                            };
                            set_world_block(chunk, origin, wx, wy, wz, blk);
                        }
                    }
                }

                // Canalzinho ligando a nascente central até a boca da cachoeira
                let steps = r.max(1);
                for s in 0..=steps {
                    let sx = (isl.waterfall_dx * s) / steps;
                    let sz = (isl.waterfall_dz * s) / steps;
                    set_world_block(chunk, origin, isl.cx + sx, isl.cy, isl.cz + sz, BLOCK_WATER);
                    set_world_block(chunk, origin, isl.cx + sx, isl.cy - 1, isl.cz + sz, BLOCK_STONE);
                }

                // Árvore de Cerejeira (Blossom) + Lanterna Dourada no topo da ilha flutuante!
                let tx = isl.cx + 2;
                let tz = isl.cz + 2;
                for dy in 1..=6 {
                    set_world_block(chunk, origin, tx, isl.cy + dy, tz, BLOCK_WOOD);
                }
                for dy in 4..=8 {
                    let cr = if dy == 8 { 1 } else if dy == 7 || dy == 4 { 2 } else { 3 };
                    for dx in -cr..=cr {
                        for dz in -cr..=cr {
                            if dx * dx + dz * dz <= cr * cr + 1 {
                                set_world_block(chunk, origin, tx + dx, isl.cy + dy, tz + dz, BLOCK_BLOSSOM_LEAVES);
                            }
                        }
                    }
                }
                set_world_block(chunk, origin, tx - 2, isl.cy + 4, tz, BLOCK_EMBER_TORCH);
                set_world_block(chunk, origin, isl.cx - 2, isl.cy + 1, isl.cz + 3, BLOCK_MOSSY_STONE);
                set_world_block(chunk, origin, isl.cx - 2, isl.cy + 2, isl.cz + 3, BLOCK_RUNIC_GOLD);
            }

            // Cachoeira vertical caindo da borda da ilha flutuante até o chão abaixo!
            let wfx = isl.cx + isl.waterfall_dx;
            let wfz = isl.cz + isl.waterfall_dz;
            if wfx + 3 >= origin[0]
                && wfx - 3 < origin[0] + CHUNK_SIZE_I32
                && wfz + 3 >= origin[2]
                && wfz - 3 < origin[2] + CHUNK_SIZE_I32
            {
                let (ground_y, _) = sample_surface_height(wfx, wfz, cfg);
                let top_wf = isl.cy;
                let bot_wf = ground_y.max(SEA_LEVEL);
                let y_lo = bot_wf.max(origin[1]);
                let y_hi = top_wf.min(origin[1] + CHUNK_SIZE_I32 - 1);
                for wy in y_lo..=y_hi {
                    set_world_block(chunk, origin, wfx, wy, wfz, BLOCK_WATER);
                    set_world_block(chunk, origin, wfx + 1, wy, wfz, BLOCK_WATER);
                }
                // Pequena piscina espumante onde a cachoeira bate no chão!
                if bot_wf >= origin[1] - 2 && bot_wf <= origin[1] + CHUNK_SIZE_I32 + 2 {
                    for dx in -2i32..=3 {
                        for dz in -2i32..=2 {
                            if dx * dx + dz * dz <= 6 {
                                set_world_block(chunk, origin, wfx + dx, bot_wf, wfz + dz, BLOCK_WATER);
                                set_world_block(chunk, origin, wfx + dx, bot_wf - 1, wfz + dz, BLOCK_SAND);
                            }
                        }
                    }
                }
            }
        }
    }
}

#[inline]
fn set_world_block_if_air(chunk: &mut CubicChunk, origin: [i32; 3], wx: i32, wy: i32, wz: i32, id: BlockId) {
    let lx = wx - origin[0];
    let ly = wy - origin[1];
    let lz = wz - origin[2];
    if lx >= 0
        && lx < CHUNK_SIZE_I32
        && ly >= 0
        && ly < CHUNK_SIZE_I32
        && lz >= 0
        && lz < CHUNK_SIZE_I32
    {
        if chunk.get(lx as usize, ly as usize, lz as usize) == BLOCK_AIR {
            chunk.set(lx as usize, ly as usize, lz as usize, id);
        }
    }
}

/// Constrói Landmarks icônicos ao redor do spawn e proceduralmente pelo mundo infinito!
fn place_landmarks(chunk: &mut CubicChunk, origin: [i32; 3], cfg: &WorldConfig) {
    // 1) Landmarks garantidos no vale inicial (horizonte rico 360° pra gravar Shorts incríveis!)
    if chunk_near(origin, 12, 12, 10) {
        place_nexus_monolith(chunk, origin, cfg, 12, 12);
    }
    if chunk_near(origin, -16, 14, 10) {
        place_campfire_site(chunk, origin, cfg, -16, 14);
    }
    if chunk_near(origin, 34, 18, 14) {
        place_cozy_windmill(chunk, origin, cfg, 34, 18);
    }
    // Vila Cozy perto do Moinho: Ferreiro (46, 12) + Alquimista (44, 28)!
    if chunk_near(origin, 46, 12, 10) {
        place_cozy_cottage(chunk, origin, cfg, 46, 12, true);
    }
    if chunk_near(origin, 44, 28, 10) {
        place_cozy_cottage(chunk, origin, cfg, 44, 28, false);
    }
    if chunk_near(origin, -28, 26, 12) {
        place_ember_watchtower(chunk, origin, cfg, -28, 26);
    }
    if chunk_near(origin, 20, -32, 14) {
        place_ancestral_blossom_tree(chunk, origin, cfg, 20, -32);
    }
    if chunk_near(origin, -26, -24, 12) {
        place_ancient_ruin_arch(chunk, origin, cfg, -26, -24);
    }
    if chunk_near(origin, -42, -60, 12) {
        place_torii_gate(chunk, origin, cfg, -42, -60);
    }
    // Primeiro Obelisco de Vento ao Norte do Spawn (0, -48): revela mapa & lança pro céu!
    if chunk_near(origin, 0, -48, 8) {
        place_wind_obelisk(chunk, origin, cfg, 0, -48);
    }

    // 2) Grandes Construções Colossais por Bioma + Mega-Dungeons Subterrâneas Multi-Sala (super-célula 192x192!)
    let gcell = 192i32;
    let gmin_x = (origin[0] - 28).div_euclid(gcell);
    let gmax_x = (origin[0] + CHUNK_SIZE_I32 + 28).div_euclid(gcell);
    let gmin_z = (origin[2] - 28).div_euclid(gcell);
    // Margem +120 em Z porque as 4 câmaras subterrâneas estendem-se até wz - 114 para o Norte!
    let gmax_z = (origin[2] + CHUNK_SIZE_I32 + 120).div_euclid(gcell);
    for gx in gmin_x..=gmax_x {
        for gz in gmin_z..=gmax_z {
            if gx == 0 && gz == 0 {
                continue;
            }
            let h_grand = hash_unit(gx, 777, gz, cfg.seed ^ 0x6AA4_D57A);
            if h_grand > 0.32 {
                let wx = gx * gcell + 48 + (hash_unit(gx, 19, gz, cfg.seed ^ 0x71A) * 96.0) as i32;
                let wz = gz * gcell + 48 + (hash_unit(gx, 37, gz, cfg.seed ^ 0x72B) * 96.0) as i32;
                let near_surface = chunk_near(origin, wx, wz, 26);
                let near_dungeon_xz = origin[0] + CHUNK_SIZE_I32 > wx - 18
                    && origin[0] <= wx + 18
                    && origin[2] + CHUNK_SIZE_I32 > wz - 114
                    && origin[2] <= wz + 6;
                if near_surface || near_dungeon_xz {
                    let (sy, biome) = sample_surface_height(wx, wz, cfg);
                    if sy > SEA_LEVEL + 2 && river_factor(wx, wz, cfg) < 0.20 {
                        if near_surface && origin[1] + CHUNK_SIZE_I32 >= sy - 6 {
                            match biome {
                                Biome::VerdantForest | Biome::AutumnForest => place_stone_castle(chunk, origin, cfg, wx, wz),
                                Biome::SunlitDesert | Biome::CrystalBadlands => place_desert_pyramid(chunk, origin, cfg, wx, wz, biome == Biome::CrystalBadlands),
                                Biome::SakuraValley => place_sakura_pagoda(chunk, origin, cfg, wx, wz),
                                Biome::TropicalJungle | Biome::MushroomGrove => place_jungle_temple(chunk, origin, cfg, wx, wz),
                                Biome::HauntedBog => place_bog_crypt(chunk, origin, cfg, wx, wz),
                                Biome::VolcanicCaldera | Biome::VoidCorruption => place_volcanic_fortress(chunk, origin, cfg, wx, wz),
                                Biome::AlpinePeaks | Biome::FrozenGlacier => place_glacier_citadel(chunk, origin, cfg, wx, wz),
                            }
                        }
                        if near_dungeon_xz {
                            place_underground_dungeon(chunk, origin, cfg, wx, wz, biome);
                        }
                    }
                }
            }
            if hash_unit(gx, 909, gz, cfg.seed ^ 0x0BE1) > 0.58 {
                let ox = gx * gcell + 40 + (hash_unit(gx, 17, gz, cfg.seed ^ 0x0BE2) * 112.0) as i32;
                let oz = gz * gcell + 40 + (hash_unit(gx, 29, gz, cfg.seed ^ 0x0BE3) * 112.0) as i32;
                if chunk_near(origin, ox, oz, 8) {
                    let (sy, _) = sample_surface_height(ox, oz, cfg);
                    if sy > SEA_LEVEL + 1 {
                        place_wind_obelisk(chunk, origin, cfg, ox, oz);
                    }
                }
            }
        }
    }

    // 3) Vilas Procedurais de Fronteira espalhadas pelo mundo inteiro (célula 240x240!)
    let vcell = 240i32;
    let vmin_x = (origin[0] - 24).div_euclid(vcell);
    let vmax_x = (origin[0] + CHUNK_SIZE_I32 + 24).div_euclid(vcell);
    let vmin_z = (origin[2] - 24).div_euclid(vcell);
    let vmax_z = (origin[2] + CHUNK_SIZE_I32 + 24).div_euclid(vcell);
    for gx in vmin_x..=vmax_x {
        for gz in vmin_z..=vmax_z {
            if gx == 0 && gz == 0 {
                continue;
            }
            if hash_unit(gx, 616, gz, cfg.seed ^ 0x711A_6E00) > 0.56 {
                let vx = gx * vcell + 60 + (hash_unit(gx, 41, gz, cfg.seed ^ 0x711A_6E01) * 120.0) as i32;
                let vz = gz * vcell + 60 + (hash_unit(gx, 59, gz, cfg.seed ^ 0x711A_6E02) * 120.0) as i32;
                if chunk_near(origin, vx, vz, 22) {
                    let (sy, biome) = sample_surface_height(vx, vz, cfg);
                    if sy > SEA_LEVEL + 2 && !matches!(biome, Biome::VolcanicCaldera | Biome::VoidCorruption) {
                        place_campfire_site(chunk, origin, cfg, vx, vz);
                        if chunk_near(origin, vx + 11, vz - 4, 8) {
                            place_cozy_cottage(chunk, origin, cfg, vx + 11, vz - 4, true);
                        }
                        if chunk_near(origin, vx - 11, vz + 6, 8) {
                            place_cozy_cottage(chunk, origin, cfg, vx - 11, vz + 6, false);
                        }
                    }
                }
            }
        }
    }

    // 2) Landmarks procedurais determinísticos a cada célula 80x80 pelo mundo infinito!
    let cell = 80i32;
    let min_gx = (origin[0] - 14).div_euclid(cell);
    let max_gx = (origin[0] + CHUNK_SIZE_I32 + 14).div_euclid(cell);
    let min_gz = (origin[2] - 14).div_euclid(cell);
    let max_gz = (origin[2] + CHUNK_SIZE_I32 + 14).div_euclid(cell);

    for gx in min_gx..=max_gx {
        for gz in min_gz..=max_gz {
            if gx == 0 && gz == 0 {
                continue;
            }
            let h = hash_unit(gx, 505, gz, cfg.seed ^ 0x1A4D);
            if h < 0.30 {
                continue;
            }
            let wx = gx * cell + 20 + (hash_unit(gx, 13, gz, cfg.seed ^ 0x31) * 40.0) as i32;
            let wz = gz * cell + 20 + (hash_unit(gx, 29, gz, cfg.seed ^ 0x42) * 40.0) as i32;
            if !chunk_near(origin, wx, wz, 14) {
                continue;
            }
            let (sy, biome) = sample_surface_height(wx, wz, cfg);
            // Se cair num rio, constrói uma Ponte de Madeira & Pedra com lanternas!
            if river_factor(wx, wz, cfg) > 0.25 {
                place_river_bridge(chunk, origin, cfg, wx, wz);
                continue;
            }
            if sy <= SEA_LEVEL + 1 {
                continue;
            }
            if biome == Biome::SakuraValley {
                place_torii_gate(chunk, origin, cfg, wx, wz);
                continue;
            }
            let kind = ((h * 100.0) as i32) % 5;
            match kind {
                0 => place_cozy_windmill(chunk, origin, cfg, wx, wz),
                1 => place_campfire_site(chunk, origin, cfg, wx, wz),
                2 => place_ember_watchtower(chunk, origin, cfg, wx, wz),
                3 => place_ancient_ruin_arch(chunk, origin, cfg, wx, wz),
                _ => place_ancestral_blossom_tree(chunk, origin, cfg, wx, wz),
            }
        }
    }
}

/// Retorna posições 3D exatas dos landmarks animados próximos (pás de Moinho, Fogueiras com fumaça, Santuários nas Ilhas)!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn watchtower_has_spiral_stairs_and_top_chest() {
        let cfg = WorldConfig::default();
        let (base_y, _) = sample_surface_height(-28, 26, &cfg);
        let (c, _, _, _) = ChunkCoord::from_world_pos(-28, base_y + 4, 26);
        let chunk = generate_chunk(c, &cfg);
        let origin = c.world_origin();
        // Verifica coluna central de pedra + degrau de madeira interno no passo 2 (1, 0)
        let lx = (-28 + 1 - origin[0]) as usize;
        let ly = (base_y + 2 - origin[1]) as usize;
        let lz = (26 - origin[2]) as usize;
        if lx < CHUNK_SIZE && ly < CHUNK_SIZE && lz < CHUNK_SIZE {
            assert_eq!(chunk.get(lx, ly, lz), BLOCK_WOOD);
        }
        let lms = nearby_animated_landmarks(glam::Vec3::new(-28.0, (base_y + 15) as f32, 26.0), 12.0, &cfg);
        assert!(
            lms.iter().any(|l| l.kind == AnimatedLandmarkKind::TreasureChest && l.pos.y >= (base_y + 14) as f32),
            "Watchtower must have guaranteed TreasureChest on top platform"
        );
    }

    #[test]
    fn all_twelve_biomes_guaranteed_across_all_world_sizes() {
        for size in [WorldSize::Small, WorldSize::Medium, WorldSize::Large, WorldSize::Infinite] {
            for seed in [0x6772_696E_6461_11A0u64, 0x1234_5678, 0xCAFE_BABE] {
                let (_, pcts) = sample_seed_atlas(seed, false, size, 32, size.preview_step_blocks());
                let present = pcts.iter().filter(|&&p| p > 0.0005).count();
                assert_eq!(
                    present, BIOME_COUNT,
                    "All 12 biomes must be guaranteed in {:?} world (seed {:#x}), got {}/12 pcts={:?}",
                    size, seed, present, pcts
                );
            }
        }
    }

    #[test]
    fn grand_structures_generate_coherent_boss_pois() {
        let cfg = WorldConfig::default();
        let pois = nearby_poi_encounters(glam::Vec3::ZERO, 650.0, &cfg);
        let bosses = pois.iter().filter(|p| p.kind == PoiEncounterKind::GrandBossCitadel).count();
        assert!(bosses >= 4, "Expected at least 4 resident Grand Boss Citadels within 650m, got {}", bosses);
    }

    #[test]
    fn colossal_mountains_and_cathedral_caves_generate_richly() {
        let cfg = WorldConfig::default();
        let anc = BiomeAnchors::new(&cfg);
        // 1) Verifica picos colossais no continente (>= 68 blocos) e escarpas no horizonte inicial (>= 34 blocos)
        let mut max_near_peak = 0i32;
        for gx in -12..=12 {
            for gz in -12..=12 {
                let (h, _, _, _) = sample_surface_column_with_anchors(gx * 48, gz * 48, &cfg, &anc);
                max_near_peak = max_near_peak.max(h);
            }
        }
        assert!(max_near_peak >= 34, "Expected scenic highland ridges >= 34 blocks near spawn, got {}", max_near_peak);

        let mut max_continental_peak = 0i32;
        for gx in -14..=14 {
            for gz in -14..=14 {
                let (h, _, _, _) = sample_surface_column_with_anchors(gx * 190, gz * 190, &cfg, &anc);
                max_continental_peak = max_continental_peak.max(h);
            }
        }
        assert!(
            max_continental_peak >= 68,
            "Expected colossal continental peaks >= 68 blocks, got {}",
            max_continental_peak
        );

        // 2) Verifica cavernas-catedral subterrâneas (ar real + magma no abismo profundo cy = -2)
        let mut cave_air = 0usize;
        let mut abyss_magma = 0usize;
        for cx in -1..=1 {
            for cz in -1..=1 {
                let c_mid = generate_chunk(ChunkCoord { x: cx, y: -1, z: cz }, &cfg);
                let c_deep = generate_chunk(ChunkCoord { x: cx, y: -2, z: cz }, &cfg);
                for x in 0..CHUNK_SIZE {
                    for y in 0..CHUNK_SIZE {
                        for z in 0..CHUNK_SIZE {
                            if c_mid.get(x, y, z) == BLOCK_AIR {
                                cave_air += 1;
                            }
                            if c_deep.get(x, y, z) == BLOCK_MAGMA {
                                abyss_magma += 1;
                            }
                        }
                    }
                }
            }
        }
        assert!(cave_air > 5000, "Expected spacious Cathedral Caves underground, got {} air blocks", cave_air);
        assert!(abyss_magma > 500, "Expected Magma Abyss rivers below y=-38, got {} magma blocks", abyss_magma);
    }

    #[test]
    fn mega_dungeons_carve_four_chambers_and_three_rune_gates() {
        let cfg = WorldConfig::default();
        let dungeons = nearby_dungeons(glam::Vec3::ZERO, 650.0, &cfg);
        assert!(!dungeons.is_empty(), "Expected at least one Mega-Dungeon within 650m");
        let d = dungeons[0];

        let block_at = |wx: i32, wy: i32, wz: i32| -> BlockId {
            let (cc, lx, ly, lz) = ChunkCoord::from_world_pos(wx, wy, wz);
            let ch = generate_chunk(cc, &cfg);
            ch.get(lx, ly, lz)
        };

        // 1) Todas as 3 câmaras de guardas devem ser salas abertas (ar livre no centro)
        for (i, rc) in d.room_centers.iter().enumerate() {
            let b = block_at(rc.x.floor() as i32, d.floor_y + 3, rc.z.floor() as i32);
            assert_eq!(b, BLOCK_AIR, "Chamber {} center must be open air", i + 1);
        }

        // 2) Todos os 3 Portões Rúnicos devem estar fisicamente selados (não-ar) inicialmente
        for (i, &gz) in d.gate_zs.iter().enumerate() {
            let b = block_at(d.cx, d.floor_y + 3, gz);
            assert_ne!(b, BLOCK_AIR, "Rune Gate {} must be sealed before clearing room", i + 1);
        }

        // 3) Câmara Colossal do Boss (29x29x16) com Altar de Runic Gold + amplo espaço aéreo acima
        let altar = block_at(d.cx, d.floor_y + 2, d.cz - 97);
        assert_eq!(altar, BLOCK_RUNIC_GOLD, "Boss Sanctum must have central Runic Gold altar");
        let air_above = block_at(d.cx, d.floor_y + 8, d.cz - 97);
        assert_eq!(air_above, BLOCK_AIR, "Boss Sanctum must have high vaulted ceiling");
    }
}
