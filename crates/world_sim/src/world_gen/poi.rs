use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoiEncounterKind {
    GrandBossCitadel,
    WatchtowerCaptain,
}

#[derive(Debug, Clone, Copy)]
pub struct PoiEncounter {
    pub id: (i32, i32, u8),
    pub kind: PoiEncounterKind,
    pub pos: glam::Vec3,
    pub biome: Biome,
    pub zone_level: u32,
}

impl PoiEncounter {
    pub const fn title(self) -> &'static str {
        match self.kind {
            PoiEncounterKind::WatchtowerCaptain => "WATCHTOWER",
            PoiEncounterKind::GrandBossCitadel => match self.biome {
                Biome::SunlitDesert | Biome::CrystalBadlands => "PYRAMID BOSS",
                Biome::SakuraValley => "PAGODA BOSS",
                Biome::TropicalJungle => "TEMPLE BOSS",
                Biome::HauntedBog => "CRYPT BOSS",
                Biome::VolcanicCaldera => "FORTRESS BOSS",
                Biome::AlpinePeaks | Biome::FrozenGlacier => "CITADEL BOSS",
                Biome::MushroomGrove => "SPORE LAIR",
                _ => "CASTLE BOSS",
            },
        }
    }
}

/// Metadados determinísticos de uma Mega-Dungeon Subterrânea Multi-Sala (4 câmaras + 3 portões selados + Câmara do Boss).
#[derive(Debug, Clone, Copy)]
pub struct DungeonLayout {
    pub id: (i32, i32, u8),
    pub biome: Biome,
    pub zone_level: u32,
    pub cx: i32,
    pub cz: i32,
    pub base_y: i32,
    pub floor_y: i32,
    pub surface_pos: glam::Vec3,
    pub room_centers: [glam::Vec3; 3],
    pub gate_zs: [i32; 3],
    pub boss_pos: glam::Vec3,
    pub min_bounds: glam::IVec3,
    pub max_bounds: glam::IVec3,
}

impl DungeonLayout {
    pub const fn title(&self) -> &'static str {
        match self.biome {
            Biome::SunlitDesert | Biome::CrystalBadlands => "PHARAOH PYRAMID DUNGEON",
            Biome::SakuraValley => "CRIMSON PAGODA SANCTUM",
            Biome::TropicalJungle | Biome::MushroomGrove => "OVERGROWN ZIGGURAT DEPTHS",
            Biome::HauntedBog => "HAUNTED BOG CATACOMBS",
            Biome::VolcanicCaldera | Biome::VoidCorruption => "CALDERA OBSIDIAN FORTRESS",
            Biome::AlpinePeaks | Biome::FrozenGlacier => "GLACIER CITADEL VAULT",
            _ => "ANCIENT CITADEL DUNGEON",
        }
    }

    #[inline]
    pub fn contains_block(&self, p: glam::IVec3) -> bool {
        p.x >= self.min_bounds.x
            && p.x <= self.max_bounds.x
            && p.y >= self.min_bounds.y
            && p.y <= self.max_bounds.y
            && p.z >= self.min_bounds.z
            && p.z <= self.max_bounds.z
    }

    /// Retorna todos os blocos do Portão Rúnico `room_idx` (0, 1 ou 2) que se estilhaçam ao derrotar os guardas da sala!
    pub fn gate_blocks(&self, room_idx: usize) -> Vec<glam::IVec3> {
        let gz = self.gate_zs[room_idx.min(2)];
        let h = if room_idx == 2 { 8 } else { 7 };
        let mut out = Vec::with_capacity(49);
        for dy in 1..h {
            for dx in -3i32..=3 {
                out.push(glam::IVec3::new(self.cx + dx, self.floor_y + dy, gz));
            }
        }
        out
    }
}

