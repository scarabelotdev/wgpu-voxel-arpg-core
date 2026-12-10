use super::theme::*;
use super::{MenuState, UiAction, UiInput};
use crate::font::{draw_text, draw_text_centered};
use crate::hud::HudBuilder;
use world_sim::profile::HeroClass;

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_codex_screen(
    hud: &mut HudBuilder,
    inp_bg: &UiInput,
    state: &mut MenuState,
    w: f32,
    h: f32,
    scale: f32,
    action: &mut UiAction,
) {
            // === GRIMÓRIO ILUSTRADO 3D (MASTER-DETAIL + PALCO 3D AO VIVO PARA CLASSES & BOSSES!) ===
            let is_3d_tab = state.codex_tab <= 1;
            if !is_3d_tab {
                hud.rect_px(0.0, 0.0, w, h, [0.05, 0.038, 0.028, 0.72]);
            }
            let (bar_y, bar_h) = draw_bottom_bar_bg(hud, w, h, scale);
            let py0 = (22.0 * scale).round();
            let ph = (bar_y - py0 - 16.0 * scale).max(400.0 * scale);

            // Coluna Esquerda: Navegador do Grimório (4 categorias + lista de entradas clicáveis)
            let lw = (318.0 * scale).min(w * 0.29).round();
            let lx0 = (22.0 * scale).round();
            draw_cozy_panel(hud, lx0, py0, lw, ph, scale, GOLD);

            let lix = lx0 + 16.0 * scale;
            let liw = lw - 32.0 * scale;
            let hdr_h = (54.0 * scale).round();
            hud.rounded_btn_px(lx0 + 8.0, py0 + 8.0, lw - 16.0, hdr_h - 6.0, 10.0 * scale, HEADER_BAND, [1.0, 0.90, 0.65, 0.10]);
            draw_text(hud, lix, py0 + 13.0 * scale, (2.0 * scale).round().max(1.6), "VoxelCore Codex", GOLD);
            draw_text(hud, lix, py0 + 36.0 * scale, (1.02 * scale).max(0.94), "Illustrated 3D Grimoire", MUTED);
            draw_divider(hud, lix, py0 + hdr_h + 4.0, liw, scale);

            // 4 Botões de Categoria em grade 2x2 limpa
            let cat_y = py0 + hdr_h + 12.0 * scale;
            let cat_h = (30.0 * scale).round();
            let cgap = (6.0 * scale).round();
            let cw2 = ((liw - cgap) * 0.5).floor();
            let cats = ["Classes 3D", "Bosses 3D", "12 Biomes", "Field Guide"];
            for (ci, clbl) in cats.iter().enumerate() {
                let cx = lix + (ci % 2) as f32 * (cw2 + cgap);
                let cy = cat_y + (ci / 2) as f32 * (cat_h + cgap);
                if draw_button(hud, inp_bg, cx, cy, cw2, cat_h, clbl, (1.12 * scale).max(0.98), state.codex_tab == ci as u8) {
                    if state.codex_tab != ci as u8 {
                        state.codex_tab = ci as u8;
                        state.codex_entry = 0;
                        state.preview_yaw_offset = 0.0;
                    }
                }
            }

            let list_y = cat_y + (cat_h + cgap) * 2.0 + 10.0 * scale;
            draw_divider(hud, lix, list_y - 5.0 * scale, liw, scale);

            match state.codex_tab {
                0 => {
                    // === ABA 0: 4 CLASSES COM PREVIEW 3D INTERATIVO NO PALCO CENTRAL ===
                    let sel_idx = state.codex_entry.min(3);
                    let row_h = (56.0 * scale).round();
                    let rgap = (8.0 * scale).round();
                    let emb = (34.0 * scale).round();
                    for (idx, &cls) in HeroClass::ALL.iter().enumerate() {
                        let ry = list_y + 8.0 * scale + idx as f32 * (row_h + rgap);
                        let sel = idx == sel_idx;
                        let hover = hit_rect(inp_bg, lix, ry, liw, row_h);
                        let ac = cls.accent_rgb();
                        let acc = [ac[0], ac[1], ac[2], 1.0];
                        hud.rounded_btn_px(
                            lix,
                            ry,
                            liw,
                            row_h,
                            9.0 * scale,
                            if sel { BTN_PRIMARY } else if hover { BTN_HOVER } else { PANEL_INNER },
                            if sel { GOLD } else if hover { acc } else { [BRONZE[0], BRONZE[1], BRONZE[2], 0.45] },
                        );
                        hud.rect_px(lix + 3.0, ry + 8.0 * scale, (3.5 * scale).round(), row_h - 16.0 * scale, acc);
                        draw_class_emblem(hud, lix + 12.0 * scale, ry + (row_h - emb) * 0.5, emb, cls);
                        let role = match cls {
                            HeroClass::Warrior => "Vanguard & Parry",
                            HeroClass::Rogue => "Precision Marksman",
                            HeroClass::Mage => "Arcane Shatter",
                            HeroClass::Summoner => "3D Spirit Minions",
                        };
                        draw_text(hud, lix + 20.0 * scale + emb, ry + 10.0 * scale, (1.42 * scale).round().max(1.18), cls.name(), if sel { GOLD } else { CREAM });
                        draw_text(hud, lix + 20.0 * scale + emb, ry + 31.0 * scale, (1.0 * scale).max(0.92), role, if sel { CYAN } else { MUTED });
                        if hover && inp_bg.mouse_clicked {
                            state.codex_entry = idx;
                            *action = UiAction::PreviewAttack;
                        }
                    }

                    // Dossiê da Classe selecionada à direita (Palco 3D livre no meio!)
                    let cls = HeroClass::ALL[sel_idx];
                    let rw = (386.0 * scale).min(w - (lx0 + lw) - 240.0 * scale).max(290.0 * scale).round();
                    let rx = (w - rw - 22.0 * scale).floor();
                    let stage_x0 = lx0 + lw + 6.0;
                    let stage_w = (rx - stage_x0 - 6.0).max(40.0);
                    if inp_bg.mouse_down {
                        if !state.preview_dragging && hit_rect(inp_bg, stage_x0, 0.0, stage_w, bar_y) {
                            state.preview_dragging = true;
                        }
                        if state.preview_dragging {
                            state.preview_yaw_offset -= inp_bg.mouse_dx * 0.011;
                            state.preview_idle_timer = 0.0;
                        }
                    } else {
                        state.preview_dragging = false;
                    }

                    let ac = cls.accent_rgb();
                    let acc = [ac[0], ac[1], ac[2], 1.0];
                    draw_cozy_panel(hud, rx, py0, rw, ph, scale, acc);
                    let rix = rx + 18.0 * scale;
                    let riw = rw - 36.0 * scale;
                    hud.rounded_btn_px(rx + 8.0, py0 + 8.0, rw - 16.0, hdr_h - 6.0, 10.0 * scale, HEADER_BAND, [1.0, 0.90, 0.65, 0.10]);
                    draw_class_emblem(hud, rix, py0 + (hdr_h - emb) * 0.5 + 2.0, emb, cls);
                    draw_text(hud, rix + emb + 10.0 * scale, py0 + 11.0 * scale, (1.85 * scale).round().max(1.45), cls.name(), GOLD);
                    draw_text(hud, rix + emb + 10.0 * scale, py0 + 34.0 * scale, (1.02 * scale).max(0.94), cls.subtitle(), CYAN);

                    let mut cy = py0 + hdr_h + 14.0 * scale;
                    let (pwr, rng, spd) = cls.stats();
                    draw_stat_bar(hud, rix, cy, riw, "Power", pwr, CRIMSON, scale);
                    draw_stat_bar(hud, rix, cy + 21.0 * scale, riw, "Range", rng, CYAN, scale);
                    draw_stat_bar(hud, rix, cy + 42.0 * scale, riw, "Speed", spd, EMERALD, scale);
                    cy += 72.0 * scale;

                    draw_text(hud, rix, cy, (1.16 * scale).max(1.0), "Combat Abilities", GOLD_SOFT);
                    cy += 20.0 * scale;
                    let skills: [(&str, &str, &str, [f32; 4]); 4] = match cls {
                        HeroClass::Warrior => [
                            ("LMB", "3-Hit Greatsword", "Heavy arc cleave + Ember wave", GOLD),
                            ("RMB", "Aegis Parry Shield", "0.28s perfect parry stuns foes", CYAN),
                            ("Q", "Whirlwind Slash", "360 spin storm around hero", CRIMSON),
                            ("E", "Sky Blade Leap", "Aerial leap & ground shockwave", EMERALD),
                        ],
                        HeroClass::Rogue => [
                            ("LMB", "Recurve Bow", "Rapid precision arrow volley", GOLD),
                            ("RMB", "Charged Piercer", "Hold up to 2.8x piercing shot", CYAN),
                            ("Q", "Arrow Barrage", "5-arrow fan & air rain shot", CRIMSON),
                            ("E", "Wind Step", "Evade backhop + haste buff", EMERALD),
                        ],
                        HeroClass::Mage => [
                            ("LMB", "Arcane Bolt", "Triggers +55% Shatter bonus", GOLD),
                            ("RMB", "Arcane Blink", "Short teleport + Frost Mark", CYAN),
                            ("Q", "Fireball Burst", "Explosive AoE flame impact", CRIMSON),
                            ("E", "Frost Nova", "Freezes nearby enemies solid", EMERALD),
                        ],
                        HeroClass::Summoner => [
                            ("LMB", "Void Wisps", "Homing bolts + 3 active minions", GOLD),
                            ("RMB", "Command Surge", "Minion AoE charge +14 HP heal", CYAN),
                            ("Q", "Dark Vortex", "Pulls foes into void rift", CRIMSON),
                            ("E", "Spirit Pulse", "Shield & haste for allies", EMERALD),
                        ],
                    };
                    let sk_h = (42.0 * scale).round();
                    for (k_lbl, s_name, s_desc, k_col) in skills {
                        hud.rounded_btn_px(rix, cy, riw, sk_h, 8.0 * scale, PANEL_INNER, [k_col[0], k_col[1], k_col[2], 0.38]);
                        let kw = draw_keycap(hud, rix + 8.0 * scale, cy + 7.0 * scale, sk_h - 14.0 * scale, k_lbl, k_col, scale);
                        draw_text(hud, rix + 16.0 * scale + kw, cy + 6.0 * scale, (1.14 * scale).max(1.0), s_name, CREAM);
                        draw_text(hud, rix + 16.0 * scale + kw, cy + 23.0 * scale, (0.94 * scale).max(0.88), s_desc, MUTED);
                        cy += sk_h + 7.0 * scale;
                    }

                    let btn_y = py0 + ph - (40.0 * scale).round() - 14.0 * scale;
                    if draw_button(hud, inp_bg, rix, btn_y, riw, (38.0 * scale).round(), "Test Class Attack Animation", (1.35 * scale).round().max(1.1), true) {
                        *action = UiAction::PreviewAttack;
                    }
                }
                1 => {
                    // === ABA 1: 6 WORLD BOSSES COM MODELO 3D AO VIVO GIRANDO NO PALCO CENTRAL ===
                    let bosses: [(&str, &str, &str, &str, &str, &str, [f32; 4], f32); 6] = [
                        ("Obsidian Guardian", "Citadel Colossus", "Void Rift & Castles", "850 HP  |  Lv.18+", "Void Shockwave Slam + Phase II Winged Flight", "Shadow Wings & Epic Gear", VIOLET, 0.92),
                        ("Spore Sovereign", "Mushroom King", "Luminous Shroom Grove", "920 HP  |  Lv.6+", "Toxic Spore Barrage + Summons Spore Slimes", "Mycelium Relic & Essences", [0.96, 0.44, 0.78, 1.0], 0.58),
                        ("Frost Titan", "Glacial Colossus", "Alpine Peaks & Glaciers", "1050 HP  |  Lv.10+", "Freezing Ground Slam + Glacial Shard Nova", "Frostplate Armor & Aether", CYAN, 0.72),
                        ("Sand Pharaoh", "Dune Sovereign", "Sunlit Dunes Pyramids", "1120 HP  |  Lv.8+", "Solar Curse Beams + Golden Guard Escort", "Sunforged Weapons & Gold", GOLD, 0.68),
                        ("Caldera Magma Wyrm", "Sky Dragon Boss", "Volcanic Caldera", "1300 HP  |  Lv.15+", "Colossal Winged Flight + Inferno Dive Breath", "Dragon Wings & Legendary", [1.0, 0.46, 0.16, 1.0], 0.98),
                        ("Haunted Bog Lich", "Spectral King", "Bog Crypts & Temples", "1000 HP  |  Lv.7+", "Spectral Soul Harvest + Summons Bog Wraiths", "Void Scepter & Relic Core", EMERALD, 0.66),
                    ];
                    let sel_idx = state.codex_entry.min(bosses.len() - 1);
                    let row_h = (48.0 * scale).round();
                    let rgap = (6.0 * scale).round();
                    for (idx, &(bname, bsub, _, _, _, _, bcol, _)) in bosses.iter().enumerate() {
                        let ry = list_y + 8.0 * scale + idx as f32 * (row_h + rgap);
                        let sel = idx == sel_idx;
                        let hover = hit_rect(inp_bg, lix, ry, liw, row_h);
                        hud.rounded_btn_px(
                            lix,
                            ry,
                            liw,
                            row_h,
                            8.0 * scale,
                            if sel { BTN_PRIMARY } else if hover { BTN_HOVER } else { PANEL_INNER },
                            if sel { GOLD } else if hover { bcol } else { [BRONZE[0], BRONZE[1], BRONZE[2], 0.42] },
                        );
                        hud.rect_px(lix + 3.0, ry + 7.0 * scale, (3.5 * scale).round(), row_h - 14.0 * scale, bcol);
                        draw_text(hud, lix + 14.0 * scale, ry + 8.0 * scale, (1.28 * scale).round().max(1.08), bname, if sel { GOLD } else { CREAM });
                        draw_text(hud, lix + 14.0 * scale, ry + 27.0 * scale, (0.96 * scale).max(0.90), bsub, if sel { bcol } else { MUTED });
                        if hover && inp_bg.mouse_clicked {
                            state.codex_entry = idx;
                        }
                    }

                    // Palco 3D central girável + Ficha do Boss à direita
                    let (bname, bsub, habitat, stats_line, mech, loot, bcol, threat) = bosses[sel_idx];
                    let rw = (386.0 * scale).min(w - (lx0 + lw) - 240.0 * scale).max(290.0 * scale).round();
                    let rx = (w - rw - 22.0 * scale).floor();
                    let stage_x0 = lx0 + lw + 6.0;
                    let stage_w = (rx - stage_x0 - 6.0).max(40.0);
                    if inp_bg.mouse_down {
                        if !state.preview_dragging && hit_rect(inp_bg, stage_x0, 0.0, stage_w, bar_y) {
                            state.preview_dragging = true;
                        }
                        if state.preview_dragging {
                            state.preview_yaw_offset -= inp_bg.mouse_dx * 0.011;
                            state.preview_idle_timer = 0.0;
                        }
                    } else {
                        state.preview_dragging = false;
                    }

                    draw_cozy_panel(hud, rx, py0, rw, ph, scale, bcol);
                    let rix = rx + 18.0 * scale;
                    let riw = rw - 36.0 * scale;
                    hud.rounded_btn_px(rx + 8.0, py0 + 8.0, rw - 16.0, hdr_h - 6.0, 10.0 * scale, HEADER_BAND, [bcol[0], bcol[1], bcol[2], 0.25]);
                    draw_text(hud, rix, py0 + 11.0 * scale, (1.72 * scale).round().max(1.38), bname, GOLD);
                    draw_text(hud, rix, py0 + 34.0 * scale, (1.06 * scale).max(0.95), bsub, bcol);

                    let mut cy = py0 + hdr_h + 16.0 * scale;
                    draw_stat_bar(hud, rix, cy, riw, "Threat", threat, bcol, scale);
                    cy += 28.0 * scale;

                    for (lbl, val, col) in [
                        ("Habitat", habitat, CYAN),
                        ("Vitality", stats_line, GOLD),
                        ("Signature Attack", mech, CREAM),
                        ("Guaranteed Drops", loot, EMERALD),
                    ] {
                        let ch = (58.0 * scale).round();
                        hud.rounded_btn_px(rix, cy, riw, ch, 8.0 * scale, PANEL_INNER, [col[0], col[1], col[2], 0.36]);
                        draw_text(hud, rix + 12.0 * scale, cy + 8.0 * scale, (1.0 * scale).max(0.92), lbl, GOLD_SOFT);
                        draw_text(hud, rix + 12.0 * scale, cy + 28.0 * scale, (1.06 * scale).max(0.95), val, col);
                        cy += ch + 8.0 * scale;
                    }
                    hud.rounded_btn_px(rix, py0 + ph - (50.0 * scale).round() - 12.0 * scale, riw, (44.0 * scale).round(), 8.0 * scale, HEADER_BAND, GOLD_SOFT);
                    draw_text_centered(hud, rx + rw * 0.5, py0 + ph - 38.0 * scale, (0.98 * scale).max(0.90), "Crown pins on Map [M] track all Citadels", GOLD);
                }
                2 => {
                    // === ABA 2: 12 BIOMAS EM MASTER-DETAIL VISUAL (SEM PAREDÃO DE TEXTO!) ===
                    let biomes: [(&str, [f32; 4], &str, &str, &str, &str, f32); 12] = [
                        ("Verdant Meadow", [0.34, 0.72, 0.34, 1.0], "Zone Lv.1+", "Colossal Oaks, Villages & Watchtowers", "Oak Timber, Copper & Herbs", "Safe starting realm for your first Base", 0.18),
                        ("Golden Autumn Woods", [0.88, 0.58, 0.20, 1.0], "Zone Lv.2+", "Crimson Maples & Stone Watchtowers", "Iron Veins & Amber Resin", "Rich mid-tier ore fields & goblin camps", 0.28),
                        ("Sakura & Bamboo Valley", [0.96, 0.56, 0.74, 1.0], "Zone Lv.3+", "3-Tier Pagodas & Lantern Bridges", "Jade Bamboo & Iron Ore", "Serene valley guarded by samurai captains", 0.34),
                        ("Luminous Mushroom Grove", [0.30, 0.84, 0.80, 1.0], "Zone Lv.4+", "Giant Glowing Shrooms & Spore Lairs", "Mycelium Essence & Aether", "Home of the Spore Sovereign World Boss", 0.44),
                        ("Sunlit Dunes & Oasis", [0.94, 0.80, 0.44, 1.0], "Zone Lv.5+", "Colossal Pyramids & Palm Oases", "Sandstone, Gold & Relics", "Home of the Sand Pharaoh in great pyramids", 0.52),
                        ("Alpine Peaks", [0.86, 0.92, 0.98, 1.0], "Zone Lv.6+", "Towering Pines & Glacial Spires", "Crystal Iron & Frost Essence", "High altitude wind thermals for wing flight", 0.60),
                        ("Haunted Emerald Bog", [0.26, 0.62, 0.42, 1.0], "Zone Lv.7+", "Weeping Willows & Sunken Crypts", "Cursed Relics & Dark Wood", "Domain of the Haunted Bog Lich", 0.66),
                        ("Tropical Jungle & Coral", [0.20, 0.72, 0.32, 1.0], "Zone Lv.8+", "Colossal Canopies & Mayan Temples", "Ancient Gold & Rare Herbs", "Dense vertical exploration & temple chests", 0.72),
                        ("Crystal Badlands", [0.84, 0.44, 0.26, 1.0], "Zone Lv.10+", "Terracotta Canyons & Aether Spires", "Pure Aether Crystals", "Primary source of Tier-3 Aether gear", 0.80),
                        ("Frozen Glacier & Aurora", [0.46, 0.84, 1.00, 1.0], "Zone Lv.12+", "Glacial Citadels & Aurora Skies", "Aether & Glacial Cores", "Stronghold of the Frost Titan", 0.86),
                        ("Volcanic Caldera", [0.98, 0.40, 0.16, 1.0], "Zone Lv.15+", "Magma Rivers & Obsidian Fortresses", "Runic Gold & Magma Cores", "Lair of the winged Caldera Magma Wyrm", 0.94),
                        ("Void & Ember Rift", [0.68, 0.32, 0.96, 1.0], "Zone Lv.18+", "Floating Monoliths & Rift Citadels", "Runic Gold & Void Relics", "Endgame domain of the Obsidian Guardian", 1.00),
                    ];
                    let sel_idx = state.codex_entry.min(biomes.len() - 1);
                    let bh_row = ((ph - (list_y - py0) - 20.0 * scale) / 12.0).clamp(24.0 * scale, 32.0 * scale).floor();
                    for (idx, &(bname, bcol, _, _, _, _, _)) in biomes.iter().enumerate() {
                        let ry = list_y + 4.0 * scale + idx as f32 * (bh_row + 2.0);
                        let sel = idx == sel_idx;
                        let hover = hit_rect(inp_bg, lix, ry, liw, bh_row);
                        hud.rounded_btn_px(
                            lix,
                            ry,
                            liw,
                            bh_row,
                            6.0 * scale,
                            if sel { BTN_PRIMARY } else if hover { BTN_HOVER } else { PANEL_INNER },
                            if sel { GOLD } else if hover { bcol } else { [BRONZE[0], BRONZE[1], BRONZE[2], 0.28] },
                        );
                        hud.rect_px(lix + 7.0 * scale, ry + 5.0 * scale, (10.0 * scale).round(), bh_row - 10.0 * scale, bcol);
                        draw_text(hud, lix + 24.0 * scale, ry + (bh_row - 8.5 * scale) * 0.5, (1.05 * scale).max(0.92), bname, if sel { GOLD } else { CREAM });
                        if hover && inp_bg.mouse_clicked {
                            state.codex_entry = idx;
                        }
                    }

                    // Painel Direito Amplo Ilustrado do Bioma selecionado
                    let (bname, bcol, zone_lv, landmarks, resources, lore, danger) = biomes[sel_idx];
                    let rx = lx0 + lw + 18.0 * scale;
                    let rw = (w - rx - 22.0 * scale).max(340.0 * scale);
                    draw_cozy_panel(hud, rx, py0, rw, ph, scale, bcol);
                    let rix = rx + 26.0 * scale;
                    let riw = rw - 52.0 * scale;

                    // Banner cromático do bioma com degradê rico!
                    let ban_h = (118.0 * scale).round();
                    hud.rounded_btn_px(rix, py0 + 22.0 * scale, riw, ban_h, 12.0 * scale, [bcol[0] * 0.28, bcol[1] * 0.28, bcol[2] * 0.28, 0.94], bcol);
                    hud.rect_px(rix + 4.0, py0 + 26.0 * scale, (8.0 * scale).round(), ban_h - 8.0 * scale, bcol);
                    draw_text(hud, rix + 24.0 * scale, py0 + 38.0 * scale, (2.4 * scale).round().max(1.8), bname, GOLD);
                    draw_text(hud, rix + 24.0 * scale, py0 + 74.0 * scale, (1.28 * scale).round().max(1.05), lore, CREAM);
                    let zb_w = (120.0 * scale).round();
                    hud.rounded_btn_px(rix + riw - zb_w - 14.0 * scale, py0 + 36.0 * scale, zb_w, (32.0 * scale).round(), 8.0 * scale, [0.08, 0.06, 0.05, 0.90], bcol);
                    draw_text_centered(hud, rix + riw - zb_w * 0.5 - 14.0 * scale, py0 + 45.0 * scale, (1.2 * scale).max(1.0), zone_lv, bcol);

                    let mut cy = py0 + 22.0 * scale + ban_h + 22.0 * scale;
                    draw_stat_bar(hud, rix, cy, riw, "Danger", danger, bcol, scale);
                    cy += 34.0 * scale;

                    let card_w = ((riw - 14.0 * scale) * 0.5).floor();
                    let card_h = (112.0 * scale).round();
                    for (ci, (hdr, body, col)) in [
                        ("Landmarks & Dungeons", landmarks, GOLD),
                        ("Native Resources & Loot", resources, EMERALD),
                    ].iter().enumerate() {
                        let cx = rix + ci as f32 * (card_w + 14.0 * scale);
                        hud.rounded_btn_px(cx, cy, card_w, card_h, 10.0 * scale, PANEL_INNER, [col[0], col[1], col[2], 0.45]);
                        draw_text(hud, cx + 16.0 * scale, cy + 16.0 * scale, (1.28 * scale).round().max(1.05), hdr, *col);
                        draw_divider(hud, cx + 16.0 * scale, cy + 40.0 * scale, card_w - 32.0 * scale, scale);
                        draw_text(hud, cx + 16.0 * scale, cy + 56.0 * scale, (1.14 * scale).max(0.98), body, CREAM);
                    }
                    cy += card_h + 18.0 * scale;
                    hud.rounded_btn_px(rix, cy, riw, (64.0 * scale).round(), 10.0 * scale, HEADER_BAND, GOLD_SOFT);
                    draw_text_centered(hud, rx + rw * 0.5, cy + 16.0 * scale, (1.16 * scale).max(1.0), "All 12 Biomes are guaranteed on every generated continent!", GOLD);
                    draw_text_centered(hud, rx + rw * 0.5, cy + 38.0 * scale, (1.02 * scale).max(0.94), "Inspect exact biome zones before playing using the 64x64 Globe on World Select.", MUTED);
                }
                _ => {
                    // === ABA 3: FIELD GUIDE COM KEYCAPS VISUAIS (ZERO WALL OF TEXT!) ===
                    let topics = ["Controls & Combat", "Base & Nightfall", "Wings & Events", "Direct Co-op"];
                    let sel_idx = state.codex_entry.min(topics.len() - 1);
                    let row_h = (52.0 * scale).round();
                    for (idx, tname) in topics.iter().enumerate() {
                        let ry = list_y + 8.0 * scale + idx as f32 * (row_h + 8.0 * scale);
                        let sel = idx == sel_idx;
                        let hover = hit_rect(inp_bg, lix, ry, liw, row_h);
                        hud.rounded_btn_px(
                            lix,
                            ry,
                            liw,
                            row_h,
                            8.0 * scale,
                            if sel { BTN_PRIMARY } else if hover { BTN_HOVER } else { PANEL_INNER },
                            if sel { GOLD } else if hover { CYAN } else { [BRONZE[0], BRONZE[1], BRONZE[2], 0.42] },
                        );
                        draw_text(hud, lix + 16.0 * scale, ry + 18.0 * scale, (1.32 * scale).round().max(1.1), tname, if sel { GOLD } else { CREAM });
                        if hover && inp_bg.mouse_clicked {
                            state.codex_entry = idx;
                        }
                    }

                    let rx = lx0 + lw + 18.0 * scale;
                    let rw = (w - rx - 22.0 * scale).max(340.0 * scale);
                    draw_cozy_panel(hud, rx, py0, rw, ph, scale, CYAN);
                    let rix = rx + 26.0 * scale;
                    let riw = rw - 52.0 * scale;
                    draw_text(hud, rix, py0 + 24.0 * scale, (2.1 * scale).round().max(1.6), topics[sel_idx], GOLD);
                    draw_divider(hud, rix, py0 + 58.0 * scale, riw, scale);

                    let rows: Vec<(&str, &str, &str, [f32; 4])> = match sel_idx {
                        0 => vec![
                            ("WASD / Space", "Move, Jump & Glide", "Hold Space in mid-air to deploy Glider or forged Wings", CYAN),
                            ("LMB / RMB", "Attack & Class Special", "Weapon combo, mining with Pickaxe, or unique Class RMB", GOLD),
                            ("Q / E / R", "Skills & Health Potion", "Cast signature abilities and drink potions in battle", EMERALD),
                            ("Shift / F", "Dash & Interact", "I-frame dodge roll; pick up gear, open chests, sleep at Base", CRIMSON),
                            ("I / K / M", "Bag, Talents & Map", "3-column Inventory, Celestial Talent Constellation & World Map", VIOLET),
                        ],
                        1 => vec![
                            ("Build Base", "Crafting Tab in [I]", "6 Wood + 6 Stone erects a 3D Hearth Sanctuary & Forge", GOLD),
                            ("Safe Zone", "22m Sanctuary Aura", "Repels hostile mobs, boosts regen & unlocks advanced forging", EMERALD),
                            ("H", "Hearthstone Recall", "Teleport straight back to your Base Hearth (10s cooldown)", CYAN),
                            ("F at Night", "Sleep Until Dawn", "Skip night danger and gain 5 min Rested buff (+15% XP)", GOLD),
                            ("Nightfall", "High-Risk 2x Rewards", "Outside Base, night mobs surge for 2x XP & 52% Rare/Epic drops", CRIMSON),
                        ],
                        2 => vec![
                            ("Glider T0", "Starter Downhill Glide", "Smooth gliding from peaks; slay bosses to forge true Wings", CYAN),
                            ("Wings T1-T4", "True Flight & Swoop", "Boss drops + Forge unlock upward flight & Elytra dive-swoop", GOLD),
                            ("F Obelisks", "Thermal Wind Updrafts", "Activate ancient Wind Obelisks to launch high across biomes", EMERALD),
                            ("N", "World Events", "Meteors, Goblin Raids, Caravans, Sky Rifts & Blood Moons", VIOLET),
                        ],
                        _ => vec![
                            ("Host Co-op", "World Select Screen", "Opens direct TCP server on port :7777 for friends", GOLD),
                            ("Join Co-op", "Main Menu -> IP:Port", "Works on LAN, Radmin VPN, Tailscale or ZeroTier", CYAN),
                            ("Shared Hero", "Portable Progression", "Your hero, gear, level & skill tree travel across all worlds", EMERALD),
                            ("Gamepad", "XInput Plug & Play", "Xbox / Steam Controller supported seamlessly in combat & menus", VIOLET),
                        ],
                    };
                    let rh = (62.0 * scale).round();
                    for (ri, (k, title, desc, col)) in rows.iter().enumerate() {
                        let ry = py0 + 74.0 * scale + ri as f32 * (rh + 10.0 * scale);
                        hud.rounded_btn_px(rix, ry, riw, rh, 9.0 * scale, PANEL_INNER, [col[0], col[1], col[2], 0.40]);
                        let kw = draw_keycap(hud, rix + 12.0 * scale, ry + 14.0 * scale, rh - 28.0 * scale, k, *col, scale);
                        draw_text(hud, rix + 24.0 * scale + kw, ry + 11.0 * scale, (1.32 * scale).round().max(1.1), title, CREAM);
                        draw_text(hud, rix + 24.0 * scale + kw, ry + 34.0 * scale, (1.04 * scale).max(0.94), desc, MUTED);
                    }
                }
            }

            // Barra Inferior Padrão Steam
            let btn_h = (40.0 * scale).round();
            let by_bar = bar_y + (bar_h - btn_h) * 0.5;
            if draw_button(hud, inp_bg, 24.0 * scale, by_bar, (220.0 * scale).round(), btn_h, "< Back to Menu [Esc]", (1.35 * scale).round().max(1.1), false) {
                *action = UiAction::BackToMainMenu;
            }
            if is_3d_tab {
                draw_text_centered(hud, w * 0.5, by_bar + 12.0 * scale, (1.12 * scale).max(0.98), "Drag 3D model in center to inspect 360", GOLD_SOFT);
            }
}
