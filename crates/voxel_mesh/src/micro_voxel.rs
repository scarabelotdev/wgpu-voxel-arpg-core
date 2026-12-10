//! Herói Micro-Voxel Atlético & Animações Procedurais (estilo Zelda / Trove × Cozy Voxel).
//! Silhueta alongada com ombreiras em camadas, cinto com bolsa, capa articulada de 3 segmentos,
//! olhos expressivos que piscam, espada grande nas costas (sacada no combo de 3 golpes) e glider de asas encurvadas.

use crate::vertex::EntityVertex;
use glam::{Mat4, Vec3};
use world_sim::blocks::{BlockInfo, BLOCK_EMBER_TORCH};
use world_sim::physics::{MovementMode, PlayerState};
use world_sim::profile::{EquippedGear, GearRarity, HeroAppearance, HeroClass, HeroRace};

pub fn append_box(
    verts: &mut Vec<EntityVertex>,
    indices: &mut Vec<u32>,
    transform: Mat4,
    half_extents: Vec3,
    color: [f32; 3],
    emissive: f32,
) {
    let hx = half_extents.x;
    let hy = half_extents.y;
    let hz = half_extents.z;

    let faces: [([Vec3; 4], Vec3); 6] = [
        (
            [
                Vec3::new(hx, -hy, -hz),
                Vec3::new(hx, hy, -hz),
                Vec3::new(hx, hy, hz),
                Vec3::new(hx, -hy, hz),
            ],
            Vec3::X,
        ),
        (
            [
                Vec3::new(-hx, -hy, -hz),
                Vec3::new(-hx, -hy, hz),
                Vec3::new(-hx, hy, hz),
                Vec3::new(-hx, hy, -hz),
            ],
            Vec3::NEG_X,
        ),
        (
            [
                Vec3::new(-hx, hy, -hz),
                Vec3::new(-hx, hy, hz),
                Vec3::new(hx, hy, hz),
                Vec3::new(hx, hy, -hz),
            ],
            Vec3::Y,
        ),
        (
            [
                Vec3::new(-hx, -hy, -hz),
                Vec3::new(hx, -hy, -hz),
                Vec3::new(hx, -hy, hz),
                Vec3::new(-hx, -hy, hz),
            ],
            Vec3::NEG_Y,
        ),
        (
            [
                Vec3::new(-hx, -hy, hz),
                Vec3::new(hx, -hy, hz),
                Vec3::new(hx, hy, hz),
                Vec3::new(-hx, hy, hz),
            ],
            Vec3::Z,
        ),
        (
            [
                Vec3::new(-hx, -hy, -hz),
                Vec3::new(-hx, hy, -hz),
                Vec3::new(hx, hy, -hz),
                Vec3::new(hx, -hy, -hz),
            ],
            Vec3::NEG_Z,
        ),
    ];

    let normal_mat = transform.inverse().transpose();
    for (corners, n_local) in faces {
        let base = verts.len() as u32;
        let n_world = normal_mat.transform_vector3(n_local).normalize_or_zero();
        for c in corners {
            let p = transform.transform_point3(c);
            verts.push(EntityVertex {
                pos: p.to_array(),
                normal: n_world.to_array(),
                color,
                emissive,
            });
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeldTool {
    ClassWeapon(u8),
    Pickaxe(u8),
    Block,
    Potion,
    None,
}

/// Override visual 3D dos equipamentos reais vestidos pelo Herói (Arma, Elmo, Peitoral, Acessório)!
#[derive(Debug, Clone, Copy, Default)]
pub struct HeroVisualGear {
    pub weapon_style: u8,
    pub weapon_rarity_rgb: Option<[f32; 3]>,
    pub helm_tint: Option<[f32; 3]>,
    pub chest_tint: Option<[f32; 3]>,
    pub accessory_glow: Option<[f32; 3]>,
    pub wings_tier_override: Option<u8>,
}

impl HeroVisualGear {
    pub fn from_equipped(eq: &EquippedGear) -> Self {
        let tier_col = |t: u8, rar: GearRarity| match t {
            1 => [0.84, 0.50, 0.28], // Copper
            2 => [0.76, 0.84, 0.94], // Iron
            3 => [0.30, 0.86, 0.98], // Aether
            4 => [0.98, 0.78, 0.26], // Runic Gold
            _ => rar.color_rgb(),
        };
        Self {
            weapon_style: eq.weapon.visual_style.min(4),
            weapon_rarity_rgb: if eq.weapon.rarity >= GearRarity::Rare {
                Some(eq.weapon.rarity.color_rgb())
            } else {
                None
            },
            helm_tint: eq.helm.as_ref().map(|h| tier_col(h.visual_style, h.rarity)),
            chest_tint: eq.chest.as_ref().map(|c| tier_col(c.visual_style, c.rarity)),
            accessory_glow: eq.accessory.as_ref().map(|a| a.rarity.color_rgb()),
            wings_tier_override: Some(eq.wings.as_ref().map(|w| w.visual_style.min(4)).unwrap_or(0)),
        }
    }
}

/// Pedestal Rúnico 3D esculpido sob os pés do herói nas telas HeroSelect, HeroCreate, Codex 3D e Inventário [I]!
/// Geometria livre de Z-fighting (nenhuma face coplanar) + disco de sombra de contato sob as botas.
pub fn append_runic_pedestal(
    verts: &mut Vec<EntityVertex>,
    indices: &mut Vec<u32>,
    base_pos: Vec3,
    accent: [f32; 3],
    time_sec: f32,
) {
    let wood_obsidian = [0.15, 0.12, 0.11];
    let stone_warm = [0.25, 0.21, 0.19];
    let bronze = [0.76, 0.56, 0.28];
    let gold = [0.96, 0.78, 0.36];
    let m = Mat4::from_translation(base_pos) * Mat4::from_scale(Vec3::splat(1.48));
    // Degrau inferior octogonal (alturas levemente deslocadas -> ZERO Z-fighting!)
    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, -0.27, 0.0)), Vec3::new(1.22, 0.11, 1.22), wood_obsidian, 0.0);
    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, -0.276, 0.0)) * Mat4::from_rotation_y(std::f32::consts::FRAC_PI_4), Vec3::new(1.20, 0.102, 1.20), wood_obsidian, 0.0);
    // Degrau superior esculpido: topo termina em y = -0.032 (limpo abaixo das solas das botas em y = 0.0!)
    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, -0.098, 0.0)), Vec3::new(0.90, 0.066, 0.90), stone_warm, 0.0);
    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, -0.104, 0.0)) * Mat4::from_rotation_y(std::f32::consts::FRAC_PI_4), Vec3::new(0.89, 0.058, 0.89), stone_warm, 0.0);
    // Moldura de bronze e filete rúnico luminoso (sem sobreposição coplanar)
    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, -0.044, 0.0)), Vec3::new(0.93, 0.016, 0.93), bronze, 0.25);
    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, -0.156, 0.0)), Vec3::new(1.25, 0.018, 1.25), accent, 0.78);
    // 4 pilares baixos de bronze nos cantos + 6 cristais rúnicos levitando em volta!
    for k in 0..4 {
        let ang = std::f32::consts::FRAC_PI_4 + (k as f32) * std::f32::consts::FRAC_PI_2;
        let p_m = m * Mat4::from_translation(Vec3::new(ang.cos() * 1.04, -0.09, ang.sin() * 1.04));
        append_box(verts, indices, p_m, Vec3::new(0.08, 0.09, 0.08), bronze, 0.15);
        append_box(verts, indices, p_m * Mat4::from_translation(Vec3::new(0.0, 0.105, 0.0)), Vec3::new(0.055, 0.025, 0.055), gold, 0.55);
    }
    for k in 0..6 {
        let ang = time_sec * 0.58 + (k as f32) * (std::f32::consts::TAU / 6.0);
        let bob = (time_sec * 2.2 + k as f32).sin() * 0.07;
        let rp = m
            * Mat4::from_translation(Vec3::new(ang.cos() * 1.18, 0.22 + bob, ang.sin() * 1.18))
            * Mat4::from_rotation_y(-ang + time_sec);
        append_box(verts, indices, rp, Vec3::new(0.048, 0.11, 0.048), accent, 0.92);
    }
}

pub fn build_player_and_gizmos_mesh(
    player: &PlayerState,
    hero_class: HeroClass,
    appearance: HeroAppearance,
    held_tool: HeldTool,
    held_block: &BlockInfo,
    aimed_block: Option<glam::IVec3>,
    time_sec: f32,
) -> (Vec<EntityVertex>, Vec<u32>) {
    build_player_with_gear_mesh(
        player,
        hero_class,
        appearance,
        HeroVisualGear::default(),
        held_tool,
        held_block,
        aimed_block,
        time_sec,
    )
}

