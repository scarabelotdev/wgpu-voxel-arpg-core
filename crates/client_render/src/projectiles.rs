//! Sistema Zero-GC de Projéteis de Classe Micro-Voxel:
//! - Mage: ArcaneBolt (projétil mágico ciano/dourado veloz com rastro de faíscas e explosão arcana)
//! - Rogue/Archer: Arrow (flecha física com arco parabólico, ponta de aço, penas esmeralda que CRAVA nos blocos!)
//! - Summoner: VoidWisp (orbes gêmeos roxo/ouro que dançam em espiral no ar)
//! - Warrior: EmberSlash (onda crescente dourada disparada no 3º golpe do combo!)

use crate::particles::ParticlePool;
use glam::{IVec3, Mat4, Vec3};
use voxel_mesh::micro_voxel::append_box;
use voxel_mesh::vertex::EntityVertex;
use world_sim::blocks::{
    BlockId, BLOCK_AUTUMN_LEAVES, BLOCK_BAMBOO, BLOCK_BLOSSOM_LEAVES, BLOCK_LEAVES, BLOCK_WOOD,
};

const MAX_PROJECTILES: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectileKind {
    ArcaneBolt,
    Arrow,
    VoidWisp,
    EmberSlash,
}

#[derive(Clone, Copy)]
struct Projectile {
    active: bool,
    kind: ProjectileKind,
    pos: Vec3,
    vel: Vec3,
    origin_yaw: f32,
    age: f32,
    max_life: f32,
    stuck: bool,
    phase: f32,
    trail_accum: f32,
}

impl Default for Projectile {
    fn default() -> Self {
        Self {
            active: false,
            kind: ProjectileKind::ArcaneBolt,
            pos: Vec3::ZERO,
            vel: Vec3::Z,
            origin_yaw: 0.0,
            age: 0.0,
            max_life: 2.0,
            stuck: false,
            phase: 0.0,
            trail_accum: 0.0,
        }
    }
}

pub struct ProjectilePool {
    items: [Projectile; MAX_PROJECTILES],
    cursor: usize,
}

impl ProjectilePool {
    pub fn new() -> Self {
        Self {
            items: [Projectile::default(); MAX_PROJECTILES],
            cursor: 0,
        }
    }

    fn alloc(&mut self, p: Projectile) {
        self.items[self.cursor] = p;
        self.cursor = (self.cursor + 1) % MAX_PROJECTILES;
    }

    pub fn spawn_arcane_bolt(&mut self, origin: Vec3, dir: Vec3) {
        let d = dir.normalize_or_zero();
        self.alloc(Projectile {
            active: true,
            kind: ProjectileKind::ArcaneBolt,
            pos: origin,
            vel: d * 38.0,
            origin_yaw: d.x.atan2(d.z),
            age: 0.0,
            max_life: 2.6,
            stuck: false,
            phase: 0.0,
            trail_accum: 0.0,
        });
    }

    pub fn spawn_arrow(&mut self, origin: Vec3, dir: Vec3) {
        let d = (dir.normalize_or_zero() + Vec3::new(0.0, 0.045, 0.0)).normalize();
        self.alloc(Projectile {
            active: true,
            kind: ProjectileKind::Arrow,
            pos: origin,
            vel: d * 42.0,
            origin_yaw: d.x.atan2(d.z),
            age: 0.0,
            max_life: 7.0,
            stuck: false,
            phase: 0.0,
            trail_accum: 0.0,
        });
    }

    pub fn spawn_void_wisps(&mut self, origin: Vec3, dir: Vec3) {
        let d = dir.normalize_or_zero();
        let yaw = d.x.atan2(d.z);
        for side in [-1.0f32, 1.0f32] {
            self.alloc(Projectile {
                active: true,
                kind: ProjectileKind::VoidWisp,
                pos: origin,
                vel: d * 28.0,
                origin_yaw: yaw,
                age: 0.0,
                max_life: 2.8,
                stuck: false,
                phase: if side > 0.0 { 0.0 } else { std::f32::consts::PI },
                trail_accum: 0.0,
            });
        }
    }

    pub fn spawn_ember_slash(&mut self, origin: Vec3, dir: Vec3) {
        let d = dir.normalize_or_zero();
        self.alloc(Projectile {
            active: true,
            kind: ProjectileKind::EmberSlash,
            pos: origin,
            vel: d * 22.0,
            origin_yaw: d.x.atan2(d.z),
            age: 0.0,
            max_life: 0.68,
            stuck: false,
            phase: 0.0,
            trail_accum: 0.0,
        });
    }

