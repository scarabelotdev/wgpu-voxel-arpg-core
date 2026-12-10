//! Pool Zero-GC de Partículas Micro-Voxel (quebra de blocos com quique, poeira nos pés, dash e fagulhas).

use glam::{IVec3, Mat4, Vec3};
use voxel_mesh::micro_voxel::append_box;
use voxel_mesh::vertex::EntityVertex;
use world_sim::blocks::{BlockId, BLOCK_AUTUMN_LEAVES, BLOCK_BAMBOO, BLOCK_BLOSSOM_LEAVES, BLOCK_LEAVES, BLOCK_WOOD};
use world_sim::world_gen::Biome;

const MAX_PARTICLES: usize = 512;

#[derive(Clone, Copy)]
struct Particle {
    active: bool,
    pos: Vec3,
    vel: Vec3,
    color: [f32; 3],
    emissive: f32,
    size: f32,
    life: f32,
    max_life: f32,
    gravity: f32,
    rot: f32,
    rot_speed: f32,
}

impl Default for Particle {
    fn default() -> Self {
        Self {
            active: false,
            pos: Vec3::ZERO,
            vel: Vec3::ZERO,
            color: [1.0; 3],
            emissive: 0.0,
            size: 0.1,
            life: 0.0,
            max_life: 1.0,
            gravity: 22.0,
            rot: 0.0,
            rot_speed: 0.0,
        }
    }
}

pub struct ParticlePool {
    items: [Particle; MAX_PARTICLES],
    cursor: usize,
    rng: u32,
}

impl ParticlePool {
    pub fn new() -> Self {
        Self {
            items: [Particle::default(); MAX_PARTICLES],
            cursor: 0,
            rng: 0x5EED_1234,
        }
    }

