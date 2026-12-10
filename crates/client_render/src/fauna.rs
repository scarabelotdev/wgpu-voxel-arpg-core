//! Vida Ambiente Passiva Micro-Voxel (Zero-GC, estilo Cozy Voxel):
//! - Bandos de pássaros circulando o céu batendo asas
//! - Borboletas pastéis (dia) e Vaga-lumes dourados brilhantes (entardecer/noite)
//! - Coelhos e Raposinhas Cozy saltitando na grama que se assustam e fogem se tu corre perto!
//! - Peixes coloridos nadando suavemente nos rios, lagos e oásis!

use glam::{IVec3, Mat4, Vec3};
use voxel_mesh::micro_voxel::append_box;
use voxel_mesh::vertex::EntityVertex;
use world_sim::blocks::{BlockId, BLOCK_WATER};
use world_sim::world_gen::{sample_surface_height, WorldConfig, SEA_LEVEL};

const NUM_BIRDS: usize = 18;
const NUM_PERCHED: usize = 12;
const NUM_FLUTTERS: usize = 26;
const NUM_CRITTERS: usize = 24;
const NUM_FISH: usize = 12;

#[derive(Clone, Copy)]
struct PerchedBird {
    pos: Vec3,
    vel: Vec3,
    yaw: f32,
    flying: bool,
    fly_timer: f32,
    flap_phase: f32,
    color: [f32; 3],
}

#[derive(Clone, Copy)]
struct Bird {
    center: Vec3,
    radius: f32,
    angle: f32,
    speed: f32,
    flap_phase: f32,
    color: [f32; 3],
}

#[derive(Clone, Copy)]
struct Flutter {
    pos: Vec3,
    home: Vec3,
    phase: f32,
    color: [f32; 3],
}

#[derive(Clone, Copy)]
struct GroundCritter {
    pos: Vec3,
    yaw: f32,
    vel_xz: Vec3,
    hop_phase: f32,
    idle_timer: f32,
    scared_timer: f32,
    is_fox: bool,
    critter_kind: u8, // 0=Rabbit, 1=Fox, 2=Forest Deer, 3=Beach Crab
    color: [f32; 3],
}

#[derive(Clone, Copy)]
struct Fish {
    pos: Vec3,
    angle: f32,
    speed: f32,
    active: bool,
    color: [f32; 3],
}

pub struct FaunaSystem {
    birds: [Bird; NUM_BIRDS],
    perched: [PerchedBird; NUM_PERCHED],
    flutters: [Flutter; NUM_FLUTTERS],
    critters: [GroundCritter; NUM_CRITTERS],
    fish: [Fish; NUM_FISH],
    rng: u32,
    initialized: bool,
}

