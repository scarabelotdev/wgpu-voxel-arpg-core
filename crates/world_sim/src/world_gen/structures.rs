use super::*;

pub(super) fn place_cozy_cottage(chunk: &mut CubicChunk, origin: [i32; 3], cfg: &WorldConfig, cx: i32, cz: i32, is_blacksmith: bool) {
    let (base_y, _) = sample_surface_height(cx, cz, cfg);
    for dx in -3i32..=3 {
        for dz in -3i32..=3 {
            for dy in -2..=0 {
                set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, BLOCK_MOSSY_STONE);
            }
        }
    }
    for dy in 1..=4 {
        for dx in -3i32..=3 {
            for dz in -3i32..=3 {
                let on_edge = dx.abs() == 3 || dz.abs() == 3;
                if !on_edge {
                    set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, BLOCK_AIR);
                    continue;
                }
                let door_z = if is_blacksmith { 3 } else { -3 };
                if dz == door_z && dx == 0 && dy <= 2 {
                    set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, BLOCK_AIR);
                    continue;
                }
                if dy == 2 && (dx == 0 || dz == 0) {
                    set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, BLOCK_AIR);
                    continue;
                }
                let blk = if dx.abs() == 3 && dz.abs() == 3 {
                    BLOCK_WOOD
                } else if dy == 1 {
                    BLOCK_STONE
                } else {
                    BLOCK_MUSHROOM_STEM
                };
                set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, blk);
            }
        }
    }
    // Telhado inclinado aconchegante de palha dourada
    for layer in 0..4i32 {
        let r = (4 - layer).max(1);
        for dx in -r..=r {
            for dz in -r..=r {
                set_world_block(chunk, origin, cx + dx, base_y + 5 + layer, cz + dz, BLOCK_ROOF_THATCH);
            }
        }
    }
    let porch_z = if is_blacksmith { 4 } else { -4 };
    set_world_block(chunk, origin, cx + 1, base_y + 3, cz + porch_z, BLOCK_PAPER_LANTERN);
    if is_blacksmith {
        // Forja acesa do lado de fora da casa do Ferreiro!
        set_world_block(chunk, origin, cx - 3, base_y + 1, cz + 4, BLOCK_CAMPFIRE_EMBER);
    } else {
        set_world_block(chunk, origin, cx - 2, base_y + 1, cz - 4, BLOCK_AETHER_CRYSTAL);
    }
}

/// Acampamento Cozy com Fogueira acesa, anel de pedras musgosas e troncos-banco!
pub(super) fn place_campfire_site(chunk: &mut CubicChunk, origin: [i32; 3], cfg: &WorldConfig, cx: i32, cz: i32) {
    let (base_y, _) = sample_surface_height(cx, cz, cfg);
    for dx in -3i32..=3 {
        for dz in -3i32..=3 {
            if dx * dx + dz * dz <= 10 {
                set_world_block(chunk, origin, cx + dx, base_y, cz + dz, BLOCK_DIRT);
                set_world_block(chunk, origin, cx + dx, base_y + 1, cz + dz, BLOCK_AIR);
                set_world_block(chunk, origin, cx + dx, base_y + 2, cz + dz, BLOCK_AIR);
            }
        }
    }
    // Fogueira central brilhante + anel de pedras
    set_world_block(chunk, origin, cx, base_y, cz, BLOCK_CAMPFIRE_EMBER);
    set_world_block(chunk, origin, cx, base_y + 1, cz, BLOCK_CAMPFIRE_EMBER);
    for &(dx, dz) in &[(-1, 0), (1, 0), (0, -1), (0, 1)] {
        set_world_block(chunk, origin, cx + dx, base_y + 1, cz + dz, BLOCK_MOSSY_STONE);
    }
    // 2 bancos de tronco ao redor + poste com lanterna de papel!
    for dz in -1i32..=1 {
        set_world_block(chunk, origin, cx - 3, base_y + 1, cz + dz, BLOCK_WOOD);
    }
    for dx in -1i32..=1 {
        set_world_block(chunk, origin, cx + dx, base_y + 1, cz - 3, BLOCK_WOOD);
    }
    for dy in 1..=3 {
        set_world_block(chunk, origin, cx + 3, base_y + dy, cz + 2, BLOCK_WOOD);
    }
    set_world_block(chunk, origin, cx + 2, base_y + 3, cz + 2, BLOCK_WOOD);
    set_world_block(chunk, origin, cx + 2, base_y + 2, cz + 2, BLOCK_PAPER_LANTERN);
}

/// Moinho de Vento Cozy (torre de pedra e madeira + telhado de palha + eixo para pás giratórias 3D!).
pub(super) fn place_cozy_windmill(chunk: &mut CubicChunk, origin: [i32; 3], cfg: &WorldConfig, cx: i32, cz: i32) {
    let (base_y, _) = sample_surface_height(cx, cz, cfg);
    // Base firme
    for dx in -3i32..=3 {
        for dz in -3i32..=3 {
            if dx.abs() == 3 && dz.abs() == 3 {
                continue;
            }
            for dy in -3..=0 {
                set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, BLOCK_MOSSY_STONE);
            }
        }
    }
    // Corpo do moinho (base pedra -> corpo madeira clara/escura -> cúpula de palha)
    for dy in 1..=12 {
        let r: i32 = if dy <= 4 { 3 } else { 2 };
        for dx in -r..=r {
            for dz in -r..=r {
                if dx.abs() == r && dz.abs() == r && dy <= 4 {
                    continue;
                }
                let on_edge = dx.abs() == r || dz.abs() == r;
                if !on_edge {
                    set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, BLOCK_AIR);
                    continue;
                }
                if dz == r && dx == 0 && dy <= 3 {
                    set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, BLOCK_AIR);
                    continue;
                }
                let blk = if dy <= 4 {
                    if dx.abs() == r && dz.abs() == r - 1 { BLOCK_WOOD } else { BLOCK_STONE }
                } else if dx.abs() == r && dz.abs() == r {
                    BLOCK_WOOD
                } else {
                    BLOCK_MUSHROOM_STEM // Estuque creme acolhedor!
                };
                set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, blk);
            }
        }
    }
    // Telhado cônico de palha dourada (Thatch)
    for layer in 0..4i32 {
        let r = (3 - layer).max(0);
        let wy = base_y + 13 + layer;
        for dx in -r..=r {
            for dz in -r..=r {
                if dx.abs() + dz.abs() <= r + 1 {
                    set_world_block(chunk, origin, cx + dx, wy, cz + dz, BLOCK_ROOF_THATCH);
                }
            }
        }
    }
    // Eixo de madeira frontal (+Z) + lanterna acolhedora na porta!
    set_world_block(chunk, origin, cx, base_y + 11, cz + 3, BLOCK_WOOD);
    set_world_block(chunk, origin, cx + 1, base_y + 3, cz + 4, BLOCK_PAPER_LANTERN);
}