/// Retorna todas as Mega-Dungeons subterrâneas próximas a `center` (usado para proteção de paredes seladas, ondas de guardas e despertar do Boss na Câmara 4!).
pub fn nearby_dungeons(center: glam::Vec3, radius: f32, cfg: &WorldConfig) -> Vec<DungeonLayout> {
    let mut out = Vec::new();
    let ir = radius as i32 + 120;
    let gcell = 192i32;
    let gmin_x = (center.x as i32 - ir).div_euclid(gcell);
    let gmax_x = (center.x as i32 + ir).div_euclid(gcell);
    let gmin_z = (center.z as i32 - ir).div_euclid(gcell);
    let gmax_z = (center.z as i32 + ir).div_euclid(gcell);
    for gx in gmin_x..=gmax_x {
        for gz in gmin_z..=gmax_z {
            if gx == 0 && gz == 0 {
                continue;
            }
            let h_grand = hash_unit(gx, 777, gz, cfg.seed ^ 0x6AA4_D57A);
            if h_grand <= 0.32 {
                continue;
            }
            let wx = gx * gcell + 48 + (hash_unit(gx, 19, gz, cfg.seed ^ 0x71A) * 96.0) as i32;
            let wz = gz * gcell + 48 + (hash_unit(gx, 37, gz, cfg.seed ^ 0x72B) * 96.0) as i32;
            let (sy, biome) = sample_surface_height(wx, wz, cfg);
            if sy <= SEA_LEVEL + 2 || river_factor(wx, wz, cfg) >= 0.20 {
                continue;
            }
            let floor_y = (sy - 16).max(-44);
            let mid_pos = glam::Vec3::new(wx as f32 + 0.5, floor_y as f32 + 2.0, (wz - 52) as f32);
            if mid_pos.distance(center) > radius + 72.0 {
                continue;
            }
            let fy = floor_y as f32 + 1.2;
            out.push(DungeonLayout {
                id: (gx, gz, 1),
                biome,
                zone_level: danger_level_at(wx as f32, wz as f32, cfg),
                cx: wx,
                cz: wz,
                base_y: sy,
                floor_y,
                surface_pos: glam::Vec3::new(wx as f32 + 0.5, (sy + 1) as f32, wz as f32 + 0.5),
                room_centers: [
                    glam::Vec3::new(wx as f32 + 0.5, fy, (wz - 24) as f32 + 0.5),
                    glam::Vec3::new(wx as f32 + 0.5, fy, (wz - 48) as f32 + 0.5),
                    glam::Vec3::new(wx as f32 + 0.5, fy, (wz - 72) as f32 + 0.5),
                ],
                gate_zs: [wz - 35, wz - 60, wz - 81],
                boss_pos: glam::Vec3::new(wx as f32 + 0.5, floor_y as f32 + 2.5, (wz - 97) as f32 + 0.5),
                min_bounds: glam::IVec3::new(wx - 17, floor_y - 2, wz - 113),
                max_bounds: glam::IVec3::new(wx + 17, floor_y + 18, wz - 1),
            });
        }
    }
    out
}

