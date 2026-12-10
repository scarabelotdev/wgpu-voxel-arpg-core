pub mod greedy;
pub mod micro_voxel;
pub mod vertex;

#[cfg(test)]
mod tests {
    use crate::greedy::mesh_chunk_binary_greedy;
    use crate::vertex::PackedVoxelVertex;
    use std::time::Instant;
    use world_sim::blocks::{BlockRegistry, BLOCK_STONE};
    use world_sim::chunk::{ChunkCoord, CubicChunk, PackedLight};
    use world_sim::world_gen::WorldConfig;
    use world_sim::WorldSim;

    #[test]
    fn packed_vertex_is_strictly_8_bytes() {
        assert_eq!(std::mem::size_of::<PackedVoxelVertex>(), 8);
    }

    #[test]
    fn solid_32x32x32_chunk_merges_into_exactly_6_quads_12_triangles() {
        let reg = BlockRegistry::load_or_embedded("data/blocks.ron");
        let mut sim = WorldSim::new(WorldConfig::default(), reg.clone());
        let coord = ChunkCoord::new(0, 0, 0);
        sim.chunks.insert(
            coord,
            CubicChunk::new_uniform(coord, BLOCK_STONE, PackedLight::FULL_SKY),
        );
        let snap = sim.build_padded_snapshot(coord).unwrap();
        let mesh = mesh_chunk_binary_greedy(&snap, &reg);

        // 32.768 voxels sólidos devem colapsar em EXATAMENTE 6 quads (24 vértices, 12 triângulos)!
        assert_eq!(mesh.vertices.len(), 24, "Expected 24 vertices (6 quads)");
        assert_eq!(mesh.triangle_count(), 12, "Expected 12 triangles");
    }

    #[test]
    fn surface_chunk_greedy_mesh_is_fast_and_compact() {
        let reg = BlockRegistry::load_or_embedded("data/blocks.ron");
        let mut sim = WorldSim::new(WorldConfig::default(), reg.clone());
        sim.ensure_chunk(ChunkCoord::new(0, 0, 0));
        let snap = sim.build_padded_snapshot(ChunkCoord::new(0, 0, 0)).unwrap();

        let t0 = Instant::now();
        let mesh = mesh_chunk_binary_greedy(&snap, &reg);
        let elapsed_us = t0.elapsed().as_micros();

        assert!(mesh.triangle_count() > 0);
        assert!(
            mesh.triangle_count() < 12_000,
            "Greedy mesh should be very compact, got {} tris",
            mesh.triangle_count()
        );
        println!(
            "[BENCH] Surface chunk (0,0,0): {} tris, {} KB GPU, {} us",
            mesh.triangle_count(),
            mesh.gpu_bytes() / 1024,
            elapsed_us
        );
    }
}