    /// Atualiza física dos projéteis e retorna `true` se houve impacto sólido (disparando chuva de folhas se acertar árvore!).
    pub fn update<F, S>(
        &mut self,
        dt: f32,
        particles: &mut ParticlePool,
        mut get_block: F,
        is_solid: S,
    ) -> bool
    where
        F: FnMut(IVec3) -> BlockId,
        S: Fn(BlockId) -> bool,
    {
        let mut any_hit = false;
        for p in &mut self.items {
            if !p.active {
                continue;
            }
            p.age += dt;
            if p.age >= p.max_life {
                p.active = false;
                continue;
            }
            if p.stuck {
                continue;
            }

            match p.kind {
                ProjectileKind::Arrow => {
                    p.vel.y -= 14.5 * dt;
                }
                ProjectileKind::VoidWisp => {
                    let right = Vec3::new(-p.origin_yaw.cos(), 0.0, p.origin_yaw.sin());
                    let sway = (p.age * 11.0 + p.phase).cos() * 4.5;
                    let bob = (p.age * 11.0 + p.phase).sin() * 4.5;
                    p.pos += (right * sway + Vec3::Y * bob) * dt * 0.45;
                }
                _ => {}
            }

            let steps = 3;
            let sub_dt = dt / steps as f32;
            let mut hit_blk: Option<BlockId> = None;
            for _ in 0..steps {
                let next = p.pos + p.vel * sub_dt;
                let cell = IVec3::new(
                    next.x.floor() as i32,
                    next.y.floor() as i32,
                    next.z.floor() as i32,
                );
                let b = get_block(cell);
                if is_solid(b) {
                    hit_blk = Some(b);
                    break;
                }
                p.pos = next;
            }

            if let Some(b) = hit_blk {
                any_hit = true;
                if matches!(
                    b,
                    BLOCK_LEAVES | BLOCK_BLOSSOM_LEAVES | BLOCK_AUTUMN_LEAVES | BLOCK_BAMBOO | BLOCK_WOOD
                ) {
                    particles.spawn_leaf_burst(p.pos, b, 14);
                }
                match p.kind {
                    ProjectileKind::Arrow => {
                        p.stuck = true;
                        p.age = (p.max_life - 5.5).max(0.0);
                        particles.spawn_magic_impact(p.pos, [0.85, 0.80, 0.68], 6);
                    }
                    ProjectileKind::ArcaneBolt => {
                        p.active = false;
                        particles.spawn_magic_impact(p.pos, [0.30, 0.90, 1.0], 14);
                    }
                    ProjectileKind::VoidWisp => {
                        p.active = false;
                        particles.spawn_magic_impact(p.pos, [0.82, 0.44, 1.0], 11);
                    }
                    ProjectileKind::EmberSlash => {
                        p.active = false;
                        particles.spawn_magic_impact(p.pos, [1.0, 0.68, 0.24], 12);
                    }
                }
                continue;
            }

            if p.active {
                p.trail_accum += dt;
                if p.trail_accum >= 0.022 {
                    p.trail_accum = 0.0;
                    match p.kind {
                        ProjectileKind::ArcaneBolt => {
                            particles.spawn_ember_spark(p.pos, [0.36, 0.92, 1.0]);
                        }
                        ProjectileKind::VoidWisp => {
                            particles.spawn_ember_spark(p.pos, [0.84, 0.48, 1.0]);
                        }
                        ProjectileKind::EmberSlash => {
                            particles.spawn_ember_spark(p.pos, [1.0, 0.72, 0.28]);
                        }
                        ProjectileKind::Arrow => {
                            if p.age < 1.0 {
                                particles.spawn_wingtip_wind(p.pos, p.vel * 0.4);
                            }
                        }
                    }
                }
            }
        }
        any_hit
    }

    /// Testa todos os projéteis ativos em voo contra o sistema de combate (inimigos).
    pub fn check_enemy_hits(
        &mut self,
        combat: &mut crate::combat::CombatSystem,
        particles: &mut ParticlePool,
        player_pos: Vec3,
    ) -> (u32, bool, bool) {
        let mut total_hits = 0u32;
        let mut any_kill = false;
        let mut any_lvl = false;
        let base_pw = combat.hero.weapon_power();
        for p in &mut self.items {
            if !p.active || p.stuck {
                continue;
            }
            let (rad, mul) = match p.kind {
                ProjectileKind::ArcaneBolt => (0.55, 1.15),
                ProjectileKind::Arrow => (0.45, 1.05),
                ProjectileKind::VoidWisp => (0.55, 0.80),
                ProjectileKind::EmberSlash => (1.25, 1.45),
            };
            if let Some((killed, lvl)) = combat.hit_enemy_at_point(
                p.pos,
                rad,
                base_pw * mul,
                p.vel.normalize_or_zero(),
                particles,
                player_pos,
            ) {
                total_hits += 1;
                any_kill |= killed;
                any_lvl |= lvl;
                if p.kind != ProjectileKind::EmberSlash {
                    p.active = false;
                }
            }
        }
        (total_hits, any_kill, any_lvl)
    }

