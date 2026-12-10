use super::theme::*;
use super::{MenuState, UiAction, UiInput, ATLAS_HD_GRID};
use crate::font::{draw_text, draw_text_centered};
use crate::hud::HudBuilder;
use world_sim::profile::{EquippedGear, GearItem, GearSlot, HeroClass, HeroRace, WorldSaveSummary, HERO_TITLES};
use world_sim::world_gen::{Biome, HdAtlasCell, WorldSize, BIOME_COUNT};

/// Dossiê RPG Completo na coluna direita (Layout 3 Colunas: Lista | Herói 3D livre no centro com giro 360° no mouse | Dossiê à direita!)
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_hero_showcase_overlay(
    hud: &mut HudBuilder,
    inp: &UiInput,
    state: &mut MenuState,
    left_panel_right_edge: f32,
    panel_y: f32,
    panel_h: f32,
    w: f32,
    h: f32,
    scale: f32,
    hero_name: &str,
    hero_title: &str,
    hero_level: u32,
    race: HeroRace,
    cls: HeroClass,
    equipped_preview: Option<&EquippedGear>,
    is_create_mode: bool,
    preview_endgame: bool,
    preview_face_zoom: bool,
    action: &mut UiAction,
) {
    let right_target = if is_create_mode { 352.0 * scale } else { 378.0 * scale };
    let avail_right = (w - left_panel_right_edge - 260.0 * scale).max(268.0 * scale);
    let rw = right_target.min(avail_right).round();
    let rx = (w - rw - 24.0 * scale).floor();
    let ry = panel_y;
    let rh = panel_h;

    // 1) Palco 3D central 100% LIMPO: arrastar o mouse no vão entre os dois painéis gira o herói 360°!
    let stage_x0 = left_panel_right_edge + 6.0;
    let stage_w = (rx - stage_x0 - 6.0).max(40.0);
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

    // 2) Painel Dossiê RPG Completo à direita (espelhando altura e acabamento do painel esquerdo!)
    let ac = cls.accent_rgb();
    let accent = [ac[0], ac[1], ac[2], 1.0];
    draw_cozy_panel(hud, rx, ry, rw, rh, scale, accent);

    let ix = rx + 18.0 * scale;
    let iw = rw - 36.0 * scale;
    let hdr_h = (66.0 * scale).round();
    hud.rounded_btn_px(
        rx + 8.0,
        ry + 8.0,
        rw - 16.0,
        hdr_h - 6.0,
        10.0 * scale,
        HEADER_BAND,
        [1.0, 1.0, 1.0, 0.07],
    );
    let emb = (38.0 * scale).round();
    draw_class_emblem(hud, ix, ry + (hdr_h - emb) * 0.5 + 2.0, emb, cls);

    let display_name = if hero_name.trim().is_empty() { "UNNAMED HERO" } else { hero_name };
    let display_title = if hero_title.trim().is_empty() { HERO_TITLES[0] } else { hero_title };
    let name_x = ix + emb + 10.0 * scale;
    let max_name_chars = if equipped_preview.is_some() { 12 } else { 18 };
    draw_text(
        hud,
        name_x,
        ry + 11.0 * scale,
        (1.85 * scale).round().max(1.4),
        &truncate_upper(display_name, max_name_chars),
        GOLD,
    );
    draw_text(
        hud,
        name_x,
        ry + 31.0 * scale,
        (1.06 * scale).max(1.0),
        &format!("<< {} >>", truncate_upper(display_title, 18)),
        CYAN,
    );
    let meta_line = if equipped_preview.is_some() {
        format!("LV.{} {} {}", hero_level.max(1), race.name(), cls.name())
    } else {
        format!("{}  -  {}", race.name(), cls.name())
    };
    draw_text(
        hud,
        name_x,
        ry + 47.0 * scale,
        (1.0 * scale).max(0.95),
        &meta_line,
        CREAM,
    );

    if let Some(eq) = equipped_preview {
        let pwr_txt = format!("PWR {}", eq.total_power());
        let pw_b = (78.0 * scale).round();
        hud.rounded_btn_px(
            rx + rw - pw_b - 14.0 * scale,
            ry + 16.0 * scale,
            pw_b,
            (28.0 * scale).round(),
            7.0 * scale,
            BTN_PRIMARY,
            GOLD,
        );
        draw_text_centered(
            hud,
            rx + rw - pw_b * 0.5 - 14.0 * scale,
            ry + 23.5 * scale,
            (1.16 * scale).max(1.0),
            &pwr_txt,
            GOLD,
        );
    }

    draw_divider(hud, ix, ry + hdr_h + 6.0 * scale, iw, scale);

    if let Some(eq) = equipped_preview {
        // === SELECT HERO: Atributos de Combate + 6 Slots Verticais Completos + Inspetor no Rodapé ===
        let stat_y = ry + hdr_h + 15.0 * scale;
        let stat_h = (44.0 * scale).round();
        let sgap = (6.0 * scale).round();
        let sw = ((iw - sgap * 3.0) / 4.0).floor();
        let stat_cards = [
            ("ATK", format!("+{:.0}", eq.bonus_atk()), CRIMSON),
            ("HP", format!("+{:.0}", eq.bonus_hp()), EMERALD),
            ("DEF", format!("{:.0}%", eq.bonus_def_pct() * 100.0), CYAN),
            ("CRIT", format!("+{:.0}%", eq.bonus_crit_pct() * 100.0), GOLD),
        ];
        for (si, (lbl, val, col)) in stat_cards.iter().enumerate() {
            let sx = ix + si as f32 * (sw + sgap);
            hud.rounded_btn_px(sx, stat_y, sw, stat_h, 7.0 * scale, PANEL_INNER, [col[0], col[1], col[2], 0.36]);
            draw_text_centered(hud, sx + sw * 0.5, stat_y + 7.0 * scale, (1.38 * scale).round().max(1.1), val, *col);
            draw_text_centered(hud, sx + sw * 0.5, stat_y + 27.0 * scale, (0.96 * scale).max(0.92), lbl, MUTED);
        }

        let gear_hdr_y = stat_y + stat_h + 12.0 * scale;
        draw_text(hud, ix, gear_hdr_y, (1.16 * scale).max(1.0), "EQUIPPED GEAR", GOLD_SOFT);

        // 6 Slots Verticais com nome inteiro do slot + raridade + nome do equipamento!
        let footer_h = (84.0 * scale).round();
        let footer_y = ry + rh - footer_h - 26.0 * scale;
        let list_top = gear_hdr_y + 18.0 * scale;
        let list_avail = (footer_y - list_top - 8.0 * scale).max(240.0 * scale);
        let row_gap = (5.0 * scale).round();
        let row_h = ((list_avail - row_gap * 5.0) / 6.0).floor().clamp(36.0 * scale, 54.0 * scale);

        let mut hovered_slot: Option<(GearSlot, Option<&GearItem>)> = None;
        for (i, &slot) in GearSlot::ALL.iter().enumerate() {
            let sy = list_top + i as f32 * (row_h + row_gap);
            let item_opt = eq.get_slot(slot);
            let hover = hit_rect(inp, ix, sy, iw, row_h);
            let rar_col = item_opt
                .map(|g| g.rarity.color_rgba())
                .unwrap_or([0.45, 0.48, 0.58, 0.38]);
            let fill = if hover {
                BTN_HOVER
            } else if item_opt.is_some() {
                [0.095, 0.105, 0.155, 0.88]
            } else {
                [0.06, 0.07, 0.10, 0.62]
            };
            let border = if hover {
                GOLD
            } else if item_opt.is_some() {
                [rar_col[0], rar_col[1], rar_col[2], 0.52]
            } else {
                [0.52, 0.55, 0.64, 0.22]
            };
            hud.rounded_btn_px(ix, sy, iw, row_h, 8.0 * scale, fill, border);
            hud.rect_px(ix + 3.0, sy + 6.0 * scale, (3.5 * scale).round(), row_h - 12.0 * scale, rar_col);

            let badge_sz = (row_h - 12.0 * scale).clamp(24.0 * scale, 34.0 * scale).round();
            let bx = ix + 11.0 * scale;
            let by = sy + (row_h - badge_sz) * 0.5;
            hud.rounded_btn_px(bx, by, badge_sz, badge_sz, 6.0 * scale, [0.05, 0.06, 0.09, 0.90], [rar_col[0], rar_col[1], rar_col[2], 0.42]);
            let isz = (badge_sz * 0.72).round();
            let ic = gear_slot_icon(slot, cls);
            let tint = if item_opt.is_some() { rar_col } else { [0.46, 0.50, 0.58, 0.48] };
            hud.icon_px(bx + (badge_sz - isz) * 0.5, by + (badge_sz - isz) * 0.5, isz, isz, ic, tint);

            let tx = bx + badge_sz + 10.0 * scale;
            draw_text(hud, tx, sy + 6.0 * scale, (0.98 * scale).max(0.92), gear_slot_full_name(slot), GOLD_SOFT);

            if let Some(g) = item_opt {
                let rar_tag = g.rarity.name();
                let tag_x = ix + iw - (rar_tag.len() as f32) * 6.4 * scale - 10.0 * scale;
                draw_text(hud, tag_x, sy + 6.0 * scale, (0.94 * scale).max(0.9), rar_tag, rar_col);
                let item_title = truncate_upper(&g.name, 26);
                draw_text(hud, tx, sy + row_h * 0.48, (1.18 * scale).max(1.0), &item_title, CREAM);
            } else {
                draw_text(hud, tx, sy + row_h * 0.48, (1.06 * scale).max(0.96), "EMPTY SLOT", MUTED);
            }

            if hover {
                hovered_slot = Some((slot, item_opt));
            }
        }

        // Caixa Inspetora no rodapé (mostra atributos completos do item ao passar o mouse ou Passiva Racial/Classe!)
        hud.rounded_btn_px(ix, footer_y, iw, footer_h, 9.0 * scale, PANEL_INNER, GOLD_SOFT);
        if let Some((slot, item_opt)) = hovered_slot {
            if let Some(g) = item_opt {
                let rc = g.rarity.color_rgba();
                draw_text(hud, ix + 10.0 * scale, footer_y + 9.0 * scale, (1.14 * scale).max(1.0), &format!("[{}] {}", g.rarity.name(), truncate_upper(&g.name, 24)), rc);
                draw_text(hud, ix + 10.0 * scale, footer_y + 32.0 * scale, (1.06 * scale).max(0.96), &g.stat_summary(), CREAM);
                if g.effect != world_sim::profile::ItemEffect::None {
                    draw_text(hud, ix + 10.0 * scale, footer_y + 55.0 * scale, (0.96 * scale).max(0.90), &format!("[{}] {}", g.effect.name(), g.effect.desc()), g.effect.color_rgba());
                } else {
                    draw_text(hud, ix + 10.0 * scale, footer_y + 55.0 * scale, (0.96 * scale).max(0.92), &format!("SLOT: {}  |  GEAR SCORE {}", gear_slot_full_name(slot), g.total_score()), GOLD_SOFT);
                }
            } else {
                draw_text(hud, ix + 10.0 * scale, footer_y + 12.0 * scale, (1.14 * scale).max(1.0), &format!("EMPTY {} SLOT", gear_slot_full_name(slot)), MUTED);
                draw_text(hud, ix + 10.0 * scale, footer_y + 38.0 * scale, (1.0 * scale).max(0.94), "LOOT FROM BOSSES, CHESTS & WORLD FORGING", CREAM);
            }
        } else {
            draw_text(hud, ix + 10.0 * scale, footer_y + 9.0 * scale, (1.08 * scale).max(0.98), &format!("{} HERITAGE", race.name()), race.accent_rgba());
            draw_text(hud, ix + 10.0 * scale, footer_y + 31.0 * scale, (1.02 * scale).max(0.95), race.passive_desc(), CREAM);
            let kit_line = match cls {
                HeroClass::Warrior => "WARRIOR: AEGIS PARRY STUN & SKY BLADE",
                HeroClass::Rogue => "ARCHER: CHARGED PIERCER & WIND STEP",
                HeroClass::Mage => "MAGE: ARCANE BLINK & SHATTER COMBO",
                HeroClass::Summoner => "SUMMONER: SHADOW KNIGHTS & SURGE",
            };
            draw_text(hud, ix + 10.0 * scale, footer_y + 54.0 * scale, (0.98 * scale).max(0.92), kit_line, GOLD);
        }

        draw_text_centered(
            hud,
            rx + rw * 0.5,
            ry + rh - 18.0 * scale,
            (0.96 * scale).max(0.9),
            "Drag hero in center to rotate 360",
            MUTED,
        );
    } else {
        // === CREATE HERO: Dossiê Vivo com Controles de Câmera/Ataque + 4 Skill Cards com Keycaps + Herança Racial ===
        let mut cy = ry + hdr_h + 12.0 * scale;
        if is_create_mode {
            let tog_h = (28.0 * scale).round();
            let tgap = (5.0 * scale).round();
            let q_w = ((iw - tgap * 3.0) / 4.0).floor();
            let bpx = (0.98 * scale).max(0.92);
            if draw_button(hud, inp, ix, cy, q_w, tog_h, "Starter", bpx, !preview_endgame) {
                if preview_endgame {
                    *action = UiAction::ToggleEndgamePreview;
                }
            }
            if draw_button(hud, inp, ix + q_w + tgap, cy, q_w, tog_h, "Endgame", bpx, preview_endgame) {
                if !preview_endgame {
                    *action = UiAction::ToggleEndgamePreview;
                }
            }
            let zoom_lbl = if preview_face_zoom { "Body" } else { "Face" };
            if draw_button(hud, inp, ix + (q_w + tgap) * 2.0, cy, q_w, tog_h, zoom_lbl, bpx, preview_face_zoom) {
                *action = UiAction::ToggleFaceZoom;
            }
            if draw_button(hud, inp, ix + (q_w + tgap) * 3.0, cy, q_w, tog_h, "Attack!", bpx, false) {
                *action = UiAction::PreviewAttack;
            }
            cy += tog_h + 12.0 * scale;
        }

        draw_text(hud, ix, cy, (1.14 * scale).max(1.0), "Combat Profile", GOLD_SOFT);
        cy += 17.0 * scale;
        let (pwr, rng, spd) = cls.stats();
        draw_stat_bar(hud, ix, cy, iw, "Power", pwr, CRIMSON, scale);
        draw_stat_bar(hud, ix, cy + 20.0 * scale, iw, "Range", rng, CYAN, scale);
        draw_stat_bar(hud, ix, cy + 40.0 * scale, iw, "Speed", spd, EMERALD, scale);
        cy += 64.0 * scale;

        // 4 Cartões Visuais de Habilidades da Classe com Keycaps [LMB] [RMB] [Q] [E]!
        draw_text(hud, ix, cy, (1.14 * scale).max(1.0), &format!("{} Abilities", cls.name()), accent);
        cy += 18.0 * scale;
        let skills: [(&str, &str, &str, [f32; 4]); 4] = match cls {
            HeroClass::Warrior => [
                ("LMB", "3-Hit Greatsword", "Heavy cleaving combo + Ember arc", GOLD),
                ("RMB", "Aegis Parry Shield", "0.28s perfect parry stuns & crits", CYAN),
                ("Q", "Whirlwind Slash", "360 spin cleave around your hero", CRIMSON),
                ("E", "Sky Blade Leap", "Launch & slam shockwave impact", EMERALD),
            ],
            HeroClass::Rogue => [
                ("LMB", "Recurve Volley", "Fast agile shots with crisp crit", GOLD),
                ("RMB", "Piercing Charge", "Hold for 2.8x piercing arrow", CYAN),
                ("Q", "Arrow Barrage", "Fan of 5 arrows + airborne rain", CRIMSON),
                ("E", "Wind Step Dash", "Evade backward & boost attack speed", EMERALD),
            ],
            HeroClass::Mage => [
                ("LMB", "Arcane Bolt", "Triggers +55% Shatter on frozen", GOLD),
                ("RMB", "Arcane Blink", "Teleport & apply Frost Mark", CYAN),
                ("Q", "Fireball Burst", "Explosive AoE flame detonation", CRIMSON),
                ("E", "Frost Nova", "Freeze nearby foes in solid ice", EMERALD),
            ],
            HeroClass::Summoner => [
                ("LMB", "Void Wisps", "Homing bolts + 3 active 3D minions", GOLD),
                ("RMB", "Command Surge", "Minions charge AoE & heal +14 HP", CYAN),
                ("Q", "Dark Vortex", "Pulls enemies into void singularity", CRIMSON),
                ("E", "Spirit Pulse", "Shields & empowers party + minions", EMERALD),
            ],
        };
        let sk_h = (36.0 * scale).round();
        let sk_gap = (5.0 * scale).round();
        for (k_lbl, s_name, s_desc, k_col) in skills {
            hud.rounded_btn_px(ix, cy, iw, sk_h, 7.0 * scale, PANEL_INNER, [k_col[0], k_col[1], k_col[2], 0.36]);
            let kw = draw_keycap(hud, ix + 7.0 * scale, cy + 6.0 * scale, sk_h - 12.0 * scale, k_lbl, k_col, scale);
            let tx = ix + 15.0 * scale + kw;
            draw_text(hud, tx, cy + 5.0 * scale, (1.08 * scale).max(0.96), s_name, CREAM);
            draw_text(hud, tx, cy + 20.0 * scale, (0.92 * scale).max(0.88), s_desc, MUTED);
            cy += sk_h + sk_gap;
        }
        cy += 6.0 * scale;

        // Card Compacto de Herança Racial + Subclasses Lv.3
        let rem_h = (ry + rh - cy - 26.0 * scale).max(78.0 * scale);
        let racc = race.accent_rgba();
        hud.rounded_btn_px(ix, cy, iw, rem_h, 9.0 * scale, PANEL_INNER, [racc[0], racc[1], racc[2], 0.52]);
        hud.rect_px(ix + 3.0, cy + 8.0 * scale, (3.5 * scale).round(), rem_h - 16.0 * scale, racc);
        draw_text(hud, ix + 14.0 * scale, cy + 8.0 * scale, (1.14 * scale).max(1.0), &format!("{} Heritage", race.name()), racc);
        draw_text(hud, ix + 14.0 * scale, cy + 27.0 * scale, (0.98 * scale).max(0.92), race.passive_desc(), GOLD);
        let subs_line = match cls {
            HeroClass::Warrior => "Lv.3 Paths: Berserker (Leech)  |  Paladin (Guard)",
            HeroClass::Rogue => "Lv.3 Paths: Ranger (Crit)  |  Windstrider (5-Shot)",
            HeroClass::Mage => "Lv.3 Paths: Pyromancer  |  Cryomancer",
            HeroClass::Summoner => "Lv.3 Paths: Necro-Void  |  Spirit Healer",
        };
        if rem_h > 62.0 * scale {
            draw_text(hud, ix + 14.0 * scale, cy + 48.0 * scale, (0.94 * scale).max(0.88), subs_line, EMERALD);
        }

        draw_text_centered(
            hud,
            rx + rw * 0.5,
            ry + rh - 18.0 * scale,
            (0.94 * scale).max(0.9),
            "Drag hero in center to rotate 360",
            MUTED,
        );
    }
}

