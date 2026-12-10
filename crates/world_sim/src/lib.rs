pub mod blocks;
pub mod chunk;
pub mod lighting;
pub mod noise;
pub mod physics;
pub mod profile;
pub mod raycast;
pub mod world_gen;

use blocks::{BlockId, BlockRegistry, BLOCK_AIR, BLOCK_WATER};
use chunk::{
    padded_index, ChunkCoord, ChunkSnapshot, CubicChunk, PackedLight, CHUNK_SIZE, CHUNK_SIZE_I32,
    PADDED_VOLUME,
};
use glam::{IVec3, Vec3};
use lighting::{compute_chunk_lighting, NeighborChunks};
use physics::{collides_aabb, PlayerState};
use std::collections::{HashMap, HashSet};
use world_gen::{generate_chunk, sample_surface_height, Biome, WorldConfig};

pub struct WorldSim {
    pub config: WorldConfig,
    pub registry: BlockRegistry,
    pub chunks: HashMap<ChunkCoord, CubicChunk>,
    pub player: PlayerState,
    pub dirty_mesh_queue: HashSet<ChunkCoord>,
    pub modified_chunks: HashSet<ChunkCoord>,
    /// Edições persistidas por chunk (reaplicadas automaticamente ao carregar/regenerar chunks e enviadas no Co-op!).
    pub persisted_edits: HashMap<ChunkCoord, Vec<(u8, u8, u8, BlockId)>>,
    pub all_edits: HashMap<(i32, i32, i32), BlockId>,
}

impl WorldSim {
    pub fn new(config: WorldConfig, registry: BlockRegistry) -> Self {
        let (spawn_y, _) = sample_surface_height(0, 0, &config);
        let player = PlayerState::new(Vec3::new(0.5, (spawn_y + 2) as f32, 0.5));
        Self {
            config,
            registry,
            chunks: HashMap::new(),
            player,
            dirty_mesh_queue: HashSet::new(),
            modified_chunks: HashSet::new(),
            persisted_edits: HashMap::new(),
            all_edits: HashMap::new(),
        }
    }

    /// Carrega lista de edições salvas (ou recebidas do Host Co-op) e reaplica nos chunks já carregados.
    pub fn load_block_edits(&mut self, edits: &[(i32, i32, i32, BlockId)]) {
        self.persisted_edits.clear();
        self.all_edits.clear();
        let mut touched_chunks = HashSet::new();
        for &(x, y, z, block_id) in edits {
            self.all_edits.insert((x, y, z), block_id);
            let (coord, lx, ly, lz) = ChunkCoord::from_world_pos(x, y, z);
            let entry = self.persisted_edits.entry(coord).or_default();
            if let Some(existing) = entry
                .iter_mut()
                .find(|e| e.0 == lx as u8 && e.1 == ly as u8 && e.2 == lz as u8)
            {
                existing.3 = block_id;
            } else {
                entry.push((lx as u8, ly as u8, lz as u8, block_id));
            }
            if let Some(chunk) = self.chunks.get_mut(&coord) {
                chunk.set(lx, ly, lz, block_id);
                chunk.modified_by_player = true;
                touched_chunks.insert(coord);
            }
            self.modified_chunks.insert(coord);
        }
        for c in touched_chunks {
            self.relight_column(c);
            self.dirty_mesh_queue.insert(c);
        }
    }

    pub fn export_block_edits(&self) -> Vec<(i32, i32, i32, BlockId)> {
        let mut out: Vec<(i32, i32, i32, BlockId)> = self
            .all_edits
            .iter()
            .map(|(&(x, y, z), &b)| (x, y, z, b))
            .collect();
        out.sort_unstable();
        out
    }