/// Portal Torii Vermelho Tradicional no Vale Sakura & Bambu com 2 lanternas de papel penduradas!
pub(super) fn place_torii_gate(chunk: &mut CubicChunk, origin: [i32; 3], cfg: &WorldConfig, cx: i32, cz: i32) {
    let (base_y, _) = sample_surface_height(cx, cz, cfg);
    // Base de pedra sob os 2 pilares vermelhos
    for &sx in &[-3i32, 3i32] {
        for dy in -2..=0 {
            set_world_block(chunk, origin, cx + sx, base_y + dy, cz, BLOCK_STONE);
        }
        set_world_block(chunk, origin, cx + sx, base_y + 1, cz, BLOCK_VOID_OBSIDIAN);
        for dy in 2..=8 {
            set_world_block(chunk, origin, cx + sx, base_y + dy, cz, BLOCK_TORII_RED);
        }
    }
    // Travessa inferior (Nuki) + Travessa superior curvada (Kasagi)
    for dx in -4i32..=4 {
        set_world_block(chunk, origin, cx + dx, base_y + 6, cz, BLOCK_TORII_RED);
    }
    for dx in -5i32..=5 {
        let lift = if dx.abs() == 5 { 1 } else { 0 };
        set_world_block(chunk, origin, cx + dx, base_y + 8 + lift, cz, BLOCK_TORII_RED);
        set_world_block(chunk, origin, cx + dx, base_y + 9 + lift, cz, BLOCK_VOID_OBSIDIAN);
    }
    // Plaquinha dourada central + 2 lanternas de papel penduradas
    set_world_block(chunk, origin, cx, base_y + 7, cz, BLOCK_RUNIC_GOLD);
    set_world_block(chunk, origin, cx - 4, base_y + 5, cz, BLOCK_PAPER_LANTERN);
    set_world_block(chunk, origin, cx + 4, base_y + 5, cz, BLOCK_PAPER_LANTERN);
}

/// Ponte arqueada de madeira e pedra cruzando rios com postes de lanterna!
pub(super) fn place_river_bridge(chunk: &mut CubicChunk, origin: [i32; 3], _cfg: &WorldConfig, cx: i32, cz: i32) {
    let deck_y = SEA_LEVEL + 2;
    for dx in -5i32..=5 {
        let arch = if dx.abs() <= 2 { 1 } else { 0 };
        let y = deck_y + arch;
        for dz in -1i32..=1 {
            set_world_block(chunk, origin, cx + dx, y, cz + dz, BLOCK_WOOD);
            set_world_block(chunk, origin, cx + dx, y + 1, cz + dz, BLOCK_AIR);
            set_world_block(chunk, origin, cx + dx, y + 2, cz + dz, BLOCK_AIR);
        }
        // Corrimão lateral + pilares até o fundo do rio nas pontas
        if dx.abs() == 4 || dx.abs() == 0 {
            for &sz in &[-2i32, 2i32] {
                set_world_block(chunk, origin, cx + dx, y, cz + sz, BLOCK_WOOD);
                set_world_block(chunk, origin, cx + dx, y + 1, cz + sz, BLOCK_WOOD);
                if dx == 0 {
                    set_world_block(chunk, origin, cx + dx, y + 2, cz + sz, BLOCK_PAPER_LANTERN);
                }
            }
        }
        if dx.abs() == 4 {
            for py in (SEA_LEVEL - 3)..=y {
                set_world_block(chunk, origin, cx + dx, py, cz - 1, BLOCK_MOSSY_STONE);
                set_world_block(chunk, origin, cx + dx, py, cz + 1, BLOCK_MOSSY_STONE);
            }
        }
    }
}

#[inline]
pub(super) fn chunk_near(origin: [i32; 3], wx: i32, wz: i32, margin: i32) -> bool {
    wx + margin >= origin[0]
        && wx - margin < origin[0] + CHUNK_SIZE_I32
        && wz + margin >= origin[2]
        && wz - margin < origin[2] + CHUNK_SIZE_I32
}

/// Santuário / Altar Void & Ember de referência ao lado do spawn.
pub(super) fn place_nexus_monolith(chunk: &mut CubicChunk, origin: [i32; 3], cfg: &WorldConfig, cx: i32, cz: i32) {
    let (base_y, _) = sample_surface_height(cx, cz, cfg);
    for dx in -2i32..=2 {
        for dz in -2i32..=2 {
            let block = if dx.abs() == 2 && dz.abs() == 2 {
                BLOCK_RUNIC_GOLD
            } else {
                BLOCK_VOID_OBSIDIAN
            };
            set_world_block(chunk, origin, cx + dx, base_y, cz + dz, block);
            set_world_block(chunk, origin, cx + dx, base_y + 1, cz + dz, BLOCK_AIR);
        }
    }
    for &(dx, dz) in &[(-2, -2), (2, -2), (-2, 2), (2, 2)] {
        set_world_block(chunk, origin, cx + dx, base_y + 1, cz + dz, BLOCK_VOID_OBSIDIAN);
        set_world_block(chunk, origin, cx + dx, base_y + 2, cz + dz, BLOCK_RUNIC_GOLD);
        set_world_block(chunk, origin, cx + dx, base_y + 3, cz + dz, BLOCK_EMBER_TORCH);
    }
    for dy in 1..=6 {
        set_world_block(chunk, origin, cx, base_y + dy, cz, BLOCK_VOID_OBSIDIAN);
    }
    set_world_block(chunk, origin, cx, base_y + 3, cz - 1, BLOCK_AETHER_CRYSTAL);
    set_world_block(chunk, origin, cx, base_y + 3, cz + 1, BLOCK_AETHER_CRYSTAL);
    set_world_block(chunk, origin, cx - 1, base_y + 3, cz, BLOCK_AETHER_CRYSTAL);
    set_world_block(chunk, origin, cx + 1, base_y + 3, cz, BLOCK_AETHER_CRYSTAL);
    set_world_block(chunk, origin, cx, base_y + 7, cz, BLOCK_AETHER_CRYSTAL);
}

