use super::*;

pub fn sample_seed_atlas(
    seed: u64,
    hardmode: bool,
    size: WorldSize,
    grid: usize,
    step_blocks: i32,
) -> (Vec<[f32; 4]>, [f32; BIOME_COUNT]) {
    sample_seed_atlas_centered(seed, hardmode, size, grid, step_blocks, 0, 0)
}

pub fn sample_seed_atlas_centered(
    seed: u64,
    hardmode: bool,
    size: WorldSize,
    grid: usize,
    step_blocks: i32,
    center_wx: i32,
    center_wz: i32,
) -> (Vec<[f32; 4]>, [f32; BIOME_COUNT]) {
    let cfg = WorldConfig {
        seed,
        hardmode,
        size,
        ..Default::default()
    };
    let mut cells = Vec::with_capacity(grid * grid);
    let mut counts = [0u32; BIOME_COUNT];
    let mut land_total = 0u32;
    let half = (grid as i32) / 2;
    let anc = BiomeAnchors::new(&cfg);
    for gz in 0..grid {
        for gx in 0..grid {
            let wx = center_wx + (gx as i32 - half) * step_blocks;
            let wz = center_wz + (gz as i32 - half) * step_blocks;
            let (h, biome, _, _) = sample_surface_column_with_anchors(wx, wz, &cfg, &anc);
            let rf = river_factor(wx, wz, &cfg);
            let b_idx = biome.idx();

            let mut col = biome.map_color();
            if h <= SEA_LEVEL - 3 {
                col = [0.09, 0.30, 0.58, 1.0];
            } else if rf > 0.32 || h <= SEA_LEVEL {
                col = [0.22, 0.62, 0.86, 1.0];
            } else {
                counts[b_idx] += 1;
                land_total += 1;
                let shade = (0.86f32 + ((h - SEA_LEVEL) as f32 * 0.008)).clamp(0.74, 1.16);
                col[0] = (col[0] * shade).clamp(0.0, 1.0);
                col[1] = (col[1] * shade).clamp(0.0, 1.0);
                col[2] = (col[2] * shade).clamp(0.0, 1.0);
            }
            cells.push(col);
        }
    }
    let total = land_total.max(1) as f32;
    let mut pcts = [0.0f32; BIOME_COUNT];
    for i in 0..BIOME_COUNT {
        pcts[i] = counts[i] as f32 / total;
    }
    (cells, pcts)
}

/// Célula cartográfica HD para o Globo Interativo 64x64 das telas Select/Create World.
#[derive(Debug, Clone, Copy)]
pub struct HdAtlasCell {
    pub color: [f32; 4],
    pub biome_idx: u8,
    pub is_ocean: bool,
    pub danger_lv: u8,
}

