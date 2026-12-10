use crate::vertex::{ChunkMeshData, FloraVertex, PackedVoxelVertex};
use world_sim::blocks::{
    BlockId, BlockRegistry, BLOCK_AIR, BLOCK_AUTUMN_GRASS, BLOCK_AUTUMN_LEAVES, BLOCK_BAMBOO,
    BLOCK_BLOSSOM_LEAVES, BLOCK_COPPER_ORE, BLOCK_CORAL_SAND, BLOCK_DEEP_SLATE, BLOCK_DIRT,
    BLOCK_GLACIER_ICE, BLOCK_GRASS, BLOCK_IRON_ORE, BLOCK_JUNGLE_GRASS, BLOCK_LEAVES,
    BLOCK_MOSSY_STONE, BLOCK_MUSHROOM_CAP, BLOCK_MUSHROOM_GRASS, BLOCK_MUSHROOM_STEM,
    BLOCK_ROOF_THATCH, BLOCK_RUNIC_GOLD, BLOCK_SAND, BLOCK_SNOW, BLOCK_STONE, BLOCK_SWAMP_GRASS,
    BLOCK_TERRACOTTA, BLOCK_TORII_RED, BLOCK_VOID_OBSIDIAN, BLOCK_VOLCANIC_BASALT, BLOCK_WATER,
    BLOCK_WOOD,
};
use world_sim::chunk::{ChunkSnapshot, PackedLight, CHUNK_SIZE};

#[inline]
fn material_tag_for(block_id: BlockId) -> u8 {
    match block_id {
        BLOCK_GRASS => 1,
        BLOCK_SNOW => 2,
        BLOCK_LEAVES => 3,
        BLOCK_DIRT => 4,
        BLOCK_STONE | BLOCK_DEEP_SLATE | BLOCK_VOLCANIC_BASALT => 5,
        BLOCK_SAND | BLOCK_CORAL_SAND => 6,
        BLOCK_WOOD | BLOCK_MUSHROOM_STEM => 7,
        BLOCK_MOSSY_STONE => 8,
        BLOCK_BLOSSOM_LEAVES => 9,
        BLOCK_MUSHROOM_CAP => 10,
        BLOCK_MUSHROOM_GRASS => 11,
        BLOCK_COPPER_ORE | BLOCK_IRON_ORE => 12,
        BLOCK_RUNIC_GOLD | BLOCK_VOID_OBSIDIAN => 13,
        BLOCK_AUTUMN_GRASS => 14,
        BLOCK_AUTUMN_LEAVES => 15,
        BLOCK_BAMBOO => 16,
        BLOCK_TORII_RED => 17,
        BLOCK_ROOF_THATCH => 18,
        BLOCK_SWAMP_GRASS | BLOCK_JUNGLE_GRASS => 19,
        BLOCK_GLACIER_ICE => 20,
        BLOCK_TERRACOTTA => 21,
        _ => 0,
    }
}

/// Calcula Ambient Occlusion (0 = quina escura, 3 = totalmente aberto) nos 4 cantos de um voxel.
#[inline]
fn vertex_ao(side1: bool, side2: bool, corner: bool) -> u8 {
    if side1 && side2 {
        0
    } else {
        3 - (side1 as u8 + side2 as u8 + corner as u8)
    }
}