/// Torre / Farol de Pedra Musgosa com INTERIOR REAL (escada em espiral de madeira, andares iluminados e Baú no topo!).
pub(super) fn place_ember_watchtower(chunk: &mut CubicChunk, origin: [i32; 3], cfg: &WorldConfig, cx: i32, cz: i32) {
    let (base_y, _) = sample_surface_height(cx, cz, cfg);
    let tower_h = 15i32;

    // Fundação firme 7x7 até o terreno inclinado
    for dx in -3i32..=3 {
        for dz in -3i32..=3 {
            if dx.abs() == 3 && dz.abs() == 3 {
                continue;
            }
            for dy in -3..=0 {
                set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, BLOCK_MOSSY_STONE);
            }
        }
    }

    // Paredes da torre (7x7 externa, 5x5 interna oca com porta em arco e janelas!)
    for dy in 1..=tower_h {
        for dx in -3i32..=3 {
            for dz in -3i32..=3 {
                if dx.abs() == 3 && dz.abs() == 3 {
                    continue;
                }
                let on_edge = dx.abs() == 3 || dz.abs() == 3;
                if !on_edge {
                    set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, BLOCK_AIR);
                    continue;
                }
                // Porta frontal larga aberta (altura 1..3 em +Z)
                if dz == 3 && dx.abs() <= 1 && dy <= 3 {
                    set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, BLOCK_AIR);
                    continue;
                }
                // Janelas nos 4 lados nos andares intermediários
                if matches!(dy, 6 | 7 | 11 | 12) && (dx == 0 || dz == 0) {
                    set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, BLOCK_AIR);
                    continue;
                }
                let is_pillar = (dx.abs() == 3 && dz.abs() == 2) || (dz.abs() == 3 && dx.abs() == 2);
                let blk = if is_pillar && dy % 2 == 0 {
                    BLOCK_STONE
                } else {
                    BLOCK_MOSSY_STONE
                };
                set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, blk);
            }
        }
    }

    // Coluna central de pedra + Escada em Espiral de madeira (degraus largos fáceis de subir correndo!)
    for dy in 1..tower_h {
        set_world_block(chunk, origin, cx, base_y + dy, cz, BLOCK_STONE);
    }
    const SPIRAL_RING: [(i32, i32); 8] = [
        (0, 1),
        (1, 1),
        (1, 0),
        (1, -1),
        (0, -1),
        (-1, -1),
        (-1, 0),
        (-1, 1),
    ];
    for step in 1..=tower_h {
        let (sx, sz) = SPIRAL_RING[(step as usize) % SPIRAL_RING.len()];
        set_world_block(chunk, origin, cx + sx, base_y + step, cz + sz, BLOCK_WOOD);
        // Alarga o degrau para a borda externa (2 blocos de largura!) sem tampar a porta de entrada
        let ox = (sx * 2).clamp(-2, 2);
        let oz = (sz * 2).clamp(-2, 2);
        if !(step <= 3 && oz == 2) {
            set_world_block(chunk, origin, cx + ox, base_y + step, cz + oz, BLOCK_WOOD);
        }
        // Limpa 3 blocos de altura livre acima de cada degrau pra subir sem bater a cabeça!
        for clr in 1..=3 {
            if step + clr < tower_h {
                set_world_block(chunk, origin, cx + sx, base_y + step + clr, cz + sz, BLOCK_AIR);
            }
        }
    }

    // Tochas internas aconchegantes iluminando a escada em espiral!
    set_world_block(chunk, origin, cx - 2, base_y + 4, cz + 2, BLOCK_EMBER_TORCH);
    set_world_block(chunk, origin, cx + 2, base_y + 9, cz - 2, BLOCK_PAPER_LANTERN);
    set_world_block(chunk, origin, cx - 2, base_y + 13, cz - 2, BLOCK_EMBER_TORCH);

    // Plataforma de vigia no topo + abertura exata da escada + ameias + Braseiro Dourado!
    let top = base_y + tower_h;
    let (exit_x, exit_z) = SPIRAL_RING[(tower_h as usize) % SPIRAL_RING.len()];
    for dx in -4i32..=4 {
        for dz in -4i32..=4 {
            if dx.abs() == 4 && dz.abs() == 4 {
                continue;
            }
            // Deixa o vão da escada aberto pra sair direto no terraço do topo!
            if (dx == exit_x && dz == exit_z)
                || (dx == (exit_x * 2).clamp(-2, 2) && dz == (exit_z * 2).clamp(-2, 2))
            {
                continue;
            }
            set_world_block(chunk, origin, cx + dx, top, cz + dz, BLOCK_WOOD);
            if dx.abs() == 4 || dz.abs() == 4 {
                if (dx + dz).abs() % 2 == 0 {
                    set_world_block(chunk, origin, cx + dx, top + 1, cz + dz, BLOCK_MOSSY_STONE);
                }
            }
        }
    }
    set_world_block(chunk, origin, cx, top + 1, cz, BLOCK_RUNIC_GOLD);
    set_world_block(chunk, origin, cx, top + 2, cz, BLOCK_EMBER_TORCH);
    set_world_block(chunk, origin, cx - 3, top + 2, cz - 3, BLOCK_EMBER_TORCH);
    set_world_block(chunk, origin, cx + 3, top + 2, cz + 3, BLOCK_EMBER_TORCH);
}

/// Arco de Ruína Antiga em Pedra Musgosa com colunas quebradas e cristal escondido.
pub(super) fn place_ancient_ruin_arch(chunk: &mut CubicChunk, origin: [i32; 3], cfg: &WorldConfig, cx: i32, cz: i32) {
    let (base_y, _) = sample_surface_height(cx, cz, cfg);
    // Dois pilares largos + arco superior parcialmente quebrado
    for &sx in &[-4i32, 4i32] {
        for dx in -1..=1 {
            for dz in -1..=1 {
                for dy in -2..=7 {
                    let blk = if (dy + dx + dz) % 4 == 0 {
                        BLOCK_STONE
                    } else {
                        BLOCK_MOSSY_STONE
                    };
                    set_world_block(chunk, origin, cx + sx + dx, base_y + dy, cz + dz, blk);
                }
            }
        }
    }
    // Travessa do arco em cima
    for dx in -4i32..=4 {
        for dz in -1..=1 {
            if dx == 1 && dz == 1 {
                continue; // Detalhe de pedra caída/ruína!
            }
            let arch_lift = if dx.abs() <= 2 { 1 } else { 0 };
            set_world_block(chunk, origin, cx + dx, base_y + 7 + arch_lift, cz + dz, BLOCK_MOSSY_STONE);
            if dx.abs() <= 1 && dz == 0 {
                set_world_block(chunk, origin, cx + dx, base_y + 8 + arch_lift, cz + dz, BLOCK_RUNIC_GOLD);
            }
        }
    }
    // Pedestal com cristal no meio do arco
    set_world_block(chunk, origin, cx, base_y + 1, cz, BLOCK_MOSSY_STONE);
    set_world_block(chunk, origin, cx, base_y + 2, cz, BLOCK_AETHER_CRYSTAL);
}

