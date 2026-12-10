use super::*;
use glam::{Mat4, Vec3};
use voxel_mesh::micro_voxel::append_box;
use voxel_mesh::vertex::EntityVertex;

pub fn append_boss_showcase_mesh(
    verts: &mut Vec<EntityVertex>,
    indices: &mut Vec<u32>,
    kind: BossKind,
    base_pos: Vec3,
    yaw: f32,
    time_sec: f32,
) {
    let (body_col, core_col, crown_col) = match kind {
        BossKind::ObsidianGuardian => ([0.16, 0.13, 0.24], [0.78, 0.34, 1.0], [0.98, 0.78, 0.30]),
        BossKind::SporeSovereign => ([0.88, 0.84, 0.78], [0.28, 0.94, 0.86], [0.82, 0.22, 0.56]),
        BossKind::FrostTitan => ([0.58, 0.78, 0.92], [0.68, 0.94, 1.0], [0.88, 0.96, 1.0]),
        BossKind::SandPharaoh => ([0.84, 0.68, 0.38], [0.28, 0.84, 0.96], [0.98, 0.80, 0.24]),
        BossKind::MagmaWyrm => ([0.24, 0.16, 0.18], [1.0, 0.54, 0.14], [1.0, 0.44, 0.12]),
        BossKind::BogLich => ([0.18, 0.28, 0.24], [0.28, 0.86, 0.64], [0.34, 0.96, 0.62]),
    };
    let em: f32 = if kind == BossKind::FrostTitan { 0.16 } else { 0.0 };
    let scale = if kind == BossKind::MagmaWyrm { 0.68 } else { 0.78 };
    let hover_y = if kind == BossKind::MagmaWyrm {
        0.55 + (time_sec * 2.6).sin() * 0.18
    } else {
        0.04
    };
    let m = Mat4::from_translation(base_pos + Vec3::new(0.0, hover_y, 0.0))
        * Mat4::from_rotation_y(yaw)
        * Mat4::from_scale(Vec3::splat(scale));

    if kind == BossKind::MagmaWyrm {
        let flap = (time_sec * 3.2).sin() * 0.40;
        append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 2.35, 0.0)), Vec3::new(1.05, 0.82, 1.55), body_col, em);
        append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 2.28, 1.22)), Vec3::new(0.68, 0.54, 0.42), core_col, 1.0);
        for k in 0..4 {
            let kz = -1.1 + k as f32 * 0.72;
            append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 3.28, kz)), Vec3::new(0.14, 0.34, 0.22), core_col, 0.95);
        }
        let neck = m * Mat4::from_translation(Vec3::new(0.0, 3.05, 1.48)) * Mat4::from_rotation_x(-0.36);
        append_box(verts, indices, neck * Mat4::from_translation(Vec3::new(0.0, 0.55, 0.0)), Vec3::new(0.46, 0.72, 0.48), body_col, em);
        let dhead = neck * Mat4::from_translation(Vec3::new(0.0, 1.25, 0.35)) * Mat4::from_rotation_x(0.32);
        append_box(verts, indices, dhead, Vec3::new(0.56, 0.46, 0.84), body_col, em);
        append_box(verts, indices, dhead * Mat4::from_translation(Vec3::new(0.0, -0.24, 0.48)), Vec3::new(0.42, 0.16, 0.62), core_col, 0.95);
        for side in [-1.0f32, 1.0f32] {
            append_box(verts, indices, dhead * Mat4::from_translation(Vec3::new(side * 0.44, 0.14, 0.34)), Vec3::new(0.12, 0.10, 0.14), core_col, 1.0);
            let dhorn = dhead * Mat4::from_translation(Vec3::new(side * 0.42, 0.54, -0.44)) * Mat4::from_rotation_x(-0.55) * Mat4::from_rotation_z(-side * 0.25);
            append_box(verts, indices, dhorn, Vec3::new(0.14, 0.62, 0.14), crown_col, 0.75);
        }
        let wag = (time_sec * 3.0).sin() * 0.24;
        let t1 = m * Mat4::from_translation(Vec3::new(0.0, 2.20, -1.65)) * Mat4::from_rotation_y(wag);
        append_box(verts, indices, t1 * Mat4::from_translation(Vec3::new(0.0, -0.10, -0.65)), Vec3::new(0.52, 0.44, 0.85), body_col, em);
        let t2 = t1 * Mat4::from_translation(Vec3::new(0.0, -0.18, -1.45)) * Mat4::from_rotation_y(wag * 0.9);
        append_box(verts, indices, t2 * Mat4::from_translation(Vec3::new(0.0, -0.08, -0.58)), Vec3::new(0.36, 0.32, 0.76), body_col, em);
        append_box(verts, indices, t2 * Mat4::from_translation(Vec3::new(0.0, -0.05, -1.42)), Vec3::new(0.46, 0.16, 0.48), core_col, 1.0);
        for side in [-1.0f32, 1.0f32] {
            append_box(verts, indices, m * Mat4::from_translation(Vec3::new(side * 0.82, 1.05, -0.25)), Vec3::new(0.34, 0.95, 0.38), body_col, em);
            let wing_root = m
                * Mat4::from_translation(Vec3::new(side * 1.02, 2.72, 0.15))
                * Mat4::from_rotation_z(side * (0.28 + flap))
                * Mat4::from_rotation_y(-side * 0.16);
            append_box(verts, indices, wing_root * Mat4::from_translation(Vec3::new(side * 1.15, 0.18, -0.10)), Vec3::new(1.25, 0.14, 0.92), body_col, em);
            append_box(verts, indices, wing_root * Mat4::from_translation(Vec3::new(side * 1.15, 0.12, -0.22)), Vec3::new(1.12, 0.08, 0.72), core_col, 0.72);
            let wing_tip = wing_root * Mat4::from_translation(Vec3::new(side * 2.28, 0.22, -0.10)) * Mat4::from_rotation_z(side * (flap * 0.55 - 0.18));
            append_box(verts, indices, wing_tip * Mat4::from_translation(Vec3::new(side * 0.95, 0.0, -0.18)), Vec3::new(1.08, 0.10, 0.78), body_col, em);
            append_box(verts, indices, wing_tip * Mat4::from_translation(Vec3::new(side * 1.02, 0.0, -0.26)), Vec3::new(0.92, 0.06, 0.56), crown_col, 0.85);
        }
    } else {
        append_box(verts, indices, m * Mat4::from_translation(Vec3::new(-0.62, 0.85, 0.0)), Vec3::new(0.42, 0.85, 0.44), body_col, em);
        append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.62, 0.85, 0.0)), Vec3::new(0.42, 0.85, 0.44), body_col, em);
        append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 2.55, 0.0)), Vec3::new(1.18, 1.05, 0.78), body_col, em);
        append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 2.60, 0.80)), Vec3::splat(0.42), core_col, 1.0);
        append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 3.95, 0.08)), Vec3::new(0.56, 0.48, 0.52), body_col, em);
        if kind == BossKind::SporeSovereign {
            append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 4.55, 0.05)), Vec3::new(1.65, 0.34, 1.65), crown_col, 0.35);
            append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 4.98, 0.05)), Vec3::new(1.15, 0.28, 1.15), crown_col, 0.35);
            append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 4.25, 0.05)), Vec3::new(1.45, 0.10, 1.45), core_col, 0.85);
        } else if kind == BossKind::FrostTitan {
            append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 4.55, 0.08)), Vec3::new(0.70, 0.22, 0.62), crown_col, 0.55);
            append_box(verts, indices, m * Mat4::from_translation(Vec3::new(-0.55, 4.95, 0.08)), Vec3::new(0.18, 0.48, 0.18), core_col, 0.85);
            append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.55, 4.95, 0.08)), Vec3::new(0.18, 0.48, 0.18), core_col, 0.85);
        } else {
            append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 4.52, 0.08)), Vec3::new(0.64, 0.18, 0.58), crown_col, 0.6);
        }
        append_box(verts, indices, m * Mat4::from_translation(Vec3::new(-0.22, 4.02, 0.60)), Vec3::new(0.12, 0.08, 0.05), core_col, 1.0);
        append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.22, 4.02, 0.60)), Vec3::new(0.12, 0.08, 0.05), core_col, 1.0);
        let arm_lift = (time_sec * 2.2).sin() * 0.22;
        for side in [-1.0f32, 1.0f32] {
            let arm = m * Mat4::from_translation(Vec3::new(side * 1.56, 3.05, 0.0)) * Mat4::from_rotation_x(side * arm_lift);
            append_box(verts, indices, arm * Mat4::from_translation(Vec3::new(0.0, -0.95, 0.0)), Vec3::new(0.40, 1.05, 0.42), body_col, em);
            append_box(verts, indices, arm * Mat4::from_translation(Vec3::new(0.0, 0.12, 0.0)), Vec3::new(0.52, 0.24, 0.54), crown_col, 0.45);
        }
        if matches!(kind, BossKind::BogLich | BossKind::ObsidianGuardian) {
            let flap = (time_sec * 3.8).sin() * 0.35;
            for side in [-1.0f32, 1.0f32] {
                let wm = m * Mat4::from_translation(Vec3::new(side * 1.05, 2.95, -0.78)) * Mat4::from_rotation_y(-side * (0.45 + flap * 0.5)) * Mat4::from_rotation_z(side * (0.28 + flap * 0.4));
                append_box(verts, indices, wm * Mat4::from_translation(Vec3::new(side * 1.25, 0.35, 0.0)), Vec3::new(1.32, 0.62, 0.12), core_col, 0.92);
                append_box(verts, indices, wm * Mat4::from_translation(Vec3::new(side * 2.15, 0.62, 0.0)), Vec3::new(0.92, 0.42, 0.10), crown_col, 0.85);
            }
        }
    }
}


