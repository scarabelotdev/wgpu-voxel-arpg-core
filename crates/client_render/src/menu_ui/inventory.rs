use super::theme::*;
use super::{MenuState, UiAction, UiInput};
use crate::combat::HeroCombatStats;
use crate::font::{draw_text, draw_text_centered};
use crate::hud::{item_icon_and_tint, HudBuilder};
use crate::ui_assets::IconId;
use world_sim::profile::{skill_tree_for, GearItem, GearSlot, HeroSubclass, ItemKind, ItemStack};

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_inventory_screen(
    hud: &mut HudBuilder,
    inp: &UiInput,
    state: &mut MenuState,
    w: f32,
    h: f32,
    scale: f32,
    action: &mut UiAction,
) {
            // === INVENTÁRIO 3 COLUNAS AAA: Esquerda = Equipamento & Stats | Centro = Herói 3D VIVO girando 360° | Direita = Gear Bag / Mochila / Crafting ===
            let hs = inp.hero_stats;
            let cls = inp.active_hero_class;
            let ac_rgb = cls.accent_rgb();
            let accent = [ac_rgb[0], ac_rgb[1], ac_rgb[2], 1.0];

            let ph = (h - 44.0 * scale).clamp(500.0 * scale, 668.0 * scale);
            let py0 = ((h - ph) * 0.5).floor();
            let lx0 = (20.0 * scale).round();
            let lw = (356.0 * scale).min(w * 0.30).round();
            let rw = (432.0 * scale).min(w * 0.36).round();
            let rx0 = (w - rw - 20.0 * scale).floor();

            // Palco 3D central 100% ABERTO: clicar e arrastar gira o herói 360°!
            let stage_x0 = lx0 + lw + 6.0;
            let stage_w = (rx0 - stage_x0 - 6.0).max(40.0);
            if inp.mouse_down {
                if !state.preview_dragging && hit_rect(inp, stage_x0, 0.0, stage_w, h) {
                    state.preview_dragging = true;
                }
                if state.preview_dragging {
                    state.preview_yaw_offset -= inp.mouse_dx * 0.011;
                    state.preview_idle_timer = 0.0;
                }
            } else {
                state.preview_dragging = false;
            }

            // === COLUNA ESQUERDA: HERÓI, ATRIBUTOS E 6 SLOTS VERTICAIS COMPLETOS ===
            draw_cozy_panel(hud, lx0, py0, lw, ph, scale, accent);
            let lix = lx0 + 16.0 * scale;
            let liw = lw - 32.0 * scale;
            let lhdr_h = (62.0 * scale).round();
            hud.rounded_btn_px(lx0 + 8.0, py0 + 8.0, lw - 16.0, lhdr_h - 6.0, 10.0 * scale, HEADER_BAND, [1.0, 1.0, 1.0, 0.07]);
            let emb = (36.0 * scale).round();
            draw_class_emblem(hud, lix, py0 + (lhdr_h - emb) * 0.5 + 2.0, emb, cls);
            let sub_lbl = if hs.subclass != HeroSubclass::None {
                format!("{} / {}", cls.name(), hs.subclass.name())
            } else {
                cls.name().to_string()
            };
            draw_text(hud, lix + emb + 10.0 * scale, py0 + 11.0 * scale, (1.68 * scale).round().max(1.35), &format!("LV.{} HERO", hs.level), GOLD);
            draw_text(hud, lix + emb + 10.0 * scale, py0 + 31.0 * scale, (1.02 * scale).max(0.92), &truncate_upper(&sub_lbl, 20), CYAN);
            draw_text(hud, lix + emb + 10.0 * scale, py0 + 46.0 * scale, (0.98 * scale).max(0.90), &format!("{} GOLD  |  {}", hs.gold, HeroCombatStats::wings_name(hs.wings_tier)), GOLD_SOFT);

            let pwr_w = (72.0 * scale).round();
            hud.rounded_btn_px(lx0 + lw - pwr_w - 14.0 * scale, py0 + 15.0 * scale, pwr_w, (26.0 * scale).round(), 6.0 * scale, BTN_PRIMARY, GOLD);
            draw_text_centered(hud, lx0 + lw - pwr_w * 0.5 - 14.0 * scale, py0 + 22.0 * scale, (1.06 * scale).max(0.95), &format!("PWR {}", hs.equipped.total_power()), GOLD);
            draw_divider(hud, lix, py0 + lhdr_h + 6.0 * scale, liw, scale);

            // 4 Mini-Cards de Stats de Combate
            let st_y = py0 + lhdr_h + 14.0 * scale;
            let st_h = (42.0 * scale).round();
            let sgap = (6.0 * scale).round();
            let sw = ((liw - sgap * 3.0) / 4.0).floor();
            let stats_row = [
                ("ATK", format!("{:.0}", hs.weapon_power()), CRIMSON),
                ("HP", format!("{:.0}", hs.max_hp), EMERALD),
                ("DEF", format!("{:.0}%", hs.damage_reduction() * 100.0), CYAN),
                ("CRIT", format!("{:.0}%", hs.crit_chance() * 100.0), GOLD),
            ];
            for (si, (lbl, val, col)) in stats_row.iter().enumerate() {
                let sx = lix + si as f32 * (sw + sgap);
                hud.rounded_btn_px(sx, st_y, sw, st_h, 7.0 * scale, PANEL_INNER, [col[0], col[1], col[2], 0.38]);
                draw_text_centered(hud, sx + sw * 0.5, st_y + 6.5 * scale, (1.3 * scale).round().max(1.05), val, *col);
                draw_text_centered(hud, sx + sw * 0.5, st_y + 25.5 * scale, (0.92 * scale).max(0.88), lbl, MUTED);
            }

            let eq_hdr_y = st_y + st_h + 10.0 * scale;
            draw_text(hud, lix, eq_hdr_y, (1.06 * scale).max(0.95), "EQUIPPED GEAR", GOLD_SOFT);

            let skill_btn_h = (36.0 * scale).round();
            let skill_btn_y = py0 + ph - skill_btn_h - 14.0 * scale;
            let list_y0 = eq_hdr_y + 16.0 * scale;
            let list_avail = (skill_btn_y - list_y0 - 10.0 * scale).max(240.0 * scale);
            let rgap = (5.0 * scale).round();
            let row_h = ((list_avail - rgap * 5.0) / 6.0).floor().clamp(36.0 * scale, 56.0 * scale);

            let mut hovered_gear_tip: Option<(f32, f32, GearItem, Option<GearItem>)> = None;
            for (i, &slot) in GearSlot::ALL.iter().enumerate() {
                let sy = list_y0 + i as f32 * (row_h + rgap);
                let item_opt = hs.equipped.get_slot(slot);
                let hover = hit_rect(inp, lix, sy, liw, row_h);
                let rar_col = item_opt.map(|g| g.rarity.color_rgba()).unwrap_or([0.45, 0.48, 0.58, 0.36]);
                let fill = if hover { BTN_HOVER } else if item_opt.is_some() { [0.095, 0.105, 0.155, 0.88] } else { [0.06, 0.07, 0.10, 0.65] };
                let border = if hover { GOLD } else if item_opt.is_some() { [rar_col[0], rar_col[1], rar_col[2], 0.55] } else { [0.52, 0.55, 0.64, 0.22] };
                hud.rounded_btn_px(lix, sy, liw, row_h, 8.0 * scale, fill, border);
                hud.rect_px(lix + 3.0, sy + 6.0 * scale, (3.5 * scale).round(), row_h - 12.0 * scale, rar_col);

                let bsz = (row_h - 12.0 * scale).clamp(24.0 * scale, 34.0 * scale).round();
                let bx = lix + 10.0 * scale;
                let by = sy + (row_h - bsz) * 0.5;
                hud.rounded_btn_px(bx, by, bsz, bsz, 6.0 * scale, [0.05, 0.06, 0.09, 0.90], [rar_col[0], rar_col[1], rar_col[2], 0.42]);
                let isz = (bsz * 0.72).round();
                let ic = gear_slot_icon(slot, cls);
                let tint = if item_opt.is_some() { rar_col } else { [0.46, 0.50, 0.58, 0.48] };
                hud.icon_px(bx + (bsz - isz) * 0.5, by + (bsz - isz) * 0.5, isz, isz, ic, tint);

                let tx = bx + bsz + 9.0 * scale;
                draw_text(hud, tx, sy + 6.0 * scale, (0.94 * scale).max(0.88), gear_slot_full_name(slot), GOLD_SOFT);
                if let Some(g) = item_opt {
                    let rtag = g.rarity.name();
                    let rtx = lix + liw - (rtag.len() as f32) * 6.2 * scale - 8.0 * scale;
                    draw_text(hud, rtx, sy + 6.0 * scale, (0.90 * scale).max(0.86), rtag, rar_col);
                    draw_text(hud, tx, sy + row_h * 0.48, (1.12 * scale).max(0.96), &truncate_upper(&g.name, 22), CREAM);
                    if hover {
                        hovered_gear_tip = Some((lix + liw + 10.0, sy, g.clone(), None));
                    }
                } else {
                    draw_text(hud, tx, sy + row_h * 0.48, (1.0 * scale).max(0.92), "EMPTY SLOT", MUTED);
                }
            }

            let sk_lbl = if hs.talent_points > 0 {
                format!("TALENTS [K]  ({} PTS!)", hs.talent_points)
            } else {
                "TALENT CONSTELLATION [K]".to_string()
            };
            if draw_button(hud, inp, lix, skill_btn_y, liw, skill_btn_h, &sk_lbl, (1.28 * scale).round().max(1.0), hs.talent_points > 0) {
                *action = UiAction::OpenSkillTree;
            }

            // Dica discreta flutuando bem embaixo do palco central (sem cobrir o boneco!)
            draw_text_centered(
                hud,
                stage_x0 + stage_w * 0.5,
                py0 + ph - 14.0 * scale,
                (1.0 * scale).max(0.92),
                "DRAG HERO TO ROTATE 360",
                [0.92, 0.90, 0.84, 0.72],
            );

            // === COLUNA DIREITA: 2 ABAS LIMPAS — [Backpack Unificada (Gear + Itens)] | [Crafting Categorizado] ===
            if state.inventory_tab > 1 {
                state.inventory_tab = 0;
            }
            draw_cozy_panel(hud, rx0, py0, rw, ph, scale, GOLD);
            let hdr_h = (54.0 * scale).round();
            hud.rounded_btn_px(rx0 + 8.0, py0 + 8.0, rw - 16.0, hdr_h - 6.0, 10.0 * scale, HEADER_BAND, [1.0, 0.90, 0.65, 0.10]);
            let tabs = [
                format!("Backpack ({} Gear)", hs.gear_bag.len()),
                "Crafting".to_string(),
            ];
            let tab_gap = 8.0 * scale;
            let tab_w = ((rw - 36.0 * scale - tab_gap) * 0.5).floor();
            let tab_h = (32.0 * scale).round();
            let tab_y = py0 + 13.0 * scale;
            for (ti, tlbl) in tabs.iter().enumerate() {
                let tx = rx0 + 18.0 * scale + ti as f32 * (tab_w + tab_gap);
                if draw_button(hud, inp, tx, tab_y, tab_w, tab_h, tlbl, (1.26 * scale).round().max(1.04), state.inventory_tab == ti as u8) {
                    state.inventory_tab = ti as u8;
                }
            }
            draw_divider(hud, rx0 + 18.0 * scale, py0 + hdr_h + 4.0, rw - 36.0 * scale, scale);

            let ix = rx0 + 18.0 * scale;
            let iw = rw - 36.0 * scale;
            let body_y = py0 + hdr_h + 14.0 * scale;
            let close_h = (36.0 * scale).round();
            let close_y = py0 + ph - close_h - 14.0 * scale;

            match state.inventory_tab {
                0 => {
                    // === ABA 0: BACKPACK UNIFICADA 4x9 (Hotbar [1-9] + Mochila contendo Materiais, Blocos E Gear ARPG juntos!) ===
                    let tip_hdr = if state.picked_inv_slot.is_some() {
                        "Click another slot to swap or merge stacks!"
                    } else {
                        "LMB: Move or Equip Gear   |   RMB: Use or Salvage Gear"
                    };
                    draw_text(hud, ix, body_y, (1.02 * scale).max(0.92), tip_hdr, if state.picked_inv_slot.is_some() { CYAN } else { GOLD_SOFT });
                    let gap = (5.0 * scale).round();
                    let cell = ((iw - gap * 8.0) / 9.0).floor().clamp(30.0, 44.0);
                    let grid_y0 = body_y + 20.0 * scale;

                    // Mapeia cada GearItem da gear_bag para os slots livres das linhas 1..3 (slots 9..36) da Backpack unificada!
                    let mut gear_in_slot: [Option<usize>; 36] = [None; 36];
                    let mut next_gear_idx = 0usize;
                    for sidx in 9..36usize {
                        if hs.inventory.get(sidx).is_none() && next_gear_idx < hs.gear_bag.len() {
                            gear_in_slot[sidx] = Some(next_gear_idx);
                            next_gear_idx += 1;
                        }
                    }

                    let mut hovered_tooltip: Option<(f32, f32, ItemStack, bool)> = None;
                    for row in 0..4usize {
                        let extra_sep = if row >= 1 { 12.0 * scale } else { 0.0 };
                        for col in 0..9usize {
                            let slot_idx = row * 9 + col;
                            let sx = ix + col as f32 * (cell + gap);
                            let sy = grid_y0 + row as f32 * (cell + gap) + extra_sep;
                            let is_hotbar = row == 0;
                            let is_picked = state.picked_inv_slot == Some(slot_idx);
                            let hover = hit_rect(inp, sx, sy, cell, cell);

                            if let Some(gi) = gear_in_slot[slot_idx] {
                                // Slot de Equipamento ARPG direto na Backpack unificada!
                                let item = &hs.gear_bag[gi];
                                let rcol = item.rarity.color_rgba();
                                let eq_curr = hs.equipped.get_slot(item.slot);
                                let delta_score = item.total_score() as i32 - eq_curr.map(|e| e.total_score() as i32).unwrap_or(0);
                                let bg = if hover { BTN_HOVER } else { [rcol[0] * 0.16 + 0.08, rcol[1] * 0.14 + 0.06, rcol[2] * 0.14 + 0.05, 0.92] };
                                let border = if hover { GOLD } else { rcol };
                                hud.rounded_btn_px(sx, sy, cell, cell, 6.0 * scale, bg, border);
                                let inset = (6.0 * scale).round();
                                hud.icon_px(sx + inset, sy + inset, cell - inset * 2.0, cell - inset * 2.0, gear_slot_icon(item.slot, cls), rcol);
                                // Badge discreto de upgrade (+) no canto superior direito!
                                if delta_score > 0 || eq_curr.is_none() {
                                    draw_text(hud, sx + cell - 9.0 * scale, sy + 2.0 * scale, (1.0 * scale).max(0.92), "+", EMERALD);
                                }
                                let ptxt = format!("{}", item.total_score());
                                let ppx = (0.86 * scale).max(0.82);
                                let pw_t = crate::font::measure_text_px(&ptxt, ppx);
                                draw_text(hud, sx + cell - pw_t - 2.0, sy + cell - 9.5 * scale, ppx, &ptxt, CREAM);
                                if hover {
                                    hovered_gear_tip = Some((sx - 280.0 * scale, sy, item.clone(), eq_curr.cloned()));
                                    if inp.mouse_clicked {
                                        *action = UiAction::EquipGear(gi);
                                    } else if inp.mouse_right_clicked {
                                        *action = UiAction::SalvageGear(gi);
                                    }
                                }
                            } else {
                                // Slot normal de Hotbar / Bloco / Material / Poção
                                let bg = if is_picked { [0.16, 0.30, 0.34, 0.94] } else if hover { BTN_HOVER } else if is_hotbar { [0.16, 0.125, 0.095, 0.90] } else { [0.105, 0.085, 0.068, 0.86] };
                                let border = if is_picked { CYAN } else if hover { GOLD } else if is_hotbar { [0.94, 0.78, 0.42, 0.68] } else { [BRONZE[0], BRONZE[1], BRONZE[2], 0.36] };
                                hud.rounded_btn_px(sx, sy, cell, cell, 6.0 * scale, bg, border);
                                if is_hotbar {
                                    draw_text(hud, sx + 3.0 * scale, sy + 2.0 * scale, (0.90 * scale).max(0.86), &format!("{}", col + 1), GOLD_SOFT);
                                }
                                if let Some(stack) = hs.inventory.get(slot_idx) {
                                    let (ic, tint) = item_icon_and_tint(stack.kind, cls);
                                    let inset = (6.0 * scale).round();
                                    hud.icon_px(sx + inset, sy + inset, cell - inset * 2.0, cell - inset * 2.0, ic, tint);
                                    if stack.count > 1 || stack.kind.is_stackable() {
                                        let q = format!("{}", stack.count);
                                        let qpx = (0.96 * scale).max(0.88);
                                        let qw = crate::font::measure_text_px(&q, qpx);
                                        draw_text(hud, sx + cell - qw - 2.0, sy + cell - 9.5 * scale, qpx, &q, CREAM);
                                    }
                                    if hover {
                                        hovered_tooltip = Some((sx + cell * 0.5, sy, stack, is_hotbar));
                                    }
                                }
                                if hover && inp.mouse_clicked {
                                    *action = UiAction::ClickInventorySlot(slot_idx);
                                } else if hover && inp.mouse_right_clicked {
                                    *action = UiAction::RightClickInventorySlot(slot_idx);
                                }
                            }
                        }
                    }

                    // Materiais Coletados + Card de Estações & NPCs da Base!
                    let mat_y = grid_y0 + 4.0 * (cell + gap) + 22.0 * scale;
                    hud.rounded_btn_px(ix, mat_y, iw, (64.0 * scale).round(), 8.0 * scale, PANEL_INNER, [BRONZE[0], BRONZE[1], BRONZE[2], 0.52]);
                    draw_text(hud, ix + 10.0 * scale, mat_y + 7.0 * scale, (1.02 * scale).max(0.92), "Gathered Materials", GOLD_SOFT);
                    draw_text(hud, ix + 10.0 * scale, mat_y + 25.0 * scale, (0.98 * scale).max(0.90), &format!("Wood {}  |  Stone {}  |  Copper {}  |  Iron {}", hs.wood, hs.stone, hs.copper, hs.iron), CREAM);
                    draw_text(hud, ix + 10.0 * scale, mat_y + 43.0 * scale, (0.98 * scale).max(0.90), &format!("Aether {}  |  Runic {}  |  Essence {}", hs.aether, hs.runic_gold, hs.essences), CYAN);

                    let npc_y = mat_y + (64.0 * scale).round() + 10.0 * scale;
                    let npc_h = (close_y - npc_y - 10.0 * scale).clamp(58.0 * scale, 96.0 * scale);
                    hud.rounded_btn_px(ix, npc_y, iw, npc_h, 8.0 * scale, HEADER_BAND, GOLD_SOFT);
                    draw_text(hud, ix + 10.0 * scale, npc_y + 8.0 * scale, (1.04 * scale).max(0.92), "Base Sanctuary & Resident NPCs", GOLD);
                    let st_w = ((iw - 28.0 * scale) / 3.0).floor();
                    let st_y = npc_y + 27.0 * scale;
                    let st_h = (npc_h - 35.0 * scale).max(26.0 * scale);
                    for (si, (sn, npc_n, has_it, col)) in [
                        ("Hearth", "Aldric", hs.has_hearth(), EMERALD),
                        ("Forge", "Borin", hs.has_forge(), GOLD),
                        ("Arcane", "Lyra", hs.has_arcane_table(), VIOLET),
                    ].iter().enumerate() {
                        let bx = ix + 8.0 * scale + si as f32 * (st_w + 6.0 * scale);
                        hud.rounded_btn_px(
                            bx,
                            st_y,
                            st_w,
                            st_h,
                            6.0 * scale,
                            if *has_it { [col[0] * 0.22 + 0.08, col[1] * 0.22 + 0.06, col[2] * 0.22 + 0.05, 0.92] } else { [0.08, 0.065, 0.055, 0.80] },
                            if *has_it { *col } else { [BRONZE[0], BRONZE[1], BRONZE[2], 0.32] },
                        );
                        draw_text_centered(hud, bx + st_w * 0.5, st_y + 4.0 * scale, (0.98 * scale).max(0.88), sn, if *has_it { *col } else { MUTED });
                        if st_h > 32.0 * scale {
                            draw_text_centered(hud, bx + st_w * 0.5, st_y + 19.0 * scale, (0.88 * scale).max(0.84), if *has_it { npc_n } else { "Not built" }, if *has_it { CREAM } else { MUTED });
                        }
                    }

                    if let Some((anchor_x, anchor_y, stack, in_hotbar)) = hovered_tooltip {
                        let (ic, tint) = item_icon_and_tint(stack.kind, cls);
                        let tw = (255.0 * scale).round();
                        let th = (68.0 * scale).round();
                        let tx = (anchor_x - tw * 0.5).clamp(rx0 + 10.0, rx0 + rw - tw - 10.0);
                        let ty = if anchor_y - th - 8.0 > py0 + 8.0 { anchor_y - th - 8.0 } else { anchor_y + cell + 8.0 };
                        hud.glass_panel_px(tx, ty, tw, th, 8.0 * scale, [0.08, 0.062, 0.050, 0.96], GOLD);
                        let isz = (22.0 * scale).round();
                        hud.icon_px(tx + 10.0 * scale, ty + 12.0 * scale, isz, isz, ic, tint);
                        draw_text(hud, tx + 18.0 * scale + isz, ty + 12.0 * scale, (1.20 * scale).round().max(1.0), &stack.kind.display_name(cls), GOLD);
                        let hint = if stack.kind == ItemKind::Potion { "RMB: Drink now  |  [R] in game" } else if in_hotbar { "RMB: Move to Backpack" } else { "RMB: Move to Hotbar" };
                        draw_text(hud, tx + 18.0 * scale + isz, ty + 34.0 * scale, (0.96 * scale).max(0.88), hint, MUTED);
                    }
                }
                _ => {
                    // === ABA 1: CRAFTING CATEGORIZADO POR ESTAÇÃO (Base | Weapons | Armor | Utility) ===
                    let near_base = inp.player_pos.distance(hs.respawn_pos) <= 24.0;
                    let near_village = inp.player_pos.length() <= 55.0;
                    let at_hearth = near_base || near_village;
                    let at_forge = (near_base && hs.has_forge()) || near_village;
                    let at_arcane = (near_base && hs.has_arcane_table()) || near_village;

                    // 4 Abas de Categoria de Crafting
                    let cgap = (5.0 * scale).round();
                    let cw4 = ((iw - cgap * 3.0) / 4.0).floor();
                    let ch_cat = (28.0 * scale).round();
                    let cat_labels = ["Base", "Weapons", "Armor", "Utility"];
                    for (ci, clbl) in cat_labels.iter().enumerate() {
                        let cx = ix + ci as f32 * (cw4 + cgap);
                        if draw_button(hud, inp, cx, body_y, cw4, ch_cat, clbl, (1.06 * scale).max(0.94), state.craft_category == ci as u8) {
                            state.craft_category = ci as u8;
                        }
                    }

                    // Faixa de Estações Ativas ao redor do Herói
                    let st_y = body_y + ch_cat + 8.0 * scale;
                    let st_h = (26.0 * scale).round();
                    hud.rounded_btn_px(ix, st_y, iw, st_h, 6.0 * scale, PANEL_INNER, [BRONZE[0], BRONZE[1], BRONZE[2], 0.45]);
                    let st_txt = if near_village {
                        "Stations Active: Village Hearth, Forge & Arcane"
                    } else if near_base {
                        match (hs.has_forge(), hs.has_arcane_table()) {
                            (true, true) => "At Base: Hearth + Forge + Arcane Table!",
                            (true, false) => "At Base: Hearth + Forge (Build Arcane Table)",
                            (false, true) => "At Base: Hearth + Arcane (Build Forge)",
                            (false, false) => "At Base: Hearth Active (Build Forge & Arcane!)",
                        }
                    } else {
                        "In Field: Hand Craft only  |  Press [H] for Base"
                    };
                    draw_text_centered(hud, ix + iw * 0.5, st_y + 7.0 * scale, (0.94 * scale).max(0.88), st_txt, if at_hearth { EMERALD } else { GOLD });

                    let mut cy = st_y + st_h + 10.0 * scale;
                    let card_h = (60.0 * scale).round();
                    let fw = (92.0 * scale).round();
                    let b_px = (1.1 * scale).max(0.95);

                    // Helper local de card de receita categorizada
                    let mut draw_recipe = |hud: &mut HudBuilder, cy_ref: &mut f32, title: &str, cost: &str, station_lbl: &str, has_mat: bool, has_station: bool, ic: IconId, act: UiAction| {
                        let ok = has_mat && has_station;
                        let bg = if ok { [0.19, 0.155, 0.108, 0.94] } else { PANEL_INNER };
                        let border = if ok { GOLD } else { [BRONZE[0], BRONZE[1], BRONZE[2], 0.42] };
                        hud.rounded_btn_px(ix, *cy_ref, iw, card_h, 8.0 * scale, bg, border);
                        let isz = (26.0 * scale).round();
                        hud.icon_px(ix + 10.0 * scale, *cy_ref + (card_h - isz) * 0.5, isz, isz, ic, if ok { [1.0; 4] } else { [0.74, 0.70, 0.65, 0.85] });
                        let tx = ix + 18.0 * scale + isz;
                        draw_text(hud, tx, *cy_ref + 7.0 * scale, (1.16 * scale).round().max(0.98), title, if ok { GOLD } else { CREAM });
                        draw_text(hud, tx, *cy_ref + 25.0 * scale, (0.96 * scale).max(0.88), cost, if has_mat { EMERALD } else { CRIMSON });
                        draw_text(hud, tx, *cy_ref + 42.0 * scale, (0.88 * scale).max(0.84), station_lbl, if has_station { CYAN } else { GOLD_SOFT });
                        let btn_lbl = if !has_station { "Need Stn" } else { "Craft" };
                        if draw_button(hud, inp, ix + iw - fw - 8.0 * scale, *cy_ref + (card_h - 30.0 * scale) * 0.5, fw, (30.0 * scale).round(), btn_lbl, b_px, ok) && ok {
                            *action = act;
                        }
                        *cy_ref += card_h + 7.0 * scale;
                    };

                    match state.craft_category {
                        0 => {
                            // BASE & STATIONS (atraem NPCs vivos!)
                            draw_recipe(
                                hud, &mut cy,
                                "Base Hearth Sanctuary",
                                &format!("Wood {}/6  |  Stone {}/6  -> Calls Guide Aldric!", hs.wood, hs.stone),
                                "Station: Build Anywhere (Sets [H] Safe Zone)",
                                hs.wood >= 6 && hs.stone >= 6,
                                true,
                                IconId::CompassStar,
                                UiAction::BuildBaseHearth,
                            );
                            draw_recipe(
                                hud, &mut cy,
                                if hs.has_forge() { "Blacksmith Forge (Built)" } else { "Blacksmith Forge Station" },
                                &format!("Stone {}/10  |  Copper {}/4  -> Calls Borin!", hs.stone, hs.copper),
                                "Station: Requires Base Hearth",
                                hs.stone >= 10 && hs.copper >= 4,
                                at_hearth,
                                IconId::Pickaxe,
                                UiAction::BuildBaseForge,
                            );
                            draw_recipe(
                                hud, &mut cy,
                                if hs.has_arcane_table() { "Arcane Table (Built)" } else { "Arcane Enchanting Table" },
                                &format!("Wood {}/8  |  Ess {}/4  |  Aether {}/2 -> Lyra!", hs.wood, hs.essences, hs.aether),
                                "Station: Requires Base Hearth",
                                hs.wood >= 8 && hs.essences >= 4 && hs.aether >= 2,
                                at_hearth,
                                IconId::Relic,
                                UiAction::BuildBaseArcaneTable,
                            );
                            draw_recipe(
                                hud, &mut cy,
                                "8x Ember Torch",
                                &format!("Wood {}/1  |  Stone {}/1", hs.wood, hs.stone),
                                "Station: Hand Craft",
                                hs.can_craft_torches(),
                                true,
                                IconId::Torch,
                                UiAction::CraftTorches,
                            );
                        }
                        1 => {
                            // WEAPONS & TOOLS
                            if let Some((title, cost)) = hs.next_weapon_cost() {
                                let req_forge = hs.weapon_tier >= 1;
                                draw_recipe(
                                    hud, &mut cy, title, cost,
                                    if req_forge { "Station: Blacksmith Forge (or Village)" } else { "Station: Base Hearth (or Village)" },
                                    hs.can_forge_weapon(),
                                    if req_forge { at_forge } else { at_hearth },
                                    IconId::Sword,
                                    UiAction::ForgeWeapon,
                                );
                            } else {
                                hud.rounded_btn_px(ix, cy, iw, card_h, 8.0 * scale, HEADER_BAND, EMERALD);
                                draw_text_centered(hud, ix + iw * 0.5, cy + 22.0 * scale, (1.18 * scale).max(1.0), "Maximum Weapon Tier Forged!", EMERALD);
                                cy += card_h + 7.0 * scale;
                            }
                            if let Some((title, cost)) = hs.next_pickaxe_cost() {
                                let req_forge = hs.pickaxe_tier >= 1;
                                draw_recipe(
                                    hud, &mut cy, title, cost,
                                    if req_forge { "Station: Blacksmith Forge (or Village)" } else { "Station: Base Hearth (or Village)" },
                                    hs.can_forge_pickaxe(),
                                    if req_forge { at_forge } else { at_hearth },
                                    IconId::Pickaxe,
                                    UiAction::ForgePickaxe,
                                );
                            } else {
                                hud.rounded_btn_px(ix, cy, iw, card_h, 8.0 * scale, HEADER_BAND, EMERALD);
                                draw_text_centered(hud, ix + iw * 0.5, cy + 22.0 * scale, (1.18 * scale).max(1.0), "Maximum Pickaxe Tier Forged!", EMERALD);
                            }
                        }
                        2 => {
                            // ARMOR & WINGS
                            if let Some((title, cost)) = hs.next_armor_cost() {
                                let req_forge = hs.armor_tier >= 1;
                                draw_recipe(
                                    hud, &mut cy, title, cost,
                                    if req_forge { "Station: Blacksmith Forge (or Village)" } else { "Station: Base Hearth (or Village)" },
                                    hs.can_forge_armor(),
                                    if req_forge { at_forge } else { at_hearth },
                                    IconId::Shield,
                                    UiAction::ForgeArmor,
                                );
                            } else {
                                hud.rounded_btn_px(ix, cy, iw, card_h, 8.0 * scale, HEADER_BAND, EMERALD);
                                draw_text_centered(hud, ix + iw * 0.5, cy + 22.0 * scale, (1.18 * scale).max(1.0), "Maximum Armor Tier Forged!", EMERALD);
                                cy += card_h + 7.0 * scale;
                            }
                            if let Some((title, cost)) = hs.next_wings_cost() {
                                draw_recipe(
                                    hud, &mut cy, title, cost,
                                    "Station: Arcane Table (or Village)",
                                    hs.can_forge_wings(),
                                    at_arcane,
                                    IconId::Sparkle,
                                    UiAction::ForgeWings,
                                );
                            } else {
                                hud.rounded_btn_px(ix, cy, iw, card_h, 8.0 * scale, HEADER_BAND, EMERALD);
                                draw_text_centered(hud, ix + iw * 0.5, cy + 22.0 * scale, (1.18 * scale).max(1.0), "Max Wings: Phoenix Void Unlocked!", EMERALD);
                            }
                        }
                        _ => {
                            // CONSUMABLES & UTILITY
                            draw_recipe(
                                hud, &mut cy,
                                "Health Potion",
                                &format!("Wood {}/2 + Ess {}/1  OR  15 Gold (Have {}G)", hs.wood, hs.essences, hs.gold),
                                "Station: Hand Craft",
                                hs.can_craft_potion(),
                                true,
                                IconId::Potion,
                                UiAction::CraftPotion,
                            );
                            draw_recipe(
                                hud, &mut cy,
                                "Boss Summon Relic",
                                &format!("Stone {}/4  |  Essence {}/2", hs.stone, hs.essences),
                                "Station: Arcane Table (or Village)",
                                hs.can_craft_relic(),
                                at_arcane,
                                IconId::Relic,
                                UiAction::CraftBossRelic,
                            );
                            draw_recipe(
                                hud, &mut cy,
                                "8x Ember Torch",
                                &format!("Wood {}/1  |  Stone {}/1", hs.wood, hs.stone),
                                "Station: Hand Craft",
                                hs.can_craft_torches(),
                                true,
                                IconId::Torch,
                                UiAction::CraftTorches,
                            );
                        }
                    }

                    // Resumo rápido de materiais no rodapé do Crafting
                    let mfoot_y = close_y - (44.0 * scale).round();
                    hud.rounded_btn_px(ix, mfoot_y, iw, (36.0 * scale).round(), 7.0 * scale, PANEL_INNER, [BRONZE[0], BRONZE[1], BRONZE[2], 0.42]);
                    draw_text_centered(
                        hud,
                        ix + iw * 0.5,
                        mfoot_y + 11.0 * scale,
                        (0.92 * scale).max(0.86),
                        &format!("W:{}  S:{}  Cu:{}  Fe:{}  Ae:{}  Rg:{}  Ess:{}", hs.wood, hs.stone, hs.copper, hs.iron, hs.aether, hs.runic_gold, hs.essences),
                        CYAN,
                    );
                }
            }

            if draw_button(hud, inp, ix, close_y, iw, close_h, "CLOSE [I / ESC]", (1.45 * scale).round().max(1.15), true) {
                *action = UiAction::ResumeGame;
            }

            // Tooltip flutuante rico de Equipamento ARPG (com Efeito Único de Combate!)
            if let Some((ax, ay, item, cmp_opt)) = hovered_gear_tip {
                let rcol = item.rarity.color_rgba();
                let has_eff = item.effect != world_sim::profile::ItemEffect::None;
                let tw = (306.0 * scale).round();
                let base_h = if cmp_opt.is_some() { 114.0 } else { 94.0 };
                let th = ((base_h + if has_eff { 34.0 } else { 0.0 }) * scale).round();
                let tx = ax.clamp(12.0, w - tw - 12.0);
                let ty = (ay - th - 8.0).clamp(12.0, h - th - 12.0);
                hud.glass_panel_px(tx, ty, tw, th, 10.0 * scale, [0.065, 0.055, 0.050, 0.96], rcol);
                draw_text(hud, tx + 12.0 * scale, ty + 10.0 * scale, (1.35 * scale).round().max(1.05), &item.name, rcol);
                draw_text(hud, tx + 12.0 * scale, ty + 29.0 * scale, (1.02 * scale).max(0.92), &format!("{} {}  |  PWR {}", item.rarity.name(), gear_slot_full_name(item.slot), item.total_score()), MUTED);
                draw_text(hud, tx + 12.0 * scale, ty + 48.0 * scale, (1.1 * scale).max(0.96), &item.stat_summary(), CREAM);
                let mut ny = ty + 68.0 * scale;
                if has_eff {
                    draw_text(hud, tx + 12.0 * scale, ny, (1.02 * scale).max(0.92), &format!("[{}] {}", item.effect.name(), item.effect.desc()), item.effect.color_rgba());
                    ny += 30.0 * scale;
                }
                if let Some(eq) = cmp_opt {
                    draw_text(hud, tx + 12.0 * scale, ny, (0.98 * scale).max(0.90), &format!("EQUIPPED: {} (PWR {})", eq.name, eq.total_score()), GOLD_SOFT);
                    draw_text(hud, tx + 12.0 * scale, ny + 19.0 * scale, (0.96 * scale).max(0.90), "LMB: EQUIP LIVE 3D  |  RMB: SALVAGE", EMERALD);
                } else {
                    draw_text(hud, tx + 12.0 * scale, ny, (0.98 * scale).max(0.90), "CURRENTLY EQUIPPED ON HERO", GOLD);
                }
            }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_skill_tree_screen(
    hud: &mut HudBuilder,
    inp: &UiInput,
    w: f32,
    h: f32,
    scale: f32,
    action: &mut UiAction,
) {
            // === TELA CHEIA [K]: CONSTELAÇÃO DE TALENTOS (Estilo Path of Exile / Skyrim!) ===
            hud.rect_px(0.0, 0.0, w, h, [0.025, 0.032, 0.062, 0.92]);
            let hs = inp.hero_stats;
            let cls = inp.active_hero_class;
            let ac_rgb = cls.accent_rgb();
            let cls_col = [ac_rgb[0], ac_rgb[1], ac_rgb[2], 1.0];
            let tree = skill_tree_for(cls);

            // Campo de estrelas sutis cintilando no fundo celestial!
            for s in 0..72u32 {
                let fx = ((s.wrapping_mul(2654435761) >> 16) as f32 / 65535.0) * w;
                let fy = ((s.wrapping_mul(2246822519) >> 16) as f32 / 65535.0) * h;
                let tw = 0.25 + 0.55 * ((inp.time_sec * 1.4 + s as f32 * 0.73).sin() * 0.5 + 0.5);
                let sz = if s % 7 == 0 { 3.0 } else { 2.0 };
                hud.rect_px(fx, fy, sz, sz, [0.86, 0.92, 1.0, tw * 0.45]);
            }

            let pad = (22.0 * scale).round();
            let top_h = (60.0 * scale).round();
            draw_cozy_panel_bg(hud, pad, pad, w - pad * 2.0, top_h, scale, GOLD, PANEL_GLASS);
            let emb = (38.0 * scale).round();
            draw_class_emblem(hud, pad + 14.0 * scale, pad + (top_h - emb) * 0.5, emb, cls);
            draw_text(hud, pad + emb + 24.0 * scale, pad + 11.0 * scale, (2.1 * scale).round().max(1.6), &format!("{} CONSTELLATION", cls.name()), GOLD);
            let sub_txt = if hs.subclass == HeroSubclass::None {
                "CHOOSE YOUR DESTINY ACROSS THE STARS  (REACH TIER 3 FOR SUBCLASS)".to_string()
            } else {
                format!("ASCENDED SUBCLASS: {}  -  {}", hs.subclass.name(), hs.subclass.desc())
            };
            draw_text(hud, pad + emb + 24.0 * scale, pad + 37.0 * scale, (1.06 * scale).max(0.94), &sub_txt, CYAN);

            // Pílula de Pontos + Respec + Trocar para Inventário [I] + Fechar [K]
            let btn_h = (34.0 * scale).round();
            let btn_y = pad + (top_h - btn_h) * 0.5;
            let close_w = (108.0 * scale).round();
            let inv_w = (128.0 * scale).round();
            let respec_w = (96.0 * scale).round();
            let pts_w = (132.0 * scale).round();
            let mut rx_b = w - pad - 12.0 * scale;

            rx_b -= close_w;
            if draw_button(hud, inp, rx_b, btn_y, close_w, btn_h, "CLOSE [K]", (1.22 * scale).round().max(1.0), true) {
                *action = UiAction::ResumeGame;
            }
            rx_b -= inv_w + 8.0 * scale;
            if draw_button(hud, inp, rx_b, btn_y, inv_w, btn_h, "INVENTORY [I]", (1.16 * scale).round().max(0.95), false) {
                *action = UiAction::OpenInventory;
            }
            let spent: u32 = hs.skill_nodes.iter().map(|&r| r as u32).sum::<u32>()
                + hs.talent_ranks.iter().map(|&r| r as u32).sum::<u32>();
            rx_b -= respec_w + 8.0 * scale;
            if draw_button(hud, inp, rx_b, btn_y, respec_w, btn_h, "RESPEC", (1.16 * scale).round().max(0.95), spent > 0) && spent > 0 {
                *action = UiAction::RespecSkillTree;
            }
            rx_b -= pts_w + 10.0 * scale;
            hud.rounded_btn_px(rx_b, btn_y, pts_w, btn_h, 8.0 * scale, if hs.talent_points > 0 { BTN_PRIMARY } else { PANEL_INNER }, if hs.talent_points > 0 { GOLD } else { GOLD_SOFT });
            draw_text_centered(hud, rx_b + pts_w * 0.5, btn_y + 10.0 * scale, (1.22 * scale).round().max(1.0), &format!("POINTS: {}", hs.talent_points), if hs.talent_points > 0 { GOLD } else { MUTED });

            // Canvas Celestial Principal da Constelação (grande, respirável, com linhas diagonais reais!)
            let det_h = (92.0 * scale).round();
            let det_y = h - det_h - pad;
            let can_y = pad + top_h + 12.0 * scale;
            let can_h = (det_y - can_y - 12.0 * scale).max(280.0 * scale);
            let can_w = w - pad * 2.0;
            draw_cozy_panel_bg(hud, pad, can_y, can_w, can_h, scale, [cls_col[0], cls_col[1], cls_col[2], 0.45], [0.032, 0.040, 0.074, 0.80]);

            // Anéis astrais sutis ao centro da constelação
            let mid_x = pad + can_w * 0.5;
            let mid_y = can_y + can_h * 0.5;
            let ring1 = can_h * 0.78;
            hud.rounded_btn_px(mid_x - ring1 * 0.5, mid_y - ring1 * 0.5, ring1, ring1, ring1 * 0.5, [0.0, 0.0, 0.0, 0.0], [cls_col[0], cls_col[1], cls_col[2], 0.12]);

            let spread_x = (can_w * 0.27).min(300.0 * scale);
            let row_margin = (54.0 * scale).round();
            let row_step = ((can_h - row_margin * 2.0) / 4.0).max(52.0 * scale);
            let node_pos = |id: usize| -> (f32, f32) {
                let d = &tree[id];
                // Row 0 = base (embaixo) ou topo? Vamos manter Row 0 (Origin) no TOPO e Ultimate na BASE ou inverso — manter Row 0 no topo para leitura natural de árvore!
                let nx = mid_x + (d.col as f32) * spread_x;
                let ny = can_y + row_margin + (d.row as f32) * row_step;
                (nx, ny)
            };

            // Títulos luminosos das duas Asas de Subclasse nas laterais!
            let opts = HeroSubclass::options_for(cls);
            draw_text_centered(hud, mid_x - spread_x, can_y + 20.0 * scale, (1.35 * scale).round().max(1.1), opts[0].name(), GOLD);
            draw_text_centered(hud, mid_x + spread_x, can_y + 20.0 * scale, (1.35 * scale).round().max(1.1), opts[1].name(), CYAN);

            // 1) Trilhas Estelares Diagonais conectando cada Estrela Pai -> Filha!
            for def in tree.iter() {
                let (x2, y2) = node_pos(def.id);
                for p_opt in [def.parent, def.parent2] {
                    let Some(pid) = p_opt else { continue; };
                    let (x1, y1) = node_pos(pid);
                    let lit = hs.skill_nodes[pid] > 0 && hs.skill_nodes[def.id] > 0;
                    let avail = hs.skill_nodes[pid] > 0;
                    let lcol = if lit {
                        GOLD
                    } else if avail {
                        [cls_col[0], cls_col[1], cls_col[2], 0.72]
                    } else {
                        [0.42, 0.48, 0.66, 0.28]
                    };
                    let segs = 22usize;
                    let dot_sz = if lit { 4.5 * scale } else if avail { 3.2 * scale } else { 2.2 * scale };
                    for s in 1..segs {
                        let t = s as f32 / segs as f32;
                        let px = x1 + (x2 - x1) * t;
                        let py = y1 + (y2 - y1) * t;
                        hud.rect_px(px - dot_sz * 0.5, py - dot_sz * 0.5, dot_sz, dot_sz, lcol);
                    }
                }
            }

            // 2) Os 10 Nós Estelares Circulares da Constelação!
            let node_d = (66.0 * scale).clamp(50.0, 76.0).round();
            let mut hovered_node: Option<usize> = None;
            for def in tree.iter() {
                let (cx, cy) = node_pos(def.id);
                let is_major = def.row == 0 || def.row == 4;
                let d = if is_major { node_d + 10.0 * scale } else { node_d };
                let r = d * 0.5;
                let dx = inp.mouse_x - cx;
                let dy = inp.mouse_y - cy;
                let hover = dx * dx + dy * dy <= r * r;
                if hover {
                    hovered_node = Some(def.id);
                }
                let rank = hs.skill_nodes[def.id];
                let maxed = rank >= def.max_rank;
                let can_buy = hs.can_unlock_skill_node(def.id);

                // Halo astral externo para nós desbloqueados ou prontos para desbloquear!
                if maxed || can_buy || hover {
                    let halo_d = d + 12.0 * scale;
                    let hcol = if maxed {
                        [1.0, 0.82, 0.36, 0.22]
                    } else if hover {
                        [1.0, 0.96, 0.76, 0.26]
                    } else {
                        [0.34, 0.88, 1.0, 0.20]
                    };
                    hud.rounded_btn_px(cx - halo_d * 0.5, cy - halo_d * 0.5, halo_d, halo_d, halo_d * 0.5, hcol, [0.0; 4]);
                }

                let fill = if maxed {
                    [0.28, 0.20, 0.08, 0.98]
                } else if rank > 0 {
                    [0.12, 0.18, 0.28, 0.96]
                } else if can_buy {
                    if hover { BTN_HOVER } else { [0.09, 0.14, 0.24, 0.94] }
                } else {
                    [0.055, 0.062, 0.10, 0.88]
                };
                let border = if hover {
                    CREAM
                } else if maxed {
                    GOLD
                } else if rank > 0 {
                    cls_col
                } else if can_buy {
                    CYAN
                } else {
                    [0.40, 0.44, 0.58, 0.45]
                };
                hud.rounded_btn_px(cx - r, cy - r, d, d, r, fill, border);

                let code_col = if maxed { GOLD } else if rank > 0 || can_buy { CREAM } else { MUTED };
                draw_text_centered(hud, cx, cy - 12.0 * scale, (1.16 * scale).max(0.95), def.code, code_col);
                let rk_txt = if maxed { "MAX".to_string() } else { format!("{}/{}", rank, def.max_rank) };
                draw_text_centered(hud, cx, cy + 5.0 * scale, (0.98 * scale).max(0.88), &rk_txt, if maxed { GOLD } else if can_buy { CYAN } else { MUTED });

                // Etiqueta legível logo abaixo do orbe para os nós principais
                draw_text_centered(hud, cx, cy + r + 5.0 * scale, (0.92 * scale).max(0.86), &truncate_upper(def.name, 18), if maxed || rank > 0 { CREAM } else { MUTED });

                if hover && inp.mouse_clicked && can_buy {
                    *action = UiAction::UnlockSkillNode(def.id as u8);
                }
            }

            // 3) Painel Inspetor Celestial na base da tela!
            draw_cozy_panel_bg(hud, pad, det_y, can_w, det_h, scale, if hovered_node.is_some() { GOLD } else { GOLD_SOFT }, PANEL_GLASS);
            if let Some(nid) = hovered_node {
                let def = &tree[nid];
                let rank = hs.skill_nodes[nid];
                let can_buy = hs.can_unlock_skill_node(nid);
                let status = if rank >= def.max_rank {
                    "STAR MASTERED (MAX RANK)"
                } else if can_buy {
                    "CLICK STAR TO AWAKEN (-1 SKILL POINT)"
                } else if hs.talent_points == 0 {
                    "EARN SKILL POINTS BY LEVELING UP"
                } else {
                    "AWAKEN CONNECTED PARENT STAR FIRST"
                };
                draw_text(hud, pad + 20.0 * scale, det_y + 12.0 * scale, (1.65 * scale).round().max(1.3), &format!("{}   ({}/{})", def.name, rank, def.max_rank), GOLD);
                draw_text(hud, pad + 20.0 * scale, det_y + 40.0 * scale, (1.18 * scale).max(1.0), def.desc, CREAM);
                draw_text(hud, pad + 20.0 * scale, det_y + 64.0 * scale, (1.06 * scale).max(0.95), status, if can_buy { EMERALD } else { CYAN });
            } else {
                draw_text(hud, pad + 20.0 * scale, det_y + 16.0 * scale, (1.5 * scale).round().max(1.2), &format!("{}  |  {} SKILL POINTS READY", cls.name(), hs.talent_points), GOLD);
                draw_text(hud, pad + 20.0 * scale, det_y + 46.0 * scale, (1.14 * scale).max(0.98), "HOVER ANY STAR IN THE CONSTELLATION TO INSPECT ITS POWER  -  CLICK GLOWING CYAN STARS TO UNLOCK!", MUTED);
            }
}