    #[inline]
    fn rand01(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x as f32) / (u32::MAX as f32)
    }

    #[inline]
    fn rand_range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.rand01()
    }

    fn spawn(&mut self, p: Particle) {
        self.items[self.cursor] = p;
        self.cursor = (self.cursor + 1) % MAX_PARTICLES;
    }

    /// Explode um bloco quebrado em 10 micro-cubos físicos da cor exata do material!
    pub fn spawn_block_break(&mut self, block_pos: IVec3, color: [f32; 3], emissive: bool) {
        let center = Vec3::new(
            block_pos.x as f32 + 0.5,
            block_pos.y as f32 + 0.5,
            block_pos.z as f32 + 0.5,
        );
        for _ in 0..10 {
            let off = Vec3::new(
                self.rand_range(-0.35, 0.35),
                self.rand_range(-0.30, 0.35),
                self.rand_range(-0.35, 0.35),
            );
            let vel = Vec3::new(
                self.rand_range(-3.6, 3.6),
                self.rand_range(2.2, 6.2),
                self.rand_range(-3.6, 3.6),
            );
            let shade = self.rand_range(0.84, 1.12);
            let life = self.rand_range(0.45, 0.85);
            let sz = self.rand_range(0.06, 0.11);
            let rot = self.rand_range(0.0, 6.28);
            let rs = self.rand_range(-8.0, 8.0);
            self.spawn(Particle {
                active: true,
                pos: center + off,
                vel,
                color: [
                    (color[0] * shade).min(1.0),
                    (color[1] * shade).min(1.0),
                    (color[2] * shade).min(1.0),
                ],
                emissive: if emissive { 1.0 } else { 0.0 },
                size: sz,
                life,
                max_life: life,
                gravity: 22.0,
                rot,
                rot_speed: rs,
            });
        }
    }

    /// Poeira sutil nos pés ao correr ou aterrissar.
    pub fn spawn_footstep_dust(&mut self, foot_pos: Vec3, count: usize) {
        for _ in 0..count {
            let vel = Vec3::new(
                self.rand_range(-1.4, 1.4),
                self.rand_range(0.8, 2.2),
                self.rand_range(-1.4, 1.4),
            );
            let life = self.rand_range(0.22, 0.42);
            let sz = self.rand_range(0.045, 0.08);
            let ox = self.rand_range(-0.22, 0.22);
            let oz = self.rand_range(-0.22, 0.22);
            self.spawn(Particle {
                active: true,
                pos: foot_pos + Vec3::new(ox, 0.08, oz),
                vel,
                color: [0.84, 0.82, 0.76],
                emissive: 0.0,
                size: sz,
                life,
                max_life: life,
                gravity: 5.5,
                rot: 0.0,
                rot_speed: 3.0,
            });
        }
    }

    /// Rastro ciano + poeira ao disparar Dash!
    pub fn spawn_dash_burst(&mut self, pos: Vec3, dir: Vec3) {
        for i in 0..8 {
            let cyan = i % 2 == 0;
            let vel = -dir * self.rand_range(2.0, 5.5)
                + Vec3::new(self.rand_range(-1.5, 1.5), self.rand_range(0.4, 2.4), self.rand_range(-1.5, 1.5));
            let life = self.rand_range(0.24, 0.46);
            let sz = self.rand_range(0.05, 0.095);
            let oy = self.rand_range(0.2, 1.3);
            self.spawn(Particle {
                active: true,
                pos: pos + Vec3::new(0.0, oy, 0.0),
                vel,
                color: if cyan { [0.24, 0.86, 1.0] } else { [0.88, 0.72, 0.36] },
                emissive: 1.0,
                size: sz,
                life,
                max_life: life,
                gravity: 3.0,
                rot: 0.0,
                rot_speed: 6.0,
            });
        }
    }

    /// Fagulhas leves subindo da Tocha ou Cristal na mão / Monolito Nexus!
    pub fn spawn_ember_spark(&mut self, origin: Vec3, color: [f32; 3]) {
        let vel = Vec3::new(
            self.rand_range(-0.45, 0.45),
            self.rand_range(0.9, 1.9),
            self.rand_range(-0.45, 0.45),
        );
        let life = self.rand_range(0.45, 0.90);
        let sz = self.rand_range(0.032, 0.055);
        let ox = self.rand_range(-0.08, 0.08);
        let oz = self.rand_range(-0.08, 0.08);
        self.spawn(Particle {
            active: true,
            pos: origin + Vec3::new(ox, 0.12, oz),
            vel,
            color,
            emissive: 1.0,
            size: sz,
            life,
            max_life: life,
            gravity: -0.6, // Sobe suavemente como brasa!
            rot: 0.0,
            rot_speed: 4.0,
        });
    }

    /// Explosão luminosa de faíscas quando um projétil mágico ou flecha acerta o terreno!
    pub fn spawn_magic_impact(&mut self, origin: Vec3, color: [f32; 3], count: usize) {
        for _ in 0..count {
            let vel = Vec3::new(
                self.rand_range(-4.5, 4.5),
                self.rand_range(1.2, 5.2),
                self.rand_range(-4.5, 4.5),
            );
            let life = self.rand_range(0.28, 0.62);
            let sz = self.rand_range(0.045, 0.09);
            let rot = self.rand_range(0.0, 6.28);
            self.spawn(Particle {
                active: true,
                pos: origin,
                vel,
                color,
                emissive: 1.0,
                size: sz,
                life,
                max_life: life,
                gravity: 11.0,
                rot,
                rot_speed: 9.0,
            });
        }
    }

    /// Splash de gotículas cristalinas ao mergulhar ou nadar na água!
    pub fn spawn_water_splash(&mut self, origin: Vec3, count: usize) {
        for _ in 0..count {
            let vel = Vec3::new(
                self.rand_range(-3.2, 3.2),
                self.rand_range(2.6, 6.2),
                self.rand_range(-3.2, 3.2),
            );
            let life = self.rand_range(0.32, 0.68);
            let sz = self.rand_range(0.045, 0.085);
            let ox = self.rand_range(-0.35, 0.35);
            let oz = self.rand_range(-0.35, 0.35);
            let bright = self.rand_range(0.75, 1.0);
            self.spawn(Particle {
                active: true,
                pos: origin + Vec3::new(ox, 0.35, oz),
                vel,
                color: [0.58 * bright, 0.92 * bright, 1.0],
                emissive: 0.35,
                size: sz,
                life,
                max_life: life,
                gravity: 16.0,
                rot: 0.0,
                rot_speed: 5.0,
            });
        }
    }

    /// Fita leve de vento cortando as pontas das asas do Glider!
    pub fn spawn_wingtip_wind(&mut self, origin: Vec3, player_vel: Vec3) {
        let vel = -player_vel * 0.22
            + Vec3::new(
                self.rand_range(-0.35, 0.35),
                self.rand_range(-0.15, 0.35),
                self.rand_range(-0.35, 0.35),
            );
        let life = self.rand_range(0.24, 0.44);
        let sz = self.rand_range(0.032, 0.055);
        self.spawn(Particle {
            active: true,
            pos: origin,
            vel,
            color: [0.92, 0.97, 1.0],
            emissive: 0.85,
            size: sz,
            life,
            max_life: life,
            gravity: -0.5,
            rot: 0.0,
            rot_speed: 3.0,
        });
    }

    /// Espiral ascendente visível dentro de uma Corrente Térmica (Updraft)!
    pub fn spawn_updraft_ribbon(&mut self, center: Vec3, top_y: f32, time_sec: f32) {
        let ang = time_sec * 3.8 + self.rand_range(0.0, 6.28);
        let rad = self.rand_range(1.2, 4.4);
        let y = self.rand_range(center.y, (top_y - 4.0).max(center.y + 4.0));
        let pos = Vec3::new(center.x + ang.cos() * rad, y, center.z + ang.sin() * rad);
        let tangent = Vec3::new(-ang.sin(), 0.0, ang.cos()) * 2.4;
        let vel = tangent + Vec3::new(0.0, self.rand_range(5.5, 9.5), 0.0);
        let is_gold = self.rand01() > 0.55;
        let life = self.rand_range(0.65, 1.25);
        let sz = self.rand_range(0.045, 0.075);
        self.spawn(Particle {
            active: true,
            pos,
            vel,
            color: if is_gold { [1.0, 0.90, 0.62] } else { [0.58, 0.95, 1.0] },
            emissive: 0.95,
            size: sz,
            life,
            max_life: life,
            gravity: -1.8,
            rot: ang,
            rot_speed: 6.0,
        });
    }

    /// Poeira impulsionada na parede ao dar Wall-Jump!
    pub fn spawn_wall_jump_dust(&mut self, pos: Vec3, normal: Vec3) {
        for _ in 0..7 {
            let vel = normal * self.rand_range(1.8, 4.4)
                + Vec3::new(
                    self.rand_range(-1.4, 1.4),
                    self.rand_range(0.8, 3.2),
                    self.rand_range(-1.4, 1.4),
                );
            let life = self.rand_range(0.28, 0.52);
            let sz = self.rand_range(0.05, 0.09);
            self.spawn(Particle {
                active: true,
                pos: pos + Vec3::new(0.0, 0.75, 0.0),
                vel,
                color: [0.95, 0.88, 0.72],
                emissive: 0.4,
                size: sz,
                life,
                max_life: life,
                gravity: 8.0,
                rot: 0.0,
                rot_speed: 6.0,
            });
        }
    }

    /// Clima & partículas atmosféricas sutis por bioma (pétalas/pólen, neve, esporos brilhantes, brasa)!
    pub fn spawn_biome_atmosphere(&mut self, center: Vec3, biome: Biome, day_factor: f32) {
        let ox = self.rand_range(-18.0, 18.0);
        let oz = self.rand_range(-18.0, 18.0);
        match biome {
            Biome::VerdantForest => {
                let is_petal = self.rand01() > 0.45;
                let oy = self.rand_range(1.5, 11.0);
                let vel = Vec3::new(
                    self.rand_range(0.3, 1.1),
                    self.rand_range(-0.65, -0.22),
                    self.rand_range(-0.4, 0.4),
                );
                let life = self.rand_range(2.6, 4.8);
                let sz = if is_petal { self.rand_range(0.045, 0.07) } else { self.rand_range(0.032, 0.05) };
                self.spawn(Particle {
                    active: true,
                    pos: center + Vec3::new(ox, oy, oz),
                    vel,
                    color: if is_petal { [0.98, 0.72, 0.82] } else { [1.0, 0.94, 0.62] },
                    emissive: if day_factor < 0.6 { 0.85 } else { 0.25 },
                    size: sz,
                    life,
                    max_life: life,
                    gravity: 0.05,
                    rot: 0.0,
                    rot_speed: 2.4,
                });
            }
            Biome::AlpinePeaks => {
                let oy = self.rand_range(5.0, 16.0);
                let vel = Vec3::new(
                    self.rand_range(-0.8, 0.8),
                    self.rand_range(-1.9, -1.0),
                    self.rand_range(-0.8, 0.8),
                );
                let life = self.rand_range(2.8, 5.2);
                let sz = self.rand_range(0.045, 0.075);
                self.spawn(Particle {
                    active: true,
                    pos: center + Vec3::new(ox, oy, oz),
                    vel,
                    color: [0.96, 0.98, 1.0],
                    emissive: 0.35,
                    size: sz,
                    life,
                    max_life: life,
                    gravity: 0.0,
                    rot: 0.0,
                    rot_speed: 1.6,
                });
            }
            Biome::MushroomGrove => {
                let oy = self.rand_range(0.4, 6.5);
                let vel = Vec3::new(
                    self.rand_range(-0.35, 0.35),
                    self.rand_range(0.35, 0.95),
                    self.rand_range(-0.35, 0.35),
                );
                let life = self.rand_range(2.5, 4.5);
                let sz = self.rand_range(0.04, 0.068);
                let is_cyan = self.rand01() > 0.4;
                self.spawn(Particle {
                    active: true,
                    pos: center + Vec3::new(ox, oy, oz),
                    vel,
                    color: if is_cyan { [0.36, 0.96, 0.96] } else { [0.96, 0.56, 0.84] },
                    emissive: 1.0,
                    size: sz,
                    life,
                    max_life: life,
                    gravity: -0.05,
                    rot: 0.0,
                    rot_speed: 2.0,
                });
            }
            Biome::SunlitDesert => {
                let oy = self.rand_range(0.5, 5.0);
                let vel = Vec3::new(
                    self.rand_range(1.6, 3.2),
                    self.rand_range(-0.2, 0.3),
                    self.rand_range(-0.5, 0.5),
                );
                let life = self.rand_range(1.4, 2.6);
                let sz = self.rand_range(0.032, 0.052);
                self.spawn(Particle {
                    active: true,
                    pos: center + Vec3::new(ox, oy, oz),
                    vel,
                    color: [0.96, 0.84, 0.56],
                    emissive: 0.1,
                    size: sz,
                    life,
                    max_life: life,
                    gravity: 0.0,
                    rot: 0.0,
                    rot_speed: 3.0,
                });
            }
            Biome::VoidCorruption => {
                let oy = self.rand_range(0.3, 6.0);
                let vel = Vec3::new(
                    self.rand_range(-0.5, 0.5),
                    self.rand_range(0.8, 2.0),
                    self.rand_range(-0.5, 0.5),
                );
                let life = self.rand_range(1.8, 3.4);
                let sz = self.rand_range(0.038, 0.062);
                let is_ember = self.rand01() > 0.35;
                self.spawn(Particle {
                    active: true,
                    pos: center + Vec3::new(ox, oy, oz),
                    vel,
                    color: if is_ember { [1.0, 0.54, 0.22] } else { [0.92, 0.28, 0.46] },
                    emissive: 1.0,
                    size: sz,
                    life,
                    max_life: life,
                    gravity: -0.25,
                    rot: 0.0,
                    rot_speed: 4.0,
                });
            }
            Biome::AutumnForest => {
                // Folhas de Outono (carmesim, laranja e dourado) planando suavemente no vento!
                let oy = self.rand_range(3.5, 11.0);
                let vel = Vec3::new(
                    self.rand_range(0.6, 1.8),
                    self.rand_range(-1.1, -0.5),
                    self.rand_range(-0.5, 0.7),
                );
                let life = self.rand_range(2.8, 5.0);
                let sz = self.rand_range(0.055, 0.085);
                let pick = self.rand01();
                let col = if pick < 0.35 {
                    [0.92, 0.28, 0.16]
                } else if pick < 0.72 {
                    [0.98, 0.56, 0.16]
                } else {
                    [0.98, 0.80, 0.24]
                };
                let rot = self.rand_range(0.0, 6.28);
                self.spawn(Particle {
                    active: true,
                    pos: center + Vec3::new(ox, oy, oz),
                    vel,
                    color: col,
                    emissive: 0.05,
                    size: sz,
                    life,
                    max_life: life,
                    gravity: 0.08,
                    rot,
                    rot_speed: 3.4,
                });
            }
            Biome::SakuraValley => {
                // Chuva suave de pétalas rosa Sakura flutuando pelo vale de bambu!
                let oy = self.rand_range(2.5, 10.5);
                let vel = Vec3::new(
                    self.rand_range(0.8, 2.1),
                    self.rand_range(-0.95, -0.35),
                    self.rand_range(-0.4, 0.8),
                );
                let life = self.rand_range(3.0, 5.2);
                let sz = self.rand_range(0.045, 0.072);
                let col = if self.rand01() > 0.35 {
                    [0.98, 0.66, 0.78]
                } else {
                    [1.0, 0.84, 0.90]
                };
                let rot = self.rand_range(0.0, 6.28);
                self.spawn(Particle {
                    active: true,
                    pos: center + Vec3::new(ox, oy, oz),
                    vel,
                    color: col,
                    emissive: 0.12,
                    size: sz,
                    life,
                    max_life: life,
                    gravity: 0.05,
                    rot,
                    rot_speed: 3.8,
                });
            }
            Biome::HauntedBog => {
                // Vagalumes esmeralda-dourados + esporos místicos flutuando vivos pelo pântano!
                for k in 0..2 {
                    let bx = self.rand_range(-16.0, 16.0);
                    let bz = self.rand_range(-16.0, 16.0);
                    let oy = self.rand_range(0.5, 5.2);
                    let vel = Vec3::new(
                        self.rand_range(-0.45, 0.45),
                        self.rand_range(0.15, 0.58),
                        self.rand_range(-0.45, 0.45),
                    );
                    let life = self.rand_range(2.6, 5.2);
                    let sz = self.rand_range(0.045, 0.078);
                    let col = if k == 0 { [0.36, 0.98, 0.64] } else { [0.98, 0.86, 0.36] };
                    self.spawn(Particle {
                        active: true,
                        pos: center + Vec3::new(bx, oy, bz),
                        vel,
                        color: col,
                        emissive: 1.0,
                        size: sz,
                        life,
                        max_life: life,
                        gravity: -0.04,
                        rot: 0.0,
                        rot_speed: 1.6,
                    });
                }
            }
            Biome::TropicalJungle => {
                // Folhinhas tropicais & esporos dourados filtrados pelo dossel da selva!
                let oy = self.rand_range(2.5, 11.5);
                let vel = Vec3::new(
                    self.rand_range(-0.6, 0.9),
                    self.rand_range(-0.75, -0.25),
                    self.rand_range(-0.6, 0.6),
                );
                let life = self.rand_range(2.4, 4.4);
                let sz = self.rand_range(0.04, 0.068);
                let gold_spark = self.rand01() > 0.65;
                self.spawn(Particle {
                    active: true,
                    pos: center + Vec3::new(ox, oy, oz),
                    vel,
                    color: if gold_spark { [0.98, 0.92, 0.46] } else { [0.22, 0.84, 0.36] },
                    emissive: if gold_spark { 0.8 } else { 0.05 },
                    size: sz,
                    life,
                    max_life: life,
                    gravity: 0.04,
                    rot: 0.0,
                    rot_speed: 2.6,
                });
            }
            Biome::CrystalBadlands => {
                // Poeira quente de terracota + centelhas prismáticas dos cristais!
                let oy = self.rand_range(0.5, 6.0);
                let vel = Vec3::new(
                    self.rand_range(1.2, 2.5),
                    self.rand_range(-0.15, 0.45),
                    self.rand_range(-0.5, 0.5),
                );
                let life = self.rand_range(1.6, 3.0);
                let sz = self.rand_range(0.036, 0.062);
                let is_crys = self.rand01() > 0.68;
                self.spawn(Particle {
                    active: true,
                    pos: center + Vec3::new(ox, oy, oz),
                    vel,
                    color: if is_crys { [0.46, 0.94, 1.0] } else { [0.88, 0.48, 0.28] },
                    emissive: if is_crys { 0.95 } else { 0.05 },
                    size: sz,
                    life,
                    max_life: life,
                    gravity: 0.0,
                    rot: 0.0,
                    rot_speed: 3.2,
                });
            }
            Biome::FrozenGlacier => {
                // Cristais de neve glacial + brilho ciano/esmeralda da Aurora!
                let oy = self.rand_range(4.0, 15.0);
                let vel = Vec3::new(
                    self.rand_range(-1.1, 1.1),
                    self.rand_range(-1.6, -0.7),
                    self.rand_range(-1.1, 1.1),
                );
                let life = self.rand_range(2.8, 5.0);
                let sz = self.rand_range(0.042, 0.076);
                let aurora = self.rand01() > 0.72;
                self.spawn(Particle {
                    active: true,
                    pos: center + Vec3::new(ox, oy, oz),
                    vel,
                    color: if aurora { [0.44, 0.96, 0.92] } else { [0.86, 0.96, 1.0] },
                    emissive: if aurora { 0.95 } else { 0.35 },
                    size: sz,
                    life,
                    max_life: life,
                    gravity: 0.0,
                    rot: 0.0,
                    rot_speed: 2.0,
                });
            }
            Biome::VolcanicCaldera => {
                // Brasas vivas e cinzas vulcânicas subindo da caldeira!
                let oy = self.rand_range(0.3, 6.5);
                let vel = Vec3::new(
                    self.rand_range(-0.7, 0.7),
                    self.rand_range(1.1, 2.6),
                    self.rand_range(-0.7, 0.7),
                );
                let life = self.rand_range(1.8, 3.6);
                let sz = self.rand_range(0.04, 0.072);
                let ember = self.rand01() > 0.30;
                self.spawn(Particle {
                    active: true,
                    pos: center + Vec3::new(ox, oy, oz),
                    vel,
                    color: if ember { [1.0, 0.44, 0.14] } else { [0.36, 0.34, 0.38] },
                    emissive: if ember { 1.0 } else { 0.0 },
                    size: sz,
                    life,
                    max_life: life,
                    gravity: -0.32,
                    rot: 0.0,
                    rot_speed: 4.5,
                });
            }
        }
    }

    /// Fumaça de cubinhos aconchegante + fagulhas quentes subindo de uma Fogueira acesa!
    pub fn spawn_campfire_smoke(&mut self, origin: Vec3) {
        let ox = self.rand_range(-0.22, 0.22);
        let oz = self.rand_range(-0.22, 0.22);
        let life = self.rand_range(1.8, 3.2);
        let sz = self.rand_range(0.14, 0.24);
        let shade = self.rand_range(0.62, 0.80);
        let vx = self.rand_range(-0.25, 0.45);
        let vy = self.rand_range(1.3, 2.2);
        let vz = self.rand_range(-0.25, 0.25);
        self.spawn(Particle {
            active: true,
            pos: origin + Vec3::new(ox, 0.2, oz),
            vel: Vec3::new(vx, vy, vz),
            color: [shade, shade, shade + 0.04],
            emissive: 0.0,
            size: sz,
            life,
            max_life: life,
            gravity: -0.15,
            rot: 0.0,
            rot_speed: 1.4,
        });
        if self.rand01() > 0.45 {
            let sx = self.rand_range(-0.28, 0.28);
            let szp = self.rand_range(-0.28, 0.28);
            let svy = self.rand_range(2.0, 3.8);
            let slife = self.rand_range(0.55, 1.1);
            self.spawn(Particle {
                active: true,
                pos: origin + Vec3::new(sx, 0.15, szp),
                vel: Vec3::new(sx * 1.4, svy, szp * 1.4),
                color: [1.0, 0.68, 0.22],
                emissive: 1.0,
                size: 0.042,
                life: slife,
                max_life: slife,
                gravity: -0.4,
                rot: 0.0,
                rot_speed: 5.0,
            });
        }
    }

    /// Chuva leve aconchegante caindo ao redor do jogador/câmera!
    pub fn spawn_rain_drops(&mut self, center: Vec3, count: usize) {
        for _ in 0..count {
            let ox = self.rand_range(-18.0, 18.0);
            let oz = self.rand_range(-18.0, 18.0);
            let oy = self.rand_range(8.0, 16.0);
            let life = self.rand_range(0.55, 0.95);
            self.spawn(Particle {
                active: true,
                pos: center + Vec3::new(ox, oy, oz),
                vel: Vec3::new(-1.8, -22.0, -0.7),
                color: [0.76, 0.90, 1.0],
                emissive: 0.45,
                size: 0.038,
                life,
                max_life: life,
                gravity: 6.0,
                rot: 0.0,
                rot_speed: 0.0,
            });
        }
    }

    /// Nevasca suave para Picos Alpinos quando o clima chuvoso está ativo!
    pub fn spawn_snow_storm(&mut self, center: Vec3, count: usize) {
        for _ in 0..count {
            let ox = self.rand_range(-18.0, 18.0);
            let oz = self.rand_range(-18.0, 18.0);
            let oy = self.rand_range(6.0, 14.0);
            let life = self.rand_range(2.2, 3.8);
            let vx = self.rand_range(-1.4, -0.4);
            let vy = self.rand_range(-2.6, -1.5);
            let vz = self.rand_range(-0.6, 0.6);
            let sz = self.rand_range(0.045, 0.075);
            self.spawn(Particle {
                active: true,
                pos: center + Vec3::new(ox, oy, oz),
                vel: Vec3::new(vx, vy, vz),
                color: [0.96, 0.98, 1.0],
                emissive: 0.35,
                size: sz,
                life,
                max_life: life,
                gravity: 0.1,
                rot: 0.0,
                rot_speed: 2.5,
            });
        }
    }

    /// Chuva de folhas/pétalas caindo quando um golpe, flecha ou magia acerta uma árvore!
    pub fn spawn_leaf_burst(&mut self, origin: Vec3, hit_block: BlockId, count: usize) {
        let palette: [[f32; 3]; 3] = match hit_block {
            BLOCK_BLOSSOM_LEAVES => [
                [0.98, 0.64, 0.78],
                [1.00, 0.80, 0.88],
                [0.88, 0.44, 0.64],
            ],
            BLOCK_AUTUMN_LEAVES => [
                [0.92, 0.28, 0.16],
                [0.98, 0.56, 0.16],
                [0.98, 0.80, 0.24],
            ],
            BLOCK_LEAVES | BLOCK_BAMBOO | BLOCK_WOOD => [
                [0.28, 0.68, 0.30],
                [0.44, 0.78, 0.34],
                [0.20, 0.52, 0.24],
            ],
            _ => return,
        };
        for i in 0..count {
            let ox = self.rand_range(-0.9, 0.9);
            let oy = self.rand_range(-0.3, 0.8);
            let oz = self.rand_range(-0.9, 0.9);
            let vx = self.rand_range(-2.2, 2.2);
            let vy = self.rand_range(-0.4, 2.4);
            let vz = self.rand_range(-2.2, 2.2);
            let life = self.rand_range(1.6, 3.0);
            let sz = self.rand_range(0.055, 0.095);
            let rot = self.rand_range(0.0, 6.28);
            self.spawn(Particle {
                active: true,
                pos: origin + Vec3::new(ox, oy, oz),
                vel: Vec3::new(vx, vy, vz),
                color: palette[i % 3],
                emissive: 0.06,
                size: sz,
                life,
                max_life: life,
                gravity: 1.6,
                rot,
                rot_speed: 5.5,
            });
        }
    }

    /// Pegada temporária deixada na areia ou na neve ao caminhar!
    pub fn spawn_footprint(&mut self, pos: Vec3, yaw: f32, right_foot: bool, is_snow: bool) {
        let side = if right_foot { 0.14 } else { -0.14 };
        let right = Vec3::new(-yaw.cos(), 0.0, yaw.sin());
        let p = Vec3::new(pos.x, pos.y + 0.03, pos.z) + right * side;
        let col = if is_snow { [0.74, 0.80, 0.90] } else { [0.68, 0.56, 0.36] };
        self.spawn(Particle {
            active: true,
            pos: p,
            vel: Vec3::ZERO,
            color: col,
            emissive: 0.0,
            size: 0.095,
            life: 4.8,
            max_life: 4.8,
            gravity: 0.0,
            rot: yaw,
            rot_speed: 0.0,
        });
    }

    /// Anel espumante que se abre na superfície da água ao pisar/correr no raso!
    pub fn spawn_water_ripple(&mut self, pos: Vec3) {
        for k in 0..8 {
            let ang = (k as f32) * (std::f32::consts::TAU / 8.0);
            let dir = Vec3::new(ang.cos(), 0.0, ang.sin());
            self.spawn(Particle {
                active: true,
                pos: Vec3::new(pos.x, pos.y + 0.08, pos.z) + dir * 0.22,
                vel: dir * 1.65,
                color: [0.82, 0.96, 1.0],
                emissive: 0.45,
                size: 0.055,
                life: 0.52,
                max_life: 0.52,
                gravity: 0.0,
                rot: ang,
                rot_speed: 0.0,
            });
        }
    }

    pub fn update<F>(&mut self, dt: f32, mut is_solid: F)
    where
        F: FnMut(IVec3) -> bool,
    {
        for p in &mut self.items {
            if !p.active {
                continue;
            }
            p.life -= dt;
            if p.life <= 0.0 {
                p.active = false;
                continue;
            }
            p.vel.y -= p.gravity * dt;
            let next = p.pos + p.vel * dt;
            let cell = IVec3::new(next.x.floor() as i32, next.y.floor() as i32, next.z.floor() as i32);
            if p.gravity > 0.0 && is_solid(cell) {
                p.vel.y = -p.vel.y * 0.35;
                p.vel.x *= 0.65;
                p.vel.z *= 0.65;
            } else {
                p.pos = next;
            }
            p.rot += p.rot_speed * dt;
        }
    }

    pub fn append_to_mesh(&self, verts: &mut Vec<EntityVertex>, indices: &mut Vec<u32>) {
        for p in &self.items {
            if !p.active {
                continue;
            }
            let s = p.size * (p.life / p.max_life).clamp(0.15, 1.0);
            let m = Mat4::from_translation(p.pos)
                * Mat4::from_rotation_y(p.rot)
                * Mat4::from_rotation_x(p.rot * 0.7);
            append_box(verts, indices, m, Vec3::splat(s), p.color, p.emissive);
        }
    }
}