impl FaunaSystem {
    pub fn new() -> Self {
        let mut s = Self {
            birds: [Bird {
                center: Vec3::ZERO,
                radius: 16.0,
                angle: 0.0,
                speed: 0.6,
                flap_phase: 0.0,
                color: [0.96, 0.94, 0.88],
            }; NUM_BIRDS],
            perched: [PerchedBird {
                pos: Vec3::ZERO,
                vel: Vec3::ZERO,
                yaw: 0.0,
                flying: false,
                fly_timer: 0.0,
                flap_phase: 0.0,
                color: [0.92, 0.36, 0.26],
            }; NUM_PERCHED],
            flutters: [Flutter {
                pos: Vec3::ZERO,
                home: Vec3::ZERO,
                phase: 0.0,
                color: [1.0, 0.84, 0.42],
            }; NUM_FLUTTERS],
            critters: [GroundCritter {
                pos: Vec3::ZERO,
                yaw: 0.0,
                vel_xz: Vec3::ZERO,
                hop_phase: 0.0,
                idle_timer: 1.0,
                scared_timer: 0.0,
                is_fox: false,
                critter_kind: 0,
                color: [0.92, 0.86, 0.78],
            }; NUM_CRITTERS],
            fish: [Fish {
                pos: Vec3::ZERO,
                angle: 0.0,
                speed: 2.0,
                active: false,
                color: [1.0, 0.56, 0.24],
            }; NUM_FISH],
            rng: 0xFA04_A123,
            initialized: false,
        };
        for i in 0..NUM_BIRDS {
            s.birds[i].color = match i % 3 {
                0 => [0.96, 0.96, 0.98], // Pomba branca
                1 => [0.42, 0.76, 0.96], // Pássaro azul-celeste
                _ => [0.98, 0.80, 0.34], // Canário dourado
            };
        }
        for i in 0..NUM_PERCHED {
            s.perched[i].color = match i % 3 {
                0 => [0.92, 0.36, 0.26], // Pintarroxo / Cardeal
                1 => [0.40, 0.76, 0.98], // Passarinho azul
                _ => [0.98, 0.82, 0.36], // Bem-te-vi dourado
            };
        }
        for i in 0..NUM_FLUTTERS {
            s.flutters[i].color = match i % 4 {
                0 => [1.0, 0.78, 0.34],
                1 => [0.98, 0.62, 0.82],
                2 => [0.46, 0.88, 1.0],
                _ => [0.98, 0.96, 0.76],
            };
        }
        for i in 0..NUM_CRITTERS {
            let ck = (i % 5) as u8;
            s.critters[i].critter_kind = ck;
            s.critters[i].is_fox = ck == 1;
            s.critters[i].color = match ck {
                1 => [0.90, 0.44, 0.20], // Raposinha ruiva aconchegante
                2 => [0.64, 0.42, 0.24], // Cervo da floresta com galhada!
                3 => [0.92, 0.34, 0.22], // Caranguejo costeiro!
                4 => [0.42, 0.30, 0.22], // Javali da floresta em manada!
                _ => [0.95, 0.92, 0.86], // Coelhinho da pradaria
            };
        }
        for i in 0..NUM_FISH {
            s.fish[i].color = match i % 3 {
                0 => [1.0, 0.52, 0.24],  // Koi laranja
                1 => [0.34, 0.90, 0.96], // Peixinho turquesa
                _ => [1.0, 0.86, 0.36],  // Carpa dourada
            };
        }
        s
    }

    #[inline]
    fn rand01(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        x as f32 / u32::MAX as f32
    }