/// Árvore Ancestral Gigante de Cerejeira (tronco largo 3x3, raízes, copa rosa enorme e lanternas penduradas!).
pub(super) fn place_ancestral_blossom_tree(chunk: &mut CubicChunk, origin: [i32; 3], cfg: &WorldConfig, cx: i32, cz: i32) {
    let (base_y, _) = sample_surface_height(cx, cz, cfg);
    let trunk_h = 11i32;

    // Raízes fortes se espalhando no chão
    for &(dx, dz) in &[(-2, 0), (2, 0), (0, -2), (0, 2), (-2, -1), (2, 1)] {
        for dy in -2..=2 {
            set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, BLOCK_WOOD);
        }
    }
    // Tronco 3x3 robusto (sem os 4 cantos em cima para ficar orgânico)
    for dy in -1..=trunk_h {
        for dx in -1i32..=1 {
            for dz in -1i32..=1 {
                if dy > 3 && dx.abs() == 1 && dz.abs() == 1 {
                    continue;
                }
                set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, BLOCK_WOOD);
            }
        }
    }
    // Copa gigantesca de folhas rosa Blossom em 3 nuvens fofas + lanternas penduradas!
    let lobes = [(0, trunk_h + 1, 0, 5), (-3, trunk_h - 1, 2, 4), (3, trunk_h, -2, 4), (0, trunk_h + 3, 1, 3)];
    for (lx, ly, lz, rad) in lobes {
        for dy in -rad..=rad {
            for dx in -rad..=rad {
                for dz in -rad..=rad {
                    let d2 = dx * dx + dz * dz + (dy * dy * 2);
                    if d2 <= rad * rad + 2 && dy >= -1 {
                        set_world_block(
                            chunk,
                            origin,
                            cx + lx + dx,
                            base_y + ly + dy,
                            cz + lz + dz,
                            BLOCK_BLOSSOM_LEAVES,
                        );
                    }
                }
            }
        }
    }
    // Lanternas douradas penduradas sob os galhos (brilham lindamente à noite com Bloom!)
    for &(dx, dz) in &[(-4, 1), (4, -1), (0, 4), (0, -4)] {
        set_world_block(chunk, origin, cx + dx, base_y + trunk_h - 2, cz + dz, BLOCK_WOOD);
        set_world_block(chunk, origin, cx + dx, base_y + trunk_h - 3, cz + dz, BLOCK_EMBER_TORCH);
    }
}

/// Obelisco de Vento Antigo (SEM Fast Travel: revela Fog-of-War, salva Respawn e lança corrente térmica gigante!).
pub(super) fn place_wind_obelisk(chunk: &mut CubicChunk, origin: [i32; 3], cfg: &WorldConfig, cx: i32, cz: i32) {
    let (base_y, _) = sample_surface_height(cx, cz, cfg);
    for dx in -3i32..=3 {
        for dz in -3i32..=3 {
            if dx * dx + dz * dz <= 10 {
                for dy in -2..=0 {
                    set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, BLOCK_MOSSY_STONE);
                }
                if dx.abs() == 2 && dz.abs() == 2 {
                    set_world_block(chunk, origin, cx + dx, base_y + 1, cz + dz, BLOCK_RUNIC_GOLD);
                    set_world_block(chunk, origin, cx + dx, base_y + 2, cz + dz, BLOCK_AETHER_CRYSTAL);
                }
            }
        }
    }
    for dy in 1..=11 {
        let blk = if dy >= 9 || dy == 5 { BLOCK_AETHER_CRYSTAL } else if dy == 1 || dy == 8 { BLOCK_RUNIC_GOLD } else { BLOCK_DEEP_SLATE };
        set_world_block(chunk, origin, cx, base_y + dy, cz, blk);
        if dy <= 6 {
            set_world_block(chunk, origin, cx + 1, base_y + dy, cz, BLOCK_STONE);
            set_world_block(chunk, origin, cx - 1, base_y + dy, cz, BLOCK_STONE);
            set_world_block(chunk, origin, cx, base_y + dy, cz + 1, BLOCK_STONE);
            set_world_block(chunk, origin, cx, base_y + dy, cz - 1, BLOCK_STONE);
        }
    }
}

/// Fortaleza / Castelo Colossal (27x27, muros de 16 blocos, 4 torres de 22 blocos, portão 5x8 e pátio de Boss!).
pub(super) fn place_stone_castle(chunk: &mut CubicChunk, origin: [i32; 3], cfg: &WorldConfig, cx: i32, cz: i32) {
    let (base_y, _) = sample_surface_height(cx, cz, cfg);
    for dx in -13i32..=13 {
        for dz in -13i32..=13 {
            for dy in -4..=0 {
                set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, BLOCK_STONE);
            }
        }
    }
    for dy in 1..=22 {
        for dx in -12i32..=12 {
            for dz in -12i32..=12 {
                let corner = dx.abs() >= 9 && dz.abs() >= 9;
                let wall = (dx.abs() == 12 || dz.abs() == 12) && dy <= 15;
                let battlement = (dx.abs() == 12 || dz.abs() == 12) && dy == 16 && ((dx + dz).abs() % 2 == 0);
                let door = dz == 12 && dx.abs() <= 2 && dy <= 8;
                let arch_side = dx.abs() == 12 && dz.abs() <= 2 && dy <= 7;
                if door || arch_side {
                    set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, BLOCK_AIR);
                } else if corner && dy <= 21 {
                    let tower_wall = dx.abs() == 12 || dx.abs() == 9 || dz.abs() == 12 || dz.abs() == 9;
                    if tower_wall || dy == 21 {
                        let blk = if dy == 21 && (dx.abs() == 12 || dz.abs() == 12) {
                            BLOCK_RUNIC_GOLD
                        } else if (dx + dz + dy) % 5 == 0 {
                            BLOCK_MOSSY_STONE
                        } else {
                            BLOCK_DEEP_SLATE
                        };
                        set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, blk);
                    }
                } else if wall || battlement {
                    let blk = if (dx + dz + dy) % 4 == 0 { BLOCK_MOSSY_STONE } else { BLOCK_STONE };
                    set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, blk);
                } else if dy <= 15 && dx.abs() < 12 && dz.abs() < 12 {
                    set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, BLOCK_AIR);
                }
            }
        }
    }
    // Altar real central + braseiros nas 4 torres colossais!
    for dx in -2i32..=2 {
        for dz in -2i32..=2 {
            set_world_block(chunk, origin, cx + dx, base_y + 1, cz + dz, BLOCK_DEEP_SLATE);
        }
    }
    set_world_block(chunk, origin, cx, base_y + 2, cz, BLOCK_RUNIC_GOLD);
    for &(tx, tz) in &[(-11, -11), (11, -11), (-11, 11), (11, 11)] {
        set_world_block(chunk, origin, cx + tx, base_y + 22, cz + tz, BLOCK_EMBER_TORCH);
    }
}