/// Retorna todos os Encontros Coerentes de POIs (Chefes residentes nas Grandes Construções 192x192 & Capitães Mini-Boss nas Torres 80x80!).
pub fn nearby_poi_encounters(center: glam::Vec3, radius: f32, cfg: &WorldConfig) -> Vec<PoiEncounter> {
    let mut out = Vec::new();
    let r2 = radius * radius;
    let ir = radius as i32 + 32;

    // 1) Grandes Construções (192x192): cada Castelo, Pirâmide, Pagode, Templo, Cripta, Fortaleza ou Cidadela tem seu Boss residente!
    let gcell = 192i32;
    let gmin_x = (center.x as i32 - ir).div_euclid(gcell);
    let gmax_x = (center.x as i32 + ir).div_euclid(gcell);
    let gmin_z = (center.z as i32 - ir).div_euclid(gcell);
    let gmax_z = (center.z as i32 + ir).div_euclid(gcell);
    for gx in gmin_x..=gmax_x {
        for gz in gmin_z..=gmax_z {
            if gx == 0 && gz == 0 {
                continue;
            }
            let h_grand = hash_unit(gx, 777, gz, cfg.seed ^ 0x6AA4_D57A);
            if h_grand > 0.32 {
                let wx = gx * gcell + 48 + (hash_unit(gx, 19, gz, cfg.seed ^ 0x71A) * 96.0) as i32;
                let wz = gz * gcell + 48 + (hash_unit(gx, 37, gz, cfg.seed ^ 0x72B) * 96.0) as i32;
                let (sy, biome) = sample_surface_height(wx, wz, cfg);
                if sy > SEA_LEVEL + 2 && river_factor(wx, wz, cfg) < 0.20 {
                    let bx = wx + 13;
                    let (bsy, _) = sample_surface_height(bx, wz, cfg);
                    let pos = glam::Vec3::new(bx as f32 + 0.5, (bsy.max(sy) + 1) as f32, wz as f32 + 0.5);
                    if pos.distance_squared(center) <= r2 {
                        out.push(PoiEncounter {
                            id: (gx, gz, 1),
                            kind: PoiEncounterKind::GrandBossCitadel,
                            pos,
                            biome,
                            zone_level: danger_level_at(pos.x, pos.z, cfg),
                        });
                    }
                }
            }
        }
    }

    // 2) Torre de Vigia inicial (-28, 26) + Torres de Vigia procedurais (80x80): Capitão Mini-Boss guardando o baú!
    let (stw_y, stw_b) = sample_surface_height(-22, 26, cfg);
    let stw_pos = glam::Vec3::new(-21.5, (stw_y + 1) as f32, 26.5);
    if stw_pos.distance_squared(center) <= r2 {
        out.push(PoiEncounter {
            id: (0, 0, 2),
            kind: PoiEncounterKind::WatchtowerCaptain,
            pos: stw_pos,
            biome: stw_b,
            zone_level: 2,
        });
    }
    if radius <= 180.0 {
        let cell = 80i32;
        let min_gx = (center.x as i32 - ir).div_euclid(cell);
        let max_gx = (center.x as i32 + ir).div_euclid(cell);
        let min_gz = (center.z as i32 - ir).div_euclid(cell);
        let max_gz = (center.z as i32 + ir).div_euclid(cell);
        for gx in min_gx..=max_gx {
            for gz in min_gz..=max_gz {
                if gx == 0 && gz == 0 {
                    continue;
                }
                let h = hash_unit(gx, 505, gz, cfg.seed ^ 0x1A4D);
                if h < 0.30 {
                    continue;
                }
                let kind = ((h * 100.0) as i32) % 5;
                if kind != 2 {
                    continue;
                }
                let wx = gx * cell + 20 + (hash_unit(gx, 13, gz, cfg.seed ^ 0x31) * 40.0) as i32;
                let wz = gz * cell + 20 + (hash_unit(gx, 29, gz, cfg.seed ^ 0x42) * 40.0) as i32;
                let (sy, biome) = sample_surface_height(wx, wz, cfg);
                if sy <= SEA_LEVEL + 1 || river_factor(wx, wz, cfg) > 0.25 || biome == Biome::SakuraValley {
                    continue;
                }
                let tx = wx + 7;
                let (tsy, _) = sample_surface_height(tx, wz, cfg);
                let pos = glam::Vec3::new(tx as f32 + 0.5, (tsy.max(sy) + 1) as f32, wz as f32 + 0.5);
                if pos.distance_squared(center) <= r2 {
                    out.push(PoiEncounter {
                        id: (gx, gz, 2),
                        kind: PoiEncounterKind::WatchtowerCaptain,
                        pos,
                        biome,
                        zone_level: danger_level_at(pos.x, pos.z, cfg),
                    });
                }
            }
        }
    }
    out
}

