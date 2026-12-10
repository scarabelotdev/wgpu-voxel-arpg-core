use crate::blocks::BlockRegistry;
use crate::chunk::{CubicChunk, PackedLight, CHUNK_SIZE};
use std::collections::VecDeque;

const DIRS: [(i32, i32, i32); 6] = [
    (1, 0, 0),
    (-1, 0, 0),
    (0, 1, 0),
    (0, -1, 0),
    (0, 0, 1),
    (0, 0, -1),
];

/// Referências opcionais aos 6 vizinhos para propagar luz RGB e SkyLight através de bordas de chunks.
#[derive(Default)]
pub struct NeighborChunks<'a> {
    pub pos_x: Option<&'a CubicChunk>,
    pub neg_x: Option<&'a CubicChunk>,
    pub pos_y: Option<&'a CubicChunk>,
    pub neg_y: Option<&'a CubicChunk>,
    pub pos_z: Option<&'a CubicChunk>,
    pub neg_z: Option<&'a CubicChunk>,
}

/// Calcula SkyLight vertical + Luz Voxel RGB local (4+4+4+4 bits) via BFS dentro do chunk,
/// puxando também luz RGB e SkyLight das faces dos 6 chunks vizinhos (sem cortes nas bordas!).
pub fn compute_chunk_lighting(
    chunk: &mut CubicChunk,
    registry: &BlockRegistry,
    neighbors: &NeighborChunks<'_>,
) {
    let mut light_grid = Box::new([PackedLight::ZERO; CHUNK_SIZE * CHUNK_SIZE * CHUNK_SIZE]);
    let mut sky_queue: VecDeque<(usize, usize, usize, u8)> = VecDeque::with_capacity(512);
    let mut rgb_queue: VecDeque<(usize, usize, usize, u8, u8, u8)> = VecDeque::with_capacity(256);

    // 1) Passada vertical de SkyLight + detecção de fontes emissivas RGB
    for x in 0..CHUNK_SIZE {
        for z in 0..CHUNK_SIZE {
            let mut sky = match neighbors.pos_y {
                Some(above) => above.get_light(x, 0, z).sky(),
                None => 15,
            };

            for y in (0..CHUNK_SIZE).rev() {
                let id = chunk.get(x, y, z);
                let info = registry.get(id);
                let idx = crate::chunk::local_index(x, y, z);

                if info.is_emissive {
                    let [er, eg, eb] = info.emission;
                    let cur = light_grid[idx];
                    light_grid[idx] = PackedLight::new(
                        cur.r().max(er),
                        cur.g().max(eg),
                        cur.b().max(eb),
                        if info.opaque { 0 } else { sky },
                    );
                    rgb_queue.push_back((x, y, z, er, eg, eb));
                }

                if info.opaque {
                    sky = 0;
                } else {
                    let cur = light_grid[idx];
                    light_grid[idx] = cur.with_sky(cur.sky().max(sky));
                    if sky > 1 {
                        sky_queue.push_back((x, y, z, sky));
                    }
                }
            }
        }
    }

    // 2) Seeding de fronteira (luz RGB e SkyLight atravessando bordas entre chunks vizinhos!)
    let mut seed_border = |x: usize, y: usize, z: usize, nl: PackedLight| {
        if registry.is_opaque(chunk.get(x, y, z)) {
            return;
        }
        let idx = crate::chunk::local_index(x, y, z);
        let cur = light_grid[idx];
        let sr = nl.r().saturating_sub(1);
        let sg = nl.g().saturating_sub(1);
        let sb = nl.b().saturating_sub(1);
        let ssky = nl.sky().saturating_sub(1);

        let nr = cur.r().max(sr);
        let ng = cur.g().max(sg);
        let nb = cur.b().max(sb);
        let nsky = cur.sky().max(ssky);

        if nr > cur.r() || ng > cur.g() || nb > cur.b() {
            light_grid[idx] = PackedLight::new(nr, ng, nb, nsky);
            rgb_queue.push_back((x, y, z, nr, ng, nb));
        } else if nsky > cur.sky() {
            light_grid[idx] = cur.with_sky(nsky);
        }
        if nsky > cur.sky() && nsky > 1 {
            sky_queue.push_back((x, y, z, nsky));
        }
    };

    if let Some(n) = neighbors.neg_x {
        for y in 0..CHUNK_SIZE {
            for z in 0..CHUNK_SIZE {
                seed_border(0, y, z, n.get_light(CHUNK_SIZE - 1, y, z));
            }
        }
    }
    if let Some(n) = neighbors.pos_x {
        for y in 0..CHUNK_SIZE {
            for z in 0..CHUNK_SIZE {
                seed_border(CHUNK_SIZE - 1, y, z, n.get_light(0, y, z));
            }
        }
    }
    if let Some(n) = neighbors.neg_z {
        for y in 0..CHUNK_SIZE {
            for x in 0..CHUNK_SIZE {
                seed_border(x, y, 0, n.get_light(x, y, CHUNK_SIZE - 1));
            }
        }
    }
    if let Some(n) = neighbors.pos_z {
        for y in 0..CHUNK_SIZE {
            for x in 0..CHUNK_SIZE {
                seed_border(x, y, CHUNK_SIZE - 1, n.get_light(x, y, 0));
            }
        }
    }
    if let Some(n) = neighbors.neg_y {
        for z in 0..CHUNK_SIZE {
            for x in 0..CHUNK_SIZE {
                seed_border(x, 0, z, n.get_light(x, CHUNK_SIZE - 1, z));
            }
        }
    }
    if let Some(n) = neighbors.pos_y {
        for z in 0..CHUNK_SIZE {
            for x in 0..CHUNK_SIZE {
                seed_border(x, CHUNK_SIZE - 1, z, n.get_light(x, 0, z));
            }
        }
    }

    // 3) Propagação lateral de SkyLight
    while let Some((x, y, z, level)) = sky_queue.pop_front() {
        if level <= 1 {
            continue;
        }
        let next = level - 1;
        for &(dx, dy, dz) in &DIRS {
            let nx = x as i32 + dx;
            let ny = y as i32 + dy;
            let nz = z as i32 + dz;
            if nx < 0
                || nx >= CHUNK_SIZE as i32
                || ny < 0
                || ny >= CHUNK_SIZE as i32
                || nz < 0
                || nz >= CHUNK_SIZE as i32
            {
                continue;
            }
            let (ux, uy, uz) = (nx as usize, ny as usize, nz as usize);
            if registry.is_opaque(chunk.get(ux, uy, uz)) {
                continue;
            }
            let idx = crate::chunk::local_index(ux, uy, uz);
            let cur = light_grid[idx];
            if cur.sky() < next {
                light_grid[idx] = cur.with_sky(next);
                sky_queue.push_back((ux, uy, uz, next));
            }
        }
    }

    // 4) Propagação BFS de Luz Voxel RGB
    while let Some((x, y, z, r, g, b)) = rgb_queue.pop_front() {
        let nr = r.saturating_sub(1);
        let ng = g.saturating_sub(1);
        let nb = b.saturating_sub(1);
        if nr == 0 && ng == 0 && nb == 0 {
            continue;
        }
        for &(dx, dy, dz) in &DIRS {
            let nx = x as i32 + dx;
            let ny = y as i32 + dy;
            let nz = z as i32 + dz;
            if nx < 0
                || nx >= CHUNK_SIZE as i32
                || ny < 0
                || ny >= CHUNK_SIZE as i32
                || nz < 0
                || nz >= CHUNK_SIZE as i32
            {
                continue;
            }
            let (ux, uy, uz) = (nx as usize, ny as usize, nz as usize);
            if registry.is_opaque(chunk.get(ux, uy, uz)) {
                continue;
            }
            let idx = crate::chunk::local_index(ux, uy, uz);
            let cur = light_grid[idx];
            let updated_r = cur.r().max(nr);
            let updated_g = cur.g().max(ng);
            let updated_b = cur.b().max(nb);
            if updated_r > cur.r() || updated_g > cur.g() || updated_b > cur.b() {
                light_grid[idx] = PackedLight::new(updated_r, updated_g, updated_b, cur.sky());
                rgb_queue.push_back((ux, uy, uz, updated_r, updated_g, updated_b));
            }
        }
    }

    chunk.lights = crate::chunk::LightStorage::Dense(light_grid);
    chunk.try_compact();
}