    pub fn ensure_chunk(&mut self, coord: ChunkCoord) -> bool {
        if self.chunks.contains_key(&coord) {
            return false;
        }
        let mut chunk = generate_chunk(coord, &self.config);
        if let Some(edits) = self.persisted_edits.get(&coord) {
            for &(lx, ly, lz, block_id) in edits {
                chunk.set(lx as usize, ly as usize, lz as usize, block_id);
            }
            chunk.modified_by_player = true;
        }
        self.compute_lighting_with_neighbors(&mut chunk, coord);
        let has_geom = !chunk.is_empty();

        // Detecta em ~2us se há luz RGB forte nas bordas (para eliminar costuras de luz sem re-iluminar chunks vazios!)
        let mut need_relight = [false; 4]; // 0:+x, 1:-x, 2:+z, 3:-z
        let mut casts_sky_shadow_down = false;
        if has_geom {
            if coord.y > 0 {
                'sky_chk: for z in 0..CHUNK_SIZE {
                    for x in 0..CHUNK_SIZE {
                        if chunk.get_light(x, 0, z).sky() < 15 {
                            casts_sky_shadow_down = true;
                            break 'sky_chk;
                        }
                    }
                }
            }
            for y in 0..CHUNK_SIZE {
                for i in 0..CHUNK_SIZE {
                    let lpx = chunk.get_light(CHUNK_SIZE - 1, y, i);
                    if lpx.r() > 3 || lpx.g() > 3 || lpx.b() > 3 {
                        need_relight[0] = true;
                    }
                    let lnx = chunk.get_light(0, y, i);
                    if lnx.r() > 3 || lnx.g() > 3 || lnx.b() > 3 {
                        need_relight[1] = true;
                    }
                    let lpz = chunk.get_light(i, y, CHUNK_SIZE - 1);
                    if lpz.r() > 3 || lpz.g() > 3 || lpz.b() > 3 {
                        need_relight[2] = true;
                    }
                    let lnz = chunk.get_light(i, y, 0);
                    if lnz.r() > 3 || lnz.g() > 3 || lnz.b() > 3 {
                        need_relight[3] = true;
                    }
                }
            }
        }
        self.chunks.insert(coord, chunk);

        if has_geom {
            self.dirty_mesh_queue.insert(coord);
        }

        // Relight inteligente só nos vizinhos realmente afetados (sombra de ilha acima + luz RGB na borda!)
        let relight_offsets: [(i32, i32, i32, bool); 5] = [
            (0, -1, 0, casts_sky_shadow_down),
            (1, 0, 0, need_relight[0]),
            (-1, 0, 0, need_relight[1]),
            (0, 0, 1, need_relight[2]),
            (0, 0, -1, need_relight[3]),
        ];
        for (dx, dy, dz, should_relight) in relight_offsets {
            if !should_relight {
                continue;
            }
            let n = ChunkCoord::new(coord.x + dx, coord.y + dy, coord.z + dz);
            if self.chunks.get(&n).is_some_and(|c| !c.is_empty()) {
                if let Some(mut nc) = self.chunks.remove(&n) {
                    self.compute_lighting_with_neighbors(&mut nc, n);
                    self.chunks.insert(n, nc);
                    self.dirty_mesh_queue.insert(n);
                }
            }
        }

