use bytemuck::{Pod, Zeroable};
use world_sim::chunk::PackedLight;

/// Vértice de terreno ultra-compacto: EXATAMENTE 8 BYTES (6x menor que float3+normal+uv+color).
///
/// Layout:
/// - word0 (u32): x(6) | y(6) | z(6) | normal_dir(3) | ao(2) | emissive(1) | material_tag(8)
/// - word1 (u32): light_r(4) | light_g(4) | light_b(4) | sky(4) | color_rgb565(16)
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq, Eq)]
pub struct PackedVoxelVertex {
    pub word0: u32,
    pub word1: u32,
}

impl PackedVoxelVertex {
    #[inline]
    #[allow(clippy::too_many_arguments)]
    pub fn pack(
        x: u32,
        y: u32,
        z: u32,
        normal_dir: u32,
        ao: u32,
        emissive: bool,
        material_tag: u8,
        light: PackedLight,
        color_rgb565: u16,
    ) -> Self {
        let word0 = (x & 0x3F)
            | ((y & 0x3F) << 6)
            | ((z & 0x3F) << 12)
            | ((normal_dir & 0x7) << 18)
            | ((ao & 0x3) << 21)
            | (if emissive { 1u32 << 23 } else { 0 })
            | ((material_tag as u32) << 24);
        let word1 = (light.0 as u32) | ((color_rgb565 as u32) << 16);
        Self { word0, word1 }
    }
}

/// Vértice para props micro-voxel do chão (tufos de grama, flores, pedrinhas, cogumelos, cristais) com peso de vento.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct FloraVertex {
    pub pos: [f32; 3],
    pub color: [f32; 3],
    pub wind: f32,
    pub emissive: f32,
}

/// Vértice para entidades micro-voxel articuladas (herói, espada com cubos rúnicos, glider, partículas).
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct EntityVertex {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    pub color: [f32; 3],
    pub emissive: f32,
}

#[derive(Debug, Default, Clone)]
pub struct ChunkMeshData {
    pub vertices: Vec<PackedVoxelVertex>,
    pub indices: Vec<u32>,
    pub water_vertices: Vec<PackedVoxelVertex>,
    pub water_indices: Vec<u32>,
    pub flora_vertices: Vec<FloraVertex>,
    pub flora_indices: Vec<u32>,
}

impl ChunkMeshData {
    #[inline]
    pub fn triangle_count(&self) -> usize {
        (self.indices.len() + self.water_indices.len() + self.flora_indices.len()) / 3
    }

    #[inline]
    pub fn gpu_bytes(&self) -> usize {
        (self.vertices.len() + self.water_vertices.len()) * std::mem::size_of::<PackedVoxelVertex>()
            + self.flora_vertices.len() * std::mem::size_of::<FloraVertex>()
            + (self.indices.len() + self.water_indices.len() + self.flora_indices.len())
                * std::mem::size_of::<u32>()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.indices.is_empty() && self.water_indices.is_empty() && self.flora_indices.is_empty()
    }
}