    /// Extrai até 3 luzes dinâmicas (pos+radius, rgb+intensity) dos projéteis ativos mais próximos para iluminar o mundo em tempo real!
    pub fn collect_dynamic_lights(&self, ref_pos: Vec3) -> ([[f32; 4]; 3], [[f32; 4]; 3]) {
        let mut candidates: Vec<(f32, [f32; 4], [f32; 4])> = Vec::with_capacity(8);
        for p in &self.items {
            if !p.active {
                continue;
            }
            let (radius, col) = match p.kind {
                ProjectileKind::ArcaneBolt => (15.0, [0.36, 0.88, 1.0, 1.95]),
                ProjectileKind::VoidWisp => (12.0, [0.80, 0.38, 1.0, 1.65]),
                ProjectileKind::EmberSlash => (14.0, [1.0, 0.62, 0.22, 1.85]),
                ProjectileKind::Arrow => {
                    if p.stuck {
                        continue;
                    }
                    (7.0, [0.32, 0.96, 0.72, 0.85])
                }
            };
            let d2 = p.pos.distance_squared(ref_pos);
            candidates.push((d2, [p.pos.x, p.pos.y, p.pos.z, radius], col));
        }
        candidates.sort_unstable_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

        let mut pos_arr = [[0.0f32; 4]; 3];
        let mut col_arr = [[0.0f32; 4]; 3];
        for (i, &(_, lp, lc)) in candidates.iter().take(3).enumerate() {
            pos_arr[i] = lp;
            col_arr[i] = lc;
        }
        (pos_arr, col_arr)
    }

    pub fn append_to_mesh(&self, verts: &mut Vec<EntityVertex>, indices: &mut Vec<u32>, time_sec: f32) {
        for p in &self.items {
            if !p.active {
                continue;
            }
            let dir = p.vel.normalize_or_zero();
            let yaw = dir.x.atan2(dir.z);
            let horiz = (dir.x * dir.x + dir.z * dir.z).sqrt().max(0.001);
            let pitch = (-dir.y).atan2(horiz);
            let base_m = Mat4::from_translation(p.pos)
                * Mat4::from_rotation_y(yaw)
                * Mat4::from_rotation_x(pitch);

            match p.kind {
                ProjectileKind::ArcaneBolt => {
                    let spin = Mat4::from_rotation_z(time_sec * 12.0 + p.age * 8.0);
                    let m = base_m * spin;
                    append_box(verts, indices, m, Vec3::new(0.11, 0.11, 0.24), [0.34, 0.92, 1.0], 1.0);
                    append_box(verts, indices, m * Mat4::from_rotation_z(0.78), Vec3::new(0.14, 0.14, 0.12), [1.0, 0.92, 0.62], 1.0);
                }
                ProjectileKind::Arrow => {
                    let wobble = if p.stuck && p.age < 1.9 {
                        ((time_sec * 36.0).sin() * 0.05) * (1.0 - (p.age / 1.9).clamp(0.0, 1.0))
                    } else {
                        0.0
                    };
                    let m = base_m * Mat4::from_rotation_x(wobble);
                    // Haste de madeira
                    append_box(verts, indices, m, Vec3::new(0.024, 0.024, 0.42), [0.58, 0.38, 0.22], 0.0);
                    // Ponta de aço brilhante
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.0, 0.44)), Vec3::new(0.045, 0.032, 0.09), [0.84, 0.88, 0.94], 0.25);
                    // Penas esmeralda na traseira!
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.0, -0.36)), Vec3::new(0.085, 0.016, 0.11), [0.24, 0.88, 0.56], 0.65);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.0, -0.36)), Vec3::new(0.016, 0.085, 0.11), [0.96, 0.96, 0.92], 0.35);
                }
                ProjectileKind::VoidWisp => {
                    let m = base_m * Mat4::from_rotation_y(time_sec * 8.0);
                    append_box(verts, indices, m, Vec3::splat(0.12), [0.82, 0.42, 1.0], 1.0);
                    append_box(verts, indices, m, Vec3::new(0.18, 0.04, 0.18), [0.98, 0.80, 0.36], 1.0);
                }
                ProjectileKind::EmberSlash => {
                    let fade = (1.0 - p.age / p.max_life).clamp(0.2, 1.0);
                    let m = base_m * Mat4::from_scale(Vec3::new(1.0 + p.age * 1.4, 1.0, fade));
                    append_box(verts, indices, m, Vec3::new(0.85, 0.055, 0.22), [1.0, 0.72, 0.26], 1.0);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.0, 0.16)), Vec3::new(0.62, 0.035, 0.12), [1.0, 0.96, 0.72], 1.0);
                }
            }
        }
    }
}