pub fn nearby_animated_landmarks(center: glam::Vec3, radius: f32, cfg: &WorldConfig) -> Vec<AnimatedLandmark> {
    let mut out = Vec::new();
    let r2 = radius * radius;
    let push_if_near = |list: &mut Vec<AnimatedLandmark>, kind: AnimatedLandmarkKind, pos: glam::Vec3, phase: f32| {
        if pos.distance_squared(center) <= r2 {
            list.push(AnimatedLandmark {
                kind,
                pos,
                seed_phase: phase,
            });
        }
    };

    // Starter Windmill (34, 18), Campfire (-16, 14), e Baús de Tesouro nos Landmarks iniciais!
    let (wm_y, _) = sample_surface_height(34, 18, cfg);
    push_if_near(&mut out, AnimatedLandmarkKind::Windmill, glam::Vec3::new(34.5, (wm_y + 11) as f32 + 0.5, 21.4), 0.4);
    let (cf_y, _) = sample_surface_height(-16, 14, cfg);
    push_if_near(&mut out, AnimatedLandmarkKind::Campfire, glam::Vec3::new(-15.5, (cf_y + 1) as f32 + 0.6, 14.5), 1.1);
    // Baús escondidos: no TOPO da Torre (-28, 26), sob o Arco (-26, -22), no Portal Torii (-42, -58)!
    let (tw_y, _) = sample_surface_height(-28, 26, cfg);
    push_if_near(
        &mut out,
        AnimatedLandmarkKind::TreasureChest,
        glam::Vec3::new(-28.0 + 2.5, (tw_y + 16) as f32, 26.0 - 1.5),
        0.2,
    );
    for &(tx, tz, ph) in &[(-26i32, -22i32, 1.4f32), (-42, -58, 2.5)] {
        let (ty, _) = sample_surface_height(tx, tz, cfg);
        push_if_near(&mut out, AnimatedLandmarkKind::TreasureChest, glam::Vec3::new(tx as f32 + 0.5, (ty + 1) as f32, tz as f32 + 0.5), ph);
    }
    // NPCs da Vila Cozy (Ferreiro em 46,16, Alquimista em 44,24 e Guild Scout/Missões em 18,16!) + Obelisco de Vento Norte (0, -48)!
    let (bs_y, _) = sample_surface_height(46, 16, cfg);
    push_if_near(&mut out, AnimatedLandmarkKind::VillageNpc, glam::Vec3::new(46.5, (bs_y + 1) as f32, 16.5), 0.0);
    let (al_y, _) = sample_surface_height(44, 24, cfg);
    push_if_near(&mut out, AnimatedLandmarkKind::VillageNpc, glam::Vec3::new(44.5, (al_y + 1) as f32, 24.5), 1.0);
    let (sc_y, _) = sample_surface_height(18, 16, cfg);
    push_if_near(&mut out, AnimatedLandmarkKind::VillageNpc, glam::Vec3::new(18.5, (sc_y + 1) as f32, 16.5), 2.0);
    let (ob_y, _) = sample_surface_height(0, -48, cfg);
    push_if_near(&mut out, AnimatedLandmarkKind::WindObelisk, glam::Vec3::new(0.5, (ob_y + 2) as f32, -47.5), 0.7);

    // Grandes Construções (Baú Épico garantido!) & Obeliscos de Vento (192x192)
    let gcell = 192i32;
    let ir_g = radius as i32 + 24;
    let gmin_x = (center.x as i32 - ir_g).div_euclid(gcell);
    let gmax_x = (center.x as i32 + ir_g).div_euclid(gcell);
    let gmin_z = (center.z as i32 - ir_g).div_euclid(gcell);
    let gmax_z = (center.z as i32 + ir_g).div_euclid(gcell);
    for gx in gmin_x..=gmax_x {
        for gz in gmin_z..=gmax_z {
            if gx == 0 && gz == 0 {
                continue;
            }
            let h_grand = hash_unit(gx, 777, gz, cfg.seed ^ 0x6AA4_D57A);
            if h_grand > 0.32 {
                let wx = gx * gcell + 48 + (hash_unit(gx, 19, gz, cfg.seed ^ 0x71A) * 96.0) as i32;
                let wz = gz * gcell + 48 + (hash_unit(gx, 37, gz, cfg.seed ^ 0x72B) * 96.0) as i32;
                let (sy, biome) = sample_surface_height(wx, wz, cfg);
                if sy > SEA_LEVEL + 2 && river_factor(wx, wz, cfg) < 0.20 {
                    let chest_h = match biome {
                        Biome::VerdantForest | Biome::AutumnForest => 11,
                        Biome::SakuraValley => 13,
                        Biome::TropicalJungle | Biome::MushroomGrove => 9,
                        Biome::AlpinePeaks | Biome::FrozenGlacier => 10,
                        _ => 2,
                    };
                    push_if_near(
                        &mut out,
                        AnimatedLandmarkKind::TreasureChest,
                        glam::Vec3::new(wx as f32 + 0.5, (sy + chest_h) as f32, wz as f32 + 0.5),
                        h_grand * 6.28,
                    );
                }
            }
            if hash_unit(gx, 909, gz, cfg.seed ^ 0x0BE1) > 0.58 {
                let ox = gx * gcell + 40 + (hash_unit(gx, 17, gz, cfg.seed ^ 0x0BE2) * 112.0) as i32;
                let oz = gz * gcell + 40 + (hash_unit(gx, 29, gz, cfg.seed ^ 0x0BE3) * 112.0) as i32;
                let (sy, _) = sample_surface_height(ox, oz, cfg);
                if sy > SEA_LEVEL + 1 {
                    push_if_near(
                        &mut out,
                        AnimatedLandmarkKind::WindObelisk,
                        glam::Vec3::new(ox as f32 + 0.5, (sy + 2) as f32, oz as f32 + 0.5),
                        (gx * 3 + gz * 5) as f32,
                    );
                }
            }
        }
    }

    // Vilas Procedurais de Fronteira (Fogueira + 2 NPCs em célula 240x240!)
    let vcell = 240i32;
    let vmin_x = (center.x as i32 - ir_g).div_euclid(vcell);
    let vmax_x = (center.x as i32 + ir_g).div_euclid(vcell);
    let vmin_z = (center.z as i32 - ir_g).div_euclid(vcell);
    let vmax_z = (center.z as i32 + ir_g).div_euclid(vcell);
    for gx in vmin_x..=vmax_x {
        for gz in vmin_z..=vmax_z {
            if gx == 0 && gz == 0 {
                continue;
            }
            if hash_unit(gx, 616, gz, cfg.seed ^ 0x711A_6E00) > 0.56 {
                let vx = gx * vcell + 60 + (hash_unit(gx, 41, gz, cfg.seed ^ 0x711A_6E01) * 120.0) as i32;
                let vz = gz * vcell + 60 + (hash_unit(gx, 59, gz, cfg.seed ^ 0x711A_6E02) * 120.0) as i32;
                let (sy, biome) = sample_surface_height(vx, vz, cfg);
                if sy > SEA_LEVEL + 2 && !matches!(biome, Biome::VolcanicCaldera | Biome::VoidCorruption) {
                    push_if_near(&mut out, AnimatedLandmarkKind::Campfire, glam::Vec3::new(vx as f32 + 0.5, (sy + 1) as f32 + 0.6, vz as f32 + 0.5), 0.5);
                    push_if_near(&mut out, AnimatedLandmarkKind::VillageNpc, glam::Vec3::new((vx + 9) as f32 + 0.5, (sy + 1) as f32, (vz - 1) as f32 + 0.5), 0.0);
                    push_if_near(&mut out, AnimatedLandmarkKind::VillageNpc, glam::Vec3::new((vx - 9) as f32 + 0.5, (sy + 1) as f32, (vz + 3) as f32 + 0.5), 1.0);
                }
            }
        }
    }

    // Landmarks procedurais 80x80
    let cell = 80i32;
    let ir = radius as i32 + 16;
    let min_gx = (center.x as i32 - ir).div_euclid(cell);
    let max_gx = (center.x as i32 + ir).div_euclid(cell);
    let min_gz = (center.z as i32 - ir).div_euclid(cell);
    let max_gz = (center.z as i32 + ir).div_euclid(cell);
    for gx in min_gx..=max_gx {
        for gz in min_gz..=max_gz {
            if gx == 0 && gz == 0 {
                continue;
            }
            let h = hash_unit(gx, 505, gz, cfg.seed ^ 0x1A4D);
            if h < 0.30 {
                continue;
            }
            let wx = gx * cell + 20 + (hash_unit(gx, 13, gz, cfg.seed ^ 0x31) * 40.0) as i32;
            let wz = gz * cell + 20 + (hash_unit(gx, 29, gz, cfg.seed ^ 0x42) * 40.0) as i32;
            let (sy, biome) = sample_surface_height(wx, wz, cfg);
            if sy <= SEA_LEVEL + 1 || river_factor(wx, wz, cfg) > 0.25 || biome == Biome::SakuraValley {
                continue;
            }
            let kind = ((h * 100.0) as i32) % 5;
            if kind == 0 {
                push_if_near(
                    &mut out,
                    AnimatedLandmarkKind::Windmill,
                    glam::Vec3::new(wx as f32 + 0.5, (sy + 11) as f32 + 0.5, wz as f32 + 3.4),
                    h * 6.28,
                );
            } else if kind == 1 {
                push_if_near(
                    &mut out,
                    AnimatedLandmarkKind::Campfire,
                    glam::Vec3::new(wx as f32 + 0.5, (sy + 1) as f32 + 0.6, wz as f32 + 0.5),
                    h * 6.28,
                );
            } else if kind == 2 {
                // Baú de Tesouro garantido no topo de TODA Torre de Vigia procedural!
                push_if_near(
                    &mut out,
                    AnimatedLandmarkKind::TreasureChest,
                    glam::Vec3::new((wx + 2) as f32 + 0.5, (sy + 16) as f32, (wz - 1) as f32 + 0.5),
                    h * 6.28,
                );
            }
        }
    }

    // Santuários com cristal levitando no topo das Ilhas Flutuantes próximas!
    let icell = 96i32;
    let imin_gx = (center.x as i32 - ir).div_euclid(icell);
    let imax_gx = (center.x as i32 + ir).div_euclid(icell);
    let imin_gz = (center.z as i32 - ir).div_euclid(icell);
    let imax_gz = (center.z as i32 + ir).div_euclid(icell);
    for gx in imin_gx..=imax_gx {
        for gz in imin_gz..=imax_gz {
            if let Some(isl) = sky_island_in_cell(gx, gz, cfg) {
                push_if_near(
                    &mut out,
                    AnimatedLandmarkKind::SkySanctuary,
                    glam::Vec3::new((isl.cx - 2) as f32 + 0.5, (isl.cy + 4) as f32, (isl.cz + 3) as f32 + 0.5),
                    (gx * 3 + gz * 7) as f32,
                );
                // Baú de Tesouro Épico no topo de cada Ilha Flutuante!
                push_if_near(
                    &mut out,
                    AnimatedLandmarkKind::TreasureChest,
                    glam::Vec3::new((isl.cx - 3) as f32 + 0.5, (isl.cy + 1) as f32, (isl.cz - 2) as f32 + 0.5),
                    (gx * 5 + gz * 11) as f32,
                );
                // Base da cachoeira para emitir névoa branca espumante!
                let wfx = isl.cx + isl.waterfall_dx;
                let wfz = isl.cz + isl.waterfall_dz;
                let (wf_gy, _) = sample_surface_height(wfx, wfz, cfg);
                push_if_near(
                    &mut out,
                    AnimatedLandmarkKind::WaterfallBase,
                    glam::Vec3::new(wfx as f32 + 0.5, wf_gy.max(SEA_LEVEL) as f32 + 0.8, wfz as f32 + 0.5),
                    (gx + gz) as f32,
                );
            }
        }
    }

    out
}