#[inline]
fn is_occluder(snap: &ChunkSnapshot, reg: &BlockRegistry, x: usize, y: usize, z: usize) -> bool {
    reg.is_opaque(snap.get_voxel(x, y, z))
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
struct FaceCell {
    block_id: BlockId,
    light: PackedLight,
    ao: [u8; 4],
}

/// Binary Greedy Meshing sobre ChunkSnapshot 34x34x34.
/// 1) Usa máscaras de bits u64 por coluna (`col & !(col >> 1)` e `col & !(col << 1)`) para
///    descartar faces internas em O(1) bitwise.
/// 2) Em cada fatia visível, funde retângulos máximos com mesmo material, luz e Corner AO usando
///    `trailing_zeros()` e operações bitwise de linha.
pub fn mesh_chunk_binary_greedy(snap: &ChunkSnapshot, reg: &BlockRegistry) -> ChunkMeshData {
    let mut mesh = ChunkMeshData {
        vertices: Vec::with_capacity(2048),
        indices: Vec::with_capacity(3072),
        water_vertices: Vec::new(),
        water_indices: Vec::new(),
        flora_vertices: Vec::new(),
        flora_indices: Vec::new(),
    };

    // Passadas nos 3 eixos para blocos opacos (areia/pedra debaixo d'água permanece visível!)
    mesh_axis_x(snap, reg, &mut mesh);
    mesh_axis_y(snap, reg, &mut mesh);
    mesh_axis_z(snap, reg, &mut mesh);

    // Malha dedicada da superfície de água translúcida (greedy merge no topo +Y!)
    mesh_water_surface(snap, reg, &mut mesh);

    // Camada de flora/props micro-voxel no chão (tufos de grama, flores, pedrinhas, cristais)
    mesh_ground_flora(snap, &mut mesh);

    mesh
}

fn push_flora_quad(
    mesh: &mut ChunkMeshData,
    p0: [f32; 3],
    p1: [f32; 3],
    p2: [f32; 3],
    p3: [f32; 3],
    c_bot: [f32; 3],
    c_top: [f32; 3],
    wind_top: f32,
    emissive: f32,
) {
    let base = mesh.flora_vertices.len() as u32;
    mesh.flora_vertices.extend_from_slice(&[
        FloraVertex { pos: p0, color: c_bot, wind: 0.0, emissive },
        FloraVertex { pos: p1, color: c_bot, wind: 0.0, emissive },
        FloraVertex { pos: p2, color: c_top, wind: wind_top, emissive },
        FloraVertex { pos: p3, color: c_top, wind: wind_top, emissive },
    ]);
    mesh.flora_indices
        .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

fn push_flora_mini_box(
    mesh: &mut ChunkMeshData,
    cx: f32,
    by: f32,
    cz: f32,
    hw: f32,
    h: f32,
    color: [f32; 3],
    wind_top: f32,
    emissive: f32,
) {
    let c_dark = [color[0] * 0.78, color[1] * 0.78, color[2] * 0.78];
    let c_top = [(color[0] * 1.12).min(1.0), (color[1] * 1.12).min(1.0), (color[2] * 1.12).min(1.0)];
    let x0 = cx - hw;
    let x1 = cx + hw;
    let z0 = cz - hw;
    let z1 = cz + hw;
    let y0 = by;
    let y1 = by + h;

    // 4 lados + topo
    push_flora_quad(mesh, [x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1], c_dark, color, wind_top, emissive);
    push_flora_quad(mesh, [x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0], c_dark, color, wind_top, emissive);
    push_flora_quad(mesh, [x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1], c_dark, color, wind_top, emissive);
    push_flora_quad(mesh, [x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0], c_dark, color, wind_top, emissive);
    push_flora_quad(mesh, [x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0], c_top, c_top, wind_top, emissive);
}

#[inline]
fn flora_hash(x: i32, y: i32, z: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(374_761_393)
        ^ (y as u32).wrapping_mul(668_265_263)
        ^ (z as u32).wrapping_mul(2_147_483_647);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^ (h >> 16)
}

/// Gera tapete denso de grama alta 3D, trevos, flores pastéis, pedrinhas e cogumelos brilhantes sobre a superfície.
fn mesh_ground_flora(snap: &ChunkSnapshot, mesh: &mut ChunkMeshData) {
    let origin = snap.coord.world_origin();
    for y in 0..CHUNK_SIZE {
        for z in 0..CHUNK_SIZE {
            for x in 0..CHUNK_SIZE {
                let id = snap.get_voxel(x + 1, y + 1, z + 1);
                // Cipós orgânicos (Hytale style) pendurados sob folhas de árvore / cerejeira!
                if (id == BLOCK_LEAVES || id == BLOCK_BLOSSOM_LEAVES)
                    && snap.get_voxel(x + 1, y, z + 1) == BLOCK_AIR
                {
                    let wx = origin[0] + x as i32;
                    let wy = origin[1] + y as i32;
                    let wz = origin[2] + z as i32;
                    let hv = flora_hash(wx, wy, wz);
                    if (hv & 255) < 20 {
                        let vx = x as f32 + 0.25 + (((hv >> 8) & 15) as f32 / 15.0) * 0.50;
                        let vz = z as f32 + 0.25 + (((hv >> 12) & 15) as f32 / 15.0) * 0.50;
                        let vlen = 0.55 + (((hv >> 16) & 7) as f32 / 7.0) * 0.85;
                        let vcol = if id == BLOCK_BLOSSOM_LEAVES {
                            [0.92, 0.58, 0.72]
                        } else {
                            [0.24, 0.62, 0.28]
                        };
                        push_flora_quad(
                            mesh,
                            [vx - 0.06, y as f32, vz],
                            [vx + 0.06, y as f32, vz],
                            [vx + 0.05, y as f32 - vlen, vz],
                            [vx - 0.05, y as f32 - vlen, vz],
                            vcol,
                            [vcol[0] * 1.12, vcol[1] * 1.12, vcol[2] * 1.12],
                            0.95,
                            0.0,
                        );
                    }
                    continue;
                }

                // Vitórias-régias (lilypads) + flor de lótus flutuando na água calma rasa!
                if id == BLOCK_WATER && snap.get_voxel(x + 1, y + 2, z + 1) == BLOCK_AIR {
                    let below = snap.get_voxel(x + 1, y, z + 1);
                    let below2 = if y >= 1 { snap.get_voxel(x + 1, y - 1, z + 1) } else { BLOCK_WATER };
                    let shallow = below != BLOCK_WATER || below2 != BLOCK_WATER;
                    if shallow {
                        let wx = origin[0] + x as i32;
                        let wy = origin[1] + y as i32;
                        let wz = origin[2] + z as i32;
                        let hl = flora_hash(wx, wy, wz);
                        if (hl & 255) < 22 {
                            let lx = x as f32 + 0.24 + (((hl >> 8) & 15) as f32 / 15.0) * 0.52;
                            let lz = z as f32 + 0.24 + (((hl >> 12) & 15) as f32 / 15.0) * 0.52;
                            let ly = (y + 1) as f32 - 0.11;
                            let pad_r = 0.22 + (((hl >> 16) & 3) as f32) * 0.03;
                            push_flora_mini_box(mesh, lx, ly, lz, pad_r, 0.028, [0.22, 0.66, 0.30], 0.12, 0.0);
                            if (hl & 255) < 7 {
                                // Flor de lótus rosa em cima da vitória-régia!
                                push_flora_mini_box(mesh, lx, ly + 0.03, lz, 0.075, 0.065, [0.98, 0.64, 0.78], 0.2, 0.15);
                                push_flora_mini_box(mesh, lx, ly + 0.07, lz, 0.032, 0.035, [1.0, 0.90, 0.44], 0.2, 0.25);
                            }
                        }
                    }
                    continue;
                }

                // Feixes Finos Micro-Voxel de Bambu Jade (3 colmos esbeltos com anéis de nó e folhinhas — FIM dos pilares gordos 1x1!)
                if id == BLOCK_BAMBOO {
                    let wx = origin[0] + x as i32;
                    let wz = origin[2] + z as i32;
                    let hb = flora_hash(wx, 0, wz); // mesmo seed X/Z pra os 3 colmos subirem contínuos e alinhados!
                    let offsets: [(f32, f32, f32); 3] = [
                        (0.24 + ((hb & 7) as f32) * 0.02, 0.26 + (((hb >> 3) & 7) as f32) * 0.02, 0.095),
                        (0.72 - (((hb >> 6) & 7) as f32) * 0.02, 0.34 + (((hb >> 9) & 7) as f32) * 0.02, 0.082),
                        (0.48 + (((hb >> 12) & 7) as f32) * 0.02, 0.74 - (((hb >> 15) & 7) as f32) * 0.02, 0.088),
                    ];
                    let base_y = y as f32;
                    let above_air = snap.get_voxel(x + 1, y + 2, z + 1) == BLOCK_AIR;
                    for (ci, &(ox, oz, rad)) in offsets.iter().enumerate() {
                        let sx = x as f32 + ox;
                        let sz = z as f32 + oz;
                        let culm_col = if ci == 0 { [0.22, 0.58, 0.24] } else if ci == 1 { [0.28, 0.66, 0.26] } else { [0.18, 0.52, 0.22] };
                        push_flora_mini_box(mesh, sx, base_y, sz, rad, 1.0, culm_col, 0.12, 0.0);
                        // Anel claro de nó no meio do colmo!
                        push_flora_mini_box(mesh, sx, base_y + 0.46, sz, rad * 1.18, 0.08, [0.56, 0.76, 0.38], 0.14, 0.0);
                        // Folhinhas delicadas saindo dos nós superiores ou do topo!
                        if above_air || ((y + ci) % 3 == 0) {
                            let ldir = if ci % 2 == 0 { 0.24 } else { -0.24 };
                            push_flora_mini_box(mesh, sx + ldir, base_y + 0.62, sz, 0.16, 0.055, [0.30, 0.68, 0.26], 0.65, 0.0);
                        }
                    }
                    continue;
                }

                if !matches!(
                    id,
                    BLOCK_GRASS
                        | BLOCK_AUTUMN_GRASS
                        | BLOCK_SAND
                        | BLOCK_VOID_OBSIDIAN
                        | BLOCK_SNOW
                        | BLOCK_MUSHROOM_GRASS
                        | BLOCK_SWAMP_GRASS
                        | BLOCK_JUNGLE_GRASS
                        | BLOCK_TERRACOTTA
                        | BLOCK_GLACIER_ICE
                        | BLOCK_VOLCANIC_BASALT
                        | BLOCK_CORAL_SAND
                ) {
                    continue;
                }
                if snap.get_voxel(x + 1, y + 2, z + 1) != BLOCK_AIR {
                    continue;
                }

                // Juncos altos na margem da água!
                let near_water = snap.get_voxel(x + 2, y + 1, z + 1) == BLOCK_WATER
                    || snap.get_voxel(x, y + 1, z + 1) == BLOCK_WATER
                    || snap.get_voxel(x + 1, y + 1, z + 2) == BLOCK_WATER
                    || snap.get_voxel(x + 1, y + 1, z) == BLOCK_WATER;
                if near_water
                    && matches!(
                        id,
                        BLOCK_GRASS | BLOCK_SAND | BLOCK_AUTUMN_GRASS | BLOCK_SWAMP_GRASS | BLOCK_JUNGLE_GRASS | BLOCK_CORAL_SAND
                    )
                {
                    let wx = origin[0] + x as i32;
                    let wy = origin[1] + y as i32;
                    let wz = origin[2] + z as i32;
                    let hr = flora_hash(wx, wy, wz);
                    if (hr & 255) < 128 {
                        let rx = x as f32 + 0.22 + (((hr >> 8) & 15) as f32 / 15.0) * 0.56;
                        let rz = z as f32 + 0.22 + (((hr >> 12) & 15) as f32 / 15.0) * 0.56;
                        let rh = 0.78 + (((hr >> 16) & 7) as f32 / 7.0) * 0.58;
                        let ry = (y + 1) as f32;
                        push_flora_mini_box(mesh, rx, ry, rz, 0.034, rh, [0.30, 0.62, 0.26], 0.95, 0.0);
                        // Espiga marrom-dourada de taboa na ponta!
                        push_flora_mini_box(mesh, rx, ry + rh * 0.72, rz, 0.054, 0.17, [0.54, 0.34, 0.18], 1.0, 0.0);
                    }
                }

                let wx = origin[0] + x as i32;
                let wy = origin[1] + y as i32;
                let wz = origin[2] + z as i32;
                let h = flora_hash(wx, wy, wz);
                let roll = h & 255;

                // Deslocamento orgânico dentro do bloco (0.18..0.82)
                let ox = 0.18 + (((h >> 8) & 31) as f32 / 31.0) * 0.64;
                let oz = 0.18 + (((h >> 13) & 31) as f32 / 31.0) * 0.64;
                let bx = x as f32 + ox;
                let by = (y + 1) as f32;
                let bz = z as f32 + oz;

                match id {
                    BLOCK_GRASS => {
                        // Grama Frondosa Hytale (base esmeralda fundindo com o chão + pontas ricas — FIM dos triângulos amarelo-claros!)
                        let meadow = ((wx as f32 * 0.035).sin() * (wz as f32 * 0.035).cos()) * 0.5 + 0.5;
                        let c_bot = [
                            0.16 + meadow * 0.06,
                            0.42 + meadow * 0.08,
                            0.16 + (1.0 - meadow) * 0.04,
                        ];
                        let c_top = [
                            0.32 + meadow * 0.12,
                            0.64 + meadow * 0.10,
                            0.20 + (1.0 - meadow) * 0.05,
                        ];

                        if roll < 134 {
                            // Moita frondosa em leque (topo orgânico 0.54*gw em vez de ponta afiada "dente de tubarão"!)
                            let gh = 0.36 + (((h >> 18) & 15) as f32 / 15.0) * 0.38;
                            let gw = 0.16 + (((h >> 22) & 7) as f32 / 7.0) * 0.07;
                            let lean_x = ((((h >> 25) & 7) as f32 / 7.0) - 0.5) * 0.18;
                            let lean_z = ((((h >> 28) & 7) as f32 / 7.0) - 0.5) * 0.18;
                            push_flora_quad(
                                mesh,
                                [bx - gw, by, bz - gw],
                                [bx + gw, by, bz + gw],
                                [bx + gw * 0.54 + lean_x, by + gh, bz + gw * 0.54 + lean_z],
                                [bx - gw * 0.54 + lean_x, by + gh, bz - gw * 0.54 + lean_z],
                                c_bot,
                                c_top,
                                1.0,
                                0.0,
                            );
                            push_flora_quad(
                                mesh,
                                [bx - gw, by, bz + gw],
                                [bx + gw, by, bz - gw],
                                [bx + gw * 0.54 - lean_x, by + gh, bz - gw * 0.54 + lean_z],
                                [bx - gw * 0.54 - lean_x, by + gh, bz + gw * 0.54 + lean_z],
                                c_bot,
                                c_top,
                                1.0,
                                0.0,
                            );
                            if roll < 44 {
                                let bx2 = x as f32 + (1.0 - ox).clamp(0.16, 0.84);
                                let bz2 = z as f32 + (1.0 - oz).clamp(0.16, 0.84);
                                let gh2 = gh * 0.78;
                                let gw2 = gw * 0.85;
                                push_flora_quad(
                                    mesh,
                                    [bx2 - gw2, by, bz2 - gw2],
                                    [bx2 + gw2, by, bz2 + gw2],
                                    [bx2 + gw2 * 0.52 + lean_z, by + gh2, bz2 + gw2 * 0.52 - lean_x],
                                    [bx2 - gw2 * 0.52 + lean_z, by + gh2, bz2 - gw2 * 0.52 - lean_x],
                                    c_bot,
                                    c_top,
                                    0.90,
                                    0.0,
                                );
                            }
                        } else if roll < 158 {
                            // Flores pastéis aconchegantes (margarida, botão-de-ouro, rosa, azul-celeste, lavanda)
                            let fh = 0.24 + (((h >> 18) & 3) as f32) * 0.05;
                            let petal = match (h >> 20) & 7 {
                                0 | 1 => [1.00, 0.86, 0.34], // Botão-de-ouro
                                2 => [1.00, 0.98, 0.94],     // Margarida creme
                                3 | 4 => [0.98, 0.62, 0.72], // Rosa pastel
                                5 => [0.54, 0.84, 1.00],     // Azul celeste
                                6 => [0.80, 0.62, 0.98],     // Lavanda
                                _ => [1.00, 0.72, 0.44],     // Pêssego dourado
                            };
                            push_flora_mini_box(mesh, bx, by, bz, 0.026, fh, [0.30, 0.66, 0.26], 0.75, 0.0);
                            push_flora_mini_box(mesh, bx, by + fh, bz, 0.084, 0.072, petal, 1.0, 0.18);
                            // Miolo quente da flor
                            push_flora_mini_box(mesh, bx, by + fh + 0.050, bz, 0.036, 0.034, [1.0, 0.92, 0.46], 1.0, 0.24);
                        } else if roll < 180 {
                            // Trevo / pedrinha lisa quente no chão
                            if roll < 174 {
                                push_flora_mini_box(mesh, bx, by, bz, 0.12, 0.065, [0.64, 0.62, 0.58], 0.0, 0.0);
                            } else {
                                push_flora_mini_box(mesh, bx, by, bz, 0.14, 0.04, [0.34, 0.72, 0.30], 0.2, 0.0);
                            }
                        } else if roll < 184 {
                            // Cogumelo fada bioluminescente (brilho mágico dourado ou turquesa à noite!)
                            let is_warm = (h >> 19) & 1 == 0;
                            let cap = if is_warm { [1.0, 0.78, 0.36] } else { [0.36, 0.94, 1.0] };
                            push_flora_mini_box(mesh, bx, by, bz, 0.036, 0.14, [0.92, 0.88, 0.80], 0.15, 0.0);
                            push_flora_mini_box(mesh, bx, by + 0.14, bz, 0.105, 0.075, cap, 0.25, 0.72);
                        } else if roll < 188 {
                            // Arbusto 3D frondoso compacto (2 camadas)!
                            push_flora_mini_box(mesh, bx, by, bz, 0.24, 0.26, [0.22, 0.54, 0.22], 0.32, 0.0);
                            push_flora_mini_box(mesh, bx + 0.04, by + 0.20, bz - 0.04, 0.16, 0.15, [0.32, 0.68, 0.26], 0.45, 0.0);
                        }
                    }
                    BLOCK_SWAMP_GRASS => {
                        // PÂNTANO EXUBERANTE (fim do chão pelado!): juncos altos, samambaias, moitas, pedras musgosas e cogumelos!
                        let bog_var = ((wx as f32 * 0.05).sin() * (wz as f32 * 0.05).cos()) * 0.5 + 0.5;
                        let c_bot = [0.14 + bog_var * 0.06, 0.34 + bog_var * 0.08, 0.20];
                        let c_top = [0.28 + bog_var * 0.12, 0.62 + bog_var * 0.12, 0.34];
                        if roll < 126 {
                            let gh = 0.42 + (((h >> 18) & 15) as f32 / 15.0) * 0.52;
                            let gw = 0.16 + (((h >> 22) & 7) as f32 / 7.0) * 0.06;
                            let lean_x = ((((h >> 25) & 7) as f32 / 7.0) - 0.5) * 0.22;
                            let lean_z = ((((h >> 28) & 7) as f32 / 7.0) - 0.5) * 0.22;
                            push_flora_quad(mesh, [bx - gw, by, bz - gw], [bx + gw, by, bz + gw], [bx + gw * 0.52 + lean_x, by + gh, bz + gw * 0.52 + lean_z], [bx - gw * 0.52 + lean_x, by + gh, bz - gw * 0.52 + lean_z], c_bot, c_top, 1.0, 0.0);
                            push_flora_quad(mesh, [bx - gw, by, bz + gw], [bx + gw, by, bz - gw], [bx + gw * 0.52 - lean_x, by + gh, bz - gw * 0.52 + lean_z], [bx - gw * 0.52 - lean_x, by + gh, bz + gw * 0.52 + lean_z], c_bot, c_top, 1.0, 0.0);
                            if roll < 70 {
                                let bx2 = x as f32 + (1.0 - ox).clamp(0.16, 0.84);
                                let bz2 = z as f32 + (1.0 - oz).clamp(0.16, 0.84);
                                push_flora_quad(mesh, [bx2 - gw * 0.85, by, bz2 - gw * 0.85], [bx2 + gw * 0.85, by, bz2 + gw * 0.85], [bx2 + gw * 0.45 + lean_z, by + gh * 0.78, bz2 + gw * 0.45 - lean_x], [bx2 - gw * 0.45 + lean_z, by + gh * 0.78, bz2 - gw * 0.45 - lean_x], c_bot, c_top, 0.9, 0.0);
                            }
                        } else if roll < 156 {
                            // Samambaia larga de pântano / arbusto úmido
                            push_flora_mini_box(mesh, bx, by, bz, 0.24, 0.20, [0.16, 0.44, 0.24], 0.38, 0.0);
                            push_flora_mini_box(mesh, bx, by + 0.16, bz, 0.18, 0.14, [0.24, 0.58, 0.30], 0.52, 0.0);
                        } else if roll < 176 {
                            // Pedra musgosa / raiz retorcida no chão do pântano
                            if roll < 168 {
                                push_flora_mini_box(mesh, bx, by, bz, 0.16, 0.10, [0.36, 0.40, 0.36], 0.0, 0.0);
                                push_flora_mini_box(mesh, bx, by + 0.09, bz, 0.14, 0.035, [0.22, 0.48, 0.26], 0.0, 0.0);
                            } else {
                                push_flora_mini_box(mesh, bx, by, bz, 0.20, 0.08, [0.34, 0.24, 0.16], 0.0, 0.0);
                            }
                        } else if roll < 188 {
                            // Cogumelos de pântano (alguns turquesa/âmbar bioluminescentes sutis!)
                            let glow = if roll < 181 { 0.62 } else { 0.0 };
                            let cap = if (h >> 19) & 1 == 0 { [0.28, 0.88, 0.72] } else { [0.88, 0.64, 0.24] };
                            push_flora_mini_box(mesh, bx, by, bz, 0.038, 0.15, [0.78, 0.76, 0.68], 0.15, 0.0);
                            push_flora_mini_box(mesh, bx, by + 0.15, bz, 0.11, 0.075, cap, 0.25, glow);
                        } else if roll < 198 {
                            // Flor de lótus/orquídea selvagem do pântano
                            let petal = if (h >> 20) & 1 == 0 { [0.82, 0.48, 0.94] } else { [0.96, 0.82, 0.36] };
                            push_flora_mini_box(mesh, bx, by, bz, 0.028, 0.26, [0.22, 0.52, 0.28], 0.75, 0.0);
                            push_flora_mini_box(mesh, bx, by + 0.26, bz, 0.09, 0.075, petal, 1.0, 0.18);
                        }
                    }
                    BLOCK_JUNGLE_GRASS => {
                        // SELVA TROPICAL EXUBERANTE: capim alto denso, samambaias, arbustos e orquídeas vibrantes!
                        let c_bot = [0.10, 0.44, 0.18];
                        let c_top = [0.26, 0.78, 0.28];
                        if roll < 138 {
                            let gh = 0.46 + (((h >> 18) & 15) as f32 / 15.0) * 0.54;
                            let gw = 0.12 + (((h >> 22) & 7) as f32 / 7.0) * 0.05;
                            let lean_x = ((((h >> 25) & 7) as f32 / 7.0) - 0.5) * 0.22;
                            let lean_z = ((((h >> 28) & 7) as f32 / 7.0) - 0.5) * 0.22;
                            push_flora_quad(mesh, [bx - gw, by, bz - gw], [bx + gw, by, bz + gw], [bx + gw * 0.22 + lean_x, by + gh, bz + gw * 0.22 + lean_z], [bx - gw * 0.22 + lean_x, by + gh, bz - gw * 0.22 + lean_z], c_bot, c_top, 1.0, 0.0);
                            push_flora_quad(mesh, [bx - gw, by, bz + gw], [bx + gw, by, bz - gw], [bx + gw * 0.22 - lean_x, by + gh, bz - gw * 0.22 + lean_z], [bx - gw * 0.22 - lean_x, by + gh, bz + gw * 0.22 + lean_z], c_bot, c_top, 1.0, 0.0);
                            if roll < 88 {
                                let bx2 = x as f32 + (1.0 - ox).clamp(0.16, 0.84);
                                let bz2 = z as f32 + (1.0 - oz).clamp(0.16, 0.84);
                                push_flora_quad(mesh, [bx2 - gw, by, bz2 - gw], [bx2 + gw, by, bz2 + gw], [bx2 + lean_z, by + gh * 0.82, bz2 - lean_x], [bx2 - gw * 0.2 + lean_z, by + gh * 0.82, bz2 - gw * 0.2 - lean_x], c_bot, c_top, 0.9, 0.0);
                            }
                        } else if roll < 172 {
                            // Orquídeas & Hibiscos tropicais super coloridos!
                            let petal = match (h >> 20) & 3 {
                                0 => [0.98, 0.26, 0.42],
                                1 => [1.00, 0.78, 0.18],
                                2 => [0.92, 0.36, 0.96],
                                _ => [0.24, 0.88, 0.96],
                            };
                            let fh = 0.28 + (((h >> 18) & 3) as f32) * 0.06;
                            push_flora_mini_box(mesh, bx, by, bz, 0.032, fh, [0.16, 0.56, 0.22], 0.75, 0.0);
                            push_flora_mini_box(mesh, bx, by + fh, bz, 0.10, 0.085, petal, 1.0, 0.16);
                        } else if roll < 194 {
                            // Arbusto tropical frondoso
                            push_flora_mini_box(mesh, bx, by, bz, 0.28, 0.30, [0.14, 0.50, 0.20], 0.35, 0.0);
                            push_flora_mini_box(mesh, bx + 0.05, by + 0.24, bz - 0.05, 0.18, 0.16, [0.24, 0.68, 0.26], 0.48, 0.0);
                        }
                    }
                    BLOCK_TERRACOTTA => {
                        // CÂNION DE TERRACOTA: capim seco dourado, mini-cactos, pedras de arenito e lascas de cristal!
                        if roll < 42 {
                            let gw = 0.12;
                            let gh = 0.34 + (((h >> 18) & 7) as f32 / 7.0) * 0.22;
                            push_flora_quad(mesh, [bx - gw, by, bz - gw], [bx + gw, by, bz + gw], [bx + gw * 0.22, by + gh, bz + gw * 0.22], [bx - gw * 0.22, by + gh, bz - gw * 0.22], [0.58, 0.42, 0.22], [0.90, 0.72, 0.36], 0.85, 0.0);
                            push_flora_quad(mesh, [bx - gw, by, bz + gw], [bx + gw, by, bz - gw], [bx + gw * 0.22, by + gh, bz - gw * 0.22], [bx - gw * 0.22, by + gh, bz + gw * 0.22], [0.58, 0.42, 0.22], [0.90, 0.72, 0.36], 0.85, 0.0);
                        } else if roll < 54 {
                            // Mini-cacto esculpido com flor amarela no topo
                            let ch = 0.32 + (((h >> 18) & 3) as f32) * 0.08;
                            push_flora_mini_box(mesh, bx, by, bz, 0.085, ch, [0.24, 0.58, 0.28], 0.08, 0.0);
                            push_flora_mini_box(mesh, bx, by + ch, bz, 0.048, 0.048, [1.0, 0.82, 0.24], 0.15, 0.15);
                        } else if roll < 74 {
                            push_flora_mini_box(mesh, bx, by, bz, 0.14, 0.08, [0.74, 0.44, 0.28], 0.0, 0.0);
                        } else if roll < 82 {
                            let col = if (h >> 19) & 1 == 0 { [0.34, 0.88, 1.0] } else { [0.98, 0.52, 0.74] };
                            push_flora_mini_box(mesh, bx, by, bz, 0.055, 0.26, col, 0.0, 0.72);
                        }
                    }
                    BLOCK_GLACIER_ICE => {
                        if roll < 32 {
                            if roll < 22 {
                                let ih = 0.18 + (((h >> 18) & 7) as f32 / 7.0) * 0.22;
                                push_flora_mini_box(mesh, bx, by, bz, 0.065, ih, [0.68, 0.92, 1.0], 0.0, 0.22);
                            } else {
                                push_flora_mini_box(mesh, bx, by, bz, 0.052, 0.24, [0.38, 0.90, 1.0], 0.0, 0.68);
                            }
                        }
                    }
                    BLOCK_VOLCANIC_BASALT => {
                        if roll < 56 {
                            if roll < 18 {
                                // Brasa vulcânica / fissura quente brotando do basalto!
                                push_flora_mini_box(mesh, bx, by, bz, 0.065, 0.14, [1.0, 0.46, 0.14], 0.0, 0.82);
                            } else if roll < 38 {
                                // Estilhaço de obsidiana
                                let oh = 0.20 + (((h >> 18) & 7) as f32 / 7.0) * 0.24;
                                push_flora_mini_box(mesh, bx, by, bz, 0.06, oh, [0.22, 0.18, 0.30], 0.0, 0.0);
                            } else {
                                push_flora_mini_box(mesh, bx, by, bz, 0.14, 0.08, [0.30, 0.26, 0.30], 0.0, 0.0);
                            }
                        }
                    }
                    BLOCK_CORAL_SAND => {
                        if roll < 68 {
                            if roll < 32 {
                                // Corais tropicais coloridos na praia!
                                let ccol = match (h >> 19) & 3 {
                                    0 => [0.98, 0.44, 0.56],
                                    1 => [1.00, 0.62, 0.28],
                                    2 => [0.28, 0.88, 0.82],
                                    _ => [0.84, 0.48, 0.96],
                                };
                                push_flora_mini_box(mesh, bx, by, bz, 0.09, 0.16, ccol, 0.18, 0.12);
                            } else if roll < 50 {
                                push_flora_mini_box(mesh, bx, by, bz, 0.08, 0.04, [0.98, 0.94, 0.86], 0.0, 0.0);
                            } else {
                                let gw = 0.11;
                                let gh = 0.34;
                                push_flora_quad(mesh, [bx - gw, by, bz - gw], [bx + gw, by, bz + gw], [bx + gw * 0.22, by + gh, bz + gw * 0.22], [bx - gw * 0.22, by + gh, bz - gw * 0.22], [0.46, 0.64, 0.30], [0.76, 0.84, 0.42], 0.9, 0.0);
                            }
                        }
                    }
                    BLOCK_SNOW => {
                        if roll < 10 {
                            // Pedrinha gelada / tufo alpino seco saindo da neve
                            if roll < 6 {
                                push_flora_mini_box(mesh, bx, by, bz, 0.11, 0.07, [0.66, 0.72, 0.80], 0.0, 0.0);
                            } else {
                                push_flora_mini_box(mesh, bx, by, bz, 0.05, 0.16, [0.58, 0.88, 1.0], 0.0, 0.65);
                            }
                        }
                    }
                    BLOCK_SAND => {
                        if roll < 16 {
                            if roll < 9 {
                                push_flora_mini_box(mesh, bx, by, bz, 0.11, 0.07, [0.84, 0.72, 0.50], 0.0, 0.0);
                            } else {
                                let gw = 0.15;
                                let gh = 0.30;
                                push_flora_quad(mesh, [bx - gw, by, bz], [bx + gw, by, bz], [bx + gw, by + gh, bz], [bx - gw, by + gh, bz], [0.62, 0.52, 0.30], [0.82, 0.70, 0.42], 0.75, 0.0);
                                push_flora_quad(mesh, [bx, by, bz - gw], [bx, by, bz + gw], [bx, by + gh, bz + gw], [bx, by + gh, bz - gw], [0.62, 0.52, 0.30], [0.82, 0.70, 0.42], 0.75, 0.0);
                            }
                        }
                    }
                    BLOCK_MUSHROOM_GRASS => {
                        if roll < 86 {
                            // Grama turquesa rica do Bosque de Cogumelos (sem estourar branco!)
                            let gh = 0.24 + (((h >> 18) & 15) as f32 / 15.0) * 0.30;
                            let gw = 0.16;
                            let c_bot = [0.12, 0.42, 0.40];
                            let c_top = [0.24, 0.74, 0.68];
                            push_flora_quad(mesh, [bx - gw, by, bz - gw], [bx + gw, by, bz + gw], [bx + gw * 0.8, by + gh, bz + gw * 0.8], [bx - gw * 0.8, by + gh, bz - gw * 0.8], c_bot, c_top, 1.0, 0.0);
                            push_flora_quad(mesh, [bx - gw, by, bz + gw], [bx + gw, by, bz - gw], [bx + gw * 0.8, by + gh, bz - gw * 0.8], [bx - gw * 0.8, by + gh, bz + gw * 0.8], c_bot, c_top, 1.0, 0.0);
                        } else if roll < 104 {
                            // Mini-cogumelo fofo (só alguns raros brilham suavemente!)
                            let is_pink = (h >> 19) & 1 == 0;
                            let cap = if is_pink { [0.88, 0.38, 0.66] } else { [0.24, 0.82, 0.84] };
                            let mh = 0.15 + (((h >> 16) & 3) as f32) * 0.04;
                            let glow = if roll < 92 { 0.45 } else { 0.0 };
                            push_flora_mini_box(mesh, bx, by, bz, 0.040, mh, [0.90, 0.86, 0.78], 0.15, 0.0);
                            push_flora_mini_box(mesh, bx, by + mh, bz, 0.11, 0.075, cap, 0.25, glow);
                        }
                    }
                    BLOCK_AUTUMN_GRASS => {
                        if roll < 95 {
                            // Grama dourada de Outono balançando ao vento!
                            let gh = 0.26 + (((h >> 18) & 15) as f32 / 15.0) * 0.36;
                            let gw = 0.16;
                            let c_bot = [0.66, 0.42, 0.16];
                            let c_top = [0.94, 0.68, 0.24];
                            push_flora_quad(mesh, [bx - gw, by, bz - gw], [bx + gw, by, bz + gw], [bx + gw * 0.8, by + gh, bz + gw * 0.8], [bx - gw * 0.8, by + gh, bz - gw * 0.8], c_bot, c_top, 1.0, 0.0);
                            push_flora_quad(mesh, [bx - gw, by, bz + gw], [bx + gw, by, bz - gw], [bx + gw * 0.8, by + gh, bz - gw * 0.8], [bx - gw * 0.8, by + gh, bz + gw * 0.8], c_bot, c_top, 1.0, 0.0);
                        } else if roll < 132 {
                            // Tapete de folhas caídas vermelhas/laranjas + cogumelinho de outono!
                            let leaf_col = if (h >> 19) & 1 == 0 { [0.88, 0.36, 0.16] } else { [0.96, 0.66, 0.20] };
                            push_flora_mini_box(mesh, bx, by, bz, 0.16, 0.025, leaf_col, 0.1, 0.0);
                        } else if roll < 140 {
                            push_flora_mini_box(mesh, bx, by, bz, 0.04, 0.14, [0.92, 0.86, 0.76], 0.1, 0.0);
                            push_flora_mini_box(mesh, bx, by + 0.14, bz, 0.11, 0.075, [0.88, 0.32, 0.18], 0.15, 0.0);
                        }
                    }
                    BLOCK_VOID_OBSIDIAN => {
                        if roll < 26 {
                            // Fragmento de cristal ciano ou brasa dourada brotando da obsidiana!
                            let is_gold = (h >> 19) & 3 == 0;
                            let col = if is_gold { [0.98, 0.76, 0.36] } else { [0.32, 0.88, 1.0] };
                            let ch = 0.24 + (((h >> 16) & 3) as f32) * 0.10;
                            push_flora_mini_box(mesh, bx, by, bz, 0.06, ch, col, 0.0, 1.0);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}

fn push_water_quad(
    mesh: &mut ChunkMeshData,
    verts: [(u32, u32, u32); 4],
    normal_dir: u32,
    shore_ao: [u8; 4],
    depth_tag: u8,
    light: PackedLight,
    color_rgb565: u16,
) {
    let base = mesh.water_vertices.len() as u32;
    for i in 0..4 {
        let (x, y, z) = verts[i];
        mesh.water_vertices.push(PackedVoxelVertex::pack(
            x,
            y,
            z,
            normal_dir,
            shore_ao[i] as u32,
            false,
            depth_tag,
            light,
            color_rgb565,
        ));
    }
    if (shore_ao[0] as u16 + shore_ao[2] as u16) > (shore_ao[1] as u16 + shore_ao[3] as u16) {
        mesh.water_indices
            .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    } else {
        mesh.water_indices
            .extend_from_slice(&[base + 1, base + 2, base + 3, base + 1, base + 3, base]);
    }
}

/// Gera quads greedy para água cristalina com profundidade real (material_tag = 1..6) e espuma de margem (shore_ao = 0..3)!
fn mesh_water_surface(snap: &ChunkSnapshot, reg: &BlockRegistry, mesh: &mut ChunkMeshData) {
    let water_info = reg.get(BLOCK_WATER);
    let color565 = water_info.color_rgb565;

    for y in 0..CHUNK_SIZE {
        let mut mask = [0u32; CHUNK_SIZE];
        let mut cell_meta = [[(0u8, [3u8; 4], 15u8); CHUNK_SIZE]; CHUNK_SIZE];
        let mut any = false;
        let py_pad = y + 1;

        for z in 0..CHUNK_SIZE {
            let mut row = 0u32;
            let pz_pad = z + 1;
            for x in 0..CHUNK_SIZE {
                let px_pad = x + 1;
                if snap.get_voxel(px_pad, py_pad, pz_pad) == BLOCK_WATER
                    && snap.get_voxel(px_pad, py_pad + 1, pz_pad) == BLOCK_AIR
                {
                    row |= 1u32 << x;
                    any = true;

                    // Profundidade vertical (1 = raso cristalino turquesa, 6 = fundo azul safira!)
                    let mut depth = 1u8;
                    while depth < 6 && py_pad >= depth as usize {
                        let below = snap.get_voxel(px_pad, py_pad - depth as usize, pz_pad);
                        if below == BLOCK_WATER {
                            depth += 1;
                        } else {
                            break;
                        }
                    }

                    // Contato com margens/pedras nos 4 cantos (0 = encostado na margem -> espuma branca!)
                    let xm = reg.is_opaque(snap.get_voxel(px_pad - 1, py_pad, pz_pad));
                    let xp = reg.is_opaque(snap.get_voxel(px_pad + 1, py_pad, pz_pad));
                    let zm = reg.is_opaque(snap.get_voxel(px_pad, py_pad, pz_pad - 1));
                    let zp = reg.is_opaque(snap.get_voxel(px_pad, py_pad, pz_pad + 1));
                    let ao = [
                        vertex_ao(xm, zm, reg.is_opaque(snap.get_voxel(px_pad - 1, py_pad, pz_pad - 1))),
                        vertex_ao(xm, zp, reg.is_opaque(snap.get_voxel(px_pad - 1, py_pad, pz_pad + 1))),
                        vertex_ao(xp, zp, reg.is_opaque(snap.get_voxel(px_pad + 1, py_pad, pz_pad + 1))),
                        vertex_ao(xp, zm, reg.is_opaque(snap.get_voxel(px_pad + 1, py_pad, pz_pad - 1))),
                    ];
                    // Inclui sky-light (4 faixas) na chave do greedy merge para nunca manchar um lago ensolarado com sombra de 1 canto!
                    let sky_bucket = snap.get_light(px_pad, py_pad + 1, pz_pad).sky() >> 2;
                    cell_meta[z][x] = (depth, ao, sky_bucket);
                }
            }
            mask[z] = row;
        }
        if !any {
            continue;
        }

        // Greedy merge 2D no plano XZ preservando profundidade e espuma de margem!
        for v in 0..CHUNK_SIZE {
            while mask[v] != 0 {
                let u = mask[v].trailing_zeros() as usize;
                let meta = cell_meta[v][u];
                let mut w = 1usize;
                while u + w < CHUNK_SIZE
                    && ((mask[v] >> (u + w)) & 1) != 0
                    && cell_meta[v][u + w] == meta
                {
                    w += 1;
                }
                let width_mask: u32 = if w == 32 { u32::MAX } else { ((1u32 << w) - 1) << u };
                let mut h = 1usize;
                'grow_h: while v + h < CHUNK_SIZE && (mask[v + h] & width_mask) == width_mask {
                    for dx in 0..w {
                        if cell_meta[v + h][u + dx] != meta {
                            break 'grow_h;
                        }
                    }
                    h += 1;
                }
                for dv in 0..h {
                    mask[v + dv] &= !width_mask;
                }
                let light = snap.get_light(u + 1, y + 2, v + 1);
                let py = (y + 1) as u32;
                let x0 = u as u32;
                let x1 = (u + w) as u32;
                let z0 = v as u32;
                let z1 = (v + h) as u32;
                push_water_quad(
                    mesh,
                    [(x0, py, z0), (x0, py, z1), (x1, py, z1), (x1, py, z0)],
                    2,
                    meta.1,
                    meta.0,
                    light,
                    color565,
                );
            }
        }
    }

    // Laterais verticais de Cachoeiras (qualquer bloco de água adjacente a Ar nas 4 direções horizontais!)
    for y in 0..CHUNK_SIZE {
        for z in 0..CHUNK_SIZE {
            for x in 0..CHUNK_SIZE {
                if snap.get_voxel(x + 1, y + 1, z + 1) != BLOCK_WATER {
                    continue;
                }
                let x0 = x as u32;
                let x1 = (x + 1) as u32;
                let y0 = y as u32;
                let y1 = (y + 1) as u32;
                let z0 = z as u32;
                let z1 = (z + 1) as u32;
                let wf_ao = [3u8; 4];
                if snap.get_voxel(x + 2, y + 1, z + 1) == BLOCK_AIR {
                    let light = snap.get_light(x + 2, y + 1, z + 1);
                    push_water_quad(mesh, [(x1, y0, z0), (x1, y1, z0), (x1, y1, z1), (x1, y0, z1)], 0, wf_ao, 2, light, color565);
                }
                if snap.get_voxel(x, y + 1, z + 1) == BLOCK_AIR {
                    let light = snap.get_light(x, y + 1, z + 1);
                    push_water_quad(mesh, [(x0, y0, z0), (x0, y0, z1), (x0, y1, z1), (x0, y1, z0)], 1, wf_ao, 2, light, color565);
                }
                if snap.get_voxel(x + 1, y + 1, z + 2) == BLOCK_AIR {
                    let light = snap.get_light(x + 1, y + 1, z + 2);
                    push_water_quad(mesh, [(x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)], 4, wf_ao, 2, light, color565);
                }
                if snap.get_voxel(x + 1, y + 1, z) == BLOCK_AIR {
                    let light = snap.get_light(x + 1, y + 1, z);
                    push_water_quad(mesh, [(x0, y0, z0), (x0, y1, z0), (x1, y1, z0), (x1, y0, z0)], 5, wf_ao, 2, light, color565);
                }
            }
        }
    }
}

fn push_quad(
    mesh: &mut ChunkMeshData,
    verts: [(u32, u32, u32); 4],
    normal_dir: u32,
    ao: [u8; 4],
    emissive: bool,
    material_tag: u8,
    light: PackedLight,
    color_rgb565: u16,
) {
    let base = mesh.vertices.len() as u32;
    for i in 0..4 {
        let (x, y, z) = verts[i];
        mesh.vertices.push(PackedVoxelVertex::pack(
            x,
            y,
            z,
            normal_dir,
            ao[i] as u32,
            emissive,
            material_tag,
            light,
            color_rgb565,
        ));
    }
    // Flip de diagonal para eliminar artefatos de interpolação de Ambient Occlusion
    if (ao[0] as u16 + ao[2] as u16) > (ao[1] as u16 + ao[3] as u16) {
        mesh.indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    } else {
        mesh.indices
            .extend_from_slice(&[base + 1, base + 2, base + 3, base + 1, base + 3, base]);
    }
}

/// Greedy merge 2D por bitmask sobre uma fatia 32x32 (u: 0..32 em bits, v: 0..32 em linhas).
fn greedy_merge_slice<F>(
    mask: &mut [u32; CHUNK_SIZE],
    cells: &[[FaceCell; CHUNK_SIZE]; CHUNK_SIZE],
    reg: &BlockRegistry,
    mut emit: F,
) where
    F: FnMut(usize, usize, usize, usize, FaceCell, u16, bool),
{
    for v in 0..CHUNK_SIZE {
        while mask[v] != 0 {
            let u = mask[v].trailing_zeros() as usize;
            let key = cells[v][u];
            let mut w = 1usize;
            while u + w < CHUNK_SIZE && ((mask[v] >> (u + w)) & 1) != 0 && cells[v][u + w] == key {
                w += 1;
            }
            let width_mask: u32 = if w == 32 { u32::MAX } else { ((1u32 << w) - 1) << u };

            let mut h = 1usize;
            'grow_h: while v + h < CHUNK_SIZE {
                if (mask[v + h] & width_mask) != width_mask {
                    break;
                }
                for du in 0..w {
                    if cells[v + h][u + du] != key {
                        break 'grow_h;
                    }
                }
                h += 1;
            }

            for dv in 0..h {
                mask[v + dv] &= !width_mask;
            }

            let info = reg.get(key.block_id);
            emit(u, v, w, h, key, info.color_rgb565, info.is_emissive);
        }
    }
}

fn mesh_axis_x(snap: &ChunkSnapshot, reg: &BlockRegistry, mesh: &mut ChunkMeshData) {
    let mut pos_slices = [[0u32; CHUNK_SIZE]; CHUNK_SIZE];
    let mut neg_slices = [[0u32; CHUNK_SIZE]; CHUNK_SIZE];
    let mut pos_any = 0u32;
    let mut neg_any = 0u32;

    // 1) Binary face culling ao longo de X (u = z, v = y) — apenas blocos opacos
    for y in 0..CHUNK_SIZE {
        for z in 0..CHUNK_SIZE {
            let mut col: u64 = 0;
            for px in 0..34usize {
                if reg.is_opaque(snap.get_voxel(px, y + 1, z + 1)) {
                    col |= 1u64 << px;
                }
            }
            let mut pf = ((col & !(col >> 1)) >> 1) as u32;
            while pf != 0 {
                let x = pf.trailing_zeros() as usize;
                pf &= pf - 1;
                pos_slices[x][y] |= 1u32 << z;
                pos_any |= 1u32 << x;
            }
            let mut nf = ((col & !(col << 1)) >> 1) as u32;
            while nf != 0 {
                let x = nf.trailing_zeros() as usize;
                nf &= nf - 1;
                neg_slices[x][y] |= 1u32 << z;
                neg_any |= 1u32 << x;
            }
        }
    }

    // 2) Greedy merge +X (normal_dir = 0)
    let mut cells = [[FaceCell::default(); CHUNK_SIZE]; CHUNK_SIZE];
    let mut slice_bits = pos_any;
    while slice_bits != 0 {
        let x = slice_bits.trailing_zeros() as usize;
        slice_bits &= slice_bits - 1;
        let ax = x + 2; // voxel de ar à frente (+X) no grid padded
        for y in 0..CHUNK_SIZE {
            let mut row = pos_slices[x][y];
            while row != 0 {
                let z = row.trailing_zeros() as usize;
                row &= row - 1;
                let id = snap.get_voxel(x + 1, y + 1, z + 1);
                let light = snap.get_light(ax, y + 1, z + 1);
                let py = y + 1;
                let pz = z + 1;
                let ym = is_occluder(snap, reg, ax, py - 1, pz);
                let yp = is_occluder(snap, reg, ax, py + 1, pz);
                let zm = is_occluder(snap, reg, ax, py, pz - 1);
                let zp = is_occluder(snap, reg, ax, py, pz + 1);
                let ao = [
                    vertex_ao(ym, zm, is_occluder(snap, reg, ax, py - 1, pz - 1)), // (y, z)
                    vertex_ao(yp, zm, is_occluder(snap, reg, ax, py + 1, pz - 1)), // (y+h, z)
                    vertex_ao(yp, zp, is_occluder(snap, reg, ax, py + 1, pz + 1)), // (y+h, z+w)
                    vertex_ao(ym, zp, is_occluder(snap, reg, ax, py - 1, pz + 1)), // (y, z+w)
                ];
                cells[y][z] = FaceCell { block_id: id, light, ao };
            }
        }
        let mut mask = pos_slices[x];
        greedy_merge_slice(&mut mask, &cells, reg, |u, v, w, h, cell, rgb565, em| {
            let px = (x + 1) as u32;
            let z0 = u as u32;
            let z1 = (u + w) as u32;
            let y0 = v as u32;
            let y1 = (v + h) as u32;
            push_quad(
                mesh,
                [(px, y0, z0), (px, y1, z0), (px, y1, z1), (px, y0, z1)],
                0,
                cell.ao,
                em,
                material_tag_for(cell.block_id),
                cell.light,
                rgb565,
            );
        });
    }

    // 3) Greedy merge -X (normal_dir = 1)
    let mut slice_bits = neg_any;
    while slice_bits != 0 {
        let x = slice_bits.trailing_zeros() as usize;
        slice_bits &= slice_bits - 1;
        let ax = x; // voxel de ar atrás (-X) no grid padded
        for y in 0..CHUNK_SIZE {
            let mut row = neg_slices[x][y];
            while row != 0 {
                let z = row.trailing_zeros() as usize;
                row &= row - 1;
                let id = snap.get_voxel(x + 1, y + 1, z + 1);
                let light = snap.get_light(ax, y + 1, z + 1);
                let py = y + 1;
                let pz = z + 1;
                let ym = is_occluder(snap, reg, ax, py - 1, pz);
                let yp = is_occluder(snap, reg, ax, py + 1, pz);
                let zm = is_occluder(snap, reg, ax, py, pz - 1);
                let zp = is_occluder(snap, reg, ax, py, pz + 1);
                let ao = [
                    vertex_ao(ym, zm, is_occluder(snap, reg, ax, py - 1, pz - 1)), // (y, z)
                    vertex_ao(ym, zp, is_occluder(snap, reg, ax, py - 1, pz + 1)), // (y, z+w)
                    vertex_ao(yp, zp, is_occluder(snap, reg, ax, py + 1, pz + 1)), // (y+h, z+w)
                    vertex_ao(yp, zm, is_occluder(snap, reg, ax, py + 1, pz - 1)), // (y+h, z)
                ];
                cells[y][z] = FaceCell { block_id: id, light, ao };
            }
        }
        let mut mask = neg_slices[x];
        greedy_merge_slice(&mut mask, &cells, reg, |u, v, w, h, cell, rgb565, em| {
            let px = x as u32;
            let z0 = u as u32;
            let z1 = (u + w) as u32;
            let y0 = v as u32;
            let y1 = (v + h) as u32;
            push_quad(
                mesh,
                [(px, y0, z0), (px, y0, z1), (px, y1, z1), (px, y1, z0)],
                1,
                cell.ao,
                em,
                material_tag_for(cell.block_id),
                cell.light,
                rgb565,
            );
        });
    }
}

fn mesh_axis_y(snap: &ChunkSnapshot, reg: &BlockRegistry, mesh: &mut ChunkMeshData) {
    let mut pos_slices = [[0u32; CHUNK_SIZE]; CHUNK_SIZE];
    let mut neg_slices = [[0u32; CHUNK_SIZE]; CHUNK_SIZE];
    let mut pos_any = 0u32;
    let mut neg_any = 0u32;

    // 1) Binary face culling ao longo de Y (u = x, v = z) — apenas blocos opacos
    for z in 0..CHUNK_SIZE {
        for x in 0..CHUNK_SIZE {
            let mut col: u64 = 0;
            for py in 0..34usize {
                if reg.is_opaque(snap.get_voxel(x + 1, py, z + 1)) {
                    col |= 1u64 << py;
                }
            }
            let mut pf = ((col & !(col >> 1)) >> 1) as u32;
            while pf != 0 {
                let y = pf.trailing_zeros() as usize;
                pf &= pf - 1;
                pos_slices[y][z] |= 1u32 << x;
                pos_any |= 1u32 << y;
            }
            let mut nf = ((col & !(col << 1)) >> 1) as u32;
            while nf != 0 {
                let y = nf.trailing_zeros() as usize;
                nf &= nf - 1;
                neg_slices[y][z] |= 1u32 << x;
                neg_any |= 1u32 << y;
            }
        }
    }

    // 2) Greedy merge +Y (topo, normal_dir = 2)
    let mut cells = [[FaceCell::default(); CHUNK_SIZE]; CHUNK_SIZE];
    let mut slice_bits = pos_any;
    while slice_bits != 0 {
        let y = slice_bits.trailing_zeros() as usize;
        slice_bits &= slice_bits - 1;
        let ay = y + 2;
        for z in 0..CHUNK_SIZE {
            let mut row = pos_slices[y][z];
            while row != 0 {
                let x = row.trailing_zeros() as usize;
                row &= row - 1;
                let id = snap.get_voxel(x + 1, y + 1, z + 1);
                let light = snap.get_light(x + 1, ay, z + 1);
                let px = x + 1;
                let pz = z + 1;
                let xm = is_occluder(snap, reg, px - 1, ay, pz);
                let xp = is_occluder(snap, reg, px + 1, ay, pz);
                let zm = is_occluder(snap, reg, px, ay, pz - 1);
                let zp = is_occluder(snap, reg, px, ay, pz + 1);
                let ao = [
                    vertex_ao(xm, zm, is_occluder(snap, reg, px - 1, ay, pz - 1)), // (x, z)
                    vertex_ao(xm, zp, is_occluder(snap, reg, px - 1, ay, pz + 1)), // (x, z+h)
                    vertex_ao(xp, zp, is_occluder(snap, reg, px + 1, ay, pz + 1)), // (x+w, z+h)
                    vertex_ao(xp, zm, is_occluder(snap, reg, px + 1, ay, pz - 1)), // (x+w, z)
                ];
                cells[z][x] = FaceCell { block_id: id, light, ao };
            }
        }
        let mut mask = pos_slices[y];
        greedy_merge_slice(&mut mask, &cells, reg, |u, v, w, h, cell, rgb565, em| {
            let py = (y + 1) as u32;
            let x0 = u as u32;
            let x1 = (u + w) as u32;
            let z0 = v as u32;
            let z1 = (v + h) as u32;
            push_quad(
                mesh,
                [(x0, py, z0), (x0, py, z1), (x1, py, z1), (x1, py, z0)],
                2,
                cell.ao,
                em,
                material_tag_for(cell.block_id),
                cell.light,
                rgb565,
            );
        });
    }

    // 3) Greedy merge -Y (fundo, normal_dir = 3)
    let mut slice_bits = neg_any;
    while slice_bits != 0 {
        let y = slice_bits.trailing_zeros() as usize;
        slice_bits &= slice_bits - 1;
        let ay = y;
        for z in 0..CHUNK_SIZE {
            let mut row = neg_slices[y][z];
            while row != 0 {
                let x = row.trailing_zeros() as usize;
                row &= row - 1;
                let id = snap.get_voxel(x + 1, y + 1, z + 1);
                let light = snap.get_light(x + 1, ay, z + 1);
                let px = x + 1;
                let pz = z + 1;
                let xm = is_occluder(snap, reg, px - 1, ay, pz);
                let xp = is_occluder(snap, reg, px + 1, ay, pz);
                let zm = is_occluder(snap, reg, px, ay, pz - 1);
                let zp = is_occluder(snap, reg, px, ay, pz + 1);
                let ao = [
                    vertex_ao(xm, zm, is_occluder(snap, reg, px - 1, ay, pz - 1)), // (x, z)
                    vertex_ao(xp, zm, is_occluder(snap, reg, px + 1, ay, pz - 1)), // (x+w, z)
                    vertex_ao(xp, zp, is_occluder(snap, reg, px + 1, ay, pz + 1)), // (x+w, z+h)
                    vertex_ao(xm, zp, is_occluder(snap, reg, px - 1, ay, pz + 1)), // (x, z+h)
                ];
                cells[z][x] = FaceCell { block_id: id, light, ao };
            }
        }
        let mut mask = neg_slices[y];
        greedy_merge_slice(&mut mask, &cells, reg, |u, v, w, h, cell, rgb565, em| {
            let py = y as u32;
            let x0 = u as u32;
            let x1 = (u + w) as u32;
            let z0 = v as u32;
            let z1 = (v + h) as u32;
            push_quad(
                mesh,
                [(x0, py, z0), (x1, py, z0), (x1, py, z1), (x0, py, z1)],
                3,
                cell.ao,
                em,
                material_tag_for(cell.block_id),
                cell.light,
                rgb565,
            );
        });
    }
}

fn mesh_axis_z(snap: &ChunkSnapshot, reg: &BlockRegistry, mesh: &mut ChunkMeshData) {
    let mut pos_slices = [[0u32; CHUNK_SIZE]; CHUNK_SIZE];
    let mut neg_slices = [[0u32; CHUNK_SIZE]; CHUNK_SIZE];
    let mut pos_any = 0u32;
    let mut neg_any = 0u32;

    // 1) Binary face culling ao longo de Z (u = x, v = y) — apenas blocos opacos
    for y in 0..CHUNK_SIZE {
        for x in 0..CHUNK_SIZE {
            let mut col: u64 = 0;
            for pz in 0..34usize {
                if reg.is_opaque(snap.get_voxel(x + 1, y + 1, pz)) {
                    col |= 1u64 << pz;
                }
            }
            let mut pf = ((col & !(col >> 1)) >> 1) as u32;
            while pf != 0 {
                let z = pf.trailing_zeros() as usize;
                pf &= pf - 1;
                pos_slices[z][y] |= 1u32 << x;
                pos_any |= 1u32 << z;
            }
            let mut nf = ((col & !(col << 1)) >> 1) as u32;
            while nf != 0 {
                let z = nf.trailing_zeros() as usize;
                nf &= nf - 1;
                neg_slices[z][y] |= 1u32 << x;
                neg_any |= 1u32 << z;
            }
        }
    }

    // 2) Greedy merge +Z (normal_dir = 4)
    let mut cells = [[FaceCell::default(); CHUNK_SIZE]; CHUNK_SIZE];
    let mut slice_bits = pos_any;
    while slice_bits != 0 {
        let z = slice_bits.trailing_zeros() as usize;
        slice_bits &= slice_bits - 1;
        let az = z + 2;
        for y in 0..CHUNK_SIZE {
            let mut row = pos_slices[z][y];
            while row != 0 {
                let x = row.trailing_zeros() as usize;
                row &= row - 1;
                let id = snap.get_voxel(x + 1, y + 1, z + 1);
                let light = snap.get_light(x + 1, y + 1, az);
                let px = x + 1;
                let py = y + 1;
                let xm = is_occluder(snap, reg, px - 1, py, az);
                let xp = is_occluder(snap, reg, px + 1, py, az);
                let ym = is_occluder(snap, reg, px, py - 1, az);
                let yp = is_occluder(snap, reg, px, py + 1, az);
                let ao = [
                    vertex_ao(xm, ym, is_occluder(snap, reg, px - 1, py - 1, az)), // (x, y)
                    vertex_ao(xp, ym, is_occluder(snap, reg, px + 1, py - 1, az)), // (x+w, y)
                    vertex_ao(xp, yp, is_occluder(snap, reg, px + 1, py + 1, az)), // (x+w, y+h)
                    vertex_ao(xm, yp, is_occluder(snap, reg, px - 1, py + 1, az)), // (x, y+h)
                ];
                cells[y][x] = FaceCell { block_id: id, light, ao };
            }
        }
        let mut mask = pos_slices[z];
        greedy_merge_slice(&mut mask, &cells, reg, |u, v, w, h, cell, rgb565, em| {
            let pz = (z + 1) as u32;
            let x0 = u as u32;
            let x1 = (u + w) as u32;
            let y0 = v as u32;
            let y1 = (v + h) as u32;
            push_quad(
                mesh,
                [(x0, y0, pz), (x1, y0, pz), (x1, y1, pz), (x0, y1, pz)],
                4,
                cell.ao,
                em,
                material_tag_for(cell.block_id),
                cell.light,
                rgb565,
            );
        });
    }

    // 3) Greedy merge -Z (normal_dir = 5)
    let mut slice_bits = neg_any;
    while slice_bits != 0 {
        let z = slice_bits.trailing_zeros() as usize;
        slice_bits &= slice_bits - 1;
        let az = z;
        for y in 0..CHUNK_SIZE {
            let mut row = neg_slices[z][y];
            while row != 0 {
                let x = row.trailing_zeros() as usize;
                row &= row - 1;
                let id = snap.get_voxel(x + 1, y + 1, z + 1);
                let light = snap.get_light(x + 1, y + 1, az);
                let px = x + 1;
                let py = y + 1;
                let xm = is_occluder(snap, reg, px - 1, py, az);
                let xp = is_occluder(snap, reg, px + 1, py, az);
                let ym = is_occluder(snap, reg, px, py - 1, az);
                let yp = is_occluder(snap, reg, px, py + 1, az);
                let ao = [
                    vertex_ao(xm, ym, is_occluder(snap, reg, px - 1, py - 1, az)), // (x, y)
                    vertex_ao(xm, yp, is_occluder(snap, reg, px - 1, py + 1, az)), // (x, y+h)
                    vertex_ao(xp, yp, is_occluder(snap, reg, px + 1, py + 1, az)), // (x+w, y+h)
                    vertex_ao(xp, ym, is_occluder(snap, reg, px + 1, py - 1, az)), // (x+w, y)
                ];
                cells[y][x] = FaceCell { block_id: id, light, ao };
            }
        }
        let mut mask = neg_slices[z];
        greedy_merge_slice(&mut mask, &cells, reg, |u, v, w, h, cell, rgb565, em| {
            let pz = z as u32;
            let x0 = u as u32;
            let x1 = (u + w) as u32;
            let y0 = v as u32;
            let y1 = (v + h) as u32;
            push_quad(
                mesh,
                [(x0, y0, pz), (x0, y1, pz), (x1, y1, pz), (x1, y0, pz)],
                5,
                cell.ao,
                em,
                material_tag_for(cell.block_id),
                cell.light,
                rgb565,
            );
        });
    }
}