impl CombatSystem {
    pub fn append_to_mesh(&self, verts: &mut Vec<EntityVertex>, indices: &mut Vec<u32>, time_sec: f32) {
        // 1) Inimigos micro-voxel detalhados
        for e in &self.enemies {
            if !e.active {
                continue;
            }
            let flash = e.hit_flash > 0.0;
            let telegraph = e.windup_timer > 0.0 && ((time_sec * 18.0).sin() > 0.0);
            let main_col = if flash {
                [1.0, 1.0, 1.0]
            } else if telegraph {
                [1.0, 0.32, 0.26]
            } else if e.slow_timer > 0.0 {
                [0.44, 0.86, 1.0]
            } else {
                e.color
            };
            let em: f32 = if flash || telegraph { 0.85 } else { 0.0 };
            let stride = e.anim_phase.sin();
            let recoil = if flash { -0.26 } else { 0.0 };
            let dark_col = [main_col[0] * 0.68, main_col[1] * 0.68, main_col[2] * 0.68];
            let hi_col = [(main_col[0] * 1.18).min(1.0), (main_col[1] * 1.18).min(1.0), (main_col[2] * 1.18).min(1.0)];

            let enemy_v_start = verts.len();
            match e.kind {
                EnemyKind::Slime => {
                    let bounce = stride.abs();
                    let sy = 0.78 + bounce * 0.34;
                    let sxz = 1.14 - bounce * 0.16;
                    let m = Mat4::from_translation(e.pos + Vec3::new(0.0, 0.36 * sy + bounce * 0.24, 0.0))
                        * Mat4::from_rotation_y(e.yaw)
                        * Mat4::from_rotation_x(recoil)
                        * Mat4::from_scale(Vec3::new(sxz, sy, sxz));
                    // Corpo gelatinoso escalonado em 3 camadas + núcleo brilhante + olhos expressivos com brilho branco!
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, -0.08, 0.0)), Vec3::new(0.50, 0.26, 0.50), dark_col, em.max(0.10));
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.10, 0.0)), Vec3::new(0.42, 0.24, 0.42), main_col, em.max(0.16));
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.26, 0.0)), Vec3::new(0.28, 0.10, 0.28), hi_col, em.max(0.22));
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.06, 0.0)) * Mat4::from_rotation_y(time_sec * 2.2), Vec3::splat(0.18), hi_col, 0.75);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(-0.16, 0.10, 0.43)), Vec3::new(0.065, 0.085, 0.03), [0.06, 0.06, 0.10], 0.0);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.16, 0.10, 0.43)), Vec3::new(0.065, 0.085, 0.03), [0.06, 0.06, 0.10], 0.0);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(-0.14, 0.13, 0.45)), Vec3::splat(0.024), [1.0, 1.0, 1.0], 0.9);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.18, 0.13, 0.45)), Vec3::splat(0.024), [1.0, 1.0, 1.0], 0.9);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(-0.26, 0.02, 0.42)), Vec3::new(0.055, 0.03, 0.02), [0.98, 0.56, 0.64], 0.1);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.26, 0.02, 0.42)), Vec3::new(0.055, 0.03, 0.02), [0.98, 0.56, 0.64], 0.1);
                }
                EnemyKind::Goblin => {
                    let bob = stride.abs() * 0.08;
                    let m = Mat4::from_translation(e.pos + Vec3::new(0.0, bob, 0.0))
                        * Mat4::from_rotation_y(e.yaw)
                        * Mat4::from_rotation_x(recoil);
                    let leather = [0.44, 0.28, 0.17];
                    let belt = [0.24, 0.15, 0.10];
                    let iron = [0.62, 0.66, 0.72];
                    // Pernas articuladas com botinhas de couro!
                    for (side, phase) in [(-1.0f32, stride), (1.0f32, -stride)] {
                        let leg = m * Mat4::from_translation(Vec3::new(side * 0.13, 0.36, 0.0)) * Mat4::from_rotation_x(phase * 0.65);
                        append_box(verts, indices, leg * Mat4::from_translation(Vec3::new(0.0, -0.14, 0.0)), Vec3::new(0.075, 0.16, 0.08), main_col, em);
                        append_box(verts, indices, leg * Mat4::from_translation(Vec3::new(0.0, -0.29, 0.03)), Vec3::new(0.085, 0.07, 0.11), belt, 0.0);
                    }
                    // Torso com túnica rasgada, cinto com fivela dourada e ombreira de ferro!
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.64, 0.0)), Vec3::new(0.23, 0.28, 0.17), leather, em);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.46, 0.0)), Vec3::new(0.25, 0.06, 0.19), belt, 0.0);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.46, 0.19)), Vec3::new(0.06, 0.055, 0.03), [0.95, 0.78, 0.32], 0.2);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(-0.27, 0.84, 0.0)), Vec3::new(0.11, 0.09, 0.14), iron, 0.0);
                    // Cabeça expressiva com nariz pontudo, sobrancelha brava, orelhas longas e capacete de couro!
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.08, 0.03)), Vec3::new(0.22, 0.21, 0.21), main_col, em);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.06, 0.26)), Vec3::new(0.055, 0.05, 0.08), dark_col, em);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.24, 0.0)), Vec3::new(0.24, 0.08, 0.24), belt, 0.0);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(-0.30, 1.10, -0.02)) * Mat4::from_rotation_z(0.25), Vec3::new(0.15, 0.055, 0.05), main_col, em);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.30, 1.10, -0.02)) * Mat4::from_rotation_z(-0.25), Vec3::new(0.15, 0.055, 0.05), main_col, em);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(-0.09, 1.10, 0.24)), Vec3::new(0.05, 0.04, 0.02), [1.0, 0.86, 0.22], 0.95);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.09, 1.10, 0.24)), Vec3::new(0.05, 0.04, 0.02), [1.0, 0.86, 0.22], 0.95);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.15, 0.24)), Vec3::new(0.18, 0.028, 0.025), dark_col, 0.0);
                    // Braço esquerdo com escudo de madeira + Braço direito erguendo maça de espinhos!
                    let l_arm = m * Mat4::from_translation(Vec3::new(-0.30, 0.80, 0.0)) * Mat4::from_rotation_x(-stride * 0.45);
                    append_box(verts, indices, l_arm * Mat4::from_translation(Vec3::new(0.0, -0.18, 0.06)), Vec3::new(0.07, 0.20, 0.07), main_col, em);
                    append_box(verts, indices, l_arm * Mat4::from_translation(Vec3::new(-0.07, -0.22, 0.16)), Vec3::new(0.05, 0.22, 0.20), leather, 0.0);
                    append_box(verts, indices, l_arm * Mat4::from_translation(Vec3::new(-0.10, -0.22, 0.16)), Vec3::new(0.03, 0.08, 0.08), iron, 0.0);
                    let swing = if e.windup_timer > 0.0 { -1.35 } else { stride * 0.45 };
                    let r_arm = m * Mat4::from_translation(Vec3::new(0.30, 0.82, 0.04)) * Mat4::from_rotation_x(swing);
                    append_box(verts, indices, r_arm * Mat4::from_translation(Vec3::new(0.0, -0.16, 0.08)), Vec3::new(0.07, 0.20, 0.07), main_col, em);
                    append_box(verts, indices, r_arm * Mat4::from_translation(Vec3::new(0.0, -0.10, 0.34)), Vec3::new(0.05, 0.05, 0.34), leather, 0.0);
                    append_box(verts, indices, r_arm * Mat4::from_translation(Vec3::new(0.0, -0.10, 0.64)), Vec3::splat(0.12), iron, 0.1);
                }
                EnemyKind::Skeleton => {
                    let bob = stride.abs() * 0.06;
                    let m = Mat4::from_translation(e.pos + Vec3::new(0.0, bob, 0.0))
                        * Mat4::from_rotation_y(e.yaw)
                        * Mat4::from_rotation_x(recoil);
                    let armor = [0.34, 0.36, 0.44];
                    let cape = [0.36, 0.16, 0.24];
                    // Pernas ósseas articuladas com grevas de ferro!
                    for (side, phase) in [(-1.0f32, stride), (1.0f32, -stride)] {
                        let leg = m * Mat4::from_translation(Vec3::new(side * 0.13, 0.68, 0.0)) * Mat4::from_rotation_x(phase * 0.55);
                        append_box(verts, indices, leg * Mat4::from_translation(Vec3::new(0.0, -0.28, 0.0)), Vec3::new(0.065, 0.30, 0.065), main_col, em);
                        append_box(verts, indices, leg * Mat4::from_translation(Vec3::new(0.0, -0.52, 0.02)), Vec3::new(0.085, 0.14, 0.095), armor, 0.0);
                    }
                    // Costelas esculpidas + peitoral + capa rasgada + ombreiras!
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.72, 0.0)), Vec3::new(0.20, 0.08, 0.12), main_col, em);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.05, 0.0)), Vec3::new(0.06, 0.28, 0.06), main_col, em);
                    for rib in 0..3 {
                        append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.90 + rib as f32 * 0.13, 0.03)), Vec3::new(0.24, 0.045, 0.14), main_col, em);
                    }
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.96, -0.18)) * Mat4::from_rotation_x(0.12 + stride.abs() * 0.08), Vec3::new(0.26, 0.42, 0.04), cape, 0.0);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(-0.30, 1.24, 0.0)), Vec3::new(0.12, 0.10, 0.15), armor, 0.0);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.30, 1.24, 0.0)), Vec3::new(0.12, 0.10, 0.15), armor, 0.0);
                    // Crânio + mandíbula + elmo com chifres + olhos violeta!
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.56, 0.0)), Vec3::new(0.21, 0.20, 0.20), main_col, em);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.38, 0.06)), Vec3::new(0.14, 0.06, 0.14), dark_col, em);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.72, -0.02)), Vec3::new(0.24, 0.09, 0.24), armor, 0.0);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(-0.08, 1.58, 0.21)), Vec3::splat(0.048), [0.84, 0.36, 1.0], 1.0);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.08, 1.58, 0.21)), Vec3::splat(0.048), [0.84, 0.36, 1.0], 1.0);
                    // Escudo redondo + Espada longa articulada!
                    let l_arm = m * Mat4::from_translation(Vec3::new(-0.32, 1.18, 0.0)) * Mat4::from_rotation_x(-stride * 0.4);
                    append_box(verts, indices, l_arm * Mat4::from_translation(Vec3::new(0.0, -0.22, 0.08)), Vec3::new(0.055, 0.24, 0.055), main_col, em);
                    append_box(verts, indices, l_arm * Mat4::from_translation(Vec3::new(-0.08, -0.26, 0.18)), Vec3::new(0.05, 0.28, 0.26), armor, 0.0);
                    let swing = if e.windup_timer > 0.0 { -1.35 } else { 0.25 + stride * 0.4 };
                    let r_arm = m * Mat4::from_translation(Vec3::new(0.32, 1.18, 0.04)) * Mat4::from_rotation_x(swing);
                    append_box(verts, indices, r_arm * Mat4::from_translation(Vec3::new(0.0, -0.20, 0.08)), Vec3::new(0.055, 0.24, 0.055), main_col, em);
                    append_box(verts, indices, r_arm * Mat4::from_translation(Vec3::new(0.0, -0.22, 0.18)), Vec3::new(0.14, 0.04, 0.05), [0.92, 0.76, 0.32], 0.2);
                    append_box(verts, indices, r_arm * Mat4::from_translation(Vec3::new(0.0, -0.22, 0.56)), Vec3::new(0.045, 0.035, 0.42), [0.76, 0.80, 0.88], 0.1);
                }
                EnemyKind::Golem => {
                    let stomp = stride.abs() * 0.07;
                    let m = Mat4::from_translation(e.pos + Vec3::new(0.0, stomp, 0.0))
                        * Mat4::from_rotation_y(e.yaw)
                        * Mat4::from_rotation_x(recoil * 0.6);
                    let moss = [0.28, 0.62, 0.32];
                    let rune = [0.34, 0.90, 1.0];
                    // Pernas colossais articuladas
                    for (side, phase) in [(-1.0f32, stride), (1.0f32, -stride)] {
                        let leg = m * Mat4::from_translation(Vec3::new(side * 0.36, 0.90, 0.0)) * Mat4::from_rotation_x(phase * 0.35);
                        append_box(verts, indices, leg * Mat4::from_translation(Vec3::new(0.0, -0.42, 0.0)), Vec3::new(0.24, 0.46, 0.26), main_col, em);
                        append_box(verts, indices, leg * Mat4::from_translation(Vec3::new(0.0, -0.80, 0.06)), Vec3::new(0.27, 0.12, 0.32), dark_col, em);
                    }
                    // Torso chanfrado com musgo e veios rúnicos brilhantes!
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.50, 0.0)), Vec3::new(0.64, 0.58, 0.42), main_col, em);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 2.04, 0.0)), Vec3::new(0.68, 0.10, 0.44), moss, 0.0);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.54, 0.44)), Vec3::splat(0.19), rune, 1.0);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.54, 0.41)), Vec3::new(0.46, 0.05, 0.04), rune, 0.85);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 2.26, 0.08)), Vec3::new(0.32, 0.26, 0.28), main_col, em);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(-0.11, 2.30, 0.36)), Vec3::new(0.06, 0.04, 0.03), rune, 1.0);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.11, 2.30, 0.36)), Vec3::new(0.06, 0.04, 0.03), rune, 1.0);
                    // Braços massivos com ombreiras de pedra + punhos pesados
                    let arm_ang = if e.windup_timer > 0.0 { -2.2 } else { stride * 0.35 };
                    for side in [-1.0f32, 1.0f32] {
                        let arm = m
                            * Mat4::from_translation(Vec3::new(side * 0.88, 1.72, 0.0))
                            * Mat4::from_rotation_x(if e.windup_timer > 0.0 { arm_ang } else { side * arm_ang });
                        append_box(verts, indices, arm * Mat4::from_translation(Vec3::new(0.0, 0.08, 0.0)), Vec3::new(0.28, 0.22, 0.28), moss, 0.0);
                        append_box(verts, indices, arm * Mat4::from_translation(Vec3::new(0.0, -0.44, 0.0)), Vec3::new(0.20, 0.42, 0.22), main_col, em);
                        append_box(verts, indices, arm * Mat4::from_translation(Vec3::new(0.0, -0.92, 0.04)), Vec3::new(0.26, 0.24, 0.28), dark_col, em);
                    }
                }
                EnemyKind::GoblinArcher => {
                    let bob = stride.abs() * 0.07;
                    let m = Mat4::from_translation(e.pos + Vec3::new(0.0, bob, 0.0))
                        * Mat4::from_rotation_y(e.yaw)
                        * Mat4::from_rotation_x(recoil);
                    let cloak = [0.16, 0.40, 0.24];
                    let wood = [0.56, 0.36, 0.18];
                    // Pernas articuladas + capa + aljava de flechas nas costas!
                    for (side, phase) in [(-1.0f32, stride), (1.0f32, -stride)] {
                        let leg = m * Mat4::from_translation(Vec3::new(side * 0.12, 0.38, 0.0)) * Mat4::from_rotation_x(phase * 0.6);
                        append_box(verts, indices, leg * Mat4::from_translation(Vec3::new(0.0, -0.18, 0.0)), Vec3::new(0.07, 0.19, 0.075), [0.22, 0.18, 0.14], 0.0);
                    }
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.68, 0.0)), Vec3::new(0.23, 0.30, 0.17), cloak, em);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.10, 0.78, -0.22)) * Mat4::from_rotation_z(0.25), Vec3::new(0.07, 0.24, 0.07), wood, 0.0);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.16, 1.00, -0.22)), Vec3::new(0.08, 0.06, 0.05), [0.96, 0.92, 0.80], 0.0);
                    // Cabeça com capuz de caçador e olhos dourados
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.12, 0.02)), Vec3::splat(0.20), main_col, em);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.26, -0.03)), Vec3::new(0.25, 0.11, 0.25), cloak, 0.0);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(-0.08, 1.13, 0.22)), Vec3::splat(0.042), [1.0, 0.86, 0.28], 1.0);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.08, 1.13, 0.22)), Vec3::splat(0.042), [1.0, 0.86, 0.28], 1.0);
                    // Braços segurando arco recurvo esculpido + flecha carregada!
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(-0.28, 0.86, 0.20)), Vec3::new(0.065, 0.07, 0.20), main_col, em);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.26, 0.84, 0.14)), Vec3::new(0.065, 0.07, 0.16), main_col, em);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(-0.30, 0.88, 0.38)), Vec3::new(0.045, 0.34, 0.055), wood, 0.12);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(-0.30, 1.20, 0.30)) * Mat4::from_rotation_x(-0.45), Vec3::new(0.04, 0.16, 0.045), wood, 0.12);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(-0.30, 0.56, 0.30)) * Mat4::from_rotation_x(0.45), Vec3::new(0.04, 0.16, 0.045), wood, 0.12);
                    if e.windup_timer > 0.0 {
                        append_box(verts, indices, m * Mat4::from_translation(Vec3::new(-0.30, 0.88, 0.56)), Vec3::new(0.035, 0.035, 0.42), [1.0, 0.84, 0.30], 1.0);
                    }
                }
                EnemyKind::SkeletonMage => {
                    // NECROMAGE VIVO (Hytale Dark Arcanist): levitação suave, capuz profundo, braços articulados conjurando, runas orbitando e anel telegrafado!
                    let hover = 0.14 + (time_sec * 3.0 + e.pos.x).sin() * 0.10;
                    let sway = (time_sec * 2.0 + e.pos.z).sin() * 0.06;
                    let cast_t = if e.windup_timer > 0.0 { 1.0 } else { 0.0 };
                    let m = Mat4::from_translation(e.pos + Vec3::new(0.0, hover, 0.0))
                        * Mat4::from_rotation_y(e.yaw)
                        * Mat4::from_rotation_z(sway)
                        * Mat4::from_rotation_x(recoil - cast_t * 0.14);
                    let robe = [0.22, 0.12, 0.38];
                    let robe_dark = [0.12, 0.07, 0.22];
                    let trim = [0.96, 0.78, 0.30];
                    let orb_col = if e.windup_timer > 0.0 { [1.0, 0.26, 0.24] } else { main_col };
                    // Manto flutuante em camadas com franjas balançando
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.38, 0.0)), Vec3::new(0.32, 0.34, 0.24), robe, em);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.08, 0.0)), Vec3::new(0.34, 0.06, 0.26), trim, 0.35);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.96, 0.0)), Vec3::new(0.26, 0.34, 0.20), robe, em);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.96, 0.21)), Vec3::new(0.08, 0.30, 0.025), trim, 0.45);
                    // Ombreiras góticas + 2 runas violeta orbitando!
                    for side in [-1.0f32, 1.0f32] {
                        append_box(verts, indices, m * Mat4::from_translation(Vec3::new(side * 0.34, 1.24, 0.0)) * Mat4::from_rotation_z(side * 0.24), Vec3::new(0.13, 0.08, 0.16), robe_dark, 0.0);
                        append_box(verts, indices, m * Mat4::from_translation(Vec3::new(side * 0.42, 1.34, 0.0)), Vec3::new(0.04, 0.09, 0.05), orb_col, 0.95);
                    }
                    // Capuz profundo envolvendo rosto sombrio + olhos brilhantes + chapéu pontudo!
                    let head = m * Mat4::from_translation(Vec3::new(0.0, 1.54, 0.0)) * Mat4::from_rotation_x((time_sec * 1.8).sin() * 0.06);
                    append_box(verts, indices, head, Vec3::splat(0.21), robe_dark, 0.0);
                    append_box(verts, indices, head * Mat4::from_translation(Vec3::new(0.0, -0.02, 0.04)), Vec3::new(0.17, 0.17, 0.18), [0.92, 0.90, 0.84], em);
                    append_box(verts, indices, head * Mat4::from_translation(Vec3::new(-0.075, 0.02, 0.225)), Vec3::new(0.045, 0.032, 0.015), orb_col, 1.0);
                    append_box(verts, indices, head * Mat4::from_translation(Vec3::new(0.075, 0.02, 0.225)), Vec3::new(0.045, 0.032, 0.015), orb_col, 1.0);
                    append_box(verts, indices, head * Mat4::from_translation(Vec3::new(0.0, 0.22, 0.0)), Vec3::new(0.42, 0.055, 0.42), robe, 0.0);
                    append_box(verts, indices, head * Mat4::from_translation(Vec3::new(0.0, 0.27, 0.0)), Vec3::new(0.24, 0.04, 0.24), trim, 0.45);
                    append_box(verts, indices, head * Mat4::from_translation(Vec3::new(0.0, 0.42, -0.04)) * Mat4::from_rotation_x(-0.24), Vec3::new(0.20, 0.18, 0.20), robe, 0.0);
                    append_box(verts, indices, head * Mat4::from_translation(Vec3::new(0.0, 0.62, -0.12)) * Mat4::from_rotation_x(-0.46), Vec3::new(0.10, 0.14, 0.10), orb_col, 0.92);
                    // Braço esquerdo conjurando + Braço direito erguendo o cajado no telegrafo!
                    let l_arm = m * Mat4::from_translation(Vec3::new(-0.34, 1.12, 0.06)) * Mat4::from_rotation_x(-0.55 - cast_t * 0.95);
                    append_box(verts, indices, l_arm * Mat4::from_translation(Vec3::new(0.0, -0.18, 0.08)), Vec3::new(0.09, 0.22, 0.09), robe, 0.0);
                    let r_arm = m * Mat4::from_translation(Vec3::new(0.36, 1.14, 0.06)) * Mat4::from_rotation_x(-0.45 - cast_t * 1.15);
                    append_box(verts, indices, r_arm * Mat4::from_translation(Vec3::new(0.0, -0.18, 0.08)), Vec3::new(0.09, 0.22, 0.09), robe, 0.0);
                    let staff_m = r_arm * Mat4::from_translation(Vec3::new(0.04, -0.18, 0.26));
                    append_box(verts, indices, staff_m, Vec3::new(0.045, 0.96, 0.045), [0.38, 0.24, 0.16], 0.0);
                    let orb_sz = if e.windup_timer > 0.0 { 0.22 + (time_sec * 16.0).sin().abs() * 0.08 } else { 0.15 };
                    append_box(verts, indices, staff_m * Mat4::from_translation(Vec3::new(0.0, 1.04, 0.0)) * Mat4::from_rotation_y(time_sec * 4.5), Vec3::splat(orb_sz), orb_col, 1.0);
                }
                EnemyKind::MummyScorpion => {
                    let m = Mat4::from_translation(e.pos) * Mat4::from_rotation_y(e.yaw) * Mat4::from_rotation_x(recoil);
                    let gold = [0.96, 0.78, 0.26];
                    let chitin = [0.46, 0.28, 0.16];
                    // 4 patas articuladas de escorpião + torso faraônico enfaixado!
                    for (sz, side, ph) in [(-0.20, -1.0, stride), (0.20, -1.0, -stride), (-0.20, 1.0, -stride), (0.20, 1.0, stride)] {
                        let leg = m * Mat4::from_translation(Vec3::new(side * 0.36, 0.42, sz)) * Mat4::from_rotation_z(side * (0.45 + ph * 0.2));
                        append_box(verts, indices, leg * Mat4::from_translation(Vec3::new(side * 0.16, -0.18, 0.0)), Vec3::new(0.08, 0.26, 0.08), chitin, 0.0);
                    }
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.88, 0.0)), Vec3::new(0.34, 0.50, 0.26), main_col, em);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.18, 0.02)), Vec3::new(0.38, 0.10, 0.30), gold, 0.35);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.56, 0.02)), Vec3::splat(0.23), main_col, em);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.80, -0.02)), Vec3::new(0.30, 0.12, 0.28), gold, 0.45);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(-0.09, 1.58, 0.25)), Vec3::splat(0.045), [0.32, 0.98, 0.54], 1.0);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.09, 1.58, 0.25)), Vec3::splat(0.045), [0.32, 0.98, 0.54], 1.0);
                    // Pinças frontais + Cauda segmentada em 3 gomos com ferrão venenoso!
                    for side in [-1.0f32, 1.0f32] {
                        let cl = m * Mat4::from_translation(Vec3::new(side * 0.42, 0.96, 0.26)) * Mat4::from_rotation_y(side * 0.3);
                        append_box(verts, indices, cl, Vec3::new(0.11, 0.10, 0.28), chitin, 0.0);
                        append_box(verts, indices, cl * Mat4::from_translation(Vec3::new(0.0, 0.0, 0.26)), Vec3::new(0.16, 0.09, 0.14), gold, 0.25);
                    }
                    let tail_sw = if e.windup_timer > 0.0 { 0.45 } else { (time_sec * 3.0).sin() * 0.12 };
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.05, -0.44)) * Mat4::from_rotation_x(0.45), Vec3::new(0.11, 0.28, 0.11), chitin, 0.0);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.55, -0.52)) * Mat4::from_rotation_x(-0.2 + tail_sw), Vec3::new(0.10, 0.28, 0.10), chitin, 0.0);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.92, -0.26 + tail_sw * 0.4)), Vec3::splat(0.13), [0.34, 0.98, 0.46], 1.0);
                }
                EnemyKind::BogWraith => {
                    let hover = 0.55 + (time_sec * 3.2 + e.pos.x).sin() * 0.22;
                    let m = Mat4::from_translation(e.pos + Vec3::new(0.0, hover, 0.0))
                        * Mat4::from_rotation_y(e.yaw)
                        * Mat4::from_rotation_x(recoil);
                    let shroud = [0.12, 0.26, 0.22];
                    // Tiras espectrais flutuantes + capuz + foice luminosa!
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.72, 0.0)), Vec3::new(0.30, 0.54, 0.22), shroud, em.max(0.20));
                    for k in -1..=1 {
                        let sway = (time_sec * 4.0 + k as f32).sin() * 0.14;
                        append_box(verts, indices, m * Mat4::from_translation(Vec3::new(k as f32 * 0.16, 0.08, sway * 0.4)), Vec3::new(0.08, 0.26, 0.07), shroud, 0.25);
                    }
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.40, 0.0)), Vec3::splat(0.24), shroud, 0.2);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.38, 0.18)), Vec3::new(0.16, 0.16, 0.08), main_col, 1.0);
                    let sc_ang = if e.windup_timer > 0.0 { -1.2 } else { (time_sec * 2.5).sin() * 0.25 };
                    let scythe = m * Mat4::from_translation(Vec3::new(0.44, 0.88, 0.18)) * Mat4::from_rotation_x(sc_ang);
                    append_box(verts, indices, scythe, Vec3::new(0.045, 0.88, 0.045), [0.34, 0.26, 0.20], 0.0);
                    append_box(verts, indices, scythe * Mat4::from_translation(Vec3::new(-0.24, 0.82, 0.14)), Vec3::new(0.30, 0.07, 0.06), main_col, 0.95);
                }
                EnemyKind::MagmaElemental => {
                    let hover = 0.45 + (time_sec * 4.0 + e.pos.z).sin() * 0.18;
                    let m = Mat4::from_translation(e.pos + Vec3::new(0.0, hover, 0.0))
                        * Mat4::from_rotation_y(e.yaw)
                        * Mat4::from_rotation_x(recoil);
                    let basalt = [0.22, 0.16, 0.19];
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.95, 0.0)), Vec3::new(0.46, 0.50, 0.40), basalt, em);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.95, 0.0)) * Mat4::from_rotation_y(time_sec * 2.5), Vec3::splat(0.34), main_col, 1.0);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.62, 0.04)), Vec3::new(0.28, 0.24, 0.26), basalt, em);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(-0.10, 1.66, 0.30)), Vec3::new(0.06, 0.04, 0.02), [1.0, 0.88, 0.30], 1.0);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.10, 1.66, 0.30)), Vec3::new(0.06, 0.04, 0.02), [1.0, 0.88, 0.30], 1.0);
                    // Punhos de lava articulados + 3 fragmentos orbitando!
                    for side in [-1.0f32, 1.0f32] {
                        let fy = 0.95 + (time_sec * 4.0 + side).sin() * 0.16;
                        append_box(verts, indices, m * Mat4::from_translation(Vec3::new(side * 0.72, fy, 0.18)), Vec3::splat(0.19), basalt, em);
                        append_box(verts, indices, m * Mat4::from_translation(Vec3::new(side * 0.72, fy, 0.36)), Vec3::splat(0.10), main_col, 1.0);
                    }
                    for k in 0..3 {
                        let a = time_sec * 2.8 + k as f32 * 2.09;
                        append_box(verts, indices, m * Mat4::from_translation(Vec3::new(a.cos() * 0.86, 1.15, a.sin() * 0.86)), Vec3::splat(0.14), main_col, 0.9);
                    }
                }
                EnemyKind::FrostYeti => {
                    let stomp = stride.abs() * 0.08;
                    let m = Mat4::from_translation(e.pos + Vec3::new(0.0, stomp, 0.0))
                        * Mat4::from_rotation_y(e.yaw)
                        * Mat4::from_rotation_x(recoil * 0.7);
                    let ice = [0.40, 0.88, 1.0];
                    // Pernas peludas articuladas + torso largo + braços com garras de gelo + chifres glaciais!
                    for (side, phase) in [(-1.0f32, stride), (1.0f32, -stride)] {
                        let leg = m * Mat4::from_translation(Vec3::new(side * 0.34, 0.92, 0.0)) * Mat4::from_rotation_x(phase * 0.4);
                        append_box(verts, indices, leg * Mat4::from_translation(Vec3::new(0.0, -0.44, 0.0)), Vec3::new(0.24, 0.48, 0.26), main_col, em);
                    }
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.56, 0.0)), Vec3::new(0.68, 0.62, 0.46), main_col, em);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.48, 0.44)), Vec3::new(0.46, 0.40, 0.08), hi_col, em);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 2.26, 0.10)), Vec3::new(0.36, 0.30, 0.32), main_col, em);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(-0.12, 2.30, 0.42)), Vec3::splat(0.055), ice, 1.0);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.12, 2.30, 0.42)), Vec3::splat(0.055), ice, 1.0);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(-0.38, 2.52, 0.08)) * Mat4::from_rotation_z(0.35), Vec3::new(0.10, 0.28, 0.10), ice, 0.85);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.38, 2.52, 0.08)) * Mat4::from_rotation_z(-0.35), Vec3::new(0.10, 0.28, 0.10), ice, 0.85);
                    let arm_ang = if e.windup_timer > 0.0 { -2.0 } else { stride * 0.42 };
                    for side in [-1.0f32, 1.0f32] {
                        let arm = m
                            * Mat4::from_translation(Vec3::new(side * 0.86, 1.82, 0.0))
                            * Mat4::from_rotation_x(if e.windup_timer > 0.0 { arm_ang } else { side * arm_ang });
                        append_box(verts, indices, arm * Mat4::from_translation(Vec3::new(0.0, -0.46, 0.0)), Vec3::new(0.22, 0.52, 0.24), main_col, em);
                        append_box(verts, indices, arm * Mat4::from_translation(Vec3::new(0.0, -0.96, 0.08)), Vec3::new(0.20, 0.16, 0.20), ice, 0.65);
                    }
                }
                EnemyKind::CorruptedSamurai => {
                    let bob = stride.abs() * 0.06;
                    let m = Mat4::from_translation(e.pos + Vec3::new(0.0, bob, 0.0))
                        * Mat4::from_rotation_y(e.yaw)
                        * Mat4::from_rotation_x(recoil);
                    let dark_lacq = [0.16, 0.14, 0.22];
                    let gold = [0.98, 0.80, 0.30];
                    // Pernas blindadas + saia hakama + armadura O-Yoroi + ombreiras Sode + Elmo Kabuto com crescente!
                    for (side, phase) in [(-1.0f32, stride), (1.0f32, -stride)] {
                        let leg = m * Mat4::from_translation(Vec3::new(side * 0.15, 0.62, 0.0)) * Mat4::from_rotation_x(phase * 0.55);
                        append_box(verts, indices, leg * Mat4::from_translation(Vec3::new(0.0, -0.28, 0.0)), Vec3::new(0.11, 0.30, 0.12), dark_lacq, 0.0);
                        append_box(verts, indices, leg * Mat4::from_translation(Vec3::new(0.0, -0.44, 0.02)), Vec3::new(0.12, 0.14, 0.14), main_col, em);
                    }
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.98, 0.0)), Vec3::new(0.30, 0.38, 0.22), main_col, em);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.66, 0.0)), Vec3::new(0.34, 0.12, 0.25), dark_lacq, 0.0);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(-0.36, 1.24, 0.0)) * Mat4::from_rotation_z(0.2), Vec3::new(0.10, 0.20, 0.22), main_col, em);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.36, 1.24, 0.0)) * Mat4::from_rotation_z(-0.2), Vec3::new(0.10, 0.20, 0.22), main_col, em);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.56, 0.0)), Vec3::splat(0.22), dark_lacq, em);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.72, -0.02)), Vec3::new(0.28, 0.10, 0.28), main_col, em);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.88, 0.16)), Vec3::new(0.36, 0.12, 0.05), gold, 0.75);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(-0.08, 1.56, 0.23)), Vec3::new(0.055, 0.03, 0.02), [1.0, 0.26, 0.34], 1.0);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.08, 1.56, 0.23)), Vec3::new(0.055, 0.03, 0.02), [1.0, 0.26, 0.34], 1.0);
                    // Katana rubi luminosa em postura de corte!
                    let swing = if e.windup_timer > 0.0 { -1.45 } else { 0.25 + stride * 0.35 };
                    let kat = m * Mat4::from_translation(Vec3::new(0.38, 1.08, 0.20)) * Mat4::from_rotation_x(swing);
                    append_box(verts, indices, kat * Mat4::from_translation(Vec3::new(0.0, -0.04, 0.12)), Vec3::new(0.11, 0.11, 0.04), gold, 0.4);
                    append_box(verts, indices, kat * Mat4::from_translation(Vec3::new(0.0, -0.04, 0.62)), Vec3::new(0.035, 0.045, 0.66), [0.98, 0.36, 0.48], 0.92);
                }
                EnemyKind::CrystalSentinel => {
                    let hover = 0.55 + (time_sec * 2.6 + e.pos.x).sin() * 0.20;
                    let m = Mat4::from_translation(e.pos + Vec3::new(0.0, hover, 0.0)) * Mat4::from_rotation_y(time_sec * 1.4);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.95, 0.0)), Vec3::new(0.36, 0.74, 0.36), main_col, 0.92);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.95, 0.38)), Vec3::splat(0.13), [1.0, 0.96, 0.84], 1.0);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.95, 0.0)) * Mat4::from_rotation_x(0.78), Vec3::new(0.86, 0.07, 0.86), [0.98, 0.82, 0.34], 0.80);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.95, 0.0)) * Mat4::from_rotation_z(0.78) * Mat4::from_rotation_y(-time_sec * 2.4), Vec3::new(0.70, 0.06, 0.70), [0.46, 0.94, 1.0], 0.80);
                }
            }
            // Escala Cube World (1.46x em torno do chão e.pos) para todos os 12 modelos 3D HD de inimigos!
            for v in &mut verts[enemy_v_start..] {
                v.pos[0] = e.pos.x + (v.pos[0] - e.pos.x) * 1.46;
                v.pos[1] = e.pos.y + (v.pos[1] - e.pos.y) * 1.46;
                v.pos[2] = e.pos.z + (v.pos[2] - e.pos.z) * 1.46;
            }

            // 1c) Arcos 3D Luminosos de Golpe (SlashArcs — espadas, cleaves, whirlwind, finishers!)
            // (desenhado fora do loop de inimigos logo abaixo)

            // Anel Vermelho Telegrafado 3D no chão durante windup de ataque (avisa hora exata de Parry/Dash!)
            if e.windup_timer > 0.0 {
                let rad = if e.is_elite { e.kind.hit_radius() + 1.8 } else { e.kind.hit_radius() + 1.1 };
                let pulse = 0.8 + 0.2 * (time_sec * 18.0).sin();
                let segs = 10;
                for k in 0..segs {
                    let ang = (k as f32) * (std::f32::consts::TAU / segs as f32) + time_sec * 2.5;
                    let rp = e.pos + Vec3::new(ang.cos() * rad, 0.12, ang.sin() * rad);
                    append_box(verts, indices, Mat4::from_translation(rp) * Mat4::from_rotation_y(-ang), Vec3::new(0.10, 0.04, 0.42), [1.0 * pulse, 0.18, 0.22], 1.0);
                }
            }
            // Estrelinhas douradas girando sobre a cabeça quando atordoado por Perfect Parry!
            if e.stun_timer > 0.0 {
                let sy = e.kind.height() + 0.35;
                for k in 0..3 {
                    let ang = time_sec * 6.5 + (k as f32) * (std::f32::consts::TAU / 3.0);
                    let sp = e.pos + Vec3::new(ang.cos() * 0.45, sy, ang.sin() * 0.45);
                    append_box(verts, indices, Mat4::from_translation(sp) * Mat4::from_rotation_y(time_sec * 5.0), Vec3::splat(0.08), [1.0, 0.88, 0.28], 1.0);
                }
            }

            // Coroa Dourada + Aura flutuante em todo Mini-Boss / Elite!
            if e.is_elite {
                let cy = e.kind.height() + 0.42 + (time_sec * 3.5).sin() * 0.10;
                let cm = Mat4::from_translation(e.pos + Vec3::new(0.0, cy, 0.0)) * Mat4::from_rotation_y(time_sec * 2.5);
                append_box(verts, indices, cm, Vec3::new(0.30, 0.10, 0.30), [1.0, 0.82, 0.26], 1.0);
                append_box(verts, indices, cm * Mat4::from_translation(Vec3::new(0.0, 0.14, 0.0)), Vec3::splat(0.12), [1.0, 0.34, 0.38], 1.0);
            }
        }

        // 1b) World Bosses (Obsidian Guardian, Spore Sovereign & Frost Titan — modelos 4.6m micro-voxel + Anel Telegrafado!)
        if self.boss.active {
            let b = &self.boss;
            let flash = b.hit_flash > 0.0;
            let (body_col, core_col, crown_col, ring_col) = match b.kind {
                BossKind::ObsidianGuardian => (
                    if flash { [1.0, 1.0, 1.0] } else { [0.16, 0.13, 0.24] },
                    if b.phase2 { [1.0, 0.22, 0.28] } else { [0.78, 0.34, 1.0] },
                    [0.98, 0.78, 0.30],
                    [1.0, 0.24, 0.22],
                ),
                BossKind::SporeSovereign => (
                    if flash { [1.0, 1.0, 1.0] } else { [0.88, 0.84, 0.78] },
                    if b.phase2 { [1.0, 0.24, 0.68] } else { [0.28, 0.94, 0.86] },
                    [0.82, 0.22, 0.56],
                    [0.94, 0.30, 0.78],
                ),
                BossKind::FrostTitan => (
                    if flash { [1.0, 1.0, 1.0] } else { [0.58, 0.78, 0.92] },
                    if b.phase2 { [0.24, 0.96, 1.0] } else { [0.68, 0.94, 1.0] },
                    [0.88, 0.96, 1.0],
                    [0.34, 0.88, 1.0],
                ),
                BossKind::SandPharaoh => (
                    if flash { [1.0, 1.0, 1.0] } else { [0.84, 0.68, 0.38] },
                    if b.phase2 { [1.0, 0.78, 0.18] } else { [0.28, 0.84, 0.96] },
                    [0.98, 0.80, 0.24],
                    [1.0, 0.78, 0.26],
                ),
                BossKind::MagmaWyrm => (
                    if flash { [1.0, 1.0, 1.0] } else { [0.24, 0.16, 0.18] },
                    if b.phase2 { [1.0, 0.28, 0.10] } else { [1.0, 0.54, 0.14] },
                    [1.0, 0.44, 0.12],
                    [1.0, 0.34, 0.12],
                ),
                BossKind::BogLich => (
                    if flash { [1.0, 1.0, 1.0] } else { [0.18, 0.28, 0.24] },
                    if b.phase2 { [0.34, 1.0, 0.62] } else { [0.28, 0.86, 0.64] },
                    [0.34, 0.96, 0.62],
                    [0.28, 0.94, 0.58],
                ),
            };
            let em: f32 = if flash { 0.9 } else if b.kind == BossKind::FrostTitan { 0.16 } else { 0.0 };
            let bob_y = if b.is_flying { (time_sec * 3.4).sin() * 0.65 } else { 0.0 };
            let boss_scale = 2.05; // Bosses Colossais (~10 voxels de altura!) imponentes mesmo frente ao herói 1.50x!
            let m = Mat4::from_translation(b.pos + Vec3::new(0.0, bob_y, 0.0))
                * Mat4::from_rotation_y(b.yaw)
                * Mat4::from_scale(Vec3::splat(boss_scale));

            if b.kind == BossKind::MagmaWyrm {
                // === DRAGÃO ALADO COLOSSAL (~9m envergadura!) com pescoço, mandíbula flamejante, cauda articulada e asas batendo! ===
                let flap = (time_sec * if b.is_flying { 5.4 } else { 2.4 }).sin() * if b.is_flying { 0.65 } else { 0.22 };
                // Torso dracônico + núcleo de magma pulsante no peito
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 2.35, 0.0)), Vec3::new(1.05, 0.82, 1.55), body_col, em);
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 2.28, 1.22)), Vec3::new(0.68, 0.54, 0.42), core_col, 1.0);
                // Crista dorsal flamejante
                for k in 0..4 {
                    let kz = -1.1 + k as f32 * 0.72;
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 3.28, kz)), Vec3::new(0.14, 0.34, 0.22), core_col, 0.95);
                }
                // Pescoço erguido + Cabeça de Dragão + Chifres + Mandíbula luminosa
                let neck = m * Mat4::from_translation(Vec3::new(0.0, 3.05, 1.48)) * Mat4::from_rotation_x(-0.36);
                append_box(verts, indices, neck * Mat4::from_translation(Vec3::new(0.0, 0.55, 0.0)), Vec3::new(0.46, 0.72, 0.48), body_col, em);
                let dhead = neck * Mat4::from_translation(Vec3::new(0.0, 1.25, 0.35)) * Mat4::from_rotation_x(0.32);
                append_box(verts, indices, dhead, Vec3::new(0.56, 0.46, 0.84), body_col, em);
                append_box(verts, indices, dhead * Mat4::from_translation(Vec3::new(0.0, -0.24, 0.48)), Vec3::new(0.42, 0.16, 0.62), core_col, 0.95);
                for side in [-1.0f32, 1.0f32] {
                    append_box(verts, indices, dhead * Mat4::from_translation(Vec3::new(side * 0.44, 0.14, 0.34)), Vec3::new(0.12, 0.10, 0.14), core_col, 1.0);
                    let dhorn = dhead * Mat4::from_translation(Vec3::new(side * 0.42, 0.54, -0.44)) * Mat4::from_rotation_x(-0.55) * Mat4::from_rotation_z(-side * 0.25);
                    append_box(verts, indices, dhorn, Vec3::new(0.14, 0.62, 0.14), crown_col, 0.75);
                }
                // Cauda dracônica longa em 3 segmentos ondulantes!
                let wag = (time_sec * 3.8).sin() * 0.26;
                let t1 = m * Mat4::from_translation(Vec3::new(0.0, 2.20, -1.65)) * Mat4::from_rotation_y(wag);
                append_box(verts, indices, t1 * Mat4::from_translation(Vec3::new(0.0, -0.10, -0.65)), Vec3::new(0.52, 0.44, 0.85), body_col, em);
                let t2 = t1 * Mat4::from_translation(Vec3::new(0.0, -0.18, -1.45)) * Mat4::from_rotation_y(wag * 0.9);
                append_box(verts, indices, t2 * Mat4::from_translation(Vec3::new(0.0, -0.08, -0.58)), Vec3::new(0.36, 0.32, 0.76), body_col, em);
                append_box(verts, indices, t2 * Mat4::from_translation(Vec3::new(0.0, -0.05, -1.42)), Vec3::new(0.46, 0.16, 0.48), core_col, 1.0);
                // Garras traseiras
                for side in [-1.0f32, 1.0f32] {
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(side * 0.82, 1.05, -0.25)), Vec3::new(0.34, 0.95, 0.38), body_col, em);
                }
                // ASAS DE DRAGÃO COLOSSAIS (envergadura total ~9m!)
                for side in [-1.0f32, 1.0f32] {
                    let wing_root = m
                        * Mat4::from_translation(Vec3::new(side * 1.02, 2.72, 0.15))
                        * Mat4::from_rotation_z(side * (0.28 + flap))
                        * Mat4::from_rotation_y(-side * 0.16);
                    append_box(verts, indices, wing_root * Mat4::from_translation(Vec3::new(side * 1.15, 0.18, -0.10)), Vec3::new(1.25, 0.14, 0.92), body_col, em);
                    append_box(verts, indices, wing_root * Mat4::from_translation(Vec3::new(side * 1.15, 0.12, -0.22)), Vec3::new(1.12, 0.08, 0.72), core_col, 0.72);
                    let wing_tip = wing_root
                        * Mat4::from_translation(Vec3::new(side * 2.28, 0.22, -0.10))
                        * Mat4::from_rotation_z(side * (flap * 0.55 - 0.18));
                    append_box(verts, indices, wing_tip * Mat4::from_translation(Vec3::new(side * 0.95, 0.0, -0.18)), Vec3::new(1.08, 0.10, 0.78), body_col, em);
                    append_box(verts, indices, wing_tip * Mat4::from_translation(Vec3::new(side * 1.02, 0.0, -0.26)), Vec3::new(0.92, 0.06, 0.56), crown_col, 0.85);
                }
            } else {
                // === TITÃS COLOSSAIS ESCULPIDOS (Respiração viva, peitoral rúnico chanfrado, ombreiras maciças & punhos pesados!) ===
                let heave = (time_sec * 2.2).sin() * 0.08;
                let stride_b = (time_sec * 2.6).sin() * 0.18;
                for (side, sph) in [(-1.0f32, stride_b), (1.0f32, -stride_b)] {
                    let leg = m * Mat4::from_translation(Vec3::new(side * 0.64, 1.65, 0.0)) * Mat4::from_rotation_x(sph);
                    append_box(verts, indices, leg * Mat4::from_translation(Vec3::new(0.0, -0.80, 0.0)), Vec3::new(0.42, 0.85, 0.44), body_col, em);
                    append_box(verts, indices, leg * Mat4::from_translation(Vec3::new(0.0, -1.52, 0.08)), Vec3::new(0.48, 0.18, 0.56), crown_col, 0.25);
                }
                let b_torso = m * Mat4::from_translation(Vec3::new(0.0, 2.55 + heave, 0.0));
                append_box(verts, indices, b_torso, Vec3::new(1.22, 1.08, 0.82), body_col, em);
                append_box(verts, indices, b_torso * Mat4::from_translation(Vec3::new(0.0, 0.10, 0.84)) * Mat4::from_rotation_z(std::f32::consts::FRAC_PI_4), Vec3::new(0.46, 0.46, 0.18), core_col, 1.0);
                append_box(verts, indices, b_torso * Mat4::from_translation(Vec3::new(0.0, -0.68, 0.0)), Vec3::new(1.26, 0.18, 0.88), crown_col, 0.35);
                let b_head = b_torso * Mat4::from_translation(Vec3::new(0.0, 1.44, 0.10));
                append_box(verts, indices, b_head, Vec3::new(0.60, 0.52, 0.56), body_col, em);
                if b.kind == BossKind::SporeSovereign {
                    append_box(verts, indices, b_head * Mat4::from_translation(Vec3::new(0.0, 0.58, 0.0)), Vec3::new(1.72, 0.34, 1.72), crown_col, 0.38);
                    append_box(verts, indices, b_head * Mat4::from_translation(Vec3::new(0.0, 1.00, 0.0)), Vec3::new(1.18, 0.28, 1.18), crown_col, 0.38);
                    append_box(verts, indices, b_head * Mat4::from_translation(Vec3::new(0.0, 0.28, 0.0)), Vec3::new(1.50, 0.10, 1.50), core_col, 0.88);
                } else if b.kind == BossKind::FrostTitan {
                    append_box(verts, indices, b_head * Mat4::from_translation(Vec3::new(0.0, 0.56, 0.0)), Vec3::new(0.74, 0.22, 0.64), crown_col, 0.55);
                    append_box(verts, indices, b_head * Mat4::from_translation(Vec3::new(-0.56, 0.96, 0.0)), Vec3::new(0.20, 0.52, 0.20), core_col, 0.90);
                    append_box(verts, indices, b_head * Mat4::from_translation(Vec3::new(0.56, 0.96, 0.0)), Vec3::new(0.20, 0.52, 0.20), core_col, 0.90);
                } else {
                    append_box(verts, indices, b_head * Mat4::from_translation(Vec3::new(0.0, 0.54, 0.0)), Vec3::new(0.68, 0.20, 0.62), crown_col, 0.65);
                    for side in [-1.0f32, 1.0f32] {
                        append_box(verts, indices, b_head * Mat4::from_translation(Vec3::new(side * 0.42, 0.86, 0.0)), Vec3::new(0.14, 0.34, 0.14), core_col, 0.90);
                    }
                }
                append_box(verts, indices, b_head * Mat4::from_translation(Vec3::new(-0.24, 0.06, 0.58)), Vec3::new(0.14, 0.08, 0.05), core_col, 1.0);
                append_box(verts, indices, b_head * Mat4::from_translation(Vec3::new(0.24, 0.06, 0.58)), Vec3::new(0.14, 0.08, 0.05), core_col, 1.0);
                let arm_lift = if b.slam_timer > 0.0 { -2.55 } else { (time_sec * 2.5).sin() * 0.28 };
                for side in [-1.0f32, 1.0f32] {
                    let arm = b_torso
                        * Mat4::from_translation(Vec3::new(side * 1.62, 0.52, 0.0))
                        * Mat4::from_rotation_x(if b.slam_timer > 0.0 { arm_lift } else { side * arm_lift });
                    append_box(verts, indices, arm * Mat4::from_translation(Vec3::new(0.0, -0.95, 0.0)), Vec3::new(0.42, 1.05, 0.44), body_col, em);
                    append_box(verts, indices, arm * Mat4::from_translation(Vec3::new(0.0, -1.92, 0.08)), Vec3::new(0.54, 0.38, 0.54), core_col, if b.slam_timer > 0.0 { 1.0 } else { 0.45 });
                    append_box(verts, indices, arm * Mat4::from_translation(Vec3::new(0.0, 0.18, 0.0)), Vec3::new(0.60, 0.30, 0.62), crown_col, 0.55);
                }
                // Asas etéreas gigantes quando BogLich ou ObsidianGuardian alçam voo na Fase II!
                if b.is_flying || b.fly_altitude > 0.6 {
                    let flap = (time_sec * 5.0).sin() * 0.55;
                    for side in [-1.0f32, 1.0f32] {
                        let wm = m
                            * Mat4::from_translation(Vec3::new(side * 1.05, 2.95, -0.78))
                            * Mat4::from_rotation_y(-side * (0.45 + flap * 0.6))
                            * Mat4::from_rotation_z(side * (0.28 + flap * 0.5));
                        append_box(verts, indices, wm * Mat4::from_translation(Vec3::new(side * 1.25, 0.35, 0.0)), Vec3::new(1.32, 0.62, 0.12), core_col, 0.92);
                        append_box(verts, indices, wm * Mat4::from_translation(Vec3::new(side * 2.15, 0.62, 0.0)), Vec3::new(0.92, 0.42, 0.10), crown_col, 0.85);
                    }
                }
            }
            // Anel Telegrafado 3D brilhando no chão durante o wind-up do Ground Slam / Dragon Dive!
            if b.slam_timer > 0.0 {
                let prog = (1.0 - b.slam_timer / if b.phase2 { 1.05 } else { 1.35 }).clamp(0.05, 1.0);
                let ring_r = 7.6 * prog;
                let segs = 16;
                for k in 0..segs {
                    let ang = (k as f32) * (std::f32::consts::TAU / segs as f32) + time_sec * 2.0;
                    let rp = b.slam_origin + Vec3::new(ang.cos() * ring_r, 0.14, ang.sin() * ring_r);
                    append_box(
                        verts,
                        indices,
                        Mat4::from_translation(rp) * Mat4::from_rotation_y(-ang),
                        Vec3::new(0.18, 0.06, 0.78),
                        ring_col,
                        1.0,
                    );
                }
            }
        }

        // 1d) Escudo Aegis 3D do Warrior quando segurando RMB (dourado vivo na janela de Perfect Parry!)
        if self.hero.is_guarding {
            let p = self.hero.guard_pos + Vec3::new(0.0, 1.12, 0.0);
            let fwd = Vec3::new(self.hero.guard_yaw.sin(), 0.0, self.hero.guard_yaw.cos());
            let sh_m = Mat4::from_translation(p + fwd * 0.78) * Mat4::from_rotation_y(self.hero.guard_yaw);
            let parry_glow = self.hero.parry_window > 0.0;
            let main_c = if parry_glow { [1.0, 0.88, 0.32] } else { [0.36, 0.78, 1.0] };
            append_box(verts, indices, sh_m, Vec3::new(0.56, 0.68, 0.07), main_c, if parry_glow { 1.0 } else { 0.72 });
            append_box(verts, indices, sh_m * Mat4::from_translation(Vec3::new(0.0, 0.0, 0.05)), Vec3::new(0.24, 0.24, 0.05), [1.0, 0.84, 0.36], 0.95);
        }

        // 1e) Lacaios 3D Autônomos do Summoner (3 Cavaleiros das Sombras micro-voxel!)
        if self.hero.hero_class == HeroClass::Summoner {
            for (mi, mn) in self.minions.iter().enumerate() {
                if !mn.active {
                    continue;
                }
                let bob = (time_sec * 3.8 + mi as f32 * 2.1).sin() * 0.14;
                let m = Mat4::from_translation(mn.pos + Vec3::new(0.0, bob, 0.0)) * Mat4::from_rotation_y(mn.yaw);
                let robe = if mn.strike_flash > 0.0 { [0.95, 0.62, 1.0] } else { [0.22, 0.14, 0.36] };
                let glow = [0.76, 0.38, 1.0];
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.42, 0.0)), Vec3::new(0.22, 0.36, 0.18), robe, 0.15);
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.90, 0.0)), Vec3::splat(0.18), [0.14, 0.10, 0.22], 0.0);
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(-0.07, 0.92, 0.18)), Vec3::new(0.04, 0.03, 0.02), glow, 1.0);
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.07, 0.92, 0.18)), Vec3::new(0.04, 0.03, 0.02), glow, 1.0);
                // Lâmina espectral flutuando ao lado do lacaio!
                let sw_x = if mn.strike_flash > 0.0 { -1.1 } else { 0.2 };
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.32, 0.56, 0.20)) * Mat4::from_rotation_x(sw_x), Vec3::new(0.04, 0.04, 0.38), glow, 1.0);
            }
        }

        // 1c) Pet Raposinha Domada com cachecol dourado/carmesim!
        if self.pet.active {
            let p = &self.pet;
            let hop_y = p.hop_phase.sin().abs() * 0.16;
            let m = Mat4::from_translation(p.pos + Vec3::new(0.0, hop_y, 0.0))
                * Mat4::from_rotation_y(p.yaw)
                * Mat4::from_scale(Vec3::splat(1.42));
            let fox_col = [0.94, 0.46, 0.18];
            append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.24, 0.0)), Vec3::new(0.16, 0.13, 0.29), fox_col, 0.0);
            // Cachecol de companheiro domado (carmesim + ponta dourada!)
            append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.30, 0.20)), Vec3::new(0.17, 0.065, 0.09), [0.88, 0.22, 0.24], 0.25);
            append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.36, 0.29)), Vec3::new(0.13, 0.12, 0.14), fox_col, 0.0);
            append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.32, 0.43)), Vec3::new(0.07, 0.06, 0.08), [0.98, 0.96, 0.92], 0.0);
            append_box(verts, indices, m * Mat4::from_translation(Vec3::new(-0.08, 0.50, 0.27)), Vec3::new(0.036, 0.075, 0.036), fox_col, 0.0);
            append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.08, 0.50, 0.27)), Vec3::new(0.036, 0.075, 0.036), fox_col, 0.0);
            let wag = (time_sec * 8.0).sin() * 0.32;
            let tail = m * Mat4::from_translation(Vec3::new(0.0, 0.28, -0.34)) * Mat4::from_rotation_y(wag);
            append_box(verts, indices, tail, Vec3::new(0.095, 0.095, 0.19), fox_col, 0.0);
            append_box(verts, indices, tail * Mat4::from_translation(Vec3::new(0.0, 0.0, -0.17)), Vec3::new(0.085, 0.085, 0.095), [1.0, 0.98, 0.94], 0.15);
        }

        // 2) Drops Físicos Diablo x Cube World com Feixe Vertical de Raridade & Halo Giratório no Chão!
        for d in &self.drops {
            if !d.active {
                continue;
            }
            let bob = (time_sec * 3.6 + d.pos.x).sin() * 0.14;
            let p = d.pos + Vec3::new(0.0, bob + 0.12, 0.0);
            let is_gear_drop = matches!(d.kind, LootKind::Gear(_));
            let col = if let LootKind::Gear(ref g) = d.kind {
                g.rarity.color_rgb()
            } else {
                d.rarity.color()
            };
            let core_m = Mat4::from_translation(p)
                * Mat4::from_rotation_y(time_sec * if is_gear_drop { 2.8 } else { 2.4 })
                * Mat4::from_rotation_x(0.45);
            if is_gear_drop {
                // Equipamento ARPG pousado: cristal relíquia 3D + halo giratório + anel luminoso no solo!
                append_box(verts, indices, core_m, Vec3::new(0.26, 0.34, 0.26), col, 1.0);
                append_box(
                    verts,
                    indices,
                    Mat4::from_translation(p) * Mat4::from_rotation_y(-time_sec * 3.4),
                    Vec3::new(0.46, 0.05, 0.46),
                    [1.0, 0.88, 0.44],
                    0.92,
                );
                // Halo rúnico no chão sob o equipamento
                let ground_p = d.pos - Vec3::new(0.0, 0.22, 0.0);
                append_box(
                    verts,
                    indices,
                    Mat4::from_translation(ground_p) * Mat4::from_rotation_y(time_sec * 1.4),
                    Vec3::new(0.62, 0.025, 0.62),
                    col,
                    0.85,
                );
                let beam_h = match d.rarity {
                    LootRarity::Common => 1.8,
                    LootRarity::Rare => 5.2,
                    LootRarity::Epic => 8.2,
                    LootRarity::Legendary => 12.5,
                };
                let beam_w = match d.rarity {
                    LootRarity::Legendary => 0.095,
                    LootRarity::Epic => 0.068,
                    _ => 0.048,
                };
                let pulse = 0.85 + 0.15 * (time_sec * 5.0 + d.pos.x).sin();
                append_box(
                    verts,
                    indices,
                    Mat4::from_translation(d.pos + Vec3::new(0.0, beam_h * 0.5, 0.0)),
                    Vec3::new(beam_w * pulse, beam_h * 0.5, beam_w * pulse),
                    col,
                    1.0,
                );
                if d.rarity == LootRarity::Legendary {
                    append_box(
                        verts,
                        indices,
                        Mat4::from_translation(p + Vec3::new(0.0, 0.35, 0.0)) * Mat4::from_rotation_y(time_sec * 4.2) * Mat4::from_rotation_x(0.4),
                        Vec3::new(0.58, 0.04, 0.58),
                        [1.0, 0.94, 0.58],
                        1.0,
                    );
                }
            } else {
                append_box(verts, indices, core_m, Vec3::splat(0.17), col, 0.95);
                if d.rarity != LootRarity::Common {
                    let bh = match d.rarity {
                        LootRarity::Rare => 3.2,
                        LootRarity::Epic => 5.2,
                        LootRarity::Legendary => 8.0,
                        LootRarity::Common => 0.0,
                    };
                    append_box(
                        verts,
                        indices,
                        Mat4::from_translation(d.pos + Vec3::new(0.0, bh * 0.5, 0.0)),
                        Vec3::new(0.045, bh * 0.5, 0.045),
                        col,
                        1.0,
                    );
                }
            }
        }

        // 2b) Projéteis 3D Inimigos & Bosses (flechas, orbes espectrais, lanças de gelo, bolas de fogo desviáveis!)
        for ep in &self.enemy_projectiles {
            if !ep.active {
                continue;
            }
            let dir = ep.vel.normalize_or_zero();
            let yaw = dir.x.atan2(dir.z);
            let pitch = (-dir.y).asin();
            let m = Mat4::from_translation(ep.pos) * Mat4::from_rotation_y(yaw) * Mat4::from_rotation_x(pitch);
            let r = ep.radius.clamp(0.32, 0.72) * 0.52;
            // Núcleo branco-quente + aura colorida alongada + rastro atrás
            append_box(verts, indices, m, Vec3::new(r * 0.72, r * 0.72, r * 1.85), ep.color, 1.0);
            append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.0, r * 0.6)), Vec3::splat(r * 0.45), [1.0, 0.98, 0.92], 1.0);
            append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.0, -r * 1.9)), Vec3::new(r * 0.35, r * 0.35, r * 0.95), ep.color, 0.85);
        }

        // 2c) Anel de Telegrafia 3D no Chão para golpes de World Boss (borda fixa no raio exato + pulso interno preenchendo!)
        if self.boss.active && self.boss.slam_timer > 0.0 {
            let progress = (1.0 - self.boss.slam_timer / self.boss.slam_max_timer.max(0.1)).clamp(0.0, 1.0);
            let outer_r = self.boss.slam_radius.max(5.0);
            let inner_r = outer_r * (0.14 + 0.86 * progress);
            let ring_col = if progress > 0.78 { [1.0, 0.24, 0.22] } else { [1.0, 0.66, 0.20] };
            let segs = 16usize;
            for k in 0..segs {
                let ang = (k as f32) * (std::f32::consts::TAU / segs as f32) + time_sec * 0.6;
                let seg_len = (outer_r * std::f32::consts::TAU / segs as f32) * 0.48;
                let op = self.boss.slam_origin + Vec3::new(ang.sin() * outer_r, 0.14, ang.cos() * outer_r);
                append_box(
                    verts,
                    indices,
                    Mat4::from_translation(op) * Mat4::from_rotation_y(ang),
                    Vec3::new(seg_len, 0.07, 0.18),
                    [1.0, 0.22, 0.20],
                    1.0,
                );
                let in_len = (inner_r * std::f32::consts::TAU / segs as f32) * 0.46;
                let ip = self.boss.slam_origin + Vec3::new(ang.sin() * inner_r, 0.12, ang.cos() * inner_r);
                append_box(
                    verts,
                    indices,
                    Mat4::from_translation(ip) * Mat4::from_rotation_y(ang),
                    Vec3::new(in_len, 0.05, 0.22),
                    ring_col,
                    0.95,
                );
            }
        }

        // 3) Arcos 3D Luminosos de Golpe (SlashArcs — espadas, cleaves, whirlwind e finishers!)
        for arc in &self.slash_arcs {
            let t = (1.0 - arc.life / arc.max_life.max(0.01)).clamp(0.0, 1.0);
            let fade = (1.0 - t * t).clamp(0.0, 1.0);
            let segs = if arc.full_ring { 14 } else { 9 };
            let span = if arc.full_ring { std::f32::consts::TAU } else { 2.15 };
            let base_ang = if arc.full_ring {
                arc.yaw + t * 2.8
            } else {
                arc.yaw - span * 0.5 + (t - 0.3) * 0.55
            };
            let base_m = Mat4::from_translation(arc.pos)
                * Mat4::from_rotation_y(arc.yaw)
                * Mat4::from_rotation_z(arc.tilt)
                * Mat4::from_rotation_y(-arc.yaw);
            for k in 0..segs {
                let frac = k as f32 / (segs.max(1) as f32);
                let ang = base_ang + frac * span;
                let r = arc.radius * (0.85 + t * 0.28);
                let edge_taper = if arc.full_ring { 1.0 } else { (frac * std::f32::consts::PI).sin().max(0.25) };
                let thick = (0.14 + 0.12 * edge_taper) * fade;
                let len = (r * span / segs as f32) * 0.62;
                let local_p = Vec3::new(ang.sin() * r, 0.0, ang.cos() * r);
                let seg_m = base_m * Mat4::from_translation(local_p) * Mat4::from_rotation_y(ang);
                append_box(verts, indices, seg_m, Vec3::new(len, 0.035 * fade + 0.01, thick), arc.color, 1.0);
                // Núcleo branco-dourado cortante na borda externa do arco!
                if edge_taper > 0.55 {
                    append_box(verts, indices, seg_m * Mat4::from_translation(Vec3::new(0.0, 0.02, thick * 0.65)), Vec3::new(len * 0.85, 0.02, thick * 0.38), [1.0, 0.96, 0.84], 1.0);
                }
            }
        }

        // 4) Acampamentos de Inimigos com Baú Selado 3D + Anel Rúnico de Barreira!
        for c in &self.camps {
            if c.looted {
                continue;
            }
            let cm = Mat4::from_translation(c.pos);
            let wood = [0.46, 0.28, 0.14];
            let gold = [0.98, 0.82, 0.30];
            // Pedestal de pedra + Baú de Tesouro esculpido
            append_box(verts, indices, cm * Mat4::from_translation(Vec3::new(0.0, 0.10, 0.0)), Vec3::new(0.85, 0.10, 0.85), [0.36, 0.38, 0.44], 0.0);
            append_box(verts, indices, cm * Mat4::from_translation(Vec3::new(0.0, 0.50, 0.0)), Vec3::new(0.54, 0.32, 0.38), wood, 0.0);
            append_box(verts, indices, cm * Mat4::from_translation(Vec3::new(0.0, 0.72, 0.0)), Vec3::new(0.56, 0.14, 0.40), [0.54, 0.34, 0.18], 0.0);
            append_box(verts, indices, cm * Mat4::from_translation(Vec3::new(0.0, 0.58, 0.40)), Vec3::new(0.11, 0.14, 0.04), gold, 0.75);
            append_box(verts, indices, cm * Mat4::from_translation(Vec3::new(-0.36, 0.54, 0.0)), Vec3::new(0.05, 0.36, 0.41), gold, 0.35);
            append_box(verts, indices, cm * Mat4::from_translation(Vec3::new(0.36, 0.54, 0.0)), Vec3::new(0.05, 0.36, 0.41), gold, 0.35);

            let sealed = !c.unsealed && c.guards_alive > 0;
            let ring_col = if sealed { [0.96, 0.24, 0.36] } else { [0.32, 0.96, 0.62] };
            let beam_col = if sealed { [0.92, 0.28, 0.42] } else { [1.0, 0.86, 0.30] };
            // Anel rúnico giratório ao redor do baú (carmesim enquanto selado -> esmeralda/ouro quando liberado!)
            let segs = 10;
            for k in 0..segs {
                let ang = time_sec * if sealed { 1.4 } else { 2.6 } + (k as f32) * (std::f32::consts::TAU / segs as f32);
                let rad = if sealed { 1.35 } else { 1.15 };
                let rp = c.pos + Vec3::new(ang.cos() * rad, 0.48 + (time_sec * 3.0 + k as f32).sin() * 0.12, ang.sin() * rad);
                append_box(verts, indices, Mat4::from_translation(rp) * Mat4::from_rotation_y(-ang), Vec3::new(0.07, 0.26, 0.18), ring_col, 0.95);
            }
            // Feixe guia fino no horizonte para avistar o acampamento voando/correndo!
            let bh = if sealed { 16.0 } else { 22.0 };
            append_box(verts, indices, cm * Mat4::from_translation(Vec3::new(0.0, bh * 0.5 + 1.0, 0.0)), Vec3::new(0.08, bh * 0.5, 0.08), beam_col, 1.0);
        }

        // 5) NPCs Vivos da Base atraídos pelas Estações (Aldric, Borin & Lyra — respirando e acenando!)
        for (kind, npos) in self.active_base_npcs() {
            let breath = (time_sec * 2.2 + npos.x).sin() * 0.03;
            let look_yaw = (self.hero.respawn_pos.x - npos.x).atan2(self.hero.respawn_pos.z - npos.z);
            let (sx, sy, body_col, trim_col, hat_col, skin_col) = match kind {
                BaseNpcKind::GuideAldric => (1.42, 1.46, [0.22, 0.48, 0.30], [0.88, 0.72, 0.34], [0.34, 0.22, 0.14], [0.94, 0.78, 0.64]),
                BaseNpcKind::BlacksmithBorin => (1.62, 1.28, [0.42, 0.24, 0.16], [0.96, 0.76, 0.30], [0.36, 0.38, 0.44], [0.92, 0.72, 0.58]),
                BaseNpcKind::AlchemistLyra => (1.36, 1.54, [0.42, 0.22, 0.62], [0.42, 0.90, 0.86], [0.32, 0.18, 0.52], [0.96, 0.84, 0.74]),
            };
            let m = Mat4::from_translation(npos)
                * Mat4::from_rotation_y(look_yaw)
                * Mat4::from_scale(Vec3::new(sx, sy, sx));
            // Pernas & botas firmes
            for side in [-1.0f32, 1.0f32] {
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(side * 0.13, 0.32, 0.0)), Vec3::new(0.09, 0.32, 0.10), [0.22, 0.18, 0.16], 0.0);
            }
            // Torso + avental/manto + cinto dourado
            append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.92 + breath, 0.0)), Vec3::new(0.24, 0.32, 0.16), body_col, 0.0);
            append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.68 + breath, 0.0)), Vec3::new(0.25, 0.06, 0.17), trim_col, 0.25);
            // Braços + item característico na mão direita
            let wave = (time_sec * 2.6 + npos.z).sin() * 0.16;
            append_box(verts, indices, m * Mat4::from_translation(Vec3::new(-0.32, 0.90 + breath, 0.0)), Vec3::new(0.08, 0.26, 0.09), body_col, 0.0);
            let arm_r = m * Mat4::from_translation(Vec3::new(0.32, 1.04 + breath, 0.0)) * Mat4::from_rotation_x(-0.55 + wave);
            append_box(verts, indices, arm_r * Mat4::from_translation(Vec3::new(0.0, -0.16, 0.0)), Vec3::new(0.08, 0.24, 0.09), body_col, 0.0);
            match kind {
                BaseNpcKind::GuideAldric => {
                    // Lanterna dourada quente na mão do Guia!
                    append_box(verts, indices, arm_r * Mat4::from_translation(Vec3::new(0.0, -0.36, 0.14)), Vec3::new(0.08, 0.11, 0.08), [1.0, 0.80, 0.32], 1.0);
                }
                BaseNpcKind::BlacksmithBorin => {
                    // Martelo de forja em brasa!
                    append_box(verts, indices, arm_r * Mat4::from_translation(Vec3::new(0.0, -0.30, 0.16)), Vec3::new(0.04, 0.04, 0.28), [0.42, 0.26, 0.14], 0.0);
                    append_box(verts, indices, arm_r * Mat4::from_translation(Vec3::new(0.0, -0.30, 0.42)), Vec3::new(0.14, 0.10, 0.10), [1.0, 0.56, 0.20], 0.75);
                }
                BaseNpcKind::AlchemistLyra => {
                    // Orbe/Poção flutuante arcana!
                    let orb_m = arm_r * Mat4::from_translation(Vec3::new(0.0, -0.32, 0.20)) * Mat4::from_rotation_y(time_sec * 2.5);
                    append_box(verts, indices, orb_m, Vec3::splat(0.11), [0.76, 0.44, 1.0], 1.0);
                }
            }
            // Cabeça + olhos + chapéu/barba/orelhas marcantes
            let head = m * Mat4::from_translation(Vec3::new(0.0, 1.46 + breath, 0.0));
            append_box(verts, indices, head, Vec3::new(0.20, 0.21, 0.20), skin_col, 0.0);
            for side in [-1.0f32, 1.0f32] {
                append_box(verts, indices, head * Mat4::from_translation(Vec3::new(side * 0.075, 0.02, 0.208)), Vec3::new(0.028, 0.032, 0.010), [0.12, 0.14, 0.20], 0.0);
            }
            match kind {
                BaseNpcKind::GuideAldric => {
                    // Chapéu de explorador com pena dourada
                    append_box(verts, indices, head * Mat4::from_translation(Vec3::new(0.0, 0.21, 0.0)), Vec3::new(0.32, 0.04, 0.32), hat_col, 0.0);
                    append_box(verts, indices, head * Mat4::from_translation(Vec3::new(0.0, 0.31, 0.0)), Vec3::new(0.21, 0.10, 0.21), hat_col, 0.0);
                    append_box(verts, indices, head * Mat4::from_translation(Vec3::new(0.18, 0.35, -0.04)), Vec3::new(0.04, 0.14, 0.06), trim_col, 0.45);
                }
                BaseNpcKind::BlacksmithBorin => {
                    // Barba trançada ruiva de Anão Ferreiro + óculos na testa!
                    append_box(verts, indices, head * Mat4::from_translation(Vec3::new(0.0, -0.18, 0.20)), Vec3::new(0.18, 0.16, 0.07), [0.78, 0.34, 0.14], 0.0);
                    append_box(verts, indices, head * Mat4::from_translation(Vec3::new(0.0, -0.26, 0.21)), Vec3::new(0.10, 0.03, 0.08), trim_col, 0.45);
                    append_box(verts, indices, head * Mat4::from_translation(Vec3::new(0.0, 0.17, 0.0)), Vec3::new(0.22, 0.08, 0.22), hat_col, 0.0);
                }
                BaseNpcKind::AlchemistLyra => {
                    // Chapéu de Alquimista pontudo + orelhas élficas!
                    for side in [-1.0f32, 1.0f32] {
                        append_box(verts, indices, head * Mat4::from_translation(Vec3::new(side * 0.24, 0.02, 0.0)) * Mat4::from_rotation_z(side * 0.35), Vec3::new(0.09, 0.028, 0.024), skin_col, 0.0);
                    }
                    append_box(verts, indices, head * Mat4::from_translation(Vec3::new(0.0, 0.22, 0.0)), Vec3::new(0.36, 0.04, 0.36), hat_col, 0.0);
                    append_box(verts, indices, head * Mat4::from_translation(Vec3::new(0.0, 0.37, -0.04)) * Mat4::from_rotation_x(-0.22), Vec3::new(0.16, 0.16, 0.16), hat_col, 0.0);
                    append_box(verts, indices, head * Mat4::from_translation(Vec3::new(0.0, 0.50, -0.09)) * Mat4::from_rotation_x(-0.4), Vec3::new(0.08, 0.09, 0.08), trim_col, 0.90);
                }
            }
        }
    }
}