/// Grande Pirâmide Monumental do Deserto / Cânion (31x31 escalonada com salão real 15x15 e entrada 5x7!).
pub(super) fn place_desert_pyramid(chunk: &mut CubicChunk, origin: [i32; 3], cfg: &WorldConfig, cx: i32, cz: i32, terracotta: bool) {
    let (base_y, _) = sample_surface_height(cx, cz, cfg);
    let mat = if terracotta { BLOCK_TERRACOTTA } else { BLOCK_SAND };
    for dx in -15i32..=15 {
        for dz in -15i32..=15 {
            for dy in -4..=0 {
                set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, mat);
            }
        }
    }
    for layer in 1..=15i32 {
        let r = 15 - layer;
        for dx in -r..=r {
            for dz in -r..=r {
                let inside = dx.abs() < (r - 2).max(0) && dz.abs() < (r - 2).max(0) && layer <= 8;
                let entry = dz > 0 && dx.abs() <= 2 && layer <= 6;
                if inside || entry {
                    set_world_block(chunk, origin, cx + dx, base_y + layer, cz + dz, BLOCK_AIR);
                } else {
                    let blk = if layer >= 14 { BLOCK_RUNIC_GOLD } else { mat };
                    set_world_block(chunk, origin, cx + dx, base_y + layer, cz + dz, blk);
                }
            }
        }
    }
    set_world_block(chunk, origin, cx, base_y + 1, cz, BLOCK_RUNIC_GOLD);
    for &(tx, tz) in &[(-5, -5), (5, -5), (-5, 5), (5, 5)] {
        set_world_block(chunk, origin, cx + tx, base_y + 2, cz + tz, BLOCK_EMBER_TORCH);
    }
}

/// Grande Pagode Sakura Monumental de 4 Andares (19x19, 24 blocos de altura com lanternas penduradas!).
pub(super) fn place_sakura_pagoda(chunk: &mut CubicChunk, origin: [i32; 3], cfg: &WorldConfig, cx: i32, cz: i32) {
    let (base_y, _) = sample_surface_height(cx, cz, cfg);
    for dx in -9i32..=9 {
        for dz in -9i32..=9 {
            for dy in -3..=0 {
                set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, BLOCK_MOSSY_STONE);
            }
        }
    }
    for tier in 0..4i32 {
        let y0 = base_y + 1 + tier * 6;
        let r_wall = 8 - tier * 2;
        let r_roof = r_wall + 2;
        for dy in 0..5 {
            for dx in -r_wall..=r_wall {
                for dz in -r_wall..=r_wall {
                    let corner = dx.abs() == r_wall && dz.abs() == r_wall;
                    if corner {
                        set_world_block(chunk, origin, cx + dx, y0 + dy, cz + dz, BLOCK_TORII_RED);
                    } else if dx.abs() == r_wall || dz.abs() == r_wall {
                        let open = dy <= 3 && (dx.abs() <= 1 || dz.abs() <= 1);
                        set_world_block(chunk, origin, cx + dx, y0 + dy, cz + dz, if open { BLOCK_AIR } else { BLOCK_WOOD });
                    } else {
                        set_world_block(chunk, origin, cx + dx, y0 + dy, cz + dz, BLOCK_AIR);
                    }
                }
            }
        }
        for dx in -r_roof..=r_roof {
            for dz in -r_roof..=r_roof {
                let up = if dx.abs() == r_roof && dz.abs() == r_roof { 1 } else { 0 };
                set_world_block(chunk, origin, cx + dx, y0 + 5 + up, cz + dz, BLOCK_TORII_RED);
            }
        }
        for &(lx, lz) in &[(r_roof, r_roof), (-r_roof, r_roof), (r_roof, -r_roof), (-r_roof, -r_roof)] {
            set_world_block(chunk, origin, cx + lx, y0 + 4, cz + lz, BLOCK_PAPER_LANTERN);
        }
    }
}

/// Grande Zigurate Monumental da Selva (25x25, 16 blocos de altura com salão interior esculpido e descida para Dungeon!).
pub(super) fn place_jungle_temple(chunk: &mut CubicChunk, origin: [i32; 3], cfg: &WorldConfig, cx: i32, cz: i32) {
    let (base_y, _) = sample_surface_height(cx, cz, cfg);
    for dx in -12i32..=12 {
        for dz in -12i32..=12 {
            for dy in -4..=0 {
                set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, BLOCK_MOSSY_STONE);
            }
        }
    }
    for layer in 1..=16i32 {
        let r = (12 - layer / 2).max(4);
        for dx in -r..=r {
            for dz in -r..=r {
                let inside = layer <= 9 && dx.abs() <= (r - 2).max(1) && dz.abs() <= (r - 2).max(1);
                let door = dz > 0 && dx.abs() <= 2 && layer <= 7;
                if inside || door {
                    set_world_block(chunk, origin, cx + dx, base_y + layer, cz + dz, BLOCK_AIR);
                } else {
                    let blk = if layer == 16 && dx.abs() <= 2 && dz.abs() <= 2 {
                        BLOCK_RUNIC_GOLD
                    } else if (dx + dz + layer) % 5 == 0 {
                        BLOCK_STONE
                    } else {
                        BLOCK_MOSSY_STONE
                    };
                    set_world_block(chunk, origin, cx + dx, base_y + layer, cz + dz, blk);
                }
            }
        }
    }
    for &(dx, dz) in &[(-4, -4), (4, -4), (-4, 4), (4, 4)] {
        for py in 17..=20 {
            set_world_block(chunk, origin, cx + dx, base_y + py, cz + dz, BLOCK_MOSSY_STONE);
        }
        set_world_block(chunk, origin, cx + dx, base_y + 21, cz + dz, BLOCK_EMBER_TORCH);
    }
    for &(tx, tz) in &[(-5, 5), (5, 5), (-5, -5), (5, -5)] {
        set_world_block(chunk, origin, cx + tx, base_y + 2, cz + tz, BLOCK_EMBER_TORCH);
    }
}