/// Gera o Atlas Cartográfico HD (ex: 64x64) com relevo topográfico sombreado NW->SE,
/// batimetria oceânica (água rasa turquesa -> oceano profundo) e metadados de bioma/perigo para hover interativo!
pub fn sample_seed_atlas_hd(
    seed: u64,
    hardmode: bool,
    size: WorldSize,
    grid: usize,
) -> (Vec<HdAtlasCell>, [f32; BIOME_COUNT], i32) {
    let cfg = WorldConfig {
        seed,
        hardmode,
        size,
        ..Default::default()
    };
    let half = (grid as i32) / 2;
    let step_blocks = ((size.continent_radius() * 1.16) / (half.max(1) as f32))
        .round()
        .max(16.0) as i32;
    let anc = BiomeAnchors::new(&cfg);

    let mut raw: Vec<(i32, Biome, f32)> = Vec::with_capacity(grid * grid);
    for gz in 0..grid {
        for gx in 0..grid {
            let wx = (gx as i32 - half) * step_blocks;
            let wz = (gz as i32 - half) * step_blocks;
            let (h, biome, _, _) = sample_surface_column_with_anchors(wx, wz, &cfg, &anc);
            let rf = river_factor(wx, wz, &cfg);
            raw.push((h, biome, rf));
        }
    }

    let is_water_at = |x: usize, z: usize| -> bool {
        let (h, _, rf) = raw[z * grid + x];
        h <= SEA_LEVEL || rf > 0.36
    };

    let step_m = match cfg.size {
        WorldSize::Small => 95.0,
        WorldSize::Medium => 180.0,
        WorldSize::Large | WorldSize::Infinite => 260.0,
    };
    let hard_bonus = if cfg.hardmode { 3u32 } else { 0u32 };

    let mut cells = Vec::with_capacity(grid * grid);
    let mut counts = [0u32; BIOME_COUNT];
    let mut land_total = 0u32;

    for gz in 0..grid {
        for gx in 0..grid {
            let (h, biome, rf) = raw[gz * grid + gx];
            let wx = ((gx as i32 - half) * step_blocks) as f32;
            let wz = ((gz as i32 - half) * step_blocks) as f32;
            let dist = (wx * wx + wz * wz).sqrt();
            let dist_lv = ((dist - 80.0).max(0.0) / step_m).floor() as u32;
            let danger_lv = (1 + dist_lv + biome.danger_bonus() + hard_bonus).min(50) as u8;
            let b_idx = biome.idx();

            let is_ocean = h <= SEA_LEVEL && rf <= 0.36;
            let is_river = rf > 0.36 && h <= SEA_LEVEL + 4;

            let col = if is_ocean {
                // Batimetria costeira: detecta proximidade de terra em raio 1 e 2 para água rasa turquesa!
                let mut near1 = false;
                let mut near2 = false;
                for dz in -2i32..=2 {
                    for dx in -2i32..=2 {
                        let nx = gx as i32 + dx;
                        let nz = gz as i32 + dz;
                        if nx >= 0 && nz >= 0 && (nx as usize) < grid && (nz as usize) < grid {
                            if !is_water_at(nx as usize, nz as usize) {
                                let d2 = dx * dx + dz * dz;
                                if d2 <= 2 {
                                    near1 = true;
                                } else if d2 <= 5 {
                                    near2 = true;
                                }
                            }
                        }
                    }
                }
                let depth_t = ((SEA_LEVEL - h) as f32 / 14.0).clamp(0.0, 1.0);
                // Sutil grade cartográfica de paralelos/meridianos no mar
                let graticule = if gx % 16 == 0 || gz % 16 == 0 { 0.03 } else { 0.0 };
                if near1 {
                    [0.19 + graticule, 0.55 + graticule, 0.72 + graticule, 1.0]
                } else if near2 {
                    [0.12 + graticule, 0.38 + graticule, 0.59 + graticule, 1.0]
                } else {
                    let r = (0.10 - depth_t * 0.045 + graticule).clamp(0.03, 1.0);
                    let g = (0.27 - depth_t * 0.11 + graticule).clamp(0.08, 1.0);
                    let b = (0.48 - depth_t * 0.17 + graticule).clamp(0.18, 1.0);
                    [r, g, b, 1.0]
                }
            } else if is_river {
                [0.21, 0.60, 0.79, 1.0]
            } else {
                counts[b_idx] += 1;
                land_total += 1;
                let h_l = raw[gz * grid + gx.saturating_sub(1)].0;
                let h_u = raw[gz.saturating_sub(1) * grid + gx].0;
                let slope = ((h - h_l) + (h - h_u)) as f32 * 0.044;
                let hillshade = (1.0 + slope).clamp(0.68, 1.28);
                let elev = (0.89 + (h - SEA_LEVEL) as f32 * 0.0085).clamp(0.80, 1.22);

                // Borda litorânea orgânica quente onde a terra encontra o mar
                let mut coastal = false;
                for &(dx, dz) in &[(-1i32, 0), (1, 0), (0, -1), (0, 1)] {
                    let nx = gx as i32 + dx;
                    let nz = gz as i32 + dz;
                    if nx >= 0 && nz >= 0 && (nx as usize) < grid && (nz as usize) < grid {
                        if raw[nz as usize * grid + nx as usize].0 <= SEA_LEVEL {
                            coastal = true;
                            break;
                        }
                    }
                }
                let mut c = biome.map_color();
                if coastal {
                    c[0] = c[0] * 0.74 + 0.86 * 0.26;
                    c[1] = c[1] * 0.74 + 0.78 * 0.26;
                    c[2] = c[2] * 0.74 + 0.56 * 0.26;
                }
                let m = hillshade * elev;
                [
                    (c[0] * m).clamp(0.0, 1.0),
                    (c[1] * m).clamp(0.0, 1.0),
                    (c[2] * m).clamp(0.0, 1.0),
                    1.0,
                ]
            };

            cells.push(HdAtlasCell {
                color: col,
                biome_idx: b_idx as u8,
                is_ocean,
                danger_lv,
            });
        }
    }

    let total = land_total.max(1) as f32;
    let mut pcts = [0.0f32; BIOME_COUNT];
    for i in 0..BIOME_COUNT {
        pcts[i] = counts[i] as f32 / total;
    }
    (cells, pcts, step_blocks)
}


