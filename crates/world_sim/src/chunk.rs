use crate::blocks::{BlockId, BLOCK_AIR};
use serde::{Deserialize, Serialize};

pub const CHUNK_SIZE: usize = 32;
pub const CHUNK_SIZE_I32: i32 = 32;
pub const CHUNK_VOLUME: usize = CHUNK_SIZE * CHUNK_SIZE * CHUNK_SIZE;
pub const PADDED_SIZE: usize = CHUNK_SIZE + 2;
pub const PADDED_VOLUME: usize = PADDED_SIZE * PADDED_SIZE * PADDED_SIZE;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ChunkCoord {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl ChunkCoord {
    #[inline]
    pub const fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }

    #[inline]
    pub fn from_world_pos(wx: i32, wy: i32, wz: i32) -> (Self, usize, usize, usize) {
        let cx = wx.div_euclid(CHUNK_SIZE_I32);
        let cy = wy.div_euclid(CHUNK_SIZE_I32);
        let cz = wz.div_euclid(CHUNK_SIZE_I32);
        let lx = wx.rem_euclid(CHUNK_SIZE_I32) as usize;
        let ly = wy.rem_euclid(CHUNK_SIZE_I32) as usize;
        let lz = wz.rem_euclid(CHUNK_SIZE_I32) as usize;
        (Self { x: cx, y: cy, z: cz }, lx, ly, lz)
    }

    #[inline]
    pub const fn world_origin(&self) -> [i32; 3] {
        [
            self.x * CHUNK_SIZE_I32,
            self.y * CHUNK_SIZE_I32,
            self.z * CHUNK_SIZE_I32,
        ]
    }
}

/// Luz Voxel empacotada em 16 bits: R(4) | G(4) | B(4) | Sky(4)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PackedLight(pub u16);

impl PackedLight {
    pub const ZERO: Self = Self(0);
    pub const FULL_SKY: Self = Self(0xF000);

    #[inline]
    pub const fn new(r: u8, g: u8, b: u8, sky: u8) -> Self {
        Self(
            ((r as u16) & 0xF)
                | (((g as u16) & 0xF) << 4)
                | (((b as u16) & 0xF) << 8)
                | (((sky as u16) & 0xF) << 12),
        )
    }

    #[inline]
    pub const fn r(self) -> u8 {
        (self.0 & 0xF) as u8
    }

    #[inline]
    pub const fn g(self) -> u8 {
        ((self.0 >> 4) & 0xF) as u8
    }

    #[inline]
    pub const fn b(self) -> u8 {
        ((self.0 >> 8) & 0xF) as u8
    }

    #[inline]
    pub const fn sky(self) -> u8 {
        ((self.0 >> 12) & 0xF) as u8
    }

    #[inline]
    pub fn with_r(self, r: u8) -> Self {
        Self((self.0 & !0x000F) | ((r as u16) & 0xF))
    }

    #[inline]
    pub fn with_g(self, g: u8) -> Self {
        Self((self.0 & !0x00F0) | (((g as u16) & 0xF) << 4))
    }

    #[inline]
    pub fn with_b(self, b: u8) -> Self {
        Self((self.0 & !0x0F00) | (((b as u16) & 0xF) << 8))
    }

    #[inline]
    pub fn with_sky(self, sky: u8) -> Self {
        Self((self.0 & !0xF000) | (((sky as u16) & 0xF) << 12))
    }
}

#[inline]
pub const fn local_index(x: usize, y: usize, z: usize) -> usize {
    x + (z << 5) + (y << 10)
}

#[inline]
pub const fn padded_index(x: usize, y: usize, z: usize) -> usize {
    x + z * PADDED_SIZE + y * PADDED_SIZE * PADDED_SIZE
}

#[derive(Debug, Clone)]
pub enum VoxelStorage {
    Uniform(BlockId),
    Dense(Box<[BlockId; CHUNK_VOLUME]>),
}

#[derive(Debug, Clone)]
pub enum LightStorage {
    Uniform(PackedLight),
    Dense(Box<[PackedLight; CHUNK_VOLUME]>),
}

#[derive(Debug, Clone)]
pub struct CubicChunk {
    pub coord: ChunkCoord,
    pub voxels: VoxelStorage,
    pub lights: LightStorage,
    pub non_air_count: u32,
    pub dirty_mesh: bool,
    pub modified_by_player: bool,
}

impl CubicChunk {
    pub fn new_uniform(coord: ChunkCoord, block: BlockId, light: PackedLight) -> Self {
        let non_air_count = if block == BLOCK_AIR { 0 } else { CHUNK_VOLUME as u32 };
        Self {
            coord,
            voxels: VoxelStorage::Uniform(block),
            lights: LightStorage::Uniform(light),
            non_air_count,
            dirty_mesh: block != BLOCK_AIR,
            modified_by_player: false,
        }
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.non_air_count == 0
    }

    #[inline]
    pub fn get(&self, x: usize, y: usize, z: usize) -> BlockId {
        match &self.voxels {
            VoxelStorage::Uniform(b) => *b,
            VoxelStorage::Dense(arr) => arr[local_index(x, y, z)],
        }
    }

    #[inline]
    pub fn set(&mut self, x: usize, y: usize, z: usize, block: BlockId) {
        let old = self.get(x, y, z);
        if old == block {
            return;
        }
        if old == BLOCK_AIR && block != BLOCK_AIR {
            self.non_air_count += 1;
        } else if old != BLOCK_AIR && block == BLOCK_AIR {
            self.non_air_count = self.non_air_count.saturating_sub(1);
        }

        match &mut self.voxels {
            VoxelStorage::Uniform(u) => {
                let fill = *u;
                let mut arr = Box::new([fill; CHUNK_VOLUME]);
                arr[local_index(x, y, z)] = block;
                self.voxels = VoxelStorage::Dense(arr);
            }
            VoxelStorage::Dense(arr) => {
                arr[local_index(x, y, z)] = block;
            }
        }
        self.dirty_mesh = true;
    }