/// Grande Catedral / Cripta Assombrada do Pântano (19x19, 14 blocos de altura com arcos altos e salão amplo!).
pub(super) fn place_bog_crypt(chunk: &mut CubicChunk, origin: [i32; 3], cfg: &WorldConfig, cx: i32, cz: i32) {
    let (base_y, _) = sample_surface_height(cx, cz, cfg);
    for dx in -9i32..=9 {
        for dz in -9i32..=9 {
            for dy in -3..=0 {
                set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, BLOCK_DEEP_SLATE);
            }
        }
    }
    for dy in 1..=13 {
        for dx in -8i32..=8 {
            for dz in -8i32..=8 {
                let wall = dx.abs() == 8 || dz.abs() == 8;
                let door = dz == 8 && dx.abs() <= 2 && dy <= 7;
                let pillar = dx.abs() == 8 && dz.abs() == 8;
                if door {
                    set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, BLOCK_AIR);
                } else if wall || dy == 13 {
                    let blk = if pillar && dy == 13 {
                        BLOCK_BOG_LANTERN
                    } else if (dx + dy) % 3 == 0 {
                        BLOCK_MOSSY_STONE
                    } else {
                        BLOCK_DEEP_SLATE
                    };
                    set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, blk);
                } else {
                    set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, BLOCK_AIR);
                }
            }
        }
    }
    set_world_block(chunk, origin, cx - 3, base_y + 3, cz + 9, BLOCK_BOG_LANTERN);
    set_world_block(chunk, origin, cx + 3, base_y + 3, cz + 9, BLOCK_BOG_LANTERN);
    set_world_block(chunk, origin, cx, base_y + 1, cz, BLOCK_RUNIC_GOLD);
}

/// Fortaleza Vulcânica Colossal (25x25, 19 blocos de altura com 4 torres de basalto/magma e portão 5x8!).
pub(super) fn place_volcanic_fortress(chunk: &mut CubicChunk, origin: [i32; 3], cfg: &WorldConfig, cx: i32, cz: i32) {
    let (base_y, _) = sample_surface_height(cx, cz, cfg);
    for dx in -12i32..=12 {
        for dz in -12i32..=12 {
            for dy in -4..=0 {
                set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, BLOCK_VOLCANIC_BASALT);
            }
        }
    }
    for dy in 1..=19 {
        for dx in -11i32..=11 {
            for dz in -11i32..=11 {
                let corner = dx.abs() >= 8 && dz.abs() >= 8;
                let wall = (dx.abs() == 11 || dz.abs() == 11) && dy <= 11;
                let door = dz == 11 && dx.abs() <= 2 && dy <= 8;
                if door {
                    set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, BLOCK_AIR);
                } else if corner || wall {
                    let blk = if corner && dy == 19 {
                        BLOCK_MAGMA
                    } else if dy % 4 == 0 {
                        BLOCK_VOID_OBSIDIAN
                    } else {
                        BLOCK_VOLCANIC_BASALT
                    };
                    set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, blk);
                } else {
                    set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, BLOCK_AIR);
                }
            }
        }
    }
    set_world_block(chunk, origin, cx, base_y + 1, cz, BLOCK_RUNIC_GOLD);
}

/// Cidadela Glacial Monumental (21x21, 20 blocos de altura com colunas gigantes de gelo e coroa cristalina!).
pub(super) fn place_glacier_citadel(chunk: &mut CubicChunk, origin: [i32; 3], cfg: &WorldConfig, cx: i32, cz: i32) {
    let (base_y, _) = sample_surface_height(cx, cz, cfg);
    for dx in -10i32..=10 {
        for dz in -10i32..=10 {
            for dy in -3..=0 {
                set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, BLOCK_GLACIER_ICE);
            }
        }
    }
    for dy in 1..=20 {
        for &(px, pz) in &[(-8, -8), (8, -8), (-8, 8), (8, 8), (0, -8), (-8, 0), (8, 0)] {
            for ox in -1i32..=1 {
                for oz in -1i32..=1 {
                    if ox.abs() + oz.abs() <= 1 {
                        let blk = if dy == 20 && ox == 0 && oz == 0 { BLOCK_AETHER_CRYSTAL } else { BLOCK_GLACIER_ICE };
                        set_world_block(chunk, origin, cx + px + ox, base_y + dy, cz + pz + oz, blk);
                    }
                }
            }
        }
        if dy == 17 {
            for dx in -8i32..=8 {
                for dz in -8i32..=8 {
                    if dx.abs() >= 6 || dz.abs() >= 6 {
                        set_world_block(chunk, origin, cx + dx, base_y + dy, cz + dz, BLOCK_GLACIER_ICE);
                    }
                }
            }
        }
    }
}

/// Paleta arquitetônica modular para as 6 Mega-Dungeons subterrâneas multi-sala!
#[derive(Clone, Copy)]
struct DungeonPalette {
    wall: BlockId,
    wall_alt: BlockId,
    floor: BlockId,
    trim: BlockId,
    light: BlockId,
    seal: BlockId,
}

fn dungeon_palette_for(biome: Biome) -> DungeonPalette {
    match biome {
        Biome::SunlitDesert | Biome::CrystalBadlands => DungeonPalette {
            wall: BLOCK_TERRACOTTA,
            wall_alt: BLOCK_SAND,
            floor: BLOCK_STONE,
            trim: BLOCK_RUNIC_GOLD,
            light: BLOCK_EMBER_TORCH,
            seal: BLOCK_CRIMSON_BREACH,
        },
        Biome::HauntedBog => DungeonPalette {
            wall: BLOCK_DEEP_SLATE,
            wall_alt: BLOCK_MOSSY_STONE,
            floor: BLOCK_DEEP_SLATE,
            trim: BLOCK_MOSSY_STONE,
            light: BLOCK_BOG_LANTERN,
            seal: BLOCK_AETHER_CRYSTAL,
        },
        Biome::TropicalJungle | Biome::MushroomGrove => DungeonPalette {
            wall: BLOCK_MOSSY_STONE,
            wall_alt: BLOCK_STONE,
            floor: BLOCK_MOSSY_STONE,
            trim: BLOCK_RUNIC_GOLD,
            light: BLOCK_EMBER_TORCH,
            seal: BLOCK_LIFE_CRYSTAL,
        },
        Biome::VolcanicCaldera | Biome::VoidCorruption => DungeonPalette {
            wall: BLOCK_VOLCANIC_BASALT,
            wall_alt: BLOCK_VOID_OBSIDIAN,
            floor: BLOCK_VOID_OBSIDIAN,
            trim: BLOCK_MAGMA,
            light: BLOCK_EMBER_TORCH,
            seal: BLOCK_CRIMSON_BREACH,
        },
        Biome::AlpinePeaks | Biome::FrozenGlacier => DungeonPalette {
            wall: BLOCK_GLACIER_ICE,
            wall_alt: BLOCK_DEEP_SLATE,
            floor: BLOCK_DEEP_SLATE,
            trim: BLOCK_AETHER_CRYSTAL,
            light: BLOCK_PAPER_LANTERN,
            seal: BLOCK_AETHER_CRYSTAL,
        },
        _ => DungeonPalette {
            wall: BLOCK_STONE,
            wall_alt: BLOCK_DEEP_SLATE,
            floor: BLOCK_DEEP_SLATE,
            trim: BLOCK_RUNIC_GOLD,
            light: BLOCK_EMBER_TORCH,
            seal: BLOCK_CRIMSON_BREACH,
        },
    }
}