/// Painel Cartográfico Direito: Globo Circular HD 64x64 (RLE) + Hover Interativo + 3 Mini-Cards + Barra de Biomas!
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_world_atlas_overlay(
    hud: &mut HudBuilder,
    inp: &UiInput,
    state: &mut MenuState,
    left_panel_right_edge: f32,
    panel_y: f32,
    panel_h: f32,
    w: f32,
    _h: f32,
    scale: f32,
    world_name: &str,
    seed: u64,
    difficulty: u8,
    event_freq: u8,
    size: WorldSize,
    save_summary: Option<WorldSaveSummary>,
) {
    let hardmode = difficulty >= 2;
    state.ensure_atlas(seed, hardmode, size);

    let stage_x = left_panel_right_edge + 24.0 * scale;
    let stage_w = (w - stage_x - 24.0 * scale).max(280.0 * scale);
    let card_w = stage_w.min(480.0 * scale).round();
    let card_h = panel_h;
    let cx = (stage_x + (stage_w - card_w) * 0.5).floor();
    let cy = panel_y;
    let accent = match difficulty {
        0 => EMERALD,
        2 => VIOLET,
        _ => CYAN,
    };

    draw_cozy_panel_bg(hud, cx, cy, card_w, card_h, scale, accent, PANEL_GLASS);

    let ix = cx + 20.0 * scale;
    let iw = card_w - 40.0 * scale;
    let hdr_h = (56.0 * scale).round();
    hud.rounded_btn_px(
        cx + 8.0,
        cy + 8.0,
        card_w - 16.0,
        hdr_h - 6.0,
        10.0 * scale,
        HEADER_BAND,
        [1.0, 1.0, 1.0, 0.07],
    );
    let title = if world_name.trim().is_empty() { "CONTINENT ATLAS" } else { world_name };
    draw_text_centered(
        hud,
        cx + card_w * 0.5,
        cy + 11.0 * scale,
        (1.88 * scale).round().max(1.45),
        title,
        GOLD,
    );
    let diff_lbl = match difficulty {
        0 => "Peaceful",
        2 => "Hardmode",
        _ => "Normal",
    };
    let _ = event_freq;
    let sub = format!(
        "{}  |  {}  |  Seed {}",
        size.label_km(),
        diff_lbl,
        seed % 100_000_000,
    );
    draw_text_centered(
        hud,
        cx + card_w * 0.5,
        cy + 34.0 * scale,
        (1.06 * scale).max(0.96),
        &sub,
        accent,
    );
    draw_divider(hud, ix, cy + hdr_h + 4.0, iw, scale);

    // 1) Globo Cartográfico Circular HD (64x64 com RLE horizontal) + Anel Dourado N/S/E/W FORA do mapa!
    let globe_d = (iw.min(card_h - 322.0 * scale)).clamp(178.0 * scale, 260.0 * scale).round();
    let globe_r = globe_d * 0.5;
    let gcx = (cx + card_w * 0.5).floor();
    let gcy = (cy + hdr_h + 30.0 * scale + globe_r).floor();

    // Sombra + Moldura Circular Dupla Dourada (SDF perfeito!)
    let outer_d = globe_d + 18.0 * scale;
    hud.rounded_btn_px(
        gcx - outer_d * 0.5,
        gcy - outer_d * 0.5 + 3.0,
        outer_d,
        outer_d,
        outer_d * 0.5,
        [0.02, 0.025, 0.045, 0.62],
        [0.0; 4],
    );
    hud.rounded_btn_px(
        gcx - outer_d * 0.5,
        gcy - outer_d * 0.5,
        outer_d,
        outer_d,
        outer_d * 0.5,
        [0.06, 0.075, 0.115, 0.96],
        GOLD,
    );
    let inner_d = globe_d + 4.0 * scale;
    hud.rounded_btn_px(
        gcx - inner_d * 0.5,
        gcy - inner_d * 0.5,
        inner_d,
        inner_d,
        inner_d * 0.5,
        [0.04, 0.10, 0.20, 1.0],
        GOLD_SOFT,
    );

    // Grade Cartográfica 64x64 mascarada dentro do círculo + fusão horizontal RLE (~5x menos quads!)
    let grid = ATLAS_HD_GRID;
    let half_g = (grid as f32) * 0.5;
    let cell_px = globe_d / (grid as f32);
    let clip_r = globe_r - 1.2;
    let clip_r2 = clip_r * clip_r;
    if state.atlas_cells.len() == grid * grid {
        for gz in 0..grid {
            let py = gcy + (gz as f32 + 0.5 - half_g) * cell_px;
            let dy = py - gcy;
            let dy2 = dy * dy;
            if dy2 > clip_r2 {
                continue;
            }
            let mut gx = 0usize;
            while gx < grid {
                let px = gcx + (gx as f32 + 0.5 - half_g) * cell_px;
                let dx = px - gcx;
                let dist_sq = dx * dx + dy2;
                if dist_sq > clip_r2 {
                    gx += 1;
                    continue;
                }
                let cell = state.atlas_cells[gz * grid + gx];
                let edge = (dist_sq.sqrt() / clip_r).clamp(0.0, 1.0);
                let vig = 1.0 - edge * edge * edge * 0.22;
                let base_c = [cell.color[0] * vig, cell.color[1] * vig, cell.color[2] * vig, 1.0];
                let mut run_len = 1usize;
                while gx + run_len < grid {
                    let ngx = gx + run_len;
                    let npx = gcx + (ngx as f32 + 0.5 - half_g) * cell_px;
                    let ndx = npx - gcx;
                    let nd2 = ndx * ndx + dy2;
                    if nd2 > clip_r2 {
                        break;
                    }
                    let ncell = state.atlas_cells[gz * grid + ngx];
                    let nedge = (nd2.sqrt() / clip_r).clamp(0.0, 1.0);
                    let nvig = 1.0 - nedge * nedge * nedge * 0.22;
                    let nr = ncell.color[0] * nvig;
                    let ng = ncell.color[1] * nvig;
                    let nb = ncell.color[2] * nvig;
                    if (nr - base_c[0]).abs() < 0.025
                        && (ng - base_c[1]).abs() < 0.025
                        && (nb - base_c[2]).abs() < 0.025
                    {
                        run_len += 1;
                    } else {
                        break;
                    }
                }
                hud.rect_px(
                    px - cell_px * 0.5,
                    py - cell_px * 0.5,
                    cell_px * (run_len as f32) + 0.55,
                    cell_px + 0.55,
                    base_c,
                );
                gx += run_len;
            }
        }
    }

    // Pinos reais de Cidadelas de Bosses (carmesim+ouro) e Santuários Celestes (ciano) sobre o Globo!
    let world_span_r = half_g * (state.atlas_step_blocks.max(1) as f32);
    for &(wx, wz, is_boss) in &state.atlas_poi_pins {
        let nx = wx / world_span_r;
        let nz = wz / world_span_r;
        if nx * nx + nz * nz <= 0.86 * 0.86 {
            let px = gcx + nx * globe_r;
            let py = gcy + nz * globe_r;
            if is_boss {
                let sz = (7.0 * scale).round();
                hud.rounded_btn_px(px - sz * 0.5, py - sz * 0.5, sz, sz, sz * 0.5, CRIMSON, GOLD);
            } else {
                let sz = (6.0 * scale).round();
                hud.rounded_btn_px(px - sz * 0.5, py - sz * 0.5, sz, sz, sz * 0.5, CYAN, CREAM);
            }
        }
    }

    // Estrela Dourada da Vila Central (Spawn 0,0) no coração do Globo!
    hud.rounded_btn_px(gcx - 5.5, gcy - 5.5, 11.0, 11.0, 5.5, [0.05, 0.04, 0.08, 0.92], GOLD);
    hud.rounded_btn_px(gcx - 3.5, gcy - 3.5, 7.0, 7.0, 3.5, GOLD, CREAM);

    // Hover Interativo no Globo: lê o bioma + nível de perigo exato sob o cursor do mouse!
    let mut hovered_cell: Option<HdAtlasCell> = None;
    let hdx = inp.mouse_x - gcx;
    let hdy = inp.mouse_y - gcy;
    if hdx * hdx + hdy * hdy <= clip_r2 && state.atlas_cells.len() == grid * grid {
        let gx = ((hdx / cell_px) + half_g).floor() as isize;
        let gz = ((hdy / cell_px) + half_g).floor() as isize;
        if gx >= 0 && gz >= 0 && (gx as usize) < grid && (gz as usize) < grid {
            hovered_cell = Some(state.atlas_cells[gz as usize * grid + gx as usize]);
            // Mira dourada sutil sobre o ponto inspecionado no globo!
            let rx_c = inp.mouse_x.round();
            let ry_c = inp.mouse_y.round();
            hud.rect_px(rx_c - 6.0, ry_c - 0.8, 12.0, 1.6, GOLD);
            hud.rect_px(rx_c - 0.8, ry_c - 6.0, 1.6, 12.0, GOLD);
            hud.rounded_btn_px(rx_c - 3.5, ry_c - 3.5, 7.0, 7.0, 3.5, [0.05, 0.05, 0.08, 0.75], CREAM);
        }
    }

    // Badges Cardinais N / S / W / E posicionados FORA do anel dourado (ZERO colisão com a borda!)
    let rim_r = globe_r + 10.5 * scale;
    let b_sz = (18.0 * scale).round();
    hud.rounded_btn_px(
        gcx - b_sz * 0.56,
        gcy - rim_r - b_sz * 0.5,
        b_sz * 1.12,
        b_sz,
        b_sz * 0.5,
        [0.16, 0.12, 0.05, 0.96],
        GOLD,
    );
    draw_text_centered(hud, gcx, gcy - rim_r - 3.5 * scale, (1.1 * scale).max(0.96), "N", GOLD);
    for &(ox, oy, lbl) in &[(0.0, rim_r, "S"), (-rim_r, 0.0, "W"), (rim_r, 0.0, "E")] {
        let bx = gcx + ox;
        let by = gcy + oy;
        hud.rounded_btn_px(
            bx - b_sz * 0.46,
            by - b_sz * 0.46,
            b_sz * 0.92,
            b_sz * 0.92,
            b_sz * 0.46,
            [0.06, 0.07, 0.11, 0.94],
            GOLD_SOFT,
        );
        draw_text_centered(hud, bx, by - 3.5 * scale, (1.0 * scale).max(0.92), lbl, CREAM);
    }

    // 2) Faixa Interativa abaixo do Globo (mostra o bioma sob o cursor OU a crônica/dica do reino!)
    let ribbon_y = gcy + rim_r + b_sz * 0.5 + 8.0 * scale;
    let ribbon_h = (30.0 * scale).round();
    let (rib_txt, rib_col, rib_border) = if let Some(hc) = hovered_cell {
        if hc.is_ocean {
            ("CHARTED SEA  |  OPEN OCEAN & WING ROUTES".to_string(), CYAN, CYAN)
        } else {
            let b = Biome::from_idx(hc.biome_idx as usize);
            let dcol = if hc.danger_lv >= 18 {
                VIOLET
            } else if hc.danger_lv >= 10 {
                CRIMSON
            } else if hc.danger_lv >= 5 {
                GOLD
            } else {
                EMERALD
            };
            (format!("{}  |  ZONE LV.{}", b.name().to_uppercase(), hc.danger_lv), dcol, dcol)
        }
    } else {
        (format!("Hover globe to inspect biomes & danger zones"), GOLD_SOFT, GOLD_SOFT)
    };
    hud.rounded_btn_px(ix, ribbon_y, iw, ribbon_h, 8.0 * scale, PANEL_INNER, [rib_border[0], rib_border[1], rib_border[2], 0.48]);
    draw_text_centered(
        hud,
        cx + card_w * 0.5,
        ribbon_y + 9.0 * scale,
        (1.06 * scale).max(0.95),
        &rib_txt,
        rib_col,
    );

    // 3) 3 Mini-Cards Limpos de Progresso / Dimensão do Reino (sem jargão de debug!)
    let cards_y = ribbon_y + ribbon_h + 10.0 * scale;
    let cards_h = (54.0 * scale).round();
    let cgap = (8.0 * scale).round();
    let cw = ((iw - cgap * 2.0) / 3.0).floor();
    let mini_cards: [(String, &str, [f32; 4]); 3] = if let Some(sum) = save_summary {
        let exp_val = if sum.has_save {
            format!("{:.1}%", sum.explored_pct)
        } else {
            "FRESH".to_string()
        };
        [
            (exp_val, "EXPLORED", if sum.has_save { CYAN } else { EMERALD }),
            (format!("{}", sum.chests_opened), "CHESTS FOUND", GOLD),
            (format!("{}", state.atlas_citadel_count), "BOSS CITADELS", CRIMSON),
        ]
    } else {
        let span_val = match size {
            WorldSize::Small => "3.0 KM",
            WorldSize::Medium => "8.0 KM",
            WorldSize::Large => "16.0 KM",
            WorldSize::Infinite => "ENDLESS",
        };
        [
            (span_val.to_string(), "CONTINENT", CYAN),
            (diff_lbl.to_string(), "DIFFICULTY", accent),
            (format!("{}", state.atlas_citadel_count), "BOSS CITADELS", CRIMSON),
        ]
    };
    for (ci, (val, lbl, col)) in mini_cards.iter().enumerate() {
        let mx = ix + ci as f32 * (cw + cgap);
        hud.rounded_btn_px(mx, cards_y, cw, cards_h, 8.0 * scale, PANEL_INNER, [col[0], col[1], col[2], 0.36]);
        draw_text_centered(hud, mx + cw * 0.5, cards_y + 10.0 * scale, (1.42 * scale).round().max(1.15), val, *col);
        draw_text_centered(hud, mx + cw * 0.5, cards_y + 34.0 * scale, (0.94 * scale).max(0.88), lbl, MUTED);
    }

    // 4) Barra Colorida Proporcional de Biomas + apenas os 4 Biomas Dominantes (fim da planilha de 12 linhas!)
    let bio_y = cards_y + cards_h + 12.0 * scale;
    draw_text(hud, ix, bio_y, (1.02 * scale).max(0.94), "DOMINANT BIOMES", GOLD_SOFT);
    let badge_all = "ALL 12 BIOMES";
    draw_text(
        hud,
        ix + iw - (badge_all.len() as f32) * 6.5 * scale,
        bio_y,
        (0.96 * scale).max(0.90),
        badge_all,
        EMERALD,
    );

    let mut ranked: Vec<(usize, f32)> = (0..BIOME_COUNT)
        .map(|i| (i, state.atlas_pcts[i]))
        .collect();
    ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    let bar_y = bio_y + 16.0 * scale;
    let bar_h = (11.0 * scale).round();
    hud.rect_px(ix, bar_y, iw, bar_h, [0.05, 0.06, 0.09, 0.92]);
    let mut bx_cur = ix;
    let total_pct: f32 = ranked.iter().map(|(_, p)| *p).sum::<f32>().max(0.001);
    for (idx_b, pct) in &ranked {
        let seg_w = iw * (*pct / total_pct);
        if seg_w >= 1.0 {
            let bcol = Biome::from_idx(*idx_b).map_color();
            hud.rect_px(bx_cur, bar_y, seg_w + 0.5, bar_h, bcol);
            bx_cur += seg_w;
        }
    }
    hud.rect_px(ix, bar_y, iw, 2.0, [1.0, 1.0, 1.0, 0.22]);
    hud.border_px(ix, bar_y, iw, bar_h, 1.0, GOLD_SOFT);

    let short_name = |idx: usize| -> &'static str {
        match idx {
            0 => "MEADOW",
            1 => "ALPINE PEAKS",
            2 => "SUNLIT DUNES",
            3 => "VOID RIFT",
            4 => "MUSHROOM",
            5 => "AUTUMN WOODS",
            6 => "SAKURA VALLEY",
            7 => "EMERALD BOG",
            8 => "JUNGLE",
            9 => "CANYON",
            10 => "GLACIER",
            _ => "VOLCANO",
        }
    };

    let leg_y = bar_y + bar_h + 10.0 * scale;
    let col_w = iw * 0.5;
    let leg_px = (1.0 * scale).max(0.92);
    for (rank_i, &(b_idx, pct)) in ranked.iter().take(4).enumerate() {
        let lx = ix + (rank_i % 2) as f32 * col_w;
        let ly = leg_y + (rank_i / 2) as f32 * (18.0 * scale);
        let bcol = Biome::from_idx(b_idx).map_color();
        let sw_sz = (9.0 * scale).round();
        hud.rect_px(lx, ly + 1.0, sw_sz, sw_sz, bcol);
        hud.border_px(lx, ly + 1.0, sw_sz, sw_sz, 1.0, GOLD_SOFT);
        let txt = format!("{}  {:2.0}%", short_name(b_idx), pct * 100.0);
        draw_text(hud, lx + sw_sz + 7.0 * scale, ly + 1.0, leg_px, &txt, CREAM);
    }
}