    #[inline]
    pub fn get_light(&self, x: usize, y: usize, z: usize) -> PackedLight {
        match &self.lights {
            LightStorage::Uniform(l) => *l,
            LightStorage::Dense(arr) => arr[local_index(x, y, z)],
        }
    }

    #[inline]
    pub fn set_light(&mut self, x: usize, y: usize, z: usize, light: PackedLight) {
        let old = self.get_light(x, y, z);
        if old == light {
            return;
        }
        match &mut self.lights {
            LightStorage::Uniform(u) => {
                let fill = *u;
                let mut arr = Box::new([fill; CHUNK_VOLUME]);
                arr[local_index(x, y, z)] = light;
                self.lights = LightStorage::Dense(arr);
            }
            LightStorage::Dense(arr) => {
                arr[local_index(x, y, z)] = light;
            }
        }
    }

    /// Tenta compactar um chunk denso de volta pra Uniform (2 bytes) se todos os voxels forem iguais.
    pub fn try_compact(&mut self) {
        if let VoxelStorage::Dense(arr) = &self.voxels {
            let first = arr[0];
            if arr.iter().all(|&b| b == first) {
                self.voxels = VoxelStorage::Uniform(first);
                self.non_air_count = if first == BLOCK_AIR { 0 } else { CHUNK_VOLUME as u32 };
            }
        }
        if let LightStorage::Dense(arr) = &self.lights {
            let first = arr[0];
            if arr.iter().all(|&l| l == first) {
                self.lights = LightStorage::Uniform(first);
            }
        }
    }

    pub fn heap_bytes(&self) -> usize {
        let v_bytes = match &self.voxels {
            VoxelStorage::Uniform(_) => 0,
            VoxelStorage::Dense(_) => CHUNK_VOLUME * std::mem::size_of::<BlockId>(),
        };
        let l_bytes = match &self.lights {
            LightStorage::Uniform(_) => 0,
            LightStorage::Dense(_) => CHUNK_VOLUME * std::mem::size_of::<PackedLight>(),
        };
        std::mem::size_of::<Self>() + v_bytes + l_bytes
    }

    /// Compressão RLE ultra-leve pra persistência de Delta e Sync Co-op.
    pub fn encode_rle(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(256);
        match &self.voxels {
            VoxelStorage::Uniform(id) => {
                out.push(0); // tag Uniform
                out.extend_from_slice(&id.to_le_bytes());
            }
            VoxelStorage::Dense(arr) => {
                out.push(1); // tag RLE
                let mut i = 0;
                while i < CHUNK_VOLUME {
                    let val = arr[i];
                    let mut run: u16 = 1;
                    while i + (run as usize) < CHUNK_VOLUME
                        && arr[i + (run as usize)] == val
                        && run < u16::MAX
                    {
                        run += 1;
                    }
                    out.extend_from_slice(&val.to_le_bytes());
                    out.extend_from_slice(&run.to_le_bytes());
                    i += run as usize;
                }
            }
        }
        out
    }

    pub fn decode_rle(coord: ChunkCoord, data: &[u8]) -> Option<Self> {
        let tag = *data.first()?;
        if tag == 0 && data.len() >= 3 {
            let id = u16::from_le_bytes([data[1], data[2]]);
            return Some(Self::new_uniform(coord, id, PackedLight::FULL_SKY));
        }
        if tag == 1 {
            let mut arr = Box::new([BLOCK_AIR; CHUNK_VOLUME]);
            let mut idx = 0usize;
            let mut pos = 1usize;
            let mut non_air = 0u32;
            while pos + 4 <= data.len() && idx < CHUNK_VOLUME {
                let id = u16::from_le_bytes([data[pos], data[pos + 1]]);
                let run = u16::from_le_bytes([data[pos + 2], data[pos + 3]]) as usize;
                pos += 4;
                let end = (idx + run).min(CHUNK_VOLUME);
                for slot in &mut arr[idx..end] {
                    *slot = id;
                }
                if id != BLOCK_AIR {
                    non_air += (end - idx) as u32;
                }
                idx = end;
            }
            let mut chunk = Self {
                coord,
                voxels: VoxelStorage::Dense(arr),
                lights: LightStorage::Uniform(PackedLight::FULL_SKY),
                non_air_count: non_air,
                dirty_mesh: true,
                modified_by_player: true,
            };
            chunk.try_compact();
            return Some(chunk);
        }
        None
    }
}

/// Snapshot imutável 34x34x34 (chunk + 1 voxel de cada vizinho) enviado às threads de meshing.
#[derive(Clone)]
pub struct ChunkSnapshot {
    pub coord: ChunkCoord,
    pub voxels: Box<[BlockId; PADDED_VOLUME]>,
    pub lights: Box<[PackedLight; PADDED_VOLUME]>,
}

impl ChunkSnapshot {
    #[inline]
    pub fn get_voxel(&self, x: usize, y: usize, z: usize) -> BlockId {
        self.voxels[padded_index(x, y, z)]
    }

    #[inline]
    pub fn get_light(&self, x: usize, y: usize, z: usize) -> PackedLight {
        self.lights[padded_index(x, y, z)]
    }
}
