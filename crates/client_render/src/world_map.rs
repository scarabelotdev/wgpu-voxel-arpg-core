//! Atlas Continental Vivo & Fog-of-War dos 7 Biomas (Small 1.2km / Medium 2.3km / Large 4.0km!).
//! 96x96 células adaptativas por tamanho do mundo, com Zoom 1x/2x/3x no Mapa Grande [M]
//! e alinhamento 100% sincronizado com a bússola (Norte = -Z = Cima, Leste = +X = Direita).

use glam::Vec3;
use world_sim::world_gen::{sample_seed_atlas, sample_surface_height, WorldConfig, WorldSize, SEA_LEVEL};

pub const MAP_GRID: usize = 96;
pub const MINI_GRID: usize = 41;
pub const MINI_STEP: i32 = 4; // 41 * 4 = 164 blocos de diâmetro no radar topográfico local!

pub struct WorldMapState {
    pub size: WorldSize,
    pub step_blocks: i32,
    pub cells: Vec<[f32; 4]>,
    pub explored: Vec<bool>,
    pub mini_cells: Vec<[f32; 4]>,
    pub mini_center_x: i32,
    pub mini_center_z: i32,
    mini_valid: bool,
    pub map_zoom: u8, // Mantido para compatibilidade (1..3)
    pub zoom_f: f32,  // Zoom suave contínuo (1.0x .. 5.0x)
    pub pan_x: f32,   // Centro atual do pan em coordenadas de mundo (X)
    pub pan_z: f32,   // Centro atual do pan em coordenadas de mundo (Z)
}

impl WorldMapState {
    pub fn new(seed: u64, hardmode: bool, size: WorldSize) -> Self {
        let step_blocks = size.map_step_blocks();
        let (cells, _) = sample_seed_atlas(seed, hardmode, size, MAP_GRID, step_blocks);
        let mut s = Self {
            size,
            step_blocks,
            cells,
            explored: vec![false; MAP_GRID * MAP_GRID],
            mini_cells: vec![[0.08, 0.10, 0.14, 1.0]; MINI_GRID * MINI_GRID],
            mini_center_x: 0,
            mini_center_z: 0,
            mini_valid: false,
            map_zoom: 2,
            zoom_f: 2.0,
            pan_x: 0.0,
            pan_z: 0.0,
        };
        s.reveal_around(Vec3::ZERO, 6);
        s
    }

    /// Atualiza o radar topográfico circular local (41x41 com sombreamento de relevo, rios e estradas) apenas quando o herói anda >= 4 blocos!
    pub fn update_local_minimap(&mut self, player_pos: Vec3, cfg: &WorldConfig) {
        let snap_x = (player_pos.x / MINI_STEP as f32).round() as i32 * MINI_STEP;
        let snap_z = (player_pos.z / MINI_STEP as f32).round() as i32 * MINI_STEP;
        if self.mini_valid && snap_x == self.mini_center_x && snap_z == self.mini_center_z {
            return;
        }
        self.mini_center_x = snap_x;
        self.mini_center_z = snap_z;
        self.mini_valid = true;

        let half = (MINI_GRID as i32) / 2;
        let r_max2 = (half + 1) * (half + 1);
        for gz in 0..MINI_GRID {
            let dz = gz as i32 - half;
            for gx in 0..MINI_GRID {
                let dx = gx as i32 - half;
                let idx = gz * MINI_GRID + gx;
                if dx * dx + dz * dz > r_max2 {
                    self.mini_cells[idx] = [0.0, 0.0, 0.0, 0.0];
                    continue;
                }
                let wx = snap_x + dx * MINI_STEP;
                let wz = snap_z + dz * MINI_STEP;
                let (h, biome) = sample_surface_height(wx, wz, cfg);
                let col = if h <= SEA_LEVEL {
                    let d = ((SEA_LEVEL - h) as f32 / 8.0).clamp(0.0, 1.0);
                    [
                        0.12 * (1.0 - d) + 0.04 * d,
                        0.58 * (1.0 - d) + 0.24 * d,
                        0.76 * (1.0 - d) + 0.48 * d,
                        1.0,
                    ]
                } else {
                    let (h_nw, _) = sample_surface_height(wx - MINI_STEP, wz - MINI_STEP, cfg);
                    let slope = ((h - h_nw) as f32 * 0.075).clamp(-0.26, 0.28);
                    let elev = ((h - SEA_LEVEL) as f32 / 46.0).clamp(0.0, 0.22);
                    let shade = (0.94 + slope + elev).clamp(0.62, 1.28);
                    let base = biome.map_color();
                    // Estradas e praça da Vila no Spawn destacadas em pedra quente!
                    let is_road = (wx.abs() <= 4 && wz.abs() <= 44) || (wz.abs() <= 4 && wx.abs() <= 44);
                    if is_road {
                        [0.72 * shade, 0.64 * shade, 0.50 * shade, 1.0]
                    } else {
                        [
                            (base[0] * shade).clamp(0.05, 1.0),
                            (base[1] * shade).clamp(0.05, 1.0),
                            (base[2] * shade).clamp(0.05, 1.0),
                            1.0,
                        ]
                    }
                };
                self.mini_cells[idx] = col;
            }
        }
    }

    pub fn center_on(&mut self, pos: Vec3) {
        self.pan_x = pos.x;
        self.pan_z = pos.z;
    }

    pub fn zoom_by(&mut self, factor: f32) {
        self.zoom_f = (self.zoom_f * factor).clamp(1.0, 5.0);
        self.map_zoom = self.zoom_f.round().clamp(1.0, 5.0) as u8;
    }

    pub fn pan_by_cells(&mut self, dcx: f32, dcz: f32) {
        let half_world = (MAP_GRID as f32 * 0.5) * self.step_blocks as f32;
        self.pan_x = (self.pan_x + dcx * self.step_blocks as f32).clamp(-half_world, half_world);
        self.pan_z = (self.pan_z + dcz * self.step_blocks as f32).clamp(-half_world, half_world);
    }

    pub fn world_to_cell(&self, pos: Vec3) -> (i32, i32) {
        let half = (MAP_GRID as i32) / 2;
        let step = self.step_blocks.max(1) as f32;
        let gx = (pos.x / step).round() as i32 + half;
        let gz = (pos.z / step).round() as i32 + half;
        (gx, gz)
    }

    pub fn reveal_around(&mut self, pos: Vec3, radius_cells: i32) {
        let (cx, cz) = self.world_to_cell(pos);
        let r2 = radius_cells * radius_cells;
        for dz in -radius_cells..=radius_cells {
            for dx in -radius_cells..=radius_cells {
                if dx * dx + dz * dz > r2 {
                    continue;
                }
                let gx = cx + dx;
                let gz = cz + dz;
                if gx >= 0 && gx < MAP_GRID as i32 && gz >= 0 && gz < MAP_GRID as i32 {
                    self.explored[gz as usize * MAP_GRID + gx as usize] = true;
                }
            }
        }
    }

    pub fn explored_percent(&self) -> f32 {
        let count = self.explored.iter().filter(|&&b| b).count();
        (count as f32 / (MAP_GRID * MAP_GRID) as f32) * 100.0
    }

    pub fn export_explored(&self) -> Vec<u16> {
        self.explored
            .iter()
            .enumerate()
            .filter_map(|(i, &b)| if b { Some(i as u16) } else { None })
            .collect()
    }

    pub fn apply_explored(&mut self, cells: &[u16]) {
        for &idx in cells {
            let i = idx as usize;
            if i < self.explored.len() {
                self.explored[i] = true;
            }
        }
    }
}