/// Verifica rapidamente se um chunk 32x32x32 intercepta o volume 3D da Mega-Dungeon associada a `(cx, base_y, cz)`.
pub(super) fn chunk_overlaps_dungeon(origin: [i32; 3], cx: i32, base_y: i32, cz: i32) -> bool {
    let floor_y = (base_y - 16).max(-44);
    let min_x = cx - 18;
    let max_x = cx + 18;
    let min_z = cz - 114;
    let max_z = cz + 6;
    let min_y = floor_y - 3;
    let max_y = base_y + 10;
    origin[0] + CHUNK_SIZE_I32 > min_x
        && origin[0] <= max_x
        && origin[1] + CHUNK_SIZE_I32 > min_y
        && origin[1] <= max_y
        && origin[2] + CHUNK_SIZE_I32 > min_z
        && origin[2] <= max_z
}

#[inline]
fn carve_chamber(
    chunk: &mut CubicChunk,
    origin: [i32; 3],
    cx: i32,
    floor_y: i32,
    cz: i32,
    rx: i32,
    rz: i32,
    height: i32,
    pal: DungeonPalette,
    pillars: bool,
) {
    // Rejeição rápida por AABB do salão
    if origin[0] + CHUNK_SIZE_I32 <= cx - rx - 2
        || origin[0] > cx + rx + 2
        || origin[1] + CHUNK_SIZE_I32 <= floor_y - 2
        || origin[1] > floor_y + height + 2
        || origin[2] + CHUNK_SIZE_I32 <= cz - rz - 2
        || origin[2] > cz + rz + 2
    {
        return;
    }
    for dy in -1..=(height + 1) {
        let wy = floor_y + dy;
        if wy < origin[1] || wy >= origin[1] + CHUNK_SIZE_I32 {
            continue;
        }
        for dx in -(rx + 1)..=(rx + 1) {
            let wx = cx + dx;
            if wx < origin[0] || wx >= origin[0] + CHUNK_SIZE_I32 {
                continue;
            }
            for dz in -(rz + 1)..=(rz + 1) {
                let wz = cz + dz;
                if wz < origin[2] || wz >= origin[2] + CHUNK_SIZE_I32 {
                    continue;
                }
                let is_shell = dy <= 0
                    || dy >= height
                    || dx.abs() >= rx
                    || dz.abs() >= rz;
                if is_shell {
                    let blk = if dy <= 0 {
                        if (dx.abs() <= 1 || dz.abs() <= 1) && dy == 0 {
                            pal.trim
                        } else if (dx + dz).abs() % 4 == 0 {
                            pal.wall_alt
                        } else {
                            pal.floor
                        }
                    } else if dy == height {
                        pal.wall_alt
                    } else if (dx + dy + dz).abs() % 5 == 0 {
                        pal.wall_alt
                    } else {
                        pal.wall
                    };
                    set_world_block(chunk, origin, wx, wy, wz, blk);
                } else {
                    set_world_block(chunk, origin, wx, wy, wz, BLOCK_AIR);
                }
            }
        }
    }
    if pillars {
        let px = (rx - 3).max(3);
        let pz = (rz - 3).max(3);
        for &(ox, oz) in &[(-px, -pz), (px, -pz), (-px, pz), (px, pz)] {
            for dy in 1..height {
                let blk = if dy == 1 || dy == height - 1 { pal.trim } else { pal.wall_alt };
                set_world_block(chunk, origin, cx + ox, floor_y + dy, cz + oz, blk);
            }
            set_world_block(chunk, origin, cx + ox, floor_y + 4, cz + oz + if oz < 0 { 1 } else { -1 }, pal.light);
        }
    }
}

#[inline]
fn carve_corridor_z(
    chunk: &mut CubicChunk,
    origin: [i32; 3],
    cx: i32,
    floor_y: i32,
    z_start: i32,
    z_end: i32,
    half_w: i32,
    height: i32,
    pal: DungeonPalette,
) {
    let zmin = z_start.min(z_end);
    let zmax = z_start.max(z_end);
    if origin[0] + CHUNK_SIZE_I32 <= cx - half_w - 2
        || origin[0] > cx + half_w + 2
        || origin[1] + CHUNK_SIZE_I32 <= floor_y - 2
        || origin[1] > floor_y + height + 2
        || origin[2] + CHUNK_SIZE_I32 <= zmin
        || origin[2] > zmax
    {
        return;
    }
    for wz in zmin..=zmax {
        if wz < origin[2] || wz >= origin[2] + CHUNK_SIZE_I32 {
            continue;
        }
        for dy in -1..=(height + 1) {
            let wy = floor_y + dy;
            if wy < origin[1] || wy >= origin[1] + CHUNK_SIZE_I32 {
                continue;
            }
            for dx in -(half_w + 1)..=(half_w + 1) {
                let wx = cx + dx;
                if wx < origin[0] || wx >= origin[0] + CHUNK_SIZE_I32 {
                    continue;
                }
                let is_wall = dy <= 0 || dy >= height || dx.abs() > half_w;
                if is_wall {
                    let blk = if dy == 0 && dx.abs() <= 1 {
                        pal.trim
                    } else if dy <= 0 {
                        pal.floor
                    } else if (wx + wy + wz).abs() % 4 == 0 {
                        pal.wall_alt
                    } else {
                        pal.wall
                    };
                    set_world_block(chunk, origin, wx, wy, wz, blk);
                } else {
                    set_world_block(chunk, origin, wx, wy, wz, BLOCK_AIR);
                }
            }
        }
        if (wz - zmin) % 4 == 2 {
            set_world_block(chunk, origin, cx - half_w, floor_y + 4, wz, pal.light);
            set_world_block(chunk, origin, cx + half_w, floor_y + 4, wz, pal.light);
        }
    }
}