pub fn build_player_with_gear_mesh(
    player: &PlayerState,
    hero_class: HeroClass,
    appearance: HeroAppearance,
    gear: HeroVisualGear,
    held_tool: HeldTool,
    held_block: &BlockInfo,
    aimed_block: Option<glam::IVec3>,
    time_sec: f32,
) -> (Vec<EntityVertex>, Vec<u32>) {
    let weapon_tier = match held_tool {
        HeldTool::ClassWeapon(t) => t.max(gear.weapon_style),
        HeldTool::Pickaxe(t) => t,
        _ => gear.weapon_style,
    };
    let mut verts = Vec::with_capacity(1800);
    let mut indices = Vec::with_capacity(2800);

    // Paleta heroica Cozy + customização do jogador (pele, cabelo, estilo e cor da roupa/capa!)
    let armor_base = gear.chest_tint.unwrap_or(match hero_class {
        HeroClass::Warrior => [0.22, 0.25, 0.34],
        HeroClass::Rogue => [0.18, 0.24, 0.24],
        HeroClass::Mage => [0.20, 0.24, 0.42],
        HeroClass::Summoner => [0.24, 0.18, 0.36],
    });
    let (tunic, cloak) = if let Some(ov) = appearance.outfit_override() {
        (
            ov,
            [
                (ov[0] * 0.84).clamp(0.05, 1.0),
                (ov[1] * 0.84).clamp(0.05, 1.0),
                (ov[2] * 0.88).clamp(0.05, 1.0),
            ],
        )
    } else {
        (
            match hero_class {
                HeroClass::Warrior => [0.68, 0.24, 0.24],
                HeroClass::Rogue => [0.20, 0.48, 0.36],
                HeroClass::Mage => [0.24, 0.42, 0.72],
                HeroClass::Summoner => [0.48, 0.26, 0.64],
            },
            match hero_class {
                HeroClass::Warrior => [0.76, 0.26, 0.22],
                HeroClass::Rogue => [0.18, 0.42, 0.34],
                HeroClass::Mage => [0.26, 0.38, 0.68],
                HeroClass::Summoner => [0.46, 0.24, 0.58],
            },
        )
    };
    let cloak_trim = [0.92, 0.76, 0.36];
    let leather = [0.40, 0.25, 0.16];
    let leather_dark = [0.26, 0.16, 0.11];
    let steel = [0.78, 0.82, 0.88];
    let gold = [0.94, 0.76, 0.34];
    let skin = appearance.skin_rgb();
    let hair = appearance.hair_rgb();
    let cyan_rune = [0.30, 0.90, 1.0];
    let ember = [1.0, 0.68, 0.24];
    let accent = gear.accessory_glow.unwrap_or_else(|| hero_class.accent_rgb());

    let run = player.run_blend;
    let glide = player.glider_open;
    let climbing = player.mode == MovementMode::Climbing;
    let dashing = player.mode == MovementMode::Dashing;
    let swimming = player.mode == MovementMode::Swimming;

    // Proporção corporal customizável + silhueta racial 3D real (Wood Elf esguio, Forge Dwarf robusto, Dragonborn imponente!)
    let (base_sx, base_sy) = match appearance.body_scale % 3 {
        1 => (1.07, 0.87),
        2 => (0.98, 1.09),
        _ => (1.00, 1.00),
    };
    let (race_sx, race_sy) = match appearance.race {
        HeroRace::Human => (1.00, 1.00),
        HeroRace::WoodElf => (0.95, 1.06),
        HeroRace::ForgeDwarf => (1.13, 0.86),
        HeroRace::Dragonborn => (1.05, 1.05),
    };
    let (body_sx, body_sy) = (base_sx * race_sx, base_sy * race_sy);
    // Escala Cube World / Veloren (1.50x -> cada bloco do terreno equivale a ~0.62m relativos ao herói!)
    const WORLD_HERO_SCALE: f32 = 1.50;
    // Squash & stretch na aterrissagem + esticamento no Dash + suavização do auto-step!
    let sy = WORLD_HERO_SCALE * body_sy * (1.0 - player.land_squash * 0.15 + if dashing { 0.08 } else { 0.0 });
    let sxz = WORLD_HERO_SCALE * body_sx * (1.0 + player.land_squash * 0.09 - if dashing { 0.04 } else { 0.0 });
    let visual_pos = player.position + Vec3::new(0.0, player.step_visual_offset, 0.0);
    let root = Mat4::from_translation(visual_pos + Vec3::new(0.0, 0.02, 0.0))
        * Mat4::from_rotation_y(player.facing_yaw)
        * Mat4::from_scale(Vec3::new(sxz, sy, sxz));

    let breath = (time_sec * 2.4).sin() * 0.018 * (1.0 - run);
    let walk_bob = (player.walk_cycle * 2.0).sin().abs() * 0.070 * run;
    let stride = player.walk_cycle.sin() * (0.72 * run + if climbing { 0.65 } else { 0.0 });

    // Animação de ataque/mineração dedicada por classe & ferramenta (FIM da espadada no Arqueiro/Mago/Summoner!)
    let (swing_active, swing_p) = if player.swing_timer > 0.0 {
        let dur = if player.combo_step == 2 { 0.30 } else { 0.24 };
        (true, 1.0 - (player.swing_timer / dur).clamp(0.0, 1.0))
    } else {
        (false, 0.0)
    };
    let is_pickaxe = matches!(held_tool, HeldTool::Pickaxe(_));
    let is_weapon_held = matches!(held_tool, HeldTool::ClassWeapon(_));
    let weapon_drawn = is_weapon_held && glide < 0.25 && !climbing;

    let attack_torso_twist = if swing_active {
        let wave = (swing_p * std::f32::consts::PI).sin();
        if is_pickaxe {
            -0.14 + wave * 0.22
        } else if is_weapon_held {
            match hero_class {
                HeroClass::Warrior => match player.combo_step {
                    0 => -0.45 + wave * 0.98,
                    1 => 0.45 - wave * 0.98,
                    _ => 0.0,
                },
                HeroClass::Rogue => 0.52 * wave, // Vira o tronco de lado para puxar o arco!
                HeroClass::Mage => -0.18 * wave, // Estende o cajado para frente
                HeroClass::Summoner => 0.0,      // Postura aberta simétrica de invocação
            }
        } else {
            0.0
        }
    } else {
        0.0
    };
    let attack_torso_lean = if swing_active && is_weapon_held && hero_class == HeroClass::Warrior && player.combo_step == 2 {
        -0.25 + (swing_p * std::f32::consts::PI).sin() * 0.55
    } else if swing_active && is_pickaxe {
        -0.12 + (swing_p * std::f32::consts::PI).sin() * 0.32
    } else {
        0.0
    };

    let spine_twist = -stride * 0.26 * run + attack_torso_twist;
    let body_tilt = if swimming {
        1.02
    } else if glide > 0.1 {
        0.46 * glide
    } else if dashing {
        0.38
    } else if climbing {
        -0.14
    } else {
        0.15 * run + attack_torso_lean
    };

    // === PROPORÇÕES HYTALE ESTILIZADO LIMPO (~1.72m firme, cabeça ~29%, zero plaquinhas soltas!) ===
    let hip_m = root * Mat4::from_translation(Vec3::new(0.0, 0.66 + walk_bob + breath * 0.4, 0.0));
    let torso_m = hip_m
        * Mat4::from_translation(Vec3::new(0.0, 0.25 + breath * 0.6, 0.0))
        * Mat4::from_rotation_y(spine_twist)
        * Mat4::from_rotation_x(body_tilt)
        * Mat4::from_rotation_z(player.bank_angle);

    // === PERNAS ARTICULADAS EM 2 SEGMENTOS (Coxa + Joelho dobrando de verdade! + Canela + Bota esculpida) ===
    let (leg_l_pitch, leg_r_pitch, knee_l, knee_r) = if swimming {
        let kick = (player.walk_cycle * 1.4).sin() * 0.42;
        (0.95 + kick, 0.95 - kick, 0.35 + kick.max(0.0) * 0.4, 0.35 + (-kick).max(0.0) * 0.4)
    } else if glide > 0.15 {
        let flutter = (time_sec * 5.2).sin() * 0.11;
        // Pernas dobram com estilo atlético enquanto plana!
        (0.38 * glide + flutter, 0.56 * glide - flutter, 0.52 * glide, 0.78 * glide)
    } else if climbing {
        let climb_l = (player.walk_cycle * 1.2).sin();
        (-0.55 + climb_l * 0.45, -0.55 - climb_l * 0.45, 0.85, 0.85)
    } else if !player.on_ground {
        (-0.42, 0.28, 0.72, 0.36)
    } else {
        // Corrida orgânica: joelho dobra forte quando a perna sobe pra trás e estica ao pisar!
        let k_l = ((-stride).max(0.0) * 1.12 + 0.12) * run;
        let k_r = (stride.max(0.0) * 1.12 + 0.12) * run;
        (stride * 0.92, -stride * 0.92, k_l, k_r)
    };

    for (side, hip_pitch, knee_bend) in [
        (-1.0f32, leg_l_pitch, knee_l),
        (1.0f32, leg_r_pitch, knee_r),
    ] {
        // Articulação do quadril (pernas firmes e proporcionais estilo Hytale!)
        let hip_joint = root
            * Mat4::from_translation(Vec3::new(side * 0.138, 0.64 + walk_bob, 0.0))
            * Mat4::from_rotation_x(hip_pitch);
        // Coxa sólida
        append_box(
            &mut verts,
            &mut indices,
            hip_joint * Mat4::from_translation(Vec3::new(0.0, -0.145, 0.0)),
            Vec3::new(0.114, 0.165, 0.120),
            armor_base,
            0.0,
        );
        // Articulação do Joelho (dobra pra trás em +X!)
        let knee_joint = hip_joint
            * Mat4::from_translation(Vec3::new(0.0, -0.30, 0.0))
            * Mat4::from_rotation_x(knee_bend);
        // Canela + Bota robusta Hytale com cano dobrado, fivela dourada e sola firme no y = 0.0!
        append_box(
            &mut verts,
            &mut indices,
            knee_joint * Mat4::from_translation(Vec3::new(0.0, -0.10, 0.0)),
            Vec3::new(0.106, 0.115, 0.112),
            armor_base,
            0.0,
        );
        append_box(
            &mut verts,
            &mut indices,
            knee_joint * Mat4::from_translation(Vec3::new(0.0, -0.21, 0.01)),
            Vec3::new(0.122, 0.105, 0.132),
            leather,
            0.0,
        );
        append_box(
            &mut verts,
            &mut indices,
            knee_joint * Mat4::from_translation(Vec3::new(0.0, -0.12, 0.01)),
            Vec3::new(0.128, 0.028, 0.138),
            if hero_class == HeroClass::Warrior { steel } else { gold },
            0.18,
        );
        // Sola + biqueira robusta
        append_box(
            &mut verts,
            &mut indices,
            knee_joint * Mat4::from_translation(Vec3::new(0.0, -0.30, 0.040)),
            Vec3::new(0.126, 0.040, 0.166),
            leather_dark,
            0.0,
        );
    }

    // === CINTURA LIMPA & CINTO HEROICO (ZERO plaquinhas/lanternas penduradas poluindo a silhueta!) ===
    append_box(&mut verts, &mut indices, hip_m, Vec3::new(0.262, 0.082, 0.162), leather, 0.0);
    append_box(
        &mut verts,
        &mut indices,
        hip_m * Mat4::from_translation(Vec3::new(0.0, 0.0, 0.166)),
        Vec3::new(0.078, 0.062, 0.026),
        gold,
        0.35,
    );

    // === TORSO & SILHUETA DISTINTA POR CLASSE (Guerreiro Placa / Arqueiro Couro Assimétrico / Mago Manto Arcano / Summoner Gótico!) ===
    // Cintura afunilada + tronco base
    append_box(&mut verts, &mut indices, torso_m * Mat4::from_translation(Vec3::new(0.0, -0.07, 0.0)), Vec3::new(0.222, 0.158, 0.138), tunic, 0.0);
    append_box(&mut verts, &mut indices, torso_m * Mat4::from_translation(Vec3::new(0.0, 0.08, 0.0)), Vec3::new(0.258, 0.205, 0.150), tunic, 0.0);

    match hero_class {
        HeroClass::Warrior => {
            // GUERREIRO: Peitoral pesado de placas, tassets blindados, ombreiras duplas colossais com crista!
            append_box(&mut verts, &mut indices, torso_m * Mat4::from_translation(Vec3::new(0.0, 0.08, 0.025)), Vec3::new(0.282, 0.185, 0.155), armor_base, 0.0);
            append_box(&mut verts, &mut indices, torso_m * Mat4::from_translation(Vec3::new(0.0, 0.12, 0.175)), Vec3::new(0.225, 0.125, 0.036), steel, 0.06);
            append_box(&mut verts, &mut indices, torso_m * Mat4::from_translation(Vec3::new(0.0, -0.04, 0.165)), Vec3::new(0.190, 0.052, 0.030), armor_base, 0.0);
            for side in [-1.0f32, 1.0f32] {
                let tasset = hip_m * Mat4::from_translation(Vec3::new(side * 0.245, -0.10, 0.01)) * Mat4::from_rotation_z(-side * 0.18);
                append_box(&mut verts, &mut indices, tasset, Vec3::new(0.046, 0.145, 0.130), armor_base, 0.0);
                append_box(&mut verts, &mut indices, tasset * Mat4::from_translation(Vec3::new(side * 0.018, -0.115, 0.0)), Vec3::new(0.048, 0.026, 0.136), gold, 0.24);
                // Ombreiras colossais em 3 camadas + crista dourada!
                let pauldron = torso_m * Mat4::from_translation(Vec3::new(side * 0.365, 0.235, 0.0)) * Mat4::from_rotation_z(-side * 0.18);
                append_box(&mut verts, &mut indices, pauldron, Vec3::new(0.152, 0.102, 0.178), armor_base, 0.0);
                append_box(&mut verts, &mut indices, pauldron * Mat4::from_translation(Vec3::new(side * 0.018, 0.084, 0.0)) * Mat4::from_rotation_z(-side * 0.14), Vec3::new(0.136, 0.042, 0.158), steel, 0.10);
                append_box(&mut verts, &mut indices, pauldron * Mat4::from_translation(Vec3::new(side * 0.072, -0.048, 0.0)), Vec3::new(0.098, 0.032, 0.184), gold, 0.30);
                append_box(&mut verts, &mut indices, pauldron * Mat4::from_translation(Vec3::new(side * 0.125, 0.03, 0.0)), Vec3::new(0.034, 0.056, 0.062), accent, 0.78);
            }
            // Gema central blindada
            append_box(&mut verts, &mut indices, torso_m * Mat4::from_translation(Vec3::new(0.0, 0.11, 0.205)) * Mat4::from_rotation_z(std::f32::consts::FRAC_PI_4), Vec3::new(0.090, 0.090, 0.024), gold, 0.32);
            append_box(&mut verts, &mut indices, torso_m * Mat4::from_translation(Vec3::new(0.0, 0.11, 0.224)) * Mat4::from_rotation_z(std::f32::consts::FRAC_PI_4), Vec3::new(0.046, 0.046, 0.020), accent, 0.95);
        }
        HeroClass::Rogue => {
            // ARQUEIRO / RANGER: Gibão de couro ágil, bandoleira cruzada no peito, cachecol de floresta e ombreira assimétrica só no ombro esquerdo!
            append_box(&mut verts, &mut indices, torso_m * Mat4::from_translation(Vec3::new(0.0, 0.06, 0.022)), Vec3::new(0.246, 0.185, 0.142), leather, 0.0);
            // Bandoleira cruzada com fivelas douradas
            append_box(&mut verts, &mut indices, torso_m * Mat4::from_translation(Vec3::new(0.0, 0.05, 0.158)) * Mat4::from_rotation_z(0.68), Vec3::new(0.040, 0.32, 0.020), leather_dark, 0.0);
            append_box(&mut verts, &mut indices, torso_m * Mat4::from_translation(Vec3::new(0.0, 0.05, 0.168)) * Mat4::from_rotation_z(-0.68), Vec3::new(0.040, 0.32, 0.020), leather_dark, 0.0);
            append_box(&mut verts, &mut indices, torso_m * Mat4::from_translation(Vec3::new(0.0, 0.06, 0.186)), Vec3::new(0.052, 0.052, 0.020), accent, 0.85);
            // Cachecol volumoso de batedor ao redor do pescoço
            append_box(&mut verts, &mut indices, torso_m * Mat4::from_translation(Vec3::new(0.0, 0.275, 0.015)), Vec3::new(0.248, 0.068, 0.195), cloak, 0.0);
            append_box(&mut verts, &mut indices, torso_m * Mat4::from_translation(Vec3::new(-0.14, 0.14, 0.165)) * Mat4::from_rotation_z(0.14), Vec3::new(0.062, 0.14, 0.024), cloak, 0.0);
            // Ombreira assimétrica de couro reforçado apenas no ombro esquerdo (braço do arco!)
            let pauldron_l = torso_m * Mat4::from_translation(Vec3::new(-0.335, 0.215, 0.0)) * Mat4::from_rotation_z(0.22);
            append_box(&mut verts, &mut indices, pauldron_l, Vec3::new(0.118, 0.072, 0.148), leather, 0.0);
            append_box(&mut verts, &mut indices, pauldron_l * Mat4::from_translation(Vec3::new(-0.04, 0.048, 0.0)), Vec3::new(0.095, 0.024, 0.136), cloak, 0.0);
            append_box(&mut verts, &mut indices, pauldron_l * Mat4::from_translation(Vec3::new(-0.08, -0.02, 0.0)), Vec3::new(0.032, 0.032, 0.155), gold, 0.30);
            // Ombro direito leve apenas com manga de tecido
            append_box(&mut verts, &mut indices, torso_m * Mat4::from_translation(Vec3::new(0.320, 0.195, 0.0)), Vec3::new(0.088, 0.056, 0.118), tunic, 0.0);
        }
        HeroClass::Mage => {
            // MAGO: Manto arcano com estola dourada frontal, runa brilhante no peito, livro mágico na cintura e cristais flutuantes nos ombros!
            append_box(&mut verts, &mut indices, torso_m * Mat4::from_translation(Vec3::new(0.0, 0.06, 0.015)), Vec3::new(0.252, 0.215, 0.155), cloak, 0.0);
            // Estola dourada bordada descendo pela frente
            for side in [-1.0f32, 1.0f32] {
                append_box(&mut verts, &mut indices, torso_m * Mat4::from_translation(Vec3::new(side * 0.105, 0.04, 0.168)), Vec3::new(0.042, 0.225, 0.022), gold, 0.30);
                // Manto nos ombros + cristal arcano levitando acima de cada ombro!
                let sh_m = torso_m * Mat4::from_translation(Vec3::new(side * 0.325, 0.215, 0.0)) * Mat4::from_rotation_z(-side * 0.18);
                append_box(&mut verts, &mut indices, sh_m, Vec3::new(0.115, 0.058, 0.152), cloak, 0.0);
                append_box(&mut verts, &mut indices, sh_m * Mat4::from_translation(Vec3::new(0.0, -0.045, 0.0)), Vec3::new(0.120, 0.020, 0.158), gold, 0.35);
                let bob_c = (time_sec * 3.0 + side).sin() * 0.045;
                let crys = torso_m * Mat4::from_translation(Vec3::new(side * 0.38, 0.34 + bob_c, -0.02)) * Mat4::from_rotation_y(time_sec * 2.2 * side) * Mat4::from_rotation_z(0.55);
                append_box(&mut verts, &mut indices, crys, Vec3::new(0.042, 0.072, 0.042), accent, 1.0);
            }
            // Amuleto arcano central + Grimório na lateral direita do quadril
            append_box(&mut verts, &mut indices, torso_m * Mat4::from_translation(Vec3::new(0.0, 0.13, 0.185)) * Mat4::from_rotation_z(std::f32::consts::FRAC_PI_4), Vec3::new(0.068, 0.068, 0.022), accent, 1.0);
            let tome = hip_m * Mat4::from_translation(Vec3::new(-0.275, -0.11, 0.05)) * Mat4::from_rotation_z(0.18);
            append_box(&mut verts, &mut indices, tome, Vec3::new(0.052, 0.115, 0.095), [0.46, 0.18, 0.24], 0.0);
            append_box(&mut verts, &mut indices, tome * Mat4::from_translation(Vec3::new(-0.042, 0.0, 0.0)), Vec3::new(0.016, 0.065, 0.055), gold, 0.45);
        }
        HeroClass::Summoner => {
            // INVOCADOR: Manto ritual gótico com gola alta erguida, ombreiras pontiagudas de obsidiana e sigilo do vazio pulsante!
            append_box(&mut verts, &mut indices, torso_m * Mat4::from_translation(Vec3::new(0.0, 0.06, 0.018)), Vec3::new(0.255, 0.210, 0.152), armor_base, 0.0);
            // Gola alta dramática atrás do pescoço
            append_box(&mut verts, &mut indices, torso_m * Mat4::from_translation(Vec3::new(0.0, 0.355, -0.145)) * Mat4::from_rotation_x(-0.22), Vec3::new(0.255, 0.125, 0.036), cloak, 0.0);
            append_box(&mut verts, &mut indices, torso_m * Mat4::from_translation(Vec3::new(0.0, 0.445, -0.165)) * Mat4::from_rotation_x(-0.22), Vec3::new(0.262, 0.024, 0.040), accent, 0.85);
            // Ombreiras góticas pontiagudas com núcleo violeta
            for side in [-1.0f32, 1.0f32] {
                let sp = torso_m * Mat4::from_translation(Vec3::new(side * 0.345, 0.235, 0.0)) * Mat4::from_rotation_z(side * 0.28);
                append_box(&mut verts, &mut indices, sp, Vec3::new(0.135, 0.068, 0.160), [0.16, 0.12, 0.24], 0.0);
                append_box(&mut verts, &mut indices, sp * Mat4::from_translation(Vec3::new(side * 0.085, 0.085, 0.0)) * Mat4::from_rotation_z(side * 0.35), Vec3::new(0.045, 0.115, 0.048), accent, 0.85);
                // Abas rituais longas nas laterais
                let drape = hip_m * Mat4::from_translation(Vec3::new(side * 0.235, -0.18, -0.02)) * Mat4::from_rotation_z(-side * 0.14);
                append_box(&mut verts, &mut indices, drape, Vec3::new(0.032, 0.22, 0.125), cloak, 0.0);
                append_box(&mut verts, &mut indices, drape * Mat4::from_translation(Vec3::new(side * 0.012, -0.19, 0.0)), Vec3::new(0.036, 0.024, 0.130), accent, 0.72);
            }
            // Sigilo do vazio no peito
            append_box(&mut verts, &mut indices, torso_m * Mat4::from_translation(Vec3::new(0.0, 0.10, 0.180)) * Mat4::from_rotation_z(std::f32::consts::FRAC_PI_4), Vec3::new(0.082, 0.082, 0.022), accent, 1.0);
            append_box(&mut verts, &mut indices, torso_m * Mat4::from_translation(Vec3::new(0.0, 0.10, 0.196)), Vec3::new(0.038, 0.038, 0.018), [0.12, 0.06, 0.20], 0.0);
        }
    }
    // Colarinho esculpido + fechos dourados da capa nos ombros
    append_box(&mut verts, &mut indices, torso_m * Mat4::from_translation(Vec3::new(0.0, 0.292, -0.01)), Vec3::new(0.220, 0.046, 0.168), cloak, 0.0);
    for side in [-1.0f32, 1.0f32] {
        append_box(&mut verts, &mut indices, torso_m * Mat4::from_translation(Vec3::new(side * 0.175, 0.265, 0.155)), Vec3::new(0.040, 0.040, 0.024), gold, 0.35);
    }

    // === COSTAS CUSTOMIZÁVEIS (0=Mochila+Capa, 1=Só Capa Real, 2=Mini-Asas articuladas, 3=Leve) ===
    let speed_factor = (run * 0.65 + glide * 1.05 + if dashing { 1.15 } else { 0.0 }).clamp(0.0, 1.35);
    let back_st = appearance.back_style % 4;
    if back_st == 0 {
        let pack_m = torso_m * Mat4::from_translation(Vec3::new(0.0, 0.03, -0.175));
        append_box(&mut verts, &mut indices, pack_m, Vec3::new(0.155, 0.165, 0.055), leather, 0.0);
        append_box(&mut verts, &mut indices, pack_m * Mat4::from_translation(Vec3::new(0.0, 0.17, -0.005)), Vec3::new(0.185, 0.055, 0.052), tunic, 0.0);
        append_box(&mut verts, &mut indices, pack_m * Mat4::from_translation(Vec3::new(-0.10, 0.17, -0.005)), Vec3::new(0.022, 0.060, 0.058), gold, 0.2);
        append_box(&mut verts, &mut indices, pack_m * Mat4::from_translation(Vec3::new(0.10, 0.17, -0.005)), Vec3::new(0.022, 0.060, 0.058), gold, 0.2);
    }

    if back_st == 0 || back_st == 1 {
        // === CAPA / CACHECOL ARTICULADO DE 4 SEGMENTOS (drapeia limpa sobre a mochila, zero clipping!) ===
        let wind_w1 = (time_sec * (3.8 + run * 4.8)).sin() * (0.06 + 0.07 * speed_factor);
        let wind_w2 = (time_sec * (3.8 + run * 4.8) - 1.0).sin() * (0.10 + 0.10 * speed_factor);
        let wind_w3 = (time_sec * (3.8 + run * 4.8) - 2.0).sin() * (0.13 + 0.12 * speed_factor);
        let wind_w4 = (time_sec * (3.8 + run * 4.8) - 3.0).sin() * (0.15 + 0.14 * speed_factor);

        let cape_z = if back_st == 1 { -0.205 } else { -0.268 };
        let cape_seg1 = torso_m
            * Mat4::from_translation(Vec3::new(0.0, 0.25, cape_z))
            * Mat4::from_rotation_x(0.22 + 0.44 * speed_factor + wind_w1);
        append_box(&mut verts, &mut indices, cape_seg1 * Mat4::from_translation(Vec3::new(0.0, -0.11, 0.0)), Vec3::new(0.24, 0.12, 0.028), cloak, 0.0);
        let cape_seg2 = cape_seg1 * Mat4::from_translation(Vec3::new(0.0, -0.22, 0.0)) * Mat4::from_rotation_x(0.09 + 0.22 * speed_factor + wind_w2);
        append_box(&mut verts, &mut indices, cape_seg2 * Mat4::from_translation(Vec3::new(0.0, -0.11, 0.0)), Vec3::new(0.26, 0.12, 0.025), cloak, 0.0);
        let cape_seg3 = cape_seg2 * Mat4::from_translation(Vec3::new(0.0, -0.22, 0.0)) * Mat4::from_rotation_x(0.08 + 0.20 * speed_factor + wind_w3);
        append_box(&mut verts, &mut indices, cape_seg3 * Mat4::from_translation(Vec3::new(0.0, -0.10, 0.0)), Vec3::new(0.28, 0.11, 0.022), cloak, 0.0);
        let cape_seg4 = cape_seg3 * Mat4::from_translation(Vec3::new(0.0, -0.20, 0.0)) * Mat4::from_rotation_x(0.06 + 0.18 * speed_factor + wind_w4);
        append_box(&mut verts, &mut indices, cape_seg4 * Mat4::from_translation(Vec3::new(0.0, -0.09, 0.0)), Vec3::new(0.30, 0.09, 0.020), cloak, 0.0);
        append_box(&mut verts, &mut indices, cape_seg4 * Mat4::from_translation(Vec3::new(0.0, -0.18, 0.0)), Vec3::new(0.305, 0.028, 0.024), cloak_trim, 0.24);
    } else if back_st == 2 {
        // MINI-ASAS ESCULPIDAS BATENDO SUAVEMENTE NAS COSTAS!
        let flap = (time_sec * 4.2).sin() * 0.22 + speed_factor * 0.20;
        for side in [-1.0f32, 1.0f32] {
            let wm = torso_m
                * Mat4::from_translation(Vec3::new(side * 0.14, 0.16, -0.20))
                * Mat4::from_rotation_y(-side * (0.48 + flap))
                * Mat4::from_rotation_z(side * 0.24);
            append_box(&mut verts, &mut indices, wm * Mat4::from_translation(Vec3::new(side * 0.20, 0.08, 0.0)), Vec3::new(0.22, 0.14, 0.028), [0.96, 0.94, 0.90], 0.25);
            append_box(&mut verts, &mut indices, wm * Mat4::from_translation(Vec3::new(side * 0.36, 0.18, 0.0)), Vec3::new(0.18, 0.10, 0.022), accent, 0.72);
            append_box(&mut verts, &mut indices, wm * Mat4::from_translation(Vec3::new(side * 0.16, -0.08, 0.0)), Vec3::new(0.16, 0.10, 0.022), gold, 0.22);
        }
    }

    // Manto longo extra na cintura para Mago & Summoner (silhueta bem distinta!)
    if matches!(hero_class, HeroClass::Mage | HeroClass::Summoner) {
        let robe_back = hip_m
            * Mat4::from_translation(Vec3::new(0.0, -0.26, -0.12))
            * Mat4::from_rotation_x(0.16 + stride.abs() * 0.22);
        append_box(&mut verts, &mut indices, robe_back, Vec3::new(0.23, 0.26, 0.036), tunic, 0.0);
        append_box(&mut verts, &mut indices, robe_back * Mat4::from_translation(Vec3::new(0.0, -0.25, 0.0)), Vec3::new(0.24, 0.035, 0.04), gold, 0.25);
    }

    // === CABEÇA EXPRESSIVA PROPORÇÃO HYTALE (~29% da altura!) + OLHOS QUE PISCAM + RAÇA & CLASSE ===
    let head_m = torso_m
        * Mat4::from_translation(Vec3::new(0.0, 0.50 + breath * 0.5, 0.0))
        * Mat4::from_rotation_y(player.head_yaw_offset - spine_twist * 0.65)
        * Mat4::from_rotation_x(player.head_pitch - body_tilt * 0.45)
        * Mat4::from_scale(Vec3::splat(1.22));
    // Pescoço firme
    append_box(&mut verts, &mut indices, torso_m * Mat4::from_translation(Vec3::new(0.0, 0.31, 0.0)), Vec3::new(0.105, 0.065, 0.105), skin, 0.0);
    // Rosto expressivo + Anatomia Racial 3D de verdade!
    let is_dragonborn = appearance.race == HeroRace::Dragonborn;
    // Escamas dracônicas ricas para Dragonborn (tinta baseada no tom escolhido, mas com contraste escamoso!)
    let dragon_scale = [
        (skin[0] * 0.72 + 0.10).clamp(0.14, 0.85),
        (skin[1] * 0.56 + 0.08).clamp(0.10, 0.76),
        (skin[2] * 0.62 + 0.12).clamp(0.12, 0.84),
    ];
    let dragon_belly = [
        (dragon_scale[0] * 1.28 + 0.12).min(0.96),
        (dragon_scale[1] * 1.22 + 0.10).min(0.92),
        (dragon_scale[2] * 1.10 + 0.08).min(0.88),
    ];
    let head_col = if is_dragonborn { dragon_scale } else { skin };
    append_box(&mut verts, &mut indices, head_m, Vec3::new(0.195, 0.20, 0.195), head_col, 0.0);

    match appearance.race {
        HeroRace::WoodElf => {
            // Orelhas élficas longas e esguias em 3 segmentos + anel dourado + tiara élfica prateada!
            for side in [-1.0f32, 1.0f32] {
                let ear_m = head_m
                    * Mat4::from_translation(Vec3::new(side * 0.22, 0.02, -0.02))
                    * Mat4::from_rotation_z(side * 0.36)
                    * Mat4::from_rotation_y(-side * 0.28);
                append_box(&mut verts, &mut indices, ear_m, Vec3::new(0.082, 0.032, 0.026), skin, 0.0);
                append_box(&mut verts, &mut indices, ear_m * Mat4::from_translation(Vec3::new(side * 0.078, 0.015, -0.01)), Vec3::new(0.062, 0.022, 0.020), skin, 0.0);
                append_box(&mut verts, &mut indices, ear_m * Mat4::from_translation(Vec3::new(side * 0.13, 0.026, -0.018)), Vec3::new(0.036, 0.014, 0.014), skin, 0.0);
                append_box(&mut verts, &mut indices, ear_m * Mat4::from_translation(Vec3::new(side * 0.045, 0.0, 0.0)), Vec3::new(0.018, 0.038, 0.032), gold, 0.45);
            }
            // Tiara élfica com gema esmeralda na testa
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, 0.118, 0.208)), Vec3::new(0.165, 0.016, 0.014), steel, 0.22);
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, 0.118, 0.220)) * Mat4::from_rotation_z(std::f32::consts::FRAC_PI_4), Vec3::new(0.028, 0.028, 0.014), [0.28, 0.94, 0.56], 0.92);
        }
        HeroRace::ForgeDwarf => {
            for side in [-1.0f32, 1.0f32] {
                append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(side * 0.208, -0.01, -0.01)), Vec3::new(0.026, 0.050, 0.038), skin, 0.0);
            }
            // Barba trançada imponente em duas pontas com anéis de ouro rúnico!
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, -0.145, 0.202)), Vec3::new(0.180, 0.105, 0.056), hair, 0.0);
            for side in [-1.0f32, 1.0f32] {
                append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(side * 0.075, -0.285, 0.200)), Vec3::new(0.062, 0.115, 0.048), hair, 0.0);
                append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(side * 0.075, -0.320, 0.208)), Vec3::new(0.068, 0.024, 0.054), gold, 0.45);
                append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(side * 0.075, -0.395, 0.194)), Vec3::new(0.044, 0.052, 0.038), hair, 0.0);
            }
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, -0.072, 0.222)), Vec3::new(0.155, 0.036, 0.030), hair, 0.0);
        }
        HeroRace::Dragonborn => {
            // === DRAGONBORN DE VERDADE: Focinho dracônico esculpido, mandíbula escamosa, crista dorsal, chifres pesados em 3 segmentos e cauda com espinhos! ===
            let horn_bone = [0.92, 0.85, 0.70];
            let horn_dark = [0.36, 0.28, 0.22];
            // Focinho superior + mandíbula inferior clara + narinas + presas discretas!
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, -0.022, 0.275)), Vec3::new(0.132, 0.072, 0.125), dragon_scale, 0.0);
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, -0.108, 0.260)), Vec3::new(0.116, 0.042, 0.112), dragon_belly, 0.0);
            // Crista nasal + sobrancelhas ósseas dracônicas marcantes
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, 0.064, 0.260)), Vec3::new(0.045, 0.028, 0.105), horn_dark, 0.0);
            for side in [-1.0f32, 1.0f32] {
                // Narinas e presas
                append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(side * 0.068, 0.008, 0.388)), Vec3::new(0.022, 0.018, 0.016), horn_dark, 0.0);
                append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(side * 0.088, -0.078, 0.340)), Vec3::new(0.016, 0.028, 0.016), [0.98, 0.96, 0.90], 0.15);
                // Arcada supraorbital escamosa + franja óssea lateral na mandíbula
                append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(side * 0.115, 0.095, 0.195)) * Mat4::from_rotation_z(-side * 0.22), Vec3::new(0.078, 0.032, 0.056), horn_dark, 0.0);
                append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(side * 0.215, -0.065, 0.02)) * Mat4::from_rotation_y(-side * 0.28), Vec3::new(0.036, 0.055, 0.095), horn_bone, 0.08);
                append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(side * 0.222, 0.035, -0.04)) * Mat4::from_rotation_y(-side * 0.35), Vec3::new(0.034, 0.044, 0.088), accent, 0.35);
                // Chifres curvos dracônicos pesados (3 segmentos afunilados que mudam de estilo com hair_style!)
                let spread = match appearance.hair_style % 5 {
                    1 => 0.56,
                    2 => 0.22,
                    3 => 0.44,
                    _ => 0.36,
                };
                let h1 = head_m
                    * Mat4::from_translation(Vec3::new(side * 0.158, 0.200, -0.02))
                    * Mat4::from_rotation_x(-0.62)
                    * Mat4::from_rotation_z(-side * spread);
                append_box(&mut verts, &mut indices, h1, Vec3::new(0.056, 0.145, 0.056), horn_dark, 0.0);
                let h2 = h1 * Mat4::from_translation(Vec3::new(side * 0.022, 0.148, -0.042)) * Mat4::from_rotation_x(-0.36);
                append_box(&mut verts, &mut indices, h2, Vec3::new(0.042, 0.135, 0.042), horn_bone, 0.10);
                let h3 = h2 * Mat4::from_translation(Vec3::new(side * 0.015, 0.128, -0.035)) * Mat4::from_rotation_x(-0.28);
                append_box(&mut verts, &mut indices, h3, Vec3::new(0.026, 0.105, 0.026), accent, 0.72);
            }
            // Crista dorsal de espinhos no topo/nuca
            for k in 0..3 {
                let sp_m = head_m * Mat4::from_translation(Vec3::new(0.0, 0.225 - k as f32 * 0.055, 0.05 - k as f32 * 0.115)) * Mat4::from_rotation_x(-0.52);
                append_box(&mut verts, &mut indices, sp_m, Vec3::new(0.028, 0.068, 0.042), accent, 0.50);
            }
            // Cauda dracônica articulada em 4 segmentos com espinhos dorsais luminosos!
            let tail_wag = (time_sec * (3.4 + run * 3.8)).sin() * 0.26;
            let t1 = hip_m
                * Mat4::from_translation(Vec3::new(0.0, -0.06, -0.18))
                * Mat4::from_rotation_x(0.38)
                * Mat4::from_rotation_y(tail_wag);
            append_box(&mut verts, &mut indices, t1 * Mat4::from_translation(Vec3::new(0.0, 0.0, -0.15)), Vec3::new(0.088, 0.080, 0.17), dragon_scale, 0.0);
            append_box(&mut verts, &mut indices, t1 * Mat4::from_translation(Vec3::new(0.0, 0.085, -0.15)), Vec3::new(0.022, 0.045, 0.055), accent, 0.55);
            let t2 = t1 * Mat4::from_translation(Vec3::new(0.0, -0.02, -0.30)) * Mat4::from_rotation_y(tail_wag * 0.9) * Mat4::from_rotation_x(-0.16);
            append_box(&mut verts, &mut indices, t2 * Mat4::from_translation(Vec3::new(0.0, 0.0, -0.14)), Vec3::new(0.068, 0.062, 0.16), dragon_scale, 0.0);
            append_box(&mut verts, &mut indices, t2 * Mat4::from_translation(Vec3::new(0.0, 0.068, -0.14)), Vec3::new(0.020, 0.042, 0.050), accent, 0.65);
            let t3 = t2 * Mat4::from_translation(Vec3::new(0.0, 0.0, -0.28)) * Mat4::from_rotation_y(tail_wag * 0.85) * Mat4::from_rotation_x(-0.10);
            append_box(&mut verts, &mut indices, t3 * Mat4::from_translation(Vec3::new(0.0, 0.0, -0.12)), Vec3::new(0.048, 0.044, 0.14), dragon_belly, 0.0);
            let t4 = t3 * Mat4::from_translation(Vec3::new(0.0, 0.0, -0.24)) * Mat4::from_rotation_y(tail_wag * 0.7);
            append_box(&mut verts, &mut indices, t4 * Mat4::from_translation(Vec3::new(0.0, 0.0, -0.08)), Vec3::new(0.052, 0.028, 0.10), accent, 0.85);
        }
        HeroRace::Human => {
            for side in [-1.0f32, 1.0f32] {
                append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(side * 0.205, -0.01, -0.01)), Vec3::new(0.022, 0.048, 0.038), skin, 0.0);
            }
        }
    }
    let blink_phase = time_sec % 3.8;
    let eye_h = if blink_phase > 3.66 { 0.008 } else { 0.040 };
    let iris_col = appearance.eye_rgb();
    let brow_tilt = if swing_active { 0.26 } else { 0.04 };
    let cheek = [
        (skin[0] * 1.02).min(1.0),
        (skin[1] * 0.84).clamp(0.0, 1.0),
        (skin[2] * 0.84).clamp(0.0, 1.0),
    ];
    for side in [-1.0f32, 1.0f32] {
        if is_dragonborn {
            // Olhos dracônicos brilhantes com fenda vertical reptiliana (sem Z-fighting!)
            let dragon_eye = [1.0, 0.78, 0.18];
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(side * 0.102, 0.044, 0.206)), Vec3::new(0.042, eye_h * 0.82, 0.014), dragon_eye, 0.92);
            if eye_h > 0.02 {
                append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(side * 0.102, 0.044, 0.220)), Vec3::new(0.011, eye_h * 0.76, 0.008), [0.06, 0.04, 0.08], 0.0);
            }
        } else {
            // Esclera + Íris + Pupila + Brilho com afastamento Z limpo (ZERO Z-fighting!)
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(side * 0.074, 0.006, 0.200)), Vec3::new(0.036, eye_h, 0.010), [0.96, 0.96, 0.98], 0.0);
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(side * 0.072, 0.004, 0.210)), Vec3::new(0.024, eye_h * 0.90, 0.008), iris_col, 0.14);
            if eye_h > 0.02 {
                append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(side * 0.072, 0.002, 0.218)), Vec3::new(0.013, 0.019, 0.006), [0.10, 0.12, 0.18], 0.0);
                append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(side * 0.082, 0.018, 0.223)), Vec3::new(0.009, 0.009, 0.005), [1.0, 0.99, 0.94], 0.85);
            }
            // Sobrancelha expressiva (franze ao atacar!)
            append_box(
                &mut verts,
                &mut indices,
                head_m * Mat4::from_translation(Vec3::new(side * 0.074, 0.068, 0.208)) * Mat4::from_rotation_z(-side * brow_tilt),
                Vec3::new(0.042, 0.013, 0.010),
                hair,
                0.0,
            );
            // Calor suave nas bochechas
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(side * 0.112, -0.048, 0.201)), Vec3::new(0.026, 0.014, 0.006), cheek, 0.0);
        }
    }

    // Acessório facial customizável (1=Barba, 2=Óculos, 3=Cicatriz, 4=Máscara Rogue)
    match appearance.face_acc % 5 {
        1 => {
            // Barba esculpida + bigode
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, -0.135, 0.192)), Vec3::new(0.145, 0.085, 0.042), hair, 0.0);
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, -0.215, 0.188)), Vec3::new(0.095, 0.055, 0.036), hair, 0.0);
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, -0.072, 0.208)), Vec3::new(0.105, 0.024, 0.022), hair, 0.0);
        }
        2 => {
            // Óculos dourados de aventureiro com lentes ciano
            for side in [-1.0f32, 1.0f32] {
                append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(side * 0.074, 0.008, 0.216)), Vec3::new(0.050, 0.042, 0.012), gold, 0.25);
                append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(side * 0.074, 0.008, 0.220)), Vec3::new(0.038, 0.030, 0.009), [0.58, 0.90, 1.0], 0.45);
            }
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, 0.012, 0.216)), Vec3::new(0.030, 0.010, 0.010), gold, 0.25);
        }
        3 => {
            // Cicatriz de batalha diagonal
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.078, -0.02, 0.204)) * Mat4::from_rotation_z(-0.42), Vec3::new(0.014, 0.085, 0.008), [0.82, 0.26, 0.28], 0.12);
        }
        4 => {
            // Máscara meia-face de explorador/ladino
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, -0.11, 0.185)), Vec3::new(0.205, 0.095, 0.048), [0.14, 0.15, 0.20], 0.0);
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, -0.03, 0.205)), Vec3::new(0.18, 0.018, 0.022), accent, 0.45);
        }
        _ => {}
    }

    // Cabelo Cube World HD em 5 estilos (suprimido no Dragonborn que usa Chifres/Crista, e encolhido no topo quando usa Elmo/Capuz -> ZERO clipping!)
    let hair_hi = [
        (hair[0] * 1.14 + 0.04).min(1.0),
        (hair[1] * 1.14 + 0.04).min(1.0),
        (hair[2] * 1.14 + 0.04).min(1.0),
    ];
    let wearing_closed_hat = !appearance.hide_hat && matches!(hero_class, HeroClass::Warrior | HeroClass::Rogue);
    if !is_dragonborn && !wearing_closed_hat {
        match appearance.hair_style % 5 {
        1 => {
            // LONG: cabelo comprido esvoaçante em camadas + mechas frontais com brilho no topo
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, 0.165, -0.01)), Vec3::new(0.225, 0.078, 0.225), hair, 0.0);
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, 0.225, -0.02)), Vec3::new(0.175, 0.036, 0.175), hair_hi, 0.0);
            let hair_sway = (time_sec * 3.0).sin() * 0.06 + speed_factor * 0.22;
            let back_hair = head_m * Mat4::from_translation(Vec3::new(0.0, -0.04, -0.185)) * Mat4::from_rotation_x(hair_sway);
            append_box(&mut verts, &mut indices, back_hair * Mat4::from_translation(Vec3::new(0.0, -0.10, 0.0)), Vec3::new(0.215, 0.28, 0.062), hair, 0.0);
            append_box(&mut verts, &mut indices, back_hair * Mat4::from_translation(Vec3::new(0.0, -0.26, 0.01)), Vec3::new(0.175, 0.09, 0.048), hair_hi, 0.0);
            for side in [-1.0f32, 1.0f32] {
                append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(side * 0.192, -0.01, 0.07)), Vec3::new(0.042, 0.21, 0.088), hair, 0.0);
                append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(side * 0.175, -0.18, 0.11)), Vec3::new(0.030, 0.08, 0.045), hair_hi, 0.0);
            }
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(-0.06, 0.125, 0.198)), Vec3::new(0.10, 0.046, 0.032), hair, 0.0);
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.08, 0.135, 0.198)), Vec3::new(0.085, 0.038, 0.032), hair_hi, 0.0);
        }
        2 => {
            // PONYTAIL: rabo de cavalo articulado em 2 segmentos + prendedor dourado + mechas!
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, 0.16, -0.01)), Vec3::new(0.215, 0.075, 0.215), hair, 0.0);
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, 0.22, -0.02)), Vec3::new(0.165, 0.035, 0.165), hair_hi, 0.0);
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, 0.04, -0.178)), Vec3::new(0.20, 0.15, 0.052), hair, 0.0);
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, 0.07, -0.238)), Vec3::new(0.065, 0.055, 0.042), gold, 0.28);
            let tail_sway = (time_sec * 4.2).sin() * 0.10 + speed_factor * 0.35;
            let tail = head_m * Mat4::from_translation(Vec3::new(0.0, 0.06, -0.265)) * Mat4::from_rotation_x(0.32 + tail_sway);
            append_box(&mut verts, &mut indices, tail * Mat4::from_translation(Vec3::new(0.0, -0.14, -0.03)), Vec3::new(0.078, 0.16, 0.078), hair, 0.0);
            append_box(&mut verts, &mut indices, tail * Mat4::from_translation(Vec3::new(0.0, -0.32, -0.05)), Vec3::new(0.052, 0.10, 0.052), hair_hi, 0.0);
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(-0.07, 0.118, 0.195)), Vec3::new(0.088, 0.048, 0.032), hair, 0.0);
        }
        3 => {
            // SHORT: corte curto estilizado Cube World com franja lateral limpa
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, 0.16, -0.01)), Vec3::new(0.212, 0.068, 0.212), hair, 0.0);
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, 0.215, -0.01)), Vec3::new(0.165, 0.030, 0.165), hair_hi, 0.0);
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, 0.06, -0.178)), Vec3::new(0.20, 0.125, 0.048), hair, 0.0);
            for side in [-1.0f32, 1.0f32] {
                append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(side * 0.192, 0.06, 0.04)), Vec3::new(0.032, 0.085, 0.095), hair, 0.0);
            }
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.05, 0.125, 0.196)), Vec3::new(0.095, 0.035, 0.028), hair_hi, 0.0);
        }
        4 => {
            // CREST: topete/crista esculpida em 3 mechas dinâmicas!
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, 0.15, -0.01)), Vec3::new(0.208, 0.058, 0.208), hair, 0.0);
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, 0.235, 0.04)) * Mat4::from_rotation_x(-0.22), Vec3::new(0.072, 0.105, 0.18), hair_hi, 0.0);
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, 0.215, -0.11)) * Mat4::from_rotation_x(-0.42), Vec3::new(0.058, 0.085, 0.12), hair, 0.0);
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, 0.04, -0.178)), Vec3::new(0.16, 0.145, 0.055), hair, 0.0);
        }
        _ => {
            // 0 = SPIKY: clássico Cube World heroico com 4 mechas anguladas no topo + franja!
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, 0.16, -0.01)), Vec3::new(0.218, 0.082, 0.218), hair, 0.0);
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, 0.02, -0.18)), Vec3::new(0.208, 0.18, 0.058), hair, 0.0);
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(-0.07, 0.112, 0.196)) * Mat4::from_rotation_z(0.18), Vec3::new(0.088, 0.052, 0.036), hair, 0.0);
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.085, 0.125, 0.196)) * Mat4::from_rotation_z(-0.22), Vec3::new(0.076, 0.042, 0.036), hair_hi, 0.0);
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.05, 0.235, -0.02)) * Mat4::from_rotation_z(-0.26), Vec3::new(0.085, 0.062, 0.095), hair_hi, 0.0);
            append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(-0.09, 0.225, -0.06)) * Mat4::from_rotation_z(0.30), Vec3::new(0.072, 0.055, 0.085), hair, 0.0);
            for side in [-1.0f32, 1.0f32] {
                append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(side * 0.196, 0.04, 0.04)), Vec3::new(0.030, 0.10, 0.082), hair, 0.0);
            }
        }
        }
    } else if !is_dragonborn {
        // Quando usa Elmo ou Capuz, mantém apenas a mecha traseira baixa/franja sutil sem clippar no elmo!
        append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, -0.06, -0.185)), Vec3::new(0.18, 0.10, 0.042), hair, 0.0);
    }

    // Silhuetas icônicas por classe na cabeça (Dragonborn preserva chifres/focinho com elmo aberto / coroa rúnica!)
    if !appearance.hide_hat {
        let helm_steel = gear.helm_tint.unwrap_or(steel);
        let helm_cloth = gear.helm_tint.unwrap_or(cloak);
        let helm_em = if gear.helm_tint.is_some() { 0.22 } else { 0.08 };
        match hero_class {
            HeroClass::Warrior => {
                if is_dragonborn {
                    // Coroa de Guerra Aberta (deixa focinho e chifres dracônicos 100% em destaque!)
                    append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, 0.145, 0.195)), Vec3::new(0.185, 0.036, 0.034), gold, 0.42);
                    append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, 0.195, 0.198)) * Mat4::from_rotation_z(std::f32::consts::FRAC_PI_4), Vec3::new(0.045, 0.045, 0.026), accent, 0.88);
                } else {
                    // Elmo de Cavaleiro esculpido com viseira dourada e pluma carmesim imponente!
                    append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, 0.165, 0.0)), Vec3::new(0.235, 0.095, 0.235), helm_steel, helm_em);
                    append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, 0.115, 0.228)), Vec3::new(0.225, 0.036, 0.035), gold, 0.35);
                    for side in [-1.0f32, 1.0f32] {
                        append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(side * 0.222, -0.02, 0.04)), Vec3::new(0.032, 0.16, 0.15), armor_base, 0.0);
                    }
                    let plume = head_m * Mat4::from_translation(Vec3::new(0.0, 0.30, -0.05)) * Mat4::from_rotation_x(-0.25 - speed_factor * 0.25);
                    append_box(&mut verts, &mut indices, plume, Vec3::new(0.046, 0.12, 0.22), accent, 0.55);
                }
            }
            HeroClass::Rogue => {
                if is_dragonborn {
                    // Capuz aberto atrás dos chifres + faixa esmeralda na testa!
                    append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, 0.02, -0.215)), Vec3::new(0.225, 0.195, 0.052), helm_cloth, 0.0);
                    append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, 0.145, 0.205)), Vec3::new(0.155, 0.026, 0.022), accent, 0.90);
                } else {
                    // Capuz de Ranger cobrindo topo e laterais + fita esmeralda brilhante!
                    append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, 0.16, -0.02)), Vec3::new(0.238, 0.085, 0.245), helm_cloth, helm_em * 0.5);
                    append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, 0.02, -0.21)), Vec3::new(0.235, 0.21, 0.055), helm_cloth, 0.0);
                    for side in [-1.0f32, 1.0f32] {
                        append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(side * 0.224, 0.01, -0.02)), Vec3::new(0.036, 0.19, 0.19), helm_cloth, 0.0);
                    }
                    append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, 0.145, 0.222)), Vec3::new(0.14, 0.028, 0.024), accent, 0.90);
                }
            }
            HeroClass::Mage => {
                // Chapéu pontudo arcano largo e curvado com fivela dourada + ponta brilhante!
                let hat_y = if is_dragonborn { 0.245 } else { 0.22 };
                append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, hat_y, -0.02)), Vec3::new(0.38, 0.036, 0.38), helm_cloth, helm_em * 0.4);
                append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, hat_y + 0.04, -0.02)), Vec3::new(0.22, 0.036, 0.22), gold, 0.35);
                append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, hat_y + 0.16, -0.05)) * Mat4::from_rotation_x(-0.20), Vec3::new(0.17, 0.14, 0.17), helm_cloth, helm_em * 0.4);
                append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, hat_y + 0.32, -0.11)) * Mat4::from_rotation_x(-0.42), Vec3::new(0.09, 0.11, 0.09), accent, 0.92);
            }
            HeroClass::Summoner => {
                // Auréola / Coroa Rúnica flutuando e girando sobre a cabeça!
                let halo_y = if is_dragonborn { 0.42 } else { 0.32 };
                let halo = head_m
                    * Mat4::from_translation(Vec3::new(0.0, halo_y + (time_sec * 3.0).sin() * 0.03, 0.0))
                    * Mat4::from_rotation_y(time_sec * 1.4);
                for k in 0..4 {
                    let a = (k as f32) * std::f32::consts::FRAC_PI_2;
                    append_box(&mut verts, &mut indices, halo * Mat4::from_translation(Vec3::new(a.cos() * 0.24, 0.0, a.sin() * 0.24)), Vec3::splat(0.046), helm_steel, 0.72);
                }
                append_box(&mut verts, &mut indices, head_m * Mat4::from_translation(Vec3::new(0.0, 0.15, 0.212)), Vec3::new(0.06, 0.06, 0.026), accent, 1.0);
            }
        }
    }
    // Companion Espírito Micro-Voxel orbitando o Summoner (avança e gira rápido ao atacar!)
    if hero_class == HeroClass::Summoner {
        let cast_surge = if swing_active && is_weapon_held { (swing_p * std::f32::consts::PI).sin() } else { 0.0 };
        let orb_bob = (time_sec * 3.2).sin() * 0.14;
        let orb_pos = Vec3::new(
            -0.84 + cast_surge * 0.84,
            1.66 + orb_bob - cast_surge * 0.20,
            0.16 + cast_surge * 1.15,
        );
        let orb_m = root
            * Mat4::from_translation(orb_pos)
            * Mat4::from_rotation_y(time_sec * (2.1 + cast_surge * 8.0))
            * Mat4::from_rotation_x(time_sec * 1.3);
        let sz = 0.12 + cast_surge * 0.06;
        append_box(&mut verts, &mut indices, orb_m, Vec3::splat(sz), accent, 1.0);
        append_box(&mut verts, &mut indices, orb_m, Vec3::new(sz * 1.8, 0.035, sz * 1.8), gold, 0.70);
    }

    // Aura Cosmética opcional (1=Ember, 2=Arcane, 3=Sakura, 4=Frost)
    let aura_idx = appearance.aura_style % 5;
    if aura_idx > 0 {
        let aura_col = match aura_idx {
            1 => [1.0, 0.56, 0.20],
            2 => [0.34, 0.88, 1.0],
            3 => [0.98, 0.56, 0.78],
            _ => [0.68, 0.94, 1.0],
        };
        for m in 0..3 {
            let ang = time_sec * 2.2 + (m as f32) * (std::f32::consts::TAU / 3.0);
            let hy = 0.72 + (m as f32) * 0.36 + (time_sec * 3.1 + m as f32).sin() * 0.12;
            let ap = root * Mat4::from_translation(Vec3::new(ang.cos() * 0.62, hy, ang.sin() * 0.62)) * Mat4::from_rotation_y(time_sec * 3.0);
            append_box(&mut verts, &mut indices, ap, Vec3::splat(0.042), aura_col, 1.0);
        }
    }

    // === BRAÇO ESQUERDO ARTICULADO (Arqueiro estende firme mirando o Arco; Mago/Summoner conjuram!) ===
    let (arm_l_rot_x, arm_l_rot_z, elbow_l_bend) = if swimming {
        let stroke = player.walk_cycle.sin();
        (-2.15 + stroke * 0.65, -0.45 - stroke.abs() * 0.35, -0.45)
    } else if glide > 0.15 {
        (-2.55 * glide, -0.34 * glide, -0.35 * glide)
    } else if climbing {
        (-1.85 + stride * 1.15, 0.0, -0.75)
    } else if weapon_drawn && hero_class == HeroClass::Rogue {
        // ARQUEIRO: braço esquerdo estendido para frente segurando o Arco Recurvo firme!
        let draw_s = if swing_active { (swing_p * std::f32::consts::PI).sin() } else { 0.45 };
        (-1.42 - draw_s * 0.14, 0.18, -0.12)
    } else if swing_active && weapon_drawn && hero_class == HeroClass::Mage {
        // MAGO: mão esquerda erguida canalizando energia arcana!
        let wave = (swing_p * std::f32::consts::PI).sin();
        (-1.05 - wave * 0.35, -0.25 * wave, -0.52)
    } else if swing_active && weapon_drawn && hero_class == HeroClass::Summoner {
        // SUMMONER: abre o braço esquerdo em gesto místico!
        let wave = (swing_p * std::f32::consts::PI).sin();
        (-1.25 * wave - 0.35, -0.68 * wave, -0.35)
    } else if matches!(held_tool, HeldTool::Block) && held_block.is_emissive {
        (-0.55 + (time_sec * 2.6).sin() * 0.04 + breath * 2.0, 0.08, -0.68)
    } else {
        (-stride * 0.85 - 0.10, 0.06, -0.18 - 0.68 * run)
    };
    let upper_l = torso_m
        * Mat4::from_translation(Vec3::new(-0.355, 0.14 + breath * 0.5, 0.0))
        * Mat4::from_rotation_x(arm_l_rot_x)
        * Mat4::from_rotation_z(arm_l_rot_z);
    append_box(&mut verts, &mut indices, upper_l * Mat4::from_translation(Vec3::new(0.0, -0.095, 0.0)), Vec3::new(0.094, 0.122, 0.094), armor_base, 0.0);
    let arm_l = upper_l
        * Mat4::from_translation(Vec3::new(0.0, -0.20, 0.0))
        * Mat4::from_rotation_x(elbow_l_bend);
    append_box(&mut verts, &mut indices, arm_l * Mat4::from_translation(Vec3::new(0.0, -0.085, 0.0)), Vec3::new(0.098, 0.102, 0.098), leather, 0.0);
    append_box(&mut verts, &mut indices, arm_l * Mat4::from_translation(Vec3::new(0.0, -0.025, 0.0)), Vec3::new(0.104, 0.025, 0.104), gold, 0.2);
    append_box(&mut verts, &mut indices, arm_l * Mat4::from_translation(Vec3::new(0.0, -0.19, 0.0)), Vec3::new(0.084, 0.070, 0.084), skin, 0.0);

    // Bloco / Tocha na mão esquerda apenas quando o slot selecionado é um Bloco!
    if glide < 0.4 && matches!(held_tool, HeldTool::Block) {
        let hc = [
            held_block.color[0] as f32 / 255.0,
            held_block.color[1] as f32 / 255.0,
            held_block.color[2] as f32 / 255.0,
        ];
        let held_m = arm_l * Mat4::from_translation(Vec3::new(0.0, -0.22, 0.12));
        if held_block.id == BLOCK_EMBER_TORCH {
            append_box(&mut verts, &mut indices, held_m, Vec3::new(0.036, 0.16, 0.036), leather, 0.0);
            append_box(&mut verts, &mut indices, held_m * Mat4::from_translation(Vec3::new(0.0, 0.12, 0.0)), Vec3::new(0.055, 0.035, 0.055), gold, 0.2);
            let flicker = 1.0 + 0.16 * (time_sec * 16.0).sin();
            append_box(
                &mut verts,
                &mut indices,
                held_m * Mat4::from_translation(Vec3::new(0.0, 0.20, 0.0)) * Mat4::from_scale(Vec3::splat(flicker)),
                Vec3::new(0.078, 0.095, 0.078),
                ember,
                1.0,
            );
        } else {
            append_box(
                &mut verts,
                &mut indices,
                held_m,
                Vec3::new(0.105, 0.105, 0.105),
                hc,
                if held_block.is_emissive { 1.0 } else { 0.0 },
            );
        }
    }

    // === BRAÇO DIREITO ARTICULADO (Animação 100% dedicada por classe/ferramenta: Espada / Arco / Cajado / Orbe / Picareta!) ===
    let (arm_r_x, arm_r_y, arm_r_z, elbow_r_bend) = if swimming {
        let stroke = player.walk_cycle.sin();
        (-2.15 - stroke * 0.65, 0.0, 0.45 + stroke.abs() * 0.35, -0.45)
    } else if glide > 0.15 {
        (-2.55 * glide, 0.0, 0.34 * glide, -0.35 * glide)
    } else if swing_active && is_pickaxe {
        // PICARETA: golpe vertical firme de mineração de cima para baixo!
        let chop = (swing_p * std::f32::consts::PI).sin();
        (-2.25 + chop * 2.65, 0.0, 0.08, -0.28)
    } else if swing_active && weapon_drawn {
        let snap = (swing_p * std::f32::consts::PI).sin();
        match hero_class {
            HeroClass::Warrior => match player.combo_step {
                0 => (-1.05 + snap * 1.48, -0.88 + snap * 2.00, 0.45, -0.32),
                1 => (-0.95 + snap * 1.38, 0.95 - snap * 2.08, -0.45, -0.32),
                _ => (-2.38 + snap * 3.18, 0.0, 0.0, -0.25),
            },
            HeroClass::Rogue => {
                // ARQUEIRO: mão direita puxa a corda até a bochecha e solta com recuo!
                (-1.28 - snap * 0.18, -0.35 * snap, 0.25, -1.25 * snap - 0.35)
            }
            HeroClass::Mage => {
                // MAGO: ergue o cajado apontando para frente (sem dar espadada!)
                (-1.32 - snap * 0.32, 0.08 * snap, -0.10, -0.24)
            }
            HeroClass::Summoner => {
                // SUMMONER: abre o braço direito em invocação arcana simétrica!
                (-1.25 * snap - 0.35, 0.0, 0.68 * snap, -0.35)
            }
        }
    } else if climbing {
        (-1.85 - stride * 1.15, 0.0, 0.0, -0.75)
    } else if is_pickaxe || (weapon_drawn && matches!(hero_class, HeroClass::Mage | HeroClass::Summoner)) {
        (-0.48 + breath * 1.5, 0.0, -0.05, -0.42)
    } else {
        (stride * 0.85 - 0.12 + breath * 2.0, 0.0, -0.06, -0.18 - 0.68 * run)
    };
    let upper_r = torso_m
        * Mat4::from_translation(Vec3::new(0.355, 0.14 + breath * 0.5, 0.0))
        * Mat4::from_rotation_y(arm_r_y)
        * Mat4::from_rotation_x(arm_r_x)
        * Mat4::from_rotation_z(arm_r_z);
    append_box(&mut verts, &mut indices, upper_r * Mat4::from_translation(Vec3::new(0.0, -0.095, 0.0)), Vec3::new(0.094, 0.122, 0.094), armor_base, 0.0);
    let arm_r = upper_r
        * Mat4::from_translation(Vec3::new(0.0, -0.20, 0.0))
        * Mat4::from_rotation_x(elbow_r_bend);
    append_box(&mut verts, &mut indices, arm_r * Mat4::from_translation(Vec3::new(0.0, -0.085, 0.0)), Vec3::new(0.098, 0.102, 0.098), leather, 0.0);
    append_box(&mut verts, &mut indices, arm_r * Mat4::from_translation(Vec3::new(0.0, -0.025, 0.0)), Vec3::new(0.104, 0.025, 0.104), gold, 0.2);
    append_box(&mut verts, &mut indices, arm_r * Mat4::from_translation(Vec3::new(0.0, -0.19, 0.0)), Vec3::new(0.084, 0.070, 0.084), skin, 0.0);

    // === PICARETA 3D OU POÇÃO NA MÃO DIREITA QUANDO EQUIPADAS NA HOTBAR! ===
    if is_pickaxe && glide < 0.35 {
        let pick_m = arm_r
            * Mat4::from_translation(Vec3::new(0.0, -0.22, 0.16))
            * Mat4::from_rotation_x(0.45);
        let (p_head, p_glow) = match weapon_tier {
            1 => ([0.88, 0.52, 0.26], 0.14), // Copper Pickaxe
            2 => ([0.86, 0.90, 0.96], 0.22), // Iron Pickaxe
            3 => ([0.30, 0.90, 1.00], 0.90), // Aether Pickaxe
            4 => ([1.00, 0.78, 0.26], 1.00), // Runic Gold Pickaxe
            _ => ([0.58, 0.60, 0.65], 0.0),  // Starter Stone Pickaxe
        };
        // Cabo de madeira + cabeça curvada da picareta em 3 segmentos!
        append_box(&mut verts, &mut indices, pick_m * Mat4::from_translation(Vec3::new(0.0, 0.0, 0.34)), Vec3::new(0.032, 0.032, 0.44), leather, 0.0);
        append_box(&mut verts, &mut indices, pick_m * Mat4::from_translation(Vec3::new(0.0, 0.0, 0.74)), Vec3::new(0.055, 0.12, 0.055), p_head, p_glow);
        append_box(&mut verts, &mut indices, pick_m * Mat4::from_translation(Vec3::new(0.0, 0.22, 0.68)) * Mat4::from_rotation_x(0.32), Vec3::new(0.042, 0.16, 0.048), p_head, p_glow);
        append_box(&mut verts, &mut indices, pick_m * Mat4::from_translation(Vec3::new(0.0, -0.22, 0.68)) * Mat4::from_rotation_x(-0.32), Vec3::new(0.042, 0.16, 0.048), p_head, p_glow);
    } else if matches!(held_tool, HeldTool::Potion) && glide < 0.35 {
        let pot_m = arm_r * Mat4::from_translation(Vec3::new(0.0, -0.22, 0.12));
        append_box(&mut verts, &mut indices, pot_m, Vec3::new(0.075, 0.085, 0.075), [0.94, 0.20, 0.28], 0.85);
        append_box(&mut verts, &mut indices, pot_m * Mat4::from_translation(Vec3::new(0.0, 0.10, 0.0)), Vec3::new(0.036, 0.045, 0.036), [0.85, 0.92, 0.98], 0.15);
    }

    // === ARMA HEROICA: NAS COSTAS QUANDO NÃO SELECIONADA, NA MÃO QUANDO SELECIONADA! ===
    let weapon = if !weapon_drawn {
        torso_m
            * Mat4::from_translation(Vec3::new(0.18, 0.36, -0.28))
            * Mat4::from_rotation_z(0.62)
            * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2)
    } else {
        arm_r
            * Mat4::from_translation(Vec3::new(0.0, -0.22, 0.16))
            * Mat4::from_rotation_x(0.55)
    };

    // Material da arma evolui visualmente conforme você equipa ou forja tiers/raridades!
    let (mut w_blade, mut w_glow, w_trim): ([f32; 3], f32, [f32; 3]) = match weapon_tier {
        1 => ([0.86, 0.52, 0.28], 0.14, gold),             // Copper / Uncommon
        2 => ([0.88, 0.92, 0.98], 0.22, [0.40, 0.78, 1.0]), // Iron / Rare
        3 => ([0.30, 0.90, 1.00], 0.92, [0.92, 0.98, 1.0]), // Aether / Epic
        4 => ([1.00, 0.78, 0.26], 1.00, [1.00, 0.42, 0.22]), // Runic Gold / Legendary
        _ => (steel, 0.0, gold),                           // Starter
    };
    if let Some(rc) = gear.weapon_rarity_rgb {
        w_blade = [
            w_blade[0] * 0.55 + rc[0] * 0.45,
            w_blade[1] * 0.55 + rc[1] * 0.45,
            w_blade[2] * 0.55 + rc[2] * 0.45,
        ];
        w_glow = w_glow.max(0.55);
    }

    match hero_class {
        HeroClass::Warrior => {
            // Espadão Micro-Voxel Cube World HD: pomo com gema, guarda alada, lâmina chanfrada com gume + espinha rúnica!
            let blade_hi = [
                (w_blade[0] * 1.12 + 0.06).min(1.0),
                (w_blade[1] * 1.12 + 0.06).min(1.0),
                (w_blade[2] * 1.12 + 0.06).min(1.0),
            ];
            append_box(&mut verts, &mut indices, weapon * Mat4::from_translation(Vec3::new(0.0, 0.0, -0.15)) * Mat4::from_rotation_z(std::f32::consts::FRAC_PI_4), Vec3::new(0.052, 0.052, 0.045), w_trim, 0.42);
            append_box(&mut verts, &mut indices, weapon * Mat4::from_translation(Vec3::new(0.0, 0.0, -0.19)), Vec3::new(0.028, 0.028, 0.024), accent, 0.90);
            append_box(&mut verts, &mut indices, weapon, Vec3::new(0.034, 0.034, 0.13), leather, 0.0);
            // Guarda alada esculpida em 3 peças
            append_box(&mut verts, &mut indices, weapon * Mat4::from_translation(Vec3::new(0.0, 0.0, 0.15)), Vec3::new(0.145, 0.046, 0.044), w_trim, 0.35);
            for side in [-1.0f32, 1.0f32] {
                append_box(&mut verts, &mut indices, weapon * Mat4::from_translation(Vec3::new(side * 0.175, 0.0, 0.20)) * Mat4::from_rotation_y(-side * 0.38), Vec3::new(0.065, 0.036, 0.036), w_trim, 0.42);
            }
            // Lâmina chanfrada com gume claro + sulco central rúnico + ponta afunilada em degraus!
            append_box(&mut verts, &mut indices, weapon * Mat4::from_translation(Vec3::new(0.0, 0.0, 0.64)), Vec3::new(0.092, 0.018, 0.46), blade_hi, w_glow);
            append_box(&mut verts, &mut indices, weapon * Mat4::from_translation(Vec3::new(0.0, 0.0, 0.62)), Vec3::new(0.054, 0.028, 0.44), w_blade, w_glow * 0.8);
            append_box(&mut verts, &mut indices, weapon * Mat4::from_translation(Vec3::new(0.0, 0.0, 1.15)), Vec3::new(0.064, 0.016, 0.075), blade_hi, w_glow);
            append_box(&mut verts, &mut indices, weapon * Mat4::from_translation(Vec3::new(0.0, 0.0, 1.26)), Vec3::new(0.034, 0.014, 0.065), blade_hi, w_glow.max(0.25));
            append_box(&mut verts, &mut indices, weapon * Mat4::from_translation(Vec3::new(0.0, 0.0, 0.40)), Vec3::new(0.032, 0.034, 0.11), cyan_rune, 1.0);
            append_box(&mut verts, &mut indices, weapon * Mat4::from_translation(Vec3::new(0.0, 0.0, 0.86)), Vec3::new(0.028, 0.034, 0.13), ember, 1.0);
        }
        HeroClass::Rogue => {
            // ARQUEIRO: Arco Recurvo laminado Cube World HD + Aljava com 3 flechas empenadas!
            let quiver = torso_m
                * Mat4::from_translation(Vec3::new(-0.14, 0.16, -0.22))
                * Mat4::from_rotation_z(-0.32);
            append_box(&mut verts, &mut indices, quiver, Vec3::new(0.072, 0.24, 0.072), leather, 0.0);
            append_box(&mut verts, &mut indices, quiver * Mat4::from_translation(Vec3::new(0.0, 0.22, 0.0)), Vec3::new(0.080, 0.026, 0.080), gold, 0.25);
            for (fx, fz, fc) in [(-0.026, 0.016, w_blade), (0.026, -0.014, [0.96, 0.94, 0.88]), (0.0, 0.024, accent)] {
                append_box(&mut verts, &mut indices, quiver * Mat4::from_translation(Vec3::new(fx, 0.29, fz)), Vec3::new(0.022, 0.075, 0.022), fc, 0.55);
            }

            let bow = if !weapon_drawn {
                torso_m
                    * Mat4::from_translation(Vec3::new(0.16, 0.22, -0.24))
                    * Mat4::from_rotation_z(0.55)
            } else {
                arm_l
                    * Mat4::from_translation(Vec3::new(0.04, -0.24, 0.12))
                    * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2)
            };
            let limb_col = if weapon_tier == 0 { leather } else { w_blade };
            append_box(&mut verts, &mut indices, bow, Vec3::new(0.034, 0.13, 0.046), w_trim, 0.35);
            for s in [-1.0f32, 1.0f32] {
                append_box(&mut verts, &mut indices, bow * Mat4::from_translation(Vec3::new(0.0, s * 0.20, -0.03)) * Mat4::from_rotation_x(-s * 0.26), Vec3::new(0.030, 0.14, 0.034), limb_col, w_glow * 0.65);
                append_box(&mut verts, &mut indices, bow * Mat4::from_translation(Vec3::new(0.0, s * 0.37, -0.10)) * Mat4::from_rotation_x(-s * 0.52), Vec3::new(0.024, 0.12, 0.028), w_trim, 0.35);
                append_box(&mut verts, &mut indices, bow * Mat4::from_translation(Vec3::new(0.0, s * 0.47, -0.14)), Vec3::new(0.026, 0.045, 0.026), accent, 0.95);
            }
            let pull_wave = if swing_active { (swing_p * std::f32::consts::PI).sin() } else { 0.0 };
            let pull_z = -0.14 - pull_wave * 0.18;
            append_box(&mut verts, &mut indices, bow * Mat4::from_translation(Vec3::new(0.0, 0.0, pull_z)), Vec3::new(0.008, 0.44, 0.008), [0.94, 0.98, 1.0], 0.55);
            if weapon_drawn {
                append_box(&mut verts, &mut indices, bow * Mat4::from_translation(Vec3::new(0.0, 0.0, 0.10 - pull_wave * 0.16)), Vec3::new(0.016, 0.016, 0.35), leather, 0.0);
                append_box(&mut verts, &mut indices, bow * Mat4::from_translation(Vec3::new(0.0, 0.0, -0.20 - pull_wave * 0.16)), Vec3::new(0.036, 0.028, 0.055), [0.96, 0.96, 0.92], 0.35);
                append_box(&mut verts, &mut indices, bow * Mat4::from_translation(Vec3::new(0.0, 0.0, 0.45 - pull_wave * 0.16)), Vec3::new(0.042, 0.024, 0.072), if weapon_tier >= 3 { w_blade } else { accent }, 1.0);
            }
        }
        HeroClass::Mage => {
            // Cajado Arcano Cube World HD: haste esculpida com anéis dourados, garra dupla e cristal diamante orbitado!
            let orb_col = if weapon_tier >= 3 { w_blade } else { accent };
            let cast_pulse = if swing_active && weapon_drawn { (swing_p * std::f32::consts::PI).sin() } else { 0.0 };
            let staff_m = if weapon_drawn {
                arm_r * Mat4::from_translation(Vec3::new(0.0, -0.22, 0.14)) * Mat4::from_rotation_x(0.25)
            } else {
                weapon
            };
            let shaft_col = if weapon_tier >= 2 { w_trim } else { leather };
            append_box(&mut verts, &mut indices, staff_m * Mat4::from_translation(Vec3::new(0.0, 0.0, 0.44)), Vec3::new(0.032, 0.032, 0.64), shaft_col, w_glow * 0.25);
            append_box(&mut verts, &mut indices, staff_m * Mat4::from_translation(Vec3::new(0.0, 0.0, 0.88)), Vec3::new(0.054, 0.054, 0.042), gold, 0.42);
            // Garra dupla dourada abraçando o cristal flutuante
            for side in [-1.0f32, 1.0f32] {
                append_box(&mut verts, &mut indices, staff_m * Mat4::from_translation(Vec3::new(side * 0.10, 0.0, 1.08)) * Mat4::from_rotation_y(-side * 0.28), Vec3::new(0.028, 0.036, 0.16), w_trim, 0.45);
                append_box(&mut verts, &mut indices, staff_m * Mat4::from_translation(Vec3::new(side * 0.13, 0.0, 1.24)) * Mat4::from_rotation_y(side * 0.35), Vec3::new(0.022, 0.028, 0.10), w_trim, 0.50);
            }
            let crystal_sz = 0.105 + weapon_tier as f32 * 0.010 + cast_pulse * 0.07;
            let crys_m = staff_m
                * Mat4::from_translation(Vec3::new(0.0, 0.0, 1.24))
                * Mat4::from_rotation_y(time_sec * 3.0)
                * Mat4::from_rotation_x(0.65);
            append_box(&mut verts, &mut indices, crys_m, Vec3::new(crystal_sz, crystal_sz * 1.35, crystal_sz), orb_col, 1.0);
            // 2 micro-fragmentos orbitando o cristal!
            for s in [-1.0f32, 1.0f32] {
                let oa = time_sec * 4.5 + if s > 0.0 { 0.0 } else { std::f32::consts::PI };
                let shard = staff_m * Mat4::from_translation(Vec3::new(oa.cos() * 0.20, oa.sin() * 0.20, 1.24));
                append_box(&mut verts, &mut indices, shard, Vec3::splat(0.032), [0.88, 0.98, 1.0], 1.0);
            }
            if cast_pulse > 0.1 {
                let ring_m = staff_m * Mat4::from_translation(Vec3::new(0.0, 0.0, 1.26)) * Mat4::from_rotation_z(time_sec * 9.0);
                append_box(&mut verts, &mut indices, ring_m, Vec3::new(0.28 * cast_pulse, 0.024, 0.024), [0.85, 0.98, 1.0], 1.0);
                append_box(&mut verts, &mut indices, ring_m, Vec3::new(0.024, 0.28 * cast_pulse, 0.024), orb_col, 1.0);
            }
        }
        HeroClass::Summoner => {
            // Cetro Astral Cube World HD com lua crescente dupla e núcleo do vazio girando!
            let orb_col = if weapon_tier >= 4 { w_blade } else { accent };
            let cast_pulse = if swing_active && weapon_drawn { (swing_p * std::f32::consts::PI).sin() } else { 0.0 };
            let scepter_m = if weapon_drawn {
                arm_r * Mat4::from_translation(Vec3::new(0.0, -0.22, 0.14)) * Mat4::from_rotation_x(0.22)
            } else {
                weapon
            };
            append_box(&mut verts, &mut indices, scepter_m * Mat4::from_translation(Vec3::new(0.0, 0.0, 0.42)), Vec3::new(0.034, 0.034, 0.56), if weapon_tier >= 1 { w_trim } else { armor_base }, w_glow * 0.35);
            append_box(&mut verts, &mut indices, scepter_m * Mat4::from_translation(Vec3::new(0.0, 0.0, 0.86)), Vec3::new(0.11, 0.036, 0.042), gold, 0.45);
            for side in [-1.0f32, 1.0f32] {
                append_box(&mut verts, &mut indices, scepter_m * Mat4::from_translation(Vec3::new(side * 0.13, 0.0, 0.98)) * Mat4::from_rotation_y(-side * 0.30), Vec3::new(0.028, 0.032, 0.14), gold, 0.50);
            }
            let core_m = scepter_m
                * Mat4::from_translation(Vec3::new(0.0, 0.0, 1.02))
                * Mat4::from_rotation_y(time_sec * 4.0)
                * Mat4::from_rotation_x(time_sec * 2.2);
            append_box(&mut verts, &mut indices, core_m, Vec3::splat(0.10 + weapon_tier as f32 * 0.010 + cast_pulse * 0.07), orb_col, 1.0);
            append_box(&mut verts, &mut indices, core_m, Vec3::new(0.18, 0.022, 0.18), gold, 0.72);
        }
    }

    // Slash Trail luminoso EXCLUSIVO do Guerreiro (nunca mais aparece no Arqueiro/Mago/Summoner/Picareta!)
    if swing_active && weapon_drawn && hero_class == HeroClass::Warrior && swing_p > 0.12 && swing_p < 0.88 {
        let trail_col = if player.combo_step == 2 { ember } else { accent };
        let hot_col = [1.0, 0.98, 0.90];
        let arc_w = if player.combo_step == 2 { 0.44 } else { 0.32 };
        let trail_m = weapon * Mat4::from_translation(Vec3::new(0.0, 0.0, 0.70));
        append_box(&mut verts, &mut indices, trail_m, Vec3::new(arc_w, 0.020, 0.56), trail_col, 1.0);
        append_box(
            &mut verts,
            &mut indices,
            trail_m * Mat4::from_rotation_y(0.28) * Mat4::from_translation(Vec3::new(-0.18, 0.0, -0.08)),
            Vec3::new(arc_w * 0.65, 0.014, 0.42),
            hot_col,
            1.0,
        );
    }

    // === ASAS 3D TIER 1..4 (Terraria Style!) dobradas nas costas no chão ou batendo largo no céu! ===
    let vis_wings = gear.wings_tier_override.unwrap_or(player.wings_tier);
    if vis_wings > 0 {
        let (w_main, w_tip, w_em) = match vis_wings {
            1 => ([0.24, 0.72, 0.36], [0.56, 0.94, 0.44], 0.20), // Leaf Meadow Wings
            2 => ([0.95, 0.96, 0.99], [0.98, 0.84, 0.38], 0.45), // Sky Feather Wings
            3 => ([0.28, 0.86, 1.00], [0.76, 0.48, 1.00], 0.92), // Aether Crystal Wings
            _ => ([1.00, 0.48, 0.16], [0.84, 0.24, 0.96], 1.00), // Phoenix Void Wings
        };
        let spread = 0.22 + glide * 0.78;
        let flap_freq = if glide > 0.2 && player.velocity.y > 0.5 { 13.5 } else { 5.2 };
        let flap_amp = if glide > 0.2 { 0.32 } else { 0.05 };
        let flap = (time_sec * flap_freq).sin() * flap_amp;
        let wings_root = torso_m * Mat4::from_translation(Vec3::new(0.0, 0.12, -0.22));
        let feathers = 3 + vis_wings.min(4) as usize;
        for side in [-1.0f32, 1.0f32] {
            let wing_arm = wings_root
                * Mat4::from_rotation_y(-side * (0.65 - spread * 0.48 + flap * 0.55))
                * Mat4::from_rotation_z(-side * (0.28 - spread * 0.18 + flap));
            for f in 0..feathers {
                let frac = f as f32 / (feathers as f32);
                let len = (0.36 + (1.0 - frac * 0.45) * (0.42 + vis_wings as f32 * 0.10)) * spread;
                let fm = wing_arm
                    * Mat4::from_translation(Vec3::new(
                        side * (0.14 + frac * 0.38 * spread + len * 0.35),
                        0.16 - frac * 0.24,
                        -0.04 - frac * 0.08,
                    ))
                    * Mat4::from_rotation_z(-side * (0.12 + frac * 0.22));
                let col = if f == 0 || f + 1 == feathers { w_tip } else { w_main };
                let em = if f + 1 == feathers { w_em } else { w_em * 0.55 };
                append_box(&mut verts, &mut indices, fm, Vec3::new(len * 0.52, 0.045, 0.10 - frac * 0.02), col, em);
            }
        }
    }

    // === GLIDER ESCULPIDO EM SEGMENTOS ENCURVADOS (quando Wings Tier == 0!) ===
    if glide > 0.03 && player.wings_tier == 0 {
        let wing_flutter = (time_sec * 8.0).sin() * 0.035;
        let glider_base = torso_m
            * Mat4::from_translation(Vec3::new(0.0, 0.80, 0.08))
            * Mat4::from_rotation_z(player.bank_angle * 0.45)
            * Mat4::from_scale(Vec3::new(glide, 1.0, 0.3 + 0.7 * glide));

        match hero_class {
            HeroClass::Warrior => {
                // Asas de Brasa e Aço em 2 segmentos + estabilizador traseiro!
                append_box(&mut verts, &mut indices, glider_base, Vec3::new(0.18, 0.05, 0.72), armor_base, 0.0);
                append_box(&mut verts, &mut indices, glider_base * Mat4::from_translation(Vec3::new(0.0, 0.04, 0.28)), Vec3::new(0.12, 0.045, 0.20), gold, 0.45);
                append_box(&mut verts, &mut indices, glider_base * Mat4::from_translation(Vec3::new(0.0, 0.06, -0.64)), Vec3::new(0.32, 0.028, 0.24), [0.76, 0.20, 0.20], 0.1);
                for side in [-1.0f32, 1.0f32] {
                    let inner = glider_base
                        * Mat4::from_translation(Vec3::new(side * 0.68, -0.01, -0.04))
                        * Mat4::from_rotation_y(-side * 0.18)
                        * Mat4::from_rotation_z(-side * (0.06 + wing_flutter));
                    append_box(&mut verts, &mut indices, inner, Vec3::new(0.62, 0.034, 0.46), [0.74, 0.18, 0.20], 0.08);
                    append_box(&mut verts, &mut indices, inner * Mat4::from_translation(Vec3::new(0.0, 0.015, 0.44)), Vec3::new(0.64, 0.044, 0.06), steel, 0.0);
                    let outer = inner
                        * Mat4::from_translation(Vec3::new(side * 0.78, -0.06, -0.14))
                        * Mat4::from_rotation_y(-side * 0.24)
                        * Mat4::from_rotation_z(-side * 0.12);
                    append_box(&mut verts, &mut indices, outer, Vec3::new(0.46, 0.028, 0.34), ember, 0.95);
                }
            }
            HeroClass::Rogue => {
                // Glider Folha Silvestre de Arqueiro (asas orgânicas em 2 segmentos + pontas esmeralda!)
                append_box(&mut verts, &mut indices, glider_base, Vec3::new(0.15, 0.045, 0.70), leather, 0.0);
                append_box(&mut verts, &mut indices, glider_base * Mat4::from_translation(Vec3::new(0.0, 0.04, -0.62)), Vec3::new(0.28, 0.025, 0.24), [0.22, 0.58, 0.34], 0.0);
                for side in [-1.0f32, 1.0f32] {
                    let inner = glider_base
                        * Mat4::from_translation(Vec3::new(side * 0.66, -0.01, -0.03))
                        * Mat4::from_rotation_y(-side * 0.14)
                        * Mat4::from_rotation_z(-side * (0.08 + wing_flutter));
                    append_box(&mut verts, &mut indices, inner, Vec3::new(0.60, 0.030, 0.48), [0.22, 0.62, 0.34], 0.0);
                    append_box(&mut verts, &mut indices, inner * Mat4::from_translation(Vec3::new(0.0, 0.014, 0.44)), Vec3::new(0.62, 0.038, 0.05), leather, 0.0);
                    let outer = inner
                        * Mat4::from_translation(Vec3::new(side * 0.74, -0.04, -0.12))
                        * Mat4::from_rotation_y(-side * 0.22)
                        * Mat4::from_rotation_z(-side * 0.10);
                    append_box(&mut verts, &mut indices, outer, Vec3::new(0.44, 0.026, 0.34), [0.34, 0.78, 0.42], 0.08);
                    append_box(&mut verts, &mut indices, outer * Mat4::from_translation(Vec3::new(side * 0.26, 0.02, 0.0)), Vec3::new(0.18, 0.03, 0.22), accent, 0.95);
                }
            }
            HeroClass::Mage => {
                // Glider Rúnico Celestial (asas largas azul-noite com moldura dourada e pontas cristal ciano!)
                append_box(&mut verts, &mut indices, glider_base, Vec3::new(0.18, 0.045, 0.74), gold, 0.38);
                append_box(&mut verts, &mut indices, glider_base * Mat4::from_translation(Vec3::new(0.0, 0.05, -0.66)), Vec3::new(0.34, 0.026, 0.22), cyan_rune, 0.95);
                for side in [-1.0f32, 1.0f32] {
                    let inner = glider_base
                        * Mat4::from_translation(Vec3::new(side * 0.68, -0.01, -0.04))
                        * Mat4::from_rotation_y(-side * 0.16)
                        * Mat4::from_rotation_z(-side * (0.06 + wing_flutter));
                    append_box(&mut verts, &mut indices, inner, Vec3::new(0.62, 0.030, 0.46), [0.16, 0.28, 0.62], 0.10);
                    append_box(&mut verts, &mut indices, inner * Mat4::from_translation(Vec3::new(0.0, 0.015, 0.44)), Vec3::new(0.64, 0.038, 0.05), gold, 0.38);
                    let outer = inner
                        * Mat4::from_translation(Vec3::new(side * 0.78, -0.04, -0.14))
                        * Mat4::from_rotation_y(-side * 0.22)
                        * Mat4::from_rotation_z(-side * 0.10);
                    append_box(&mut verts, &mut indices, outer, Vec3::new(0.46, 0.032, 0.32), cyan_rune, 1.0);
                }
            }
            HeroClass::Summoner => {
                // Asas Etéreas do Vazio (4 penas de cristal violeta/ouro flutuando com batida suave!)
                let flap = (time_sec * 6.0).sin() * 0.14;
                append_box(&mut verts, &mut indices, glider_base * Mat4::from_translation(Vec3::new(0.0, -0.18, -0.16)), Vec3::new(0.26, 0.26, 0.05), gold, 0.65);
                for side in [-1.0f32, 1.0f32] {
                    for f in 0..4 {
                        let frac = f as f32;
                        let feather = glider_base
                            * Mat4::from_translation(Vec3::new(side * (0.44 + frac * 0.36), -0.04 + frac * 0.05, -0.08 - frac * 0.11))
                            * Mat4::from_rotation_y(-side * (0.12 + frac * 0.09))
                            * Mat4::from_rotation_z(-side * (0.06 + flap));
                        let fcol = if f == 3 { [0.98, 0.84, 1.0] } else { accent };
                        append_box(&mut verts, &mut indices, feather, Vec3::new(0.20, 0.032, 0.50 - frac * 0.06), fcol, 0.95);
                    }
                }
            }
        }
        if hero_class != HeroClass::Summoner {
            append_box(&mut verts, &mut indices, glider_base * Mat4::from_translation(Vec3::new(-0.40, -0.15, 0.02)), Vec3::new(0.028, 0.15, 0.028), leather_dark, 0.0);
            append_box(&mut verts, &mut indices, glider_base * Mat4::from_translation(Vec3::new(0.40, -0.15, 0.02)), Vec3::new(0.028, 0.15, 0.028), leather_dark, 0.0);
        }
    }

    // === DESTAQUE 3D ELEGANTE NO BLOCO MIRADO (cantoneiras suaves pulsantes!) ===
    if let Some(bp) = aimed_block {
        let center = Vec3::new(bp.x as f32 + 0.5, bp.y as f32 + 0.5, bp.z as f32 + 0.5);
        let t = 0.018;
        let h = 0.514;
        let pulse = 0.82 + 0.18 * (time_sec * 5.0).sin();
        let hl_color = [1.0 * pulse, 0.90 * pulse, 0.56 * pulse];
        for &(sy, sz) in &[(-h, -h), (-h, h), (h, -h), (h, h)] {
            append_box(&mut verts, &mut indices, Mat4::from_translation(center + Vec3::new(0.0, sy, sz)), Vec3::new(h, t, t), hl_color, 1.0);
        }
        for &(sx, sz) in &[(-h, -h), (-h, h), (h, -h), (h, h)] {
            append_box(&mut verts, &mut indices, Mat4::from_translation(center + Vec3::new(sx, 0.0, sz)), Vec3::new(t, h, t), hl_color, 1.0);
        }
        for &(sx, sy) in &[(-h, -h), (-h, h), (h, -h), (h, h)] {
            append_box(&mut verts, &mut indices, Mat4::from_translation(center + Vec3::new(sx, sy, 0.0)), Vec3::new(t, t, h), hl_color, 1.0);
        }
    }

    (verts, indices)
}