        for &(dx, dy, dz) in &[
            (1, 0, 0),
            (-1, 0, 0),
            (0, 1, 0),
            (0, -1, 0),
            (0, 0, 1),
            (0, 0, -1),
        ] {
            let n = ChunkCoord::new(coord.x + dx, coord.y + dy, coord.z + dz);
            if let Some(nc) = self.chunks.get(&n) {
                if !nc.is_empty() {
                    self.dirty_mesh_queue.insert(n);
                }
            }
        }
        true
    }

    fn compute_lighting_with_neighbors(&self, chunk: &mut CubicChunk, coord: ChunkCoord) {
        let neighbors = NeighborChunks {
            pos_x: self.chunks.get(&ChunkCoord::new(coord.x + 1, coord.y, coord.z)),
            neg_x: self.chunks.get(&ChunkCoord::new(coord.x - 1, coord.y, coord.z)),
            pos_y: self.chunks.get(&ChunkCoord::new(coord.x, coord.y + 1, coord.z)),
            neg_y: self.chunks.get(&ChunkCoord::new(coord.x, coord.y - 1, coord.z)),
            pos_z: self.chunks.get(&ChunkCoord::new(coord.x, coord.y, coord.z + 1)),
            neg_z: self.chunks.get(&ChunkCoord::new(coord.x, coord.y, coord.z - 1)),
        };
        compute_chunk_lighting(chunk, &self.registry, &neighbors);
    }

    pub fn get_block(&self, pos: IVec3) -> BlockId {
        let (coord, lx, ly, lz) = ChunkCoord::from_world_pos(pos.x, pos.y, pos.z);
        self.chunks
            .get(&coord)
            .map_or(BLOCK_AIR, |c| c.get(lx, ly, lz))
    }

    pub fn is_solid(&self, pos: IVec3) -> bool {
        self.registry.is_solid(self.get_block(pos))
    }

    pub fn current_biome(&self) -> Biome {
        let px = self.player.position.x.floor() as i32;
        let pz = self.player.position.z.floor() as i32;
        world_gen::sample_biome(px, pz, &self.config)
    }

    pub fn try_break_block(&mut self, pos: IVec3) -> bool {
        let id = self.get_block(pos);
        if id == BLOCK_AIR {
            return false;
        }
        let info = self.registry.get(id);
        if info.pickaxe_tier > self.player.pickaxe_tier {
            return false;
        }
        self.set_block(pos, BLOCK_AIR);
        true
    }

    pub fn try_place_block(&mut self, pos: IVec3, block_id: BlockId) -> bool {
        if block_id == BLOCK_AIR || self.get_block(pos) != BLOCK_AIR {
            return false;
        }
        // Não permite colocar bloco sólido colidindo dentro do corpo do jogador
        let foot = self.player.position;
        if self.registry.is_solid(block_id) {
            let overlaps = collides_aabb(foot, &mut |p| p == pos);
            if overlaps {
                return false;
            }
        }
        self.set_block(pos, block_id);
        true
    }

    pub fn set_block(&mut self, pos: IVec3, block_id: BlockId) {
        let (coord, lx, ly, lz) = ChunkCoord::from_world_pos(pos.x, pos.y, pos.z);
        self.ensure_chunk(coord);
        if let Some(chunk) = self.chunks.get_mut(&coord) {
            chunk.set(lx, ly, lz, block_id);
            chunk.modified_by_player = true;
        }
        self.modified_chunks.insert(coord);
        self.all_edits.insert((pos.x, pos.y, pos.z), block_id);
        let list = self.persisted_edits.entry(coord).or_default();
        if let Some(existing) = list
            .iter_mut()
            .find(|e| e.0 == lx as u8 && e.1 == ly as u8 && e.2 == lz as u8)
        {
            existing.3 = block_id;
        } else {
            list.push((lx as u8, ly as u8, lz as u8, block_id));
        }

        // Recalcula luz no chunk editado e no chunk diretamente abaixo (para SkyLight)
        self.relight_column(coord);
        self.dirty_mesh_queue.insert(coord);

        // Marca vizinhos se editou na borda (para AO e face culling exatos)
        if lx == 0 {
            self.dirty_mesh_queue
                .insert(ChunkCoord::new(coord.x - 1, coord.y, coord.z));
        } else if lx == CHUNK_SIZE - 1 {
            self.dirty_mesh_queue
                .insert(ChunkCoord::new(coord.x + 1, coord.y, coord.z));
        }
        if ly == 0 {
            self.dirty_mesh_queue
                .insert(ChunkCoord::new(coord.x, coord.y - 1, coord.z));
        } else if ly == CHUNK_SIZE - 1 {
            self.dirty_mesh_queue
                .insert(ChunkCoord::new(coord.x, coord.y + 1, coord.z));
        }
        if lz == 0 {
            self.dirty_mesh_queue
                .insert(ChunkCoord::new(coord.x, coord.y, coord.z - 1));
        } else if lz == CHUNK_SIZE - 1 {
            self.dirty_mesh_queue
                .insert(ChunkCoord::new(coord.x, coord.y, coord.z + 1));
        }
    }

    /// Aplica dezenas/centenas de edições em lote (ex: cortar árvore colossal na raiz) com 1 único relight por chunk!
    pub fn set_blocks_batch(&mut self, edits: &[(IVec3, BlockId)]) {
        if edits.is_empty() {
            return;
        }
        let mut touched: HashSet<ChunkCoord> = HashSet::new();
        for &(pos, block_id) in edits {
            let (coord, lx, ly, lz) = ChunkCoord::from_world_pos(pos.x, pos.y, pos.z);
            self.ensure_chunk(coord);
            if let Some(chunk) = self.chunks.get_mut(&coord) {
                chunk.set(lx, ly, lz, block_id);
                chunk.modified_by_player = true;
            }
            self.modified_chunks.insert(coord);
            self.all_edits.insert((pos.x, pos.y, pos.z), block_id);
            let list = self.persisted_edits.entry(coord).or_default();
            if let Some(existing) = list
                .iter_mut()
                .find(|e| e.0 == lx as u8 && e.1 == ly as u8 && e.2 == lz as u8)
            {
                existing.3 = block_id;
            } else {
                list.push((lx as u8, ly as u8, lz as u8, block_id));
            }
            touched.insert(coord);
            self.dirty_mesh_queue.insert(coord);
            if lx == 0 {
                self.dirty_mesh_queue.insert(ChunkCoord::new(coord.x - 1, coord.y, coord.z));
            } else if lx == CHUNK_SIZE - 1 {
                self.dirty_mesh_queue.insert(ChunkCoord::new(coord.x + 1, coord.y, coord.z));
            }
            if ly == 0 {
                self.dirty_mesh_queue.insert(ChunkCoord::new(coord.x, coord.y - 1, coord.z));
            } else if ly == CHUNK_SIZE - 1 {
                self.dirty_mesh_queue.insert(ChunkCoord::new(coord.x, coord.y + 1, coord.z));
            }
            if lz == 0 {
                self.dirty_mesh_queue.insert(ChunkCoord::new(coord.x, coord.y, coord.z - 1));
            } else if lz == CHUNK_SIZE - 1 {
                self.dirty_mesh_queue.insert(ChunkCoord::new(coord.x, coord.y, coord.z + 1));
            }
        }
        let mut relight_targets: HashSet<ChunkCoord> = HashSet::new();
        for c in touched {
            relight_targets.insert(c);
            relight_targets.insert(ChunkCoord::new(c.x, c.y - 1, c.z));
            relight_targets.insert(ChunkCoord::new(c.x + 1, c.y, c.z));
            relight_targets.insert(ChunkCoord::new(c.x - 1, c.y, c.z));
            relight_targets.insert(ChunkCoord::new(c.x, c.y, c.z + 1));
            relight_targets.insert(ChunkCoord::new(c.x, c.y, c.z - 1));
            relight_targets.insert(ChunkCoord::new(c.x, c.y + 1, c.z));
        }
        for c in relight_targets {
            if let Some(mut chunk) = self.chunks.remove(&c) {
                self.compute_lighting_with_neighbors(&mut chunk, c);
                self.chunks.insert(c, chunk);
                self.dirty_mesh_queue.insert(c);
            }
        }
    }

    fn relight_column(&mut self, center: ChunkCoord) {
        // Relight no chunk editado + vizinhos adjacentes para luz RGB cruzar fronteiras suavemente
        let targets = [
            center,
            ChunkCoord::new(center.x, center.y - 1, center.z),
            ChunkCoord::new(center.x + 1, center.y, center.z),
            ChunkCoord::new(center.x - 1, center.y, center.z),
            ChunkCoord::new(center.x, center.y, center.z + 1),
            ChunkCoord::new(center.x, center.y, center.z - 1),
            ChunkCoord::new(center.x, center.y + 1, center.z),
        ];
        for c in targets {
            if let Some(mut chunk) = self.chunks.remove(&c) {
                self.compute_lighting_with_neighbors(&mut chunk, c);
                self.chunks.insert(c, chunk);
                self.dirty_mesh_queue.insert(c);
            }
        }
    }

    /// Monta um snapshot imutável 34x34x34 para uma worker thread rodar Binary Greedy Meshing sem locks.
    pub fn build_padded_snapshot(&self, coord: ChunkCoord) -> Option<ChunkSnapshot> {
        let center = self.chunks.get(&coord)?;
        if center.is_empty() {
            return None;
        }
        let mut voxels = Box::new([BLOCK_AIR; PADDED_VOLUME]);
        let mut lights = Box::new([PackedLight::FULL_SKY; PADDED_VOLUME]);
        let origin = coord.world_origin();

        // Copia interior rápido 32x32x32
        for y in 0..CHUNK_SIZE {
            for z in 0..CHUNK_SIZE {
                for x in 0..CHUNK_SIZE {
                    let pidx = padded_index(x + 1, y + 1, z + 1);
                    voxels[pidx] = center.get(x, y, z);
                    lights[pidx] = center.get_light(x, y, z);
                }
            }
        }

        // Copia a casca de 1 voxel dos chunks vizinhos (para face culling e AO contínuo entre chunks)
        for py in 0..34usize {
            for pz in 0..34usize {
                for px in 0..34usize {
                    if px >= 1 && px <= 32 && py >= 1 && py <= 32 && pz >= 1 && pz <= 32 {
                        continue;
                    }
                    let wx = origin[0] + px as i32 - 1;
                    let wy = origin[1] + py as i32 - 1;
                    let wz = origin[2] + pz as i32 - 1;
                    let (nc, lx, ly, lz) = ChunkCoord::from_world_pos(wx, wy, wz);
                    let pidx = padded_index(px, py, pz);
                    if let Some(neighbor) = self.chunks.get(&nc) {
                        voxels[pidx] = neighbor.get(lx, ly, lz);
                        lights[pidx] = neighbor.get_light(lx, ly, lz);
                    } else {
                        // Evita falsas "paredes de cachoeira" nas bordas de rios/oceanos contra chunks ainda não carregados!
                        let in_x = px.clamp(1, 32);
                        let in_y = py.clamp(1, 32);
                        let in_z = pz.clamp(1, 32);
                        let inside_v = voxels[padded_index(in_x, in_y, in_z)];
                        if wy <= world_gen::SEA_LEVEL && inside_v == BLOCK_WATER {
                            voxels[pidx] = BLOCK_WATER;
                        } else {
                            voxels[pidx] = BLOCK_AIR;
                        }
                        lights[pidx] = PackedLight::FULL_SKY;
                    }
                }
            }
        }

        Some(ChunkSnapshot {
            coord,
            voxels,
            lights,
        })
    }

    /// Carrega chunks ao redor do jogador (cubic streaming) e descarrega chunks distantes pra economizar RAM.
    pub fn stream_around_player(&mut self, radius_xz: i32, min_cy: i32, max_cy: i32, budget: usize) -> usize {
        self.stream_around_player_oriented(radius_xz, min_cy, max_cy, budget, (0.0, 0.0))
    }

    /// Streaming orientado pela direção da câmera: carrega primeiro o entorno imediato e logo em seguida o horizonte à frente!
    pub fn stream_around_player_oriented(
        &mut self,
        radius_xz: i32,
        min_cy: i32,
        max_cy: i32,
        budget: usize,
        forward_xz: (f32, f32),
    ) -> usize {
        let (pc, _, _, _) = ChunkCoord::from_world_pos(
            self.player.position.x.floor() as i32,
            self.player.position.y.floor() as i32,
            self.player.position.z.floor() as i32,
        );
        let fwd_len = (forward_xz.0 * forward_xz.0 + forward_xz.1 * forward_xz.1).sqrt();
        let (fx, fz) = if fwd_len > 0.01 {
            (forward_xz.0 / fwd_len, forward_xz.1 / fwd_len)
        } else {
            (0.0, 0.0)
        };

        let mut candidates: Vec<(i32, ChunkCoord)> = Vec::new();
        for cy in (min_cy..=max_cy).rev() {
            for dz in -radius_xz..=radius_xz {
                for dx in -radius_xz..=radius_xz {
                    if dx * dx + dz * dz > radius_xz * radius_xz + 2 {
                        continue;
                    }
                    let c = ChunkCoord::new(pc.x + dx, cy, pc.z + dz);
                    if !self.chunks.contains_key(&c) {
                        let d_xz2 = dx * dx + dz * dz;
                        let dist2 = (d_xz2 + (cy - pc.y) * (cy - pc.y)) as f32;
                        let score = if d_xz2 <= 2 || fwd_len <= 0.01 {
                            dist2 * 100.0
                        } else {
                            let d_xz = (d_xz2 as f32).sqrt();
                            let dot = (dx as f32 / d_xz) * fx + (dz as f32 / d_xz) * fz;
                            // Desconto de até 42% para chunks no campo de visão frontal!
                            let bias = 1.0 - 0.42 * dot.max(0.0);
                            dist2 * bias * 100.0
                        };
                        candidates.push((score as i32, c));
                    }
                }
            }
        }
        candidates.sort_unstable_by_key(|&(s, _)| s);

        let mut loaded = 0;
        for (_, c) in candidates.into_iter().take(budget) {
            if self.ensure_chunk(c) {
                loaded += 1;
            }
        }

        // Eviction firme de chunks fora do raio + 1 (mantém RAM < 320 MB mesmo voando rápido pelos 16 km!)
        let evict_r2 = (radius_xz + 1) * (radius_xz + 1);
        let to_remove: Vec<ChunkCoord> = self
            .chunks
            .keys()
            .copied()
            .filter(|c| {
                let dx = c.x - pc.x;
                let dz = c.z - pc.z;
                !self.modified_chunks.contains(c) && (dx * dx + dz * dz > evict_r2)
            })
            .collect();

        let removed = !to_remove.is_empty();
        for c in to_remove {
            self.chunks.remove(&c);
            self.dirty_mesh_queue.remove(&c);
        }
        if removed && self.chunks.capacity() > self.chunks.len().saturating_mul(2).max(260) {
            self.chunks.shrink_to_fit();
        }

        loaded
    }

    pub fn chunk_memory_bytes(&self) -> usize {
        self.chunks.values().map(CubicChunk::heap_bytes).sum()
    }

    pub fn world_to_chunk_dist_sq(player_pos: Vec3, coord: ChunkCoord) -> f32 {
        let origin = coord.world_origin();
        let center = Vec3::new(
            origin[0] as f32 + (CHUNK_SIZE_I32 as f32 * 0.5),
            origin[1] as f32 + (CHUNK_SIZE_I32 as f32 * 0.5),
            origin[2] as f32 + (CHUNK_SIZE_I32 as f32 * 0.5),
        );
        player_pos.distance_squared(center)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks::{BLOCK_EMBER_TORCH, BLOCK_STONE};

    #[test]
    fn data_driven_blocks_load_and_support_rle_roundtrip() {
        let reg = BlockRegistry::load_or_embedded("data/blocks.ron");
        assert!(reg.len() >= 18);
        assert!(reg.get(BLOCK_EMBER_TORCH).is_emissive);

        let cfg = WorldConfig::default();
        let chunk = generate_chunk(ChunkCoord::new(0, 0, 0), &cfg);
        let rle = chunk.encode_rle();
        let decoded = CubicChunk::decode_rle(ChunkCoord::new(0, 0, 0), &rle).unwrap();
        assert_eq!(chunk.non_air_count, decoded.non_air_count);
        assert!(rle.len() < 12_000, "RLE should compact typical surface chunk, got {} bytes", rle.len());
    }

    #[test]
    fn torch_emits_rgb_light_into_dark_cavern() {
        let reg = BlockRegistry::load_or_embedded("data/blocks.ron");
        let mut chunk = CubicChunk::new_uniform(ChunkCoord::new(0, -1, 0), BLOCK_STONE, PackedLight::ZERO);
        for x in 10..20 {
            for y in 10..20 {
                for z in 10..20 {
                    chunk.set(x, y, z, BLOCK_AIR);
                }
            }
        }
        chunk.set(15, 15, 15, BLOCK_EMBER_TORCH);
        compute_chunk_lighting(&mut chunk, &reg, &NeighborChunks::default());
        let near = chunk.get_light(16, 15, 15);
        assert!(near.r() >= 13, "Ember torch must illuminate neighbor R channel, got {}", near.r());
        assert!(near.g() >= 8);
    }

    #[test]
    fn persisted_block_edits_replay_across_world_reload() {
        let reg = BlockRegistry::load_or_embedded("data/blocks.ron");
        let cfg = WorldConfig::default();
        let mut sim = WorldSim::new(cfg.clone(), reg.clone());
        let target = IVec3::new(5, 25, -7);
        sim.set_block(target, BLOCK_EMBER_TORCH);
        sim.set_block(IVec3::new(6, 25, -7), BLOCK_AIR);
        let exported = sim.export_block_edits();
        assert_eq!(exported.len(), 2);

        let mut reloaded = WorldSim::new(cfg, reg);
        reloaded.load_block_edits(&exported);
        let (coord, _, _, _) = ChunkCoord::from_world_pos(target.x, target.y, target.z);
        reloaded.ensure_chunk(coord);
        assert_eq!(reloaded.get_block(target), BLOCK_EMBER_TORCH);
        assert_eq!(reloaded.get_block(IVec3::new(6, 25, -7)), BLOCK_AIR);
    }
}