    #[inline]
    fn rand_range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.rand01()
    }

    pub fn update<F>(
        &mut self,
        dt: f32,
        player_pos: Vec3,
        player_speed: f32,
        attract_fireflies: bool,
        cfg: &WorldConfig,
        mut get_block: F,
    ) where
        F: FnMut(IVec3) -> BlockId,
    {
        if !self.initialized {
            self.initialized = true;
            for i in 0..NUM_BIRDS {
                let ang = self.rand_range(0.0, 6.28);
                let dist = self.rand_range(12.0, 42.0);
                let cx = player_pos.x + ang.cos() * dist;
                let cz = player_pos.z + ang.sin() * dist;
                let h = self.rand_range(26.0, 52.0);
                let r = self.rand_range(10.0, 24.0);
                let sp = self.rand_range(0.45, 0.95) * if i % 2 == 0 { 1.0 } else { -1.0 };
                let fp = self.rand_range(0.0, 6.28);
                self.birds[i].center = Vec3::new(cx, h, cz);
                self.birds[i].radius = r;
                self.birds[i].angle = ang;
                self.birds[i].speed = sp;
                self.birds[i].flap_phase = fp;
            }
            for i in 0..NUM_FLUTTERS {
                let ang = self.rand_range(0.0, 6.28);
                let dist = self.rand_range(4.0, 24.0);
                let wx = player_pos.x + ang.cos() * dist;
                let wz = player_pos.z + ang.sin() * dist;
                let (sy, _) = sample_surface_height(wx as i32, wz as i32, cfg);
                let wy = (sy.max(SEA_LEVEL) + 2) as f32 + self.rand_range(0.2, 2.2);
                self.flutters[i].home = Vec3::new(wx, wy, wz);
                self.flutters[i].pos = self.flutters[i].home;
                self.flutters[i].phase = self.rand_range(0.0, 6.28);
            }
            for i in 0..NUM_CRITTERS {
                self.respawn_critter(i, player_pos, cfg);
            }
            self.respawn_perched_flock(player_pos, cfg);
        }

        // 1b) Bando de passarinhos pousados no chão que LEVANTAM VOO EM BANDO quando tu corre perto!
        let mut startle_all = false;
        for i in 0..NUM_PERCHED {
            if !self.perched[i].flying
                && self.perched[i].pos.distance(player_pos) < 7.8
                && player_speed > 2.2
            {
                startle_all = true;
                break;
            }
        }
        for i in 0..NUM_PERCHED {
            if startle_all && !self.perched[i].flying && self.perched[i].pos.distance(player_pos) < 16.0 {
                let away = (self.perched[i].pos - player_pos).normalize_or_zero();
                let jitter_x = self.rand_range(-0.45, 0.45);
                let jitter_z = self.rand_range(-0.45, 0.45);
                let dir = Vec3::new(away.x + jitter_x, 0.72, away.z + jitter_z).normalize();
                self.perched[i].vel = dir * self.rand_range(8.5, 12.5);
                self.perched[i].yaw = dir.x.atan2(dir.z);
                self.perched[i].flying = true;
                self.perched[i].fly_timer = self.rand_range(2.6, 4.0);
            }
            if self.perched[i].flying {
                self.perched[i].pos += self.perched[i].vel * dt;
                self.perched[i].vel.y += 1.6 * dt;
                self.perched[i].flap_phase += dt * 22.0;
                self.perched[i].fly_timer -= dt;
                if self.perched[i].fly_timer <= 0.0 {
                    self.respawn_perched_single(i, player_pos, cfg);
                }
            } else {
                self.perched[i].flap_phase += dt * 4.5;
                if self.perched[i].pos.distance(player_pos) > 42.0 {
                    self.respawn_perched_single(i, player_pos, cfg);
                }
            }
        }

        // 1) Atualiza pássaros voando alto em círculos
        for i in 0..NUM_BIRDS {
            self.birds[i].angle += self.birds[i].speed * dt;
            self.birds[i].flap_phase += dt * 9.5;
            let bpos = Vec3::new(
                self.birds[i].center.x + self.birds[i].angle.cos() * self.birds[i].radius,
                self.birds[i].center.y,
                self.birds[i].center.z + self.birds[i].angle.sin() * self.birds[i].radius,
            );
            if bpos.distance(player_pos) > 78.0 {
                let ang = self.rand_range(0.0, 6.28);
                let dist = self.rand_range(18.0, 44.0);
                let h = self.rand_range(26.0, 56.0);
                self.birds[i].center = Vec3::new(player_pos.x + ang.cos() * dist, h, player_pos.z + ang.sin() * dist);
            }
        }

        // 2) Atualiza borboletas / vaga-lumes (à noite ou com tocha/lanterna, vaga-lumes se aproximam e orbitam o herói!)
        for i in 0..NUM_FLUTTERS {
            self.flutters[i].phase += dt * 3.4;
            let p = self.flutters[i].phase;
            if attract_fireflies && self.flutters[i].home.distance(player_pos) < 16.0 {
                let target_home = player_pos + Vec3::new((p * 0.4 + i as f32).cos() * 2.6, 1.5, (p * 0.4 + i as f32).sin() * 2.6);
                let pull = 1.0 - (-0.85 * dt).exp();
                self.flutters[i].home += (target_home - self.flutters[i].home) * pull;
            }
            let home = self.flutters[i].home;
            self.flutters[i].pos = home
                + Vec3::new(
                    (p * 0.7).sin() * 2.0,
                    (p * 1.9).sin() * 0.50,
                    (p * 0.9).cos() * 2.0,
                );
            if home.distance(player_pos) > 34.0 {
                let ang = self.rand_range(0.0, 6.28);
                let dist = self.rand_range(8.0, 26.0);
                let wx = player_pos.x + ang.cos() * dist;
                let wz = player_pos.z + ang.sin() * dist;
                let (sy, _) = sample_surface_height(wx as i32, wz as i32, cfg);
                let wy = (sy.max(SEA_LEVEL) + 2) as f32 + self.rand_range(0.2, 2.0);
                self.flutters[i].home = Vec3::new(wx, wy, wz);
                self.flutters[i].pos = self.flutters[i].home;
            }
        }

        // 3) Atualiza Coelhos & Raposinhas (saltitam e fogem se o herói corre perto!)
        for i in 0..NUM_CRITTERS {
            let dist_p = self.critters[i].pos.distance(player_pos);
            if dist_p > 46.0 {
                self.respawn_critter(i, player_pos, cfg);
                continue;
            }

            if dist_p < 6.2 && player_speed > 3.2 {
                let away = Vec3::new(
                    self.critters[i].pos.x - player_pos.x,
                    0.0,
                    self.critters[i].pos.z - player_pos.z,
                )
                .normalize_or_zero();
                let flee_spd = if self.critters[i].is_fox { 6.2 } else { 5.4 };
                self.critters[i].vel_xz = away * flee_spd;
                self.critters[i].yaw = away.x.atan2(away.z);
                self.critters[i].scared_timer = 1.8;
            } else if self.critters[i].scared_timer > 0.0 {
                self.critters[i].scared_timer -= dt;
            } else {
                self.critters[i].idle_timer -= dt;
                if self.critters[i].idle_timer <= 0.0 {
                    if self.rand01() > 0.45 {
                        let a = self.rand_range(0.0, 6.28);
                        let spd = if self.critters[i].is_fox { 2.4 } else { 1.8 };
                        self.critters[i].vel_xz = Vec3::new(a.sin() * spd, 0.0, a.cos() * spd);
                        self.critters[i].yaw = a;
                        self.critters[i].idle_timer = self.rand_range(1.2, 2.8);
                    } else {
                        self.critters[i].vel_xz = Vec3::ZERO;
                        self.critters[i].idle_timer = self.rand_range(1.5, 3.6);
                    }
                }
            }

            let speed = self.critters[i].vel_xz.length();
            if speed > 0.1 {
                let nx = self.critters[i].pos.x + self.critters[i].vel_xz.x * dt;
                let nz = self.critters[i].pos.z + self.critters[i].vel_xz.z * dt;
                let (sy, _) = sample_surface_height(nx.floor() as i32, nz.floor() as i32, cfg);
                if sy > SEA_LEVEL {
                    self.critters[i].pos.x = nx;
                    self.critters[i].pos.z = nz;
                    self.critters[i].pos.y += ((sy + 1) as f32 - self.critters[i].pos.y) * (1.0 - (-12.0 * dt).exp());
                    self.critters[i].hop_phase += dt * (6.0 + speed * 1.4);
                } else {
                    self.critters[i].vel_xz = -self.critters[i].vel_xz;
                    self.critters[i].yaw = self.critters[i].vel_xz.x.atan2(self.critters[i].vel_xz.z);
                }
            } else {
                self.critters[i].hop_phase = 0.0;
            }
        }

        // 4) Atualiza Peixes coloridos dentro da água próxima!
        for i in 0..NUM_FISH {
            if !self.fish[i].active || self.fish[i].pos.distance(player_pos) > 38.0 {
                // Tenta achar um bloco de água próximo ao jogador
                let ang = self.rand_range(0.0, 6.28);
                let dist = self.rand_range(5.0, 26.0);
                let wx = (player_pos.x + ang.cos() * dist).floor() as i32;
                let wz = (player_pos.z + ang.sin() * dist).floor() as i32;
                let wy = SEA_LEVEL - 1;
                if get_block(IVec3::new(wx, wy, wz)) == BLOCK_WATER {
                    self.fish[i].pos = Vec3::new(wx as f32 + 0.5, wy as f32 + 0.45, wz as f32 + 0.5);
                    self.fish[i].angle = ang;
                    self.fish[i].speed = self.rand_range(1.4, 2.6);
                    self.fish[i].active = true;
                } else {
                    self.fish[i].active = false;
                }
                continue;
            }
            self.fish[i].angle += dt * 0.65 * if i % 2 == 0 { 1.0 } else { -1.0 };
            let step = Vec3::new(self.fish[i].angle.sin(), 0.0, self.fish[i].angle.cos()) * (self.fish[i].speed * dt);
            let next = self.fish[i].pos + step;
            let cell = IVec3::new(next.x.floor() as i32, next.y.floor() as i32, next.z.floor() as i32);
            if get_block(cell) == BLOCK_WATER {
                self.fish[i].pos = next;
            } else {
                self.fish[i].angle += 2.3;
            }
        }
    }

    fn respawn_perched_flock(&mut self, player_pos: Vec3, cfg: &WorldConfig) {
        let ang = self.rand_range(0.0, 6.28);
        let dist = self.rand_range(11.0, 22.0);
        let cx = player_pos.x + ang.cos() * dist;
        let cz = player_pos.z + ang.sin() * dist;
        for i in 0..NUM_PERCHED {
            let ox = self.rand_range(-3.2, 3.2);
            let oz = self.rand_range(-3.2, 3.2);
            let wx = cx + ox;
            let wz = cz + oz;
            let (sy, _) = sample_surface_height(wx.floor() as i32, wz.floor() as i32, cfg);
            let wy = (sy.max(SEA_LEVEL) + 1) as f32 + 0.10;
            self.perched[i].pos = Vec3::new(wx, wy, wz);
            self.perched[i].vel = Vec3::ZERO;
            self.perched[i].yaw = self.rand_range(0.0, 6.28);
            self.perched[i].flying = false;
            self.perched[i].fly_timer = 0.0;
        }
    }

    fn respawn_perched_single(&mut self, idx: usize, player_pos: Vec3, cfg: &WorldConfig) {
        let ang = self.rand_range(0.0, 6.28);
        let dist = self.rand_range(14.0, 30.0);
        let wx = player_pos.x + ang.cos() * dist;
        let wz = player_pos.z + ang.sin() * dist;
        let (sy, _) = sample_surface_height(wx.floor() as i32, wz.floor() as i32, cfg);
        let wy = (sy.max(SEA_LEVEL) + 1) as f32 + 0.10;
        self.perched[idx].pos = Vec3::new(wx, wy, wz);
        self.perched[idx].vel = Vec3::ZERO;
        self.perched[idx].yaw = self.rand_range(0.0, 6.28);
        self.perched[idx].flying = false;
        self.perched[idx].fly_timer = 0.0;
    }

    fn respawn_critter(&mut self, idx: usize, player_pos: Vec3, cfg: &WorldConfig) {
        let ang = self.rand_range(0.0, 6.28);
        let dist = self.rand_range(10.0, 32.0);
        let wx = player_pos.x + ang.cos() * dist;
        let wz = player_pos.z + ang.sin() * dist;
        let (sy, _) = sample_surface_height(wx.floor() as i32, wz.floor() as i32, cfg);
        let wy = (sy.max(SEA_LEVEL) + 1) as f32;
        self.critters[idx].pos = Vec3::new(wx, wy, wz);
        self.critters[idx].yaw = ang;
        self.critters[idx].vel_xz = Vec3::ZERO;
        self.critters[idx].scared_timer = 0.0;
        self.critters[idx].idle_timer = self.rand_range(0.5, 2.5);
    }

    /// Retorna posição de uma raposinha selvagem próxima (para domar com [F]!).
    pub fn find_nearby_fox(&self, player_pos: Vec3, max_dist: f32) -> Option<Vec3> {
        self.critters
            .iter()
            .find(|c| c.is_fox && c.pos.distance(player_pos) <= max_dist)
            .map(|c| c.pos)
    }

    /// Inspeciona qual animal da fauna passiva está sob a mira do jogador (Target Inspector HUD!)
    pub fn inspect_ray(
        &self,
        origin: Vec3,
        dir: Vec3,
        max_dist: f32,
    ) -> Option<(&'static str, &'static str, Vec3, [f32; 4])> {
        let mut best: Option<(f32, &'static str, &'static str, Vec3, [f32; 4])> = None;
        for c in &self.critters {
            let center = c.pos + Vec3::new(0.0, 0.65, 0.0);
            let to = center - origin;
            let proj = to.dot(dir);
            if proj < 1.2 || proj > max_dist {
                continue;
            }
            let rad = match c.critter_kind {
                2 => 1.35, // Cervo
                4 => 1.20, // Capivara
                _ => 0.95,
            };
            let perp2 = (to - dir * proj).length_squared();
            if perp2 <= rad * rad && best.map(|b| proj < b.0).unwrap_or(true) {
                let (name, mood, col) = match c.critter_kind {
                    1 => ("Wild Meadow Fox", if c.scared_timer > 0.0 { "Startled Fauna" } else { "Curious Fauna  [F] Pet" }, [0.98, 0.56, 0.24, 1.0]),
                    2 => ("Woodland Stag", if c.scared_timer > 0.0 { "Fleeing Fauna" } else { "Timid Forest Fauna" }, [0.88, 0.74, 0.50, 1.0]),
                    3 => ("Shoreline Crab", "Peaceful Coastal Fauna", [0.98, 0.44, 0.30, 1.0]),
                    4 => ("Meadow Capybara", "Chill Friendly Fauna", [0.84, 0.66, 0.44, 1.0]),
                    _ => ("Meadow Rabbit", if c.scared_timer > 0.0 { "Hopping Away" } else { "Peaceful Fauna" }, [0.96, 0.92, 0.84, 1.0]),
                };
                best = Some((proj, name, mood, center, col));
            }
        }
        best.map(|(_, n, m, p, c)| (n, m, p, c))
    }

    pub fn append_to_mesh(
        &self,
        verts: &mut Vec<EntityVertex>,
        indices: &mut Vec<u32>,
        day_factor: f32,
        time_sec: f32,
    ) {
        let is_firefly = day_factor < 0.62;

        // 1) Pássaros no céu
        for b in &self.birds {
            let px = b.center.x + b.angle.cos() * b.radius;
            let pz = b.center.z + b.angle.sin() * b.radius;
            let py = b.center.y + (b.angle * 2.0).sin() * 1.4;
            let tangent_yaw = if b.speed >= 0.0 {
                (-b.angle.sin()).atan2(b.angle.cos())
            } else {
                (b.angle.sin()).atan2(-b.angle.cos())
            };
            let m = Mat4::from_translation(Vec3::new(px, py, pz)) * Mat4::from_rotation_y(tangent_yaw);
            // Corpo + bico
            append_box(verts, indices, m, Vec3::new(0.11, 0.08, 0.24), b.color, 0.0);
            append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.01, 0.28)), Vec3::new(0.04, 0.03, 0.07), [0.98, 0.72, 0.22], 0.0);
            // Asas batendo
            let flap = b.flap_phase.sin() * 0.68;
            let wl = m * Mat4::from_translation(Vec3::new(-0.24, 0.02, 0.0)) * Mat4::from_rotation_z(flap);
            let wr = m * Mat4::from_translation(Vec3::new(0.24, 0.02, 0.0)) * Mat4::from_rotation_z(-flap);
            append_box(verts, indices, wl, Vec3::new(0.22, 0.025, 0.14), b.color, 0.0);
            append_box(verts, indices, wr, Vec3::new(0.22, 0.025, 0.14), b.color, 0.0);
        }

        // 1b) Passarinhos pousados que levantam voo em bando!
        for pb in &self.perched {
            let peck = if pb.flying { 0.0 } else { (pb.flap_phase.sin().max(0.0)) * 0.25 };
            let m = Mat4::from_translation(pb.pos)
                * Mat4::from_rotation_y(pb.yaw)
                * Mat4::from_rotation_x(if pb.flying { -0.25 } else { peck });
            append_box(verts, indices, m, Vec3::new(0.08, 0.065, 0.14), pb.color, 0.0);
            append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.02, 0.16)), Vec3::new(0.03, 0.025, 0.05), [0.98, 0.74, 0.22], 0.0);
            let flap = if pb.flying { pb.flap_phase.sin() * 0.92 } else { 0.12 };
            let wl = m * Mat4::from_translation(Vec3::new(-0.14, 0.02, 0.0)) * Mat4::from_rotation_z(flap);
            let wr = m * Mat4::from_translation(Vec3::new(0.14, 0.02, 0.0)) * Mat4::from_rotation_z(-flap);
            append_box(verts, indices, wl, Vec3::new(0.13, 0.018, 0.09), pb.color, 0.0);
            append_box(verts, indices, wr, Vec3::new(0.13, 0.018, 0.09), pb.color, 0.0);
        }

        // 2) Borboletas (dia) ou Vaga-lumes brilhantes (pôr do sol / noite!)
        for f in &self.flutters {
            let m = Mat4::from_translation(f.pos) * Mat4::from_rotation_y(f.phase * 0.8);
            if is_firefly {
                let pulse = 0.65 + 0.35 * (time_sec * 4.5 + f.phase).sin();
                let col = [1.0 * pulse, 0.88 * pulse, 0.36 * pulse];
                append_box(verts, indices, m, Vec3::splat(0.055), col, 1.0);
            } else {
                let wing = (f.phase * 4.2).sin() * 0.85;
                let wl = m * Mat4::from_translation(Vec3::new(-0.07, 0.0, 0.0)) * Mat4::from_rotation_z(wing);
                let wr = m * Mat4::from_translation(Vec3::new(0.07, 0.0, 0.0)) * Mat4::from_rotation_z(-wing);
                append_box(verts, indices, wl, Vec3::new(0.07, 0.012, 0.06), f.color, 0.25);
                append_box(verts, indices, wr, Vec3::new(0.07, 0.012, 0.06), f.color, 0.25);
            }
        }

        // 3) Coelhos, Raposinhas, Cervos da Floresta, Javalis & Caranguejos no chão!
        for c in &self.critters {
            let hop_y = c.hop_phase.sin().abs()
                * match c.critter_kind {
                    1 => 0.18,
                    2 => 0.14,
                    3 => 0.05,
                    _ => 0.30,
                };
            let m = Mat4::from_translation(c.pos + Vec3::new(0.0, hop_y, 0.0))
                * Mat4::from_rotation_y(c.yaw)
                * Mat4::from_scale(Vec3::splat(1.36));
            if c.critter_kind == 1 {
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.24, 0.0)), Vec3::new(0.15, 0.13, 0.28), c.color, 0.0);
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.36, 0.28)), Vec3::new(0.13, 0.12, 0.14), c.color, 0.0);
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.32, 0.42)), Vec3::new(0.07, 0.06, 0.08), [0.96, 0.94, 0.90], 0.0);
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(-0.08, 0.50, 0.26)), Vec3::new(0.035, 0.07, 0.035), c.color, 0.0);
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.08, 0.50, 0.26)), Vec3::new(0.035, 0.07, 0.035), c.color, 0.0);
                let wag = (time_sec * 6.0 + c.pos.x).sin() * 0.25;
                let tail = m * Mat4::from_translation(Vec3::new(0.0, 0.28, -0.34)) * Mat4::from_rotation_y(wag);
                append_box(verts, indices, tail, Vec3::new(0.09, 0.09, 0.18), c.color, 0.0);
                append_box(verts, indices, tail * Mat4::from_translation(Vec3::new(0.0, 0.0, -0.16)), Vec3::new(0.08, 0.08, 0.09), [0.98, 0.96, 0.94], 0.0);
            } else if c.critter_kind == 2 {
                // Cervo elegante com pernas esguias e galhada!
                for &(lx, lz) in &[(-0.14f32, 0.26f32), (0.14, 0.26), (-0.14, -0.26), (0.14, -0.26)] {
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(lx, 0.34, lz)), Vec3::new(0.055, 0.34, 0.055), [0.46, 0.30, 0.18], 0.0);
                }
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.72, 0.0)), Vec3::new(0.22, 0.20, 0.44), c.color, 0.0);
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.06, 0.34)), Vec3::new(0.11, 0.26, 0.12), c.color, 0.0);
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.28, 0.44)), Vec3::new(0.14, 0.13, 0.22), c.color, 0.0);
                for side in [-1.0f32, 1.0f32] {
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(side * 0.14, 1.54, 0.38)) * Mat4::from_rotation_z(-side * 0.35), Vec3::new(0.035, 0.22, 0.035), [0.84, 0.76, 0.62], 0.0);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(side * 0.26, 1.62, 0.42)), Vec3::new(0.10, 0.03, 0.03), [0.84, 0.76, 0.62], 0.0);
                }
            } else if c.critter_kind == 4 {
                // Capivara serena da floresta/rio (corpo rechonchudo marrom quente, focinho quadrado fofo, orelhinhas arredondadas!)
                let trot = c.hop_phase.sin() * 0.32;
                let breath = (time_sec * 2.4 + c.pos.x).sin() * 0.015;
                let paw_col = [0.30, 0.21, 0.14];
                for &(lx, lz, ph) in &[(-0.15f32, 0.22f32, trot), (0.15, 0.22, -trot), (-0.15, -0.22, -trot), (0.15, -0.22, trot)] {
                    let leg = m * Mat4::from_translation(Vec3::new(lx, 0.18, lz)) * Mat4::from_rotation_x(ph);
                    append_box(verts, indices, leg * Mat4::from_translation(Vec3::new(0.0, -0.09, 0.0)), Vec3::new(0.068, 0.12, 0.068), paw_col, 0.0);
                }
                let fur = [0.58, 0.40, 0.24];
                let fur_dark = [0.42, 0.28, 0.16];
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.37 + breath, 0.0)), Vec3::new(0.24, 0.21, 0.38), fur, 0.0);
                let ch = m * Mat4::from_translation(Vec3::new(0.0, 0.48 + breath, 0.42));
                append_box(verts, indices, ch, Vec3::new(0.16, 0.14, 0.22), fur, 0.0);
                append_box(verts, indices, ch * Mat4::from_translation(Vec3::new(0.0, -0.02, 0.21)), Vec3::new(0.12, 0.09, 0.05), fur_dark, 0.0);
                for side in [-1.0f32, 1.0f32] {
                    append_box(verts, indices, ch * Mat4::from_translation(Vec3::new(side * 0.13, 0.13, -0.08)), Vec3::new(0.042, 0.048, 0.036), fur_dark, 0.0);
                    append_box(verts, indices, ch * Mat4::from_translation(Vec3::new(side * 0.162, 0.04, 0.04)), Vec3::new(0.014, 0.024, 0.030), [0.08, 0.06, 0.06], 0.0);
                }
            } else if c.critter_kind == 3 {
                // Caranguejo costeiro com pinças levantadas!
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.14, 0.0)), Vec3::new(0.22, 0.09, 0.16), c.color, 0.0);
                let snip = (time_sec * 5.5 + c.pos.x).sin() * 0.25;
                for side in [-1.0f32, 1.0f32] {
                    let claw = m * Mat4::from_translation(Vec3::new(side * 0.26, 0.22, 0.14)) * Mat4::from_rotation_x(snip);
                    append_box(verts, indices, claw, Vec3::new(0.09, 0.07, 0.12), [0.98, 0.42, 0.24], 0.08);
                    append_box(verts, indices, m * Mat4::from_translation(Vec3::new(side * 0.08, 0.26, 0.12)), Vec3::splat(0.03), [0.06, 0.06, 0.08], 0.0);
                }
            } else {
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.18, 0.0)), Vec3::new(0.13, 0.13, 0.18), c.color, 0.0);
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.30, 0.16)), Vec3::new(0.11, 0.10, 0.11), c.color, 0.0);
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(-0.06, 0.46, 0.14)), Vec3::new(0.032, 0.11, 0.032), c.color, 0.0);
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.06, 0.46, 0.14)), Vec3::new(0.032, 0.11, 0.032), c.color, 0.0);
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.18, -0.20)), Vec3::splat(0.065), [1.0, 0.98, 0.96], 0.0);
            }
        }

        // 4) Peixes coloridos nadando nos rios/oásis (dando pulinhos alegres fora d'água de vez em quando!)
        for (idx, fi) in self.fish.iter().enumerate() {
            if !fi.active {
                continue;
            }
            let wag = (time_sec * 8.0 + fi.pos.x).sin() * 0.35;
            let cycle = (time_sec * 0.42 + idx as f32 * 1.37) % 1.0;
            let jump_y = if cycle < 0.14 {
                let t = cycle / 0.14;
                (t * std::f32::consts::PI).sin() * 1.15
            } else {
                0.0
            };
            let pitch = if jump_y > 0.05 { -0.45 } else { 0.0 };
            let m = Mat4::from_translation(fi.pos + Vec3::new(0.0, jump_y, 0.0))
                * Mat4::from_rotation_y(fi.angle)
                * Mat4::from_rotation_x(pitch);
            append_box(verts, indices, m, Vec3::new(0.065, 0.08, 0.18), fi.color, 0.15);
            let tail = m * Mat4::from_translation(Vec3::new(0.0, 0.0, -0.22)) * Mat4::from_rotation_y(wag);
            append_box(verts, indices, tail, Vec3::new(0.03, 0.09, 0.09), [1.0, 0.92, 0.72], 0.15);
        }
    }
}