#[inline]
fn place_rune_gate(
    chunk: &mut CubicChunk,
    origin: [i32; 3],
    cx: i32,
    floor_y: i32,
    gz: i32,
    half_w: i32,
    height: i32,
    pal: DungeonPalette,
) {
    if gz < origin[2] || gz >= origin[2] + CHUNK_SIZE_I32 {
        return;
    }
    for dy in 1..height {
        for dx in -half_w..=half_w {
            let blk = if dx.abs() == half_w || dy == height - 1 {
                pal.trim
            } else {
                pal.seal
            };
            set_world_block(chunk, origin, cx + dx, floor_y + dy, gz, blk);
        }
    }
}

/// Gera a Mega-Dungeon Subterrânea Multi-Sala (Escadaria 7x7 -> Sala 1 Átrio -> Portão 1 -> Sala 2 Guardas -> Portão 2 -> Sala 3 Tesouro/Elite -> Portão do Boss -> Sala 4 Câmara Colossal do Boss 29x29x16!).
pub(super) fn place_underground_dungeon(
    chunk: &mut CubicChunk,
    origin: [i32; 3],
    cfg: &WorldConfig,
    cx: i32,
    cz: i32,
    biome: Biome,
) {
    let (base_y, _) = sample_surface_height(cx, cz, cfg);
    if !chunk_overlaps_dungeon(origin, cx, base_y, cz) {
        return;
    }
    let pal = dungeon_palette_for(biome);
    let floor_y = (base_y - 16).max(-44);
    let descent = (base_y - floor_y).max(1);

    // 0) Escadaria Monumental 7 blocos de largura descendo do centro da estrutura de superfície até a Sala 1!
    for step in 0..=descent {
        let wz = cz - 2 - step;
        let step_y = base_y - step;
        if wz < origin[2] || wz >= origin[2] + CHUNK_SIZE_I32 {
            continue;
        }
        for dx in -4i32..=4 {
            let wx = cx + dx;
            if wx < origin[0] || wx >= origin[0] + CHUNK_SIZE_I32 {
                continue;
            }
            // Degrau sólido + paredes laterais seladas + teto alto (7 blocos de altura livre!)
            set_world_block(chunk, origin, wx, step_y - 1, wz, pal.wall_alt);
            set_world_block(chunk, origin, wx, step_y, wz, if dx.abs() <= 1 { pal.trim } else { pal.floor });
            for dy in 1..=7 {
                let blk = if dx.abs() == 4 {
                    pal.wall
                } else if dy == 7 && step >= 3 {
                    pal.wall_alt
                } else {
                    BLOCK_AIR
                };
                set_world_block(chunk, origin, wx, step_y + dy, wz, blk);
            }
        }
        if step % 4 == 2 {
            set_world_block(chunk, origin, cx - 3, step_y + 4, wz, pal.light);
            set_world_block(chunk, origin, cx + 3, step_y + 4, wz, pal.light);
        }
    }

    // 1) Câmara 1 — Átrio de Entrada (15x15, altura 10) em z = cz - 24
    carve_chamber(chunk, origin, cx, floor_y, cz - 24, 7, 7, 10, pal, true);
    // Liga o pé da escadaria até a Câmara 1
    carve_corridor_z(chunk, origin, cx, floor_y, cz - 2 - descent, cz - 17, 3, 7, pal);

    // 2) Câmara 2 — Salão dos Guardas (17x17, altura 11) em z = cz - 48
    carve_chamber(chunk, origin, cx, floor_y, cz - 48, 8, 8, 11, pal, true);
    // Corredor 1 (7x7) + Portão Rúnico 1 em z = cz - 35
    carve_corridor_z(chunk, origin, cx, floor_y, cz - 31, cz - 40, 3, 7, pal);
    place_rune_gate(chunk, origin, cx, floor_y, cz - 35, 3, 7, pal);

    // 3) Câmara 3 — Santuário do Tesouro & Elites (15x15, altura 10) em z = cz - 72
    carve_chamber(chunk, origin, cx, floor_y, cz - 72, 7, 7, 10, pal, true);
    // Corredor 2 (7x7) + Portão Rúnico 2 em z = cz - 60
    carve_corridor_z(chunk, origin, cx, floor_y, cz - 56, cz - 65, 3, 7, pal);
    place_rune_gate(chunk, origin, cx, floor_y, cz - 60, 3, 7, pal);

    // 4) Câmara 4 — CÂMARA COLOSSAL DO BOSS (29x29, teto abobadado de 16 blocos!) em z = cz - 97
    carve_chamber(chunk, origin, cx, floor_y, cz - 97, 14, 14, 16, pal, true);
    // Corredor do Boss (7x8) + Grande Selo do Boss em z = cz - 81
    carve_corridor_z(chunk, origin, cx, floor_y, cz - 79, cz - 83, 3, 8, pal);
    place_rune_gate(chunk, origin, cx, floor_y, cz - 81, 3, 8, pal);

    // Pilares secundários + Altar Central do Boss + Braseiros perimetrais na Câmara 4!
    for &(px, pz) in &[(-10, -97), (10, -97), (0, -108)] {
        for dy in 1..15 {
            set_world_block(chunk, origin, cx + px, floor_y + dy, cz + pz, if dy % 4 == 0 { pal.trim } else { pal.wall_alt });
        }
        set_world_block(chunk, origin, cx + px, floor_y + 5, cz + pz + if pz < -97 { 1 } else { 0 }, pal.light);
    }
    for dx in -2i32..=2 {
        for dz in -2i32..=2 {
            set_world_block(chunk, origin, cx + dx, floor_y + 1, cz - 97 + dz, pal.wall_alt);
        }
    }
    set_world_block(chunk, origin, cx, floor_y + 2, cz - 97, BLOCK_RUNIC_GOLD);
    for &(bx, bz) in &[(-6, -91), (6, -91), (-6, -103), (6, -103)] {
        set_world_block(chunk, origin, cx + bx, floor_y + 1, cz + bz, pal.trim);
        set_world_block(chunk, origin, cx + bx, floor_y + 2, cz + bz, pal.light);
    }
}

