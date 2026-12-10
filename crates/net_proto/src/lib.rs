//! Protocolo Host-Client Co-op (2-4 jogadores) via TCP direto (porta padrão 7777) + LZ4 framing.
//! Funciona em LAN, Radmin VPN, Tailscale, ZeroTier ou Port Forward sem servidor pago!

use lz4_flex::{compress_prepend_size, decompress_size_prepended};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::io::{self, Read, Write};
use world_sim::blocks::BlockId;
use world_sim::chunk::{ChunkCoord, CubicChunk};
use world_sim::profile::{HeroAppearance, HeroClass};
use world_sim::world_gen::WorldConfig;

pub const DEFAULT_COOP_PORT: u16 = 7777;
pub const MAX_PACKET_BYTES: usize = 4 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoxelEdit {
    pub wx: i32,
    pub wy: i32,
    pub wz: i32,
    pub block_id: BlockId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompressedChunkDelta {
    pub coord: ChunkCoord,
    pub lz4_rle_bytes: Vec<u8>,
}

impl CompressedChunkDelta {
    pub fn from_chunk(chunk: &CubicChunk) -> Self {
        let rle = chunk.encode_rle();
        let compressed = compress_prepend_size(&rle);
        Self {
            coord: chunk.coord,
            lz4_rle_bytes: compressed,
        }
    }

    pub fn into_chunk(&self) -> Option<CubicChunk> {
        let rle = decompress_size_prepended(&self.lz4_rle_bytes).ok()?;
        CubicChunk::decode_rle(self.coord, &rle)
    }
}

/// Estado cinemático completo de um herói remoto (joelhos, cotovelos, glider, ataque, tier de arma!).
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct PeerMotion {
    pub pos: [f32; 3],
    pub facing_yaw: f32,
    pub head_yaw: f32,
    pub walk_cycle: f32,
    pub run_blend: f32,
    pub bank_angle: f32,
    pub glider_open: f32,
    pub mode: u8,
    pub swing_timer: f32,
    pub combo_step: u8,
    pub weapon_tier: u8,
    pub hp: f32,
    pub max_hp: f32,
}

impl Default for PeerMotion {
    fn default() -> Self {
        Self {
            pos: [0.0, 20.0, 0.0],
            facing_yaw: 0.0,
            head_yaw: 0.0,
            walk_cycle: 0.0,
            run_blend: 0.0,
            bank_angle: 0.0,
            glider_open: 0.0,
            mode: 0,
            swing_timer: 0.0,
            combo_step: 0,
            weapon_tier: 0,
            hp: 100.0,
            max_hp: 100.0,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct NetEnemy {
    pub idx: u8,
    pub kind: u8, // 0=Slime, 1=Goblin, 2=Skeleton, 3=Golem
    pub pos: [f32; 3],
    pub yaw: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub hit_flash: f32,
    pub windup: f32,
    pub anim_phase: f32,
    pub color: [f32; 3],
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct NetBoss {
    pub kind: u8, // 0=ObsidianGuardian, 1=SporeSovereign, 2=FrostTitan
    pub pos: [f32; 3],
    pub yaw: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub phase2: bool,
    pub hit_flash: f32,
    pub slam_timer: f32,
    pub slam_origin: [f32; 3],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ClientMessage {
    Join {
        name: String,
        class: HeroClass,
        appearance: HeroAppearance,
        weapon_tier: u8,
    },
    PlayerUpdate(PeerMotion),
    RequestVoxelEdit(VoxelEdit),
    CastProjectile {
        kind: u8, // 0=ArcaneBolt, 1=Arrow, 2=VoidWisp, 3=EmberSlash, 4=Fireball, 5=IceShard
        origin: [f32; 3],
        dir: [f32; 3],
    },
    DamageEnemy {
        enemy_idx: u8,
        is_boss: bool,
        dmg: f32,
        push: [f32; 3],
    },
    OpenChest {
        key: (i32, i32, i32),
        pos: [f32; 3],
    },
    SummonBoss {
        kind: u8,
        altar: [f32; 3],
    },
    CoopHealPulse {
        origin: [f32; 3],
        amount: f32,
    },
    Chat(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ServerMessage {
    Welcome {
        player_id: u32,
        world_name: String,
        world_config: WorldConfig,
        day_time: f32,
        weather_mode: u8,
        initial_edits: Vec<(i32, i32, i32, BlockId)>,
        opened_chests: Vec<(i32, i32, i32)>,
    },
    PeerJoined {
        id: u32,
        name: String,
        class: HeroClass,
        appearance: HeroAppearance,
        weapon_tier: u8,
    },
    PeerLeft {
        id: u32,
    },
    PeerUpdate {
        id: u32,
        motion: PeerMotion,
    },
    BroadcastVoxelEdit(VoxelEdit),
    BroadcastProjectile {
        owner_id: u32,
        kind: u8,
        origin: [f32; 3],
        dir: [f32; 3],
    },
    WorldStateSync {
        day_time: f32,
        weather_mode: u8,
        enemies: Vec<NetEnemy>,
        boss: Option<NetBoss>,
    },
    ShareReward {
        xp: u32,
        gold: u32,
        essence: u32,
        potion: bool,
        pos: [f32; 3],
        reason: String,
    },
    BroadcastChestOpened {
        key: (i32, i32, i32),
        pos: [f32; 3],
    },
    BroadcastHeal {
        sender: String,
        origin: [f32; 3],
        amount: f32,
    },
    BroadcastChat {
        sender: String,
        text: String,
    },
}

/// Serializa e comprime qualquer mensagem com LZ4 prefixada por tamanho (`u32` big-endian).
pub fn encode_packet<T: Serialize>(msg: &T) -> io::Result<Vec<u8>> {
    let text = ron::to_string(msg)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
    let compressed = compress_prepend_size(text.as_bytes());
    let len = compressed.len();
    if len > MAX_PACKET_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "packet exceeds MAX_PACKET_BYTES",
        ));
    }
    let mut out = Vec::with_capacity(4 + len);
    out.extend_from_slice(&(len as u32).to_be_bytes());
    out.extend_from_slice(&compressed);
    Ok(out)
}

pub fn write_packet<T: Serialize, W: Write>(w: &mut W, msg: &T) -> io::Result<()> {
    let bytes = encode_packet(msg)?;
    w.write_all(&bytes)
}

pub fn read_packet<T: DeserializeOwned, R: Read>(r: &mut R) -> io::Result<T> {
    let mut len_buf = [0u8; 4];
    r.read_exact(&mut len_buf)?;
    let len = u32::from_be_bytes(len_buf) as usize;
    if len == 0 || len > MAX_PACKET_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("invalid packet length: {len}"),
        ));
    }
    let mut compressed = vec![0u8; len];
    r.read_exact(&mut compressed)?;
    let raw = decompress_size_prepended(&compressed)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
    let text = std::str::from_utf8(&raw)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
    ron::from_str(text).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    use world_sim::world_gen::generate_chunk;

    #[test]
    fn chunk_delta_compresses_to_tiny_payload() {
        let cfg = WorldConfig::default();
        let chunk = generate_chunk(ChunkCoord::new(0, 0, 0), &cfg);
        let delta = CompressedChunkDelta::from_chunk(&chunk);
        assert!(
            delta.lz4_rle_bytes.len() < 4096,
            "Compressed chunk delta should be < 4 KB for fast Co-op sync, got {} bytes",
            delta.lz4_rle_bytes.len()
        );
        let restored = delta.into_chunk().expect("decompress must succeed");
        assert_eq!(restored.non_air_count, chunk.non_air_count);
    }

    #[test]
    fn lz4_framed_coop_packets_roundtrip_cleanly() {
        let msg = ClientMessage::PlayerUpdate(PeerMotion {
            pos: [12.5, 24.0, -8.25],
            facing_yaw: 1.57,
            glider_open: 0.85,
            weapon_tier: 3,
            ..Default::default()
        });
        let wire = encode_packet(&msg).expect("encode must succeed");
        assert!(wire.len() < 240, "PeerUpdate packet must be compact, got {} bytes", wire.len());
        let mut cursor = Cursor::new(wire);
        let decoded: ClientMessage = read_packet(&mut cursor).expect("decode must succeed");
        match decoded {
            ClientMessage::PlayerUpdate(m) => {
                assert_eq!(m.weapon_tier, 3);
                assert!((m.pos[0] - 12.5).abs() < 0.001);
            }
            _ => panic!("wrong variant"),
        }
    }
}
