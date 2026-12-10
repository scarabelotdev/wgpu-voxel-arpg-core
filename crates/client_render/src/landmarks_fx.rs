//! Estruturas 3D Animadas dos Landmarks (Moinhos de Vento com pás girando, Santuários nas Ilhas Flutuantes e Fumaça de Fogueira!).

use crate::particles::ParticlePool;
use glam::{Mat4, Vec3};
use std::collections::HashSet;
use voxel_mesh::micro_voxel::append_box;
use voxel_mesh::vertex::EntityVertex;
use world_sim::world_gen::{nearby_animated_landmarks, AnimatedLandmarkKind, WorldConfig};

pub fn chest_key(pos: Vec3) -> (i32, i32, i32) {
    (pos.x.floor() as i32, pos.y.floor() as i32, pos.z.floor() as i32)
}

/// Adiciona pás giratórias de Moinho, Cristais Levitantes de Santuário e Baús de Tesouro 3D (fechados ou abertos!),
/// e emite fumaça/brasas das Fogueiras próximas!
pub fn update_and_append_landmarks_fx(
    verts: &mut Vec<EntityVertex>,
    indices: &mut Vec<u32>,
    particles: &mut ParticlePool,
    opened_chests: &HashSet<(i32, i32, i32)>,
    center: Vec3,
    cfg: &WorldConfig,
    time_sec: f32,
    emit_smoke: bool,
) {
    let landmarks = nearby_animated_landmarks(center, 150.0, cfg);
    let wood = [0.46, 0.30, 0.18];
    let sail_cream = [0.95, 0.90, 0.78];
    let sail_trim = [0.76, 0.62, 0.38];
    let gold = [0.96, 0.78, 0.34];
    let cyan = [0.32, 0.90, 1.0];

    for lm in landmarks {
        match lm.kind {
            AnimatedLandmarkKind::Windmill => {
                // Eixo central + 4 pás grandes de madeira e vela de linho girando suavemente ao vento!
                let angle = time_sec * 0.75 + lm.seed_phase;
                let hub = Mat4::from_translation(lm.pos) * Mat4::from_rotation_z(angle);
                append_box(verts, indices, hub, Vec3::splat(0.42), wood, 0.0);
                append_box(
                    verts,
                    indices,
                    hub * Mat4::from_translation(Vec3::new(0.0, 0.0, 0.35)),
                    Vec3::splat(0.24),
                    gold,
                    0.25,
                );

                for i in 0..4 {
                    let blade = hub * Mat4::from_rotation_z((i as f32) * std::f32::consts::FRAC_PI_2);
                    // Viga principal da pá (5.4m de comprimento!)
                    append_box(
                        verts,
                        indices,
                        blade * Mat4::from_translation(Vec3::new(0.0, 2.75, 0.18)),
                        Vec3::new(0.16, 2.75, 0.12),
                        wood,
                        0.0,
                    );
                    // Vela de tecido creme deslocada pro lado da viga com leve inclinação aerodinâmica
                    let sail_m = blade
                        * Mat4::from_translation(Vec3::new(0.58, 3.2, 0.22))
                        * Mat4::from_rotation_y(0.18);
                    append_box(verts, indices, sail_m, Vec3::new(0.46, 2.1, 0.05), sail_cream, 0.0);
                    // Travessas horizontais na vela
                    for &ry in &[1.6f32, 2.7, 3.8, 4.9] {
                        append_box(
                            verts,
                            indices,
                            blade * Mat4::from_translation(Vec3::new(0.52, ry, 0.20)),
                            Vec3::new(0.52, 0.08, 0.09),
                            sail_trim,
                            0.0,
                        );
                    }
                }
            }
            AnimatedLandmarkKind::SkySanctuary => {
                // Cristal Aether gigante levitando e girando + 2 anéis dourados orbitando sobre a ilha flutuante!
                let bob = (time_sec * 1.8 + lm.seed_phase).sin() * 0.38;
                let p = lm.pos + Vec3::new(0.0, bob, 0.0);
                let core = Mat4::from_translation(p)
                    * Mat4::from_rotation_y(time_sec * 1.1 + lm.seed_phase)
                    * Mat4::from_rotation_x(0.35)
                    * Mat4::from_rotation_z(0.35);
                append_box(verts, indices, core, Vec3::new(0.42, 0.72, 0.42), cyan, 1.0);
                let ring1 = Mat4::from_translation(p)
                    * Mat4::from_rotation_y(-time_sec * 1.5)
                    * Mat4::from_rotation_x(0.45);
                append_box(verts, indices, ring1, Vec3::new(0.95, 0.08, 0.95), gold, 0.55);
            }
            AnimatedLandmarkKind::Campfire => {
                if emit_smoke {
                    particles.spawn_campfire_smoke(lm.pos);
                }
            }
            AnimatedLandmarkKind::WaterfallBase => {
                if emit_smoke {
                    // Névoa branca espumante subindo na base da cachoeira!
                    particles.spawn_water_ripple(lm.pos);
                }
            }
            AnimatedLandmarkKind::WindObelisk => {
                // Farol de Vento Antigo: cristal girando no topo + anéis dourados subindo + feixe celeste alto!
                let top = lm.pos + Vec3::new(0.0, 10.5 + (time_sec * 2.2 + lm.seed_phase).sin() * 0.4, 0.0);
                let core = Mat4::from_translation(top)
                    * Mat4::from_rotation_y(time_sec * 1.8)
                    * Mat4::from_rotation_x(0.45)
                    * Mat4::from_rotation_z(0.45);
                append_box(verts, indices, core, Vec3::new(0.46, 0.85, 0.46), cyan, 1.0);
                // Feixe fino de luz celeste guiando quem voa de asas no horizonte!
                append_box(verts, indices, Mat4::from_translation(lm.pos + Vec3::new(0.0, 28.0, 0.0)), Vec3::new(0.11, 24.0, 0.11), cyan, 0.95);
                for k in 0..2 {
                    let phase = (time_sec * 0.65 + k as f32 * 0.5).fract();
                    let ry = lm.pos.y + 1.0 + phase * 12.0;
                    let r_sz = 1.15 - phase * 0.45;
                    let rm = Mat4::from_translation(Vec3::new(lm.pos.x, ry, lm.pos.z))
                        * Mat4::from_rotation_y(time_sec * 2.2 + k as f32 * 1.5);
                    append_box(verts, indices, rm, Vec3::new(r_sz, 0.07, r_sz), gold, 0.85);
                }
            }
            AnimatedLandmarkKind::VillageNpc => {
                let role = if lm.seed_phase >= 1.5 { 2u8 } else if lm.seed_phase >= 0.5 { 1u8 } else { 0u8 };
                // Patrulha viva suave ao redor da barraca/praça com pernas articuladas e direção natural!
                let walk_t = time_sec * 0.55 + lm.seed_phase * 2.1;
                let off_x = walk_t.sin() * 1.45;
                let off_z = (walk_t * 2.0).sin() * 0.55;
                let dx = walk_t.cos() * 1.45;
                let dz = (walk_t * 2.0).cos() * 1.10;
                let walk_yaw = dx.atan2(dz);
                let stride = (time_sec * 4.5 + lm.seed_phase).sin();
                let bob = stride.abs() * 0.05;
                let npc_pos = lm.pos + Vec3::new(off_x, bob, off_z);
                let sh_m = Mat4::from_translation(Vec3::new(npc_pos.x, lm.pos.y + 0.025, npc_pos.z));
                append_box(verts, indices, sh_m, Vec3::new(0.54, 0.014, 0.48), [0.025, 0.032, 0.052], 0.0);
                append_box(verts, indices, sh_m * Mat4::from_rotation_y(std::f32::consts::FRAC_PI_4), Vec3::new(0.48, 0.013, 0.54), [0.025, 0.032, 0.052], 0.0);
                let m = Mat4::from_translation(npc_pos)
                    * Mat4::from_rotation_y(walk_yaw)
                    * Mat4::from_scale(Vec3::splat(1.46));
                let (robe, apron) = match role {
                    0 => ([0.58, 0.28, 0.20], [0.24, 0.22, 0.26]), // Ferreiro
                    1 => ([0.42, 0.24, 0.64], [0.24, 0.78, 0.88]), // Alquimista
                    _ => ([0.18, 0.52, 0.34], [0.94, 0.78, 0.30]), // Guild Scout (Missões!)
                };
                // Pernas caminhando + tronco + avental/capa + cabeça + chapéu/barba + braços!
                for (side, ph) in [(-1.0f32, stride), (1.0f32, -stride)] {
                    let leg = m * Mat4::from_translation(Vec3::new(side * 0.11, 0.44, 0.0)) * Mat4::from_rotation_x(ph * 0.42);
                    append_box(verts, indices, leg * Mat4::from_translation(Vec3::new(0.0, -0.22, 0.0)), Vec3::new(0.085, 0.22, 0.095), [0.28, 0.22, 0.18], 0.0);
                }
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.06, 0.0)), Vec3::new(0.26, 0.34, 0.18), robe, 0.0);
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.96, 0.19)), Vec3::new(0.18, 0.30, 0.03), apron, if role == 0 { 0.0 } else { 0.38 });
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.60, 0.0)), Vec3::splat(0.20), [0.94, 0.78, 0.66], 0.0);
                if role == 0 {
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.46, 0.19)), Vec3::new(0.16, 0.10, 0.06), [0.34, 0.22, 0.14], 0.0);
                } else if role == 1 {
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.82, 0.0)), Vec3::new(0.32, 0.04, 0.32), robe, 0.0);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 2.00, 0.0)), Vec3::new(0.16, 0.16, 0.16), robe, 0.0);
                } else {
                    // Chapéu de Explorador com pena dourada!
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.82, 0.0)), Vec3::new(0.28, 0.08, 0.28), robe, 0.0);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.22, 1.98, -0.04)) * Mat4::from_rotation_z(-0.3), Vec3::new(0.04, 0.18, 0.05), gold, 0.5);
                }
                for (side, ph) in [(-1.0f32, -stride), (1.0f32, stride)] {
                    let arm = m * Mat4::from_translation(Vec3::new(side * 0.32, 1.24, 0.0)) * Mat4::from_rotation_x(ph * 0.38);
                    append_box(verts, indices, arm * Mat4::from_translation(Vec3::new(0.0, -0.20, 0.0)), Vec3::new(0.08, 0.24, 0.08), robe, 0.0);
                }
                // Marcador flutuante sobre o NPC (Ouro = Ferreiro, Esmeralda = Alquimista, "!" Dourado = Guild Scout!)
                let icon_col = match role {
                    0 => gold,
                    1 => [0.34, 0.96, 0.56],
                    _ => [1.0, 0.88, 0.22],
                };
                let iy = 2.38 + (time_sec * 3.0 + lm.seed_phase).sin() * 0.10;
                if role == 2 {
                    append_box(verts, indices, Mat4::from_translation(npc_pos + Vec3::new(0.0, iy + 0.18, 0.0)), Vec3::new(0.06, 0.20, 0.06), icon_col, 1.0);
                    append_box(verts, indices, Mat4::from_translation(npc_pos + Vec3::new(0.0, iy - 0.10, 0.0)), Vec3::splat(0.06), icon_col, 1.0);
                } else {
                    append_box(
                        verts,
                        indices,
                        Mat4::from_translation(npc_pos + Vec3::new(0.0, iy, 0.0)) * Mat4::from_rotation_y(time_sec * 2.0),
                        Vec3::splat(0.11),
                        icon_col,
                        1.0,
                    );
                }
            }
            AnimatedLandmarkKind::TreasureChest => {
                let opened = opened_chests.contains(&chest_key(lm.pos));
                let m = Mat4::from_translation(lm.pos + Vec3::new(0.0, 0.34, 0.0));
                // Base do baú (madeira nobre + cintas douradas)
                append_box(verts, indices, m, Vec3::new(0.46, 0.30, 0.34), wood, 0.0);
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(-0.34, 0.0, 0.0)), Vec3::new(0.06, 0.32, 0.36), gold, 0.35);
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.34, 0.0, 0.0)), Vec3::new(0.06, 0.32, 0.36), gold, 0.35);
                // Tampa (abre pra trás se já foi saqueado!)
                let lid_m = if opened {
                    m * Mat4::from_translation(Vec3::new(0.0, 0.30, -0.32))
                        * Mat4::from_rotation_x(-1.35)
                        * Mat4::from_translation(Vec3::new(0.0, 0.12, 0.32))
                } else {
                    m * Mat4::from_translation(Vec3::new(0.0, 0.36, 0.0))
                };
                append_box(verts, indices, lid_m, Vec3::new(0.47, 0.14, 0.35), [0.54, 0.34, 0.20], 0.0);
                // Fechadura dourada brilhante (pisca convidativamente se estiver fechado!)
                let lock_glow = if opened { 0.15 } else { 0.75 + 0.25 * (time_sec * 4.0).sin() };
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.22, 0.36)), Vec3::new(0.11, 0.14, 0.05), gold, lock_glow);
                if !opened {
                    // Pontinho mágico flutuando em cima do baú fechado pra chamar atenção no horizonte!
                    let spark_y = 0.85 + (time_sec * 3.0 + lm.seed_phase).sin() * 0.16;
                    append_box(
                        verts,
                        indices,
                        Mat4::from_translation(lm.pos + Vec3::new(0.0, spark_y, 0.0)) * Mat4::from_rotation_y(time_sec * 2.5),
                        Vec3::splat(0.10),
                        gold,
                        1.0,
                    );
                }
            }
        }
    }
}
