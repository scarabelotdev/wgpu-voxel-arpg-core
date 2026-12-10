use super::{UiInput};
use crate::font::{draw_text, draw_text_centered};
use crate::hud::HudBuilder;
use crate::ui_assets::IconId;
use world_sim::profile::{GearSlot, HeroClass};

// Paleta Warm Fantasy Craft (Hytale / Valheim / Cube World): carvalho escuro / obsidiana quente,
// nogueira acolhedora nos cartões, molduras em bronze-ouro forjado e creme pergaminho legível!
pub(super) const PANEL_BG: [f32; 4] = [0.098, 0.078, 0.064, 0.90];
pub(super) const PANEL_GLASS: [f32; 4] = [0.090, 0.072, 0.058, 0.82];
pub(super) const PANEL_INNER: [f32; 4] = [0.145, 0.116, 0.092, 0.88];
pub(super) const HEADER_BAND: [f32; 4] = [0.185, 0.140, 0.096, 0.74];
pub(super) const BTN_IDLE: [f32; 4] = [0.155, 0.124, 0.098, 0.90];
pub(super) const BTN_HOVER: [f32; 4] = [0.245, 0.194, 0.140, 0.96];
pub(super) const BTN_PRIMARY: [f32; 4] = [0.405, 0.258, 0.105, 0.96];
pub(super) const BTN_PRIMARY_HOVER: [f32; 4] = [0.535, 0.352, 0.145, 1.00];
pub(super) const BTN_DANGER: [f32; 4] = [0.34, 0.11, 0.12, 0.88];
pub(super) const BTN_DANGER_HOVER: [f32; 4] = [0.52, 0.17, 0.18, 0.98];
pub(super) const GOLD: [f32; 4] = [0.99, 0.84, 0.46, 1.0];
pub(super) const GOLD_SOFT: [f32; 4] = [0.84, 0.68, 0.40, 0.56];
pub(super) const BRONZE: [f32; 4] = [0.68, 0.50, 0.28, 0.86];
pub(super) const CREAM: [f32; 4] = [0.98, 0.95, 0.88, 1.0];
pub(super) const MUTED: [f32; 4] = [0.78, 0.72, 0.63, 0.92];
pub(super) const CYAN: [f32; 4] = [0.38, 0.88, 0.96, 1.0];
pub(super) const EMERALD: [f32; 4] = [0.36, 0.88, 0.54, 1.0];
pub(super) const CRIMSON: [f32; 4] = [0.94, 0.36, 0.36, 1.0];
pub(super) const VIOLET: [f32; 4] = [0.80, 0.50, 0.98, 1.0];

pub(super) fn hit_rect(inp: &UiInput, x: f32, y: f32, w: f32, h: f32) -> bool {
    inp.mouse_x >= x && inp.mouse_x <= x + w && inp.mouse_y >= y && inp.mouse_y <= y + h
}

/// Painel artesanal Warm Fantasy Craft SDF com cantos chanfrados em bronze-ouro forjado!
pub(super) fn draw_cozy_panel_bg(
    hud: &mut HudBuilder,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    scale: f32,
    accent_border: [f32; 4],
    bg: [f32; 4],
) {
    let border = [
        accent_border[0],
        accent_border[1],
        accent_border[2],
        (accent_border[3] * 0.82).min(0.92),
    ];
    hud.glass_panel_px(x, y, w, h, 14.0 * scale, bg, border);
    // Ornamentos discretos em L bronze-ouro nos 4 cantos (assinatura Warm Fantasy Craft!)
    if w > 180.0 * scale && h > 110.0 * scale {
        let arm = (13.0 * scale).round();
        let th = (2.0 * scale).round().max(1.5);
        let pad = (5.0 * scale).round();
        let ccol = [GOLD[0], GOLD[1], GOLD[2], 0.58];
        // Top-left
        hud.rect_px(x + pad, y + pad, arm, th, ccol);
        hud.rect_px(x + pad, y + pad, th, arm, ccol);
        // Top-right
        hud.rect_px(x + w - pad - arm, y + pad, arm, th, ccol);
        hud.rect_px(x + w - pad - th, y + pad, th, arm, ccol);
        // Bottom-left
        hud.rect_px(x + pad, y + h - pad - th, arm, th, ccol);
        hud.rect_px(x + pad, y + h - pad - arm, th, arm, ccol);
        // Bottom-right
        hud.rect_px(x + w - pad - arm, y + h - pad - th, arm, th, ccol);
        hud.rect_px(x + w - pad - th, y + h - pad - arm, th, arm, ccol);
    }
}

pub(super) fn draw_cozy_panel(hud: &mut HudBuilder, x: f32, y: f32, w: f32, h: f32, scale: f32, accent_border: [f32; 4]) {
    draw_cozy_panel_bg(hud, x, y, w, h, scale, accent_border, PANEL_BG);
}

/// Stepper superior elegante centralizado no topo da tela (fora das caixas laterais!)
pub(super) fn draw_top_stepper(hud: &mut HudBuilder, w: f32, active_step: u8, scale: f32) {
    let bw = (420.0 * scale).min(w - 48.0).round();
    let bh = (34.0 * scale).round();
    let bx = ((w - bw) * 0.5).floor();
    let by = (14.0 * scale).round();
    hud.rounded_btn_px(bx, by, bw, bh, bh * 0.5, [0.09, 0.072, 0.058, 0.88], BRONZE);

    let steps = ["1. Choose Hero", "2. Choose World", "3. Enter Realm"];
    let seg_w = bw / 3.0;
    let px = (1.18 * scale).max(1.0);
    for (i, lbl) in steps.iter().enumerate() {
        let sx = bx + i as f32 * seg_w;
        let active = i as u8 == active_step;
        let done = (i as u8) < active_step;
        if active {
            hud.rounded_btn_px(sx + 4.0, by + 4.0, seg_w - 8.0, bh - 8.0, (bh - 8.0) * 0.5, BTN_PRIMARY, GOLD);
        }
        let col = if active { GOLD } else if done { EMERALD } else { MUTED };
        draw_text_centered(hud, sx + seg_w * 0.5, by + (bh - 7.5 * px) * 0.5, px, lbl, col);
    }
}

/// Barra inferior limpa padrão Steam (Back à esquerda, contexto no centro, CTA primário à direita)
pub(super) fn draw_bottom_bar_bg(hud: &mut HudBuilder, w: f32, h: f32, scale: f32) -> (f32, f32) {
    let bar_h = (62.0 * scale).round();
    let bar_y = h - bar_h;
    hud.rect_grad_px(0.0, bar_y - 16.0 * scale, w, 16.0 * scale, [0.06, 0.045, 0.035, 0.0], [0.06, 0.045, 0.035, 0.84]);
    hud.rect_px(0.0, bar_y, w, bar_h, [0.075, 0.058, 0.046, 0.93]);
    hud.rect_px(0.0, bar_y, w, 1.5, [GOLD[0], GOLD[1], GOLD[2], 0.36]);
    (bar_y, bar_h)
}

/// Keycap tátil estilo teclado/controle (ex: [LMB], [RMB], [Q], [E], [WASD])
pub(super) fn draw_keycap(hud: &mut HudBuilder, x: f32, y: f32, h: f32, key_lbl: &str, accent: [f32; 4], scale: f32) -> f32 {
    let px = (1.06 * scale).max(0.96);
    let tw = crate::font::measure_text_px(key_lbl, px);
    let kw = (tw + 14.0 * scale).max(h * 1.15).round();
    hud.rounded_btn_px(x, y, kw, h, 5.0 * scale, [0.07, 0.055, 0.045, 0.96], [accent[0], accent[1], accent[2], 0.82]);
    hud.rect_px(x + 3.0, y + h - 3.0, kw - 6.0, 2.0, [accent[0], accent[1], accent[2], 0.36]);
    draw_text_centered(hud, x + kw * 0.5, y + (h - 7.5 * px) * 0.5, px, key_lbl, accent);
    kw
}

/// Toggle Switch ON/OFF estilo pill interativo (Settings Steam)
pub(super) fn draw_toggle_switch(
    hud: &mut HudBuilder,
    inp: &UiInput,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    title: &str,
    value: bool,
    scale: f32,
) -> (bool, bool) {
    let hover = hit_rect(inp, x, y, w, h);
    hud.rounded_btn_px(
        x,
        y,
        w,
        h,
        8.0 * scale,
        if hover { BTN_HOVER } else { PANEL_INNER },
        if hover { GOLD } else { [BRONZE[0], BRONZE[1], BRONZE[2], 0.45] },
    );
    let tpx = (1.32 * scale).round().max(1.08);
    draw_text(hud, x + 14.0 * scale, y + (h - 7.5 * tpx) * 0.5, tpx, title, CREAM);

    let pill_w = (58.0 * scale).round();
    let pill_h = (24.0 * scale).round();
    let px_p = x + w - pill_w - 14.0 * scale;
    let py_p = y + (h - pill_h) * 0.5;
    let track_col = if value { [0.22, 0.48, 0.28, 0.96] } else { [0.12, 0.10, 0.09, 0.95] };
    let track_border = if value { EMERALD } else { GOLD_SOFT };
    hud.rounded_btn_px(px_p, py_p, pill_w, pill_h, pill_h * 0.5, track_col, track_border);

    let knob_d = (pill_h - 6.0).round();
    let knob_x = if value { px_p + pill_w - knob_d - 3.0 } else { px_p + 3.0 };
    hud.rounded_btn_px(
        knob_x,
        py_p + 3.0,
        knob_d,
        knob_d,
        knob_d * 0.5,
        if value { GOLD } else { MUTED },
        CREAM,
    );
    let lbl_x = px_p - 38.0 * scale;
    draw_text(
        hud,
        lbl_x,
        y + (h - 7.5 * (1.06 * scale).max(0.95)) * 0.5,
        (1.06 * scale).max(0.95),
        if value { "On" } else { "Off" },
        if value { EMERALD } else { MUTED },
    );
    (hover && inp.mouse_clicked, hover)
}

/// Seletor Segmentado Steam (ex: Low | Medium | High) dentro de uma trilha única
pub(super) fn draw_segmented_row(
    hud: &mut HudBuilder,
    inp: &UiInput,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    title: &str,
    options: &[&str],
    selected: usize,
    scale: f32,
) -> (Option<usize>, bool) {
    let hover_row = hit_rect(inp, x, y, w, h);
    hud.rounded_btn_px(
        x,
        y,
        w,
        h,
        8.0 * scale,
        if hover_row { [0.18, 0.145, 0.112, 0.92] } else { PANEL_INNER },
        if hover_row { GOLD_SOFT } else { [BRONZE[0], BRONZE[1], BRONZE[2], 0.42] },
    );
    let tpx = (1.32 * scale).round().max(1.08);
    draw_text(hud, x + 14.0 * scale, y + (h - 7.5 * tpx) * 0.5, tpx, title, CREAM);

    let seg_total_w = (w * 0.50).clamp(180.0 * scale, 290.0 * scale).round();
    let seg_h = (h - 10.0 * scale).round();
    let sx0 = x + w - seg_total_w - 10.0 * scale;
    let sy0 = y + (h - seg_h) * 0.5;
    hud.rounded_btn_px(sx0, sy0, seg_total_w, seg_h, 7.0 * scale, [0.075, 0.060, 0.048, 0.95], [BRONZE[0], BRONZE[1], BRONZE[2], 0.45]);

    let n = options.len().max(1);
    let ow = (seg_total_w - 6.0) / n as f32;
    let mut picked = None;
    let opx = (1.08 * scale).max(0.96);
    for (i, opt) in options.iter().enumerate() {
        let ox = sx0 + 3.0 + i as f32 * ow;
        let is_sel = i == selected;
        let h_opt = hit_rect(inp, ox, sy0, ow, seg_h);
        if is_sel || h_opt {
            hud.rounded_btn_px(
                ox,
                sy0 + 2.0,
                ow,
                seg_h - 4.0,
                5.0 * scale,
                if is_sel { BTN_PRIMARY } else { BTN_HOVER },
                if is_sel { GOLD } else { GOLD_SOFT },
            );
        }
        draw_text_centered(
            hud,
            ox + ow * 0.5,
            sy0 + (seg_h - 7.5 * opx) * 0.5,
            opx,
            opt,
            if is_sel { GOLD } else if h_opt { CREAM } else { MUTED },
        );
        if h_opt && inp.mouse_clicked {
            picked = Some(i);
        }
    }
    (picked, hover_row)
}

/// Slider contínuo clicável e arrastável diretamente na barra (Settings Steam!)
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_drag_slider(
    hud: &mut HudBuilder,
    inp: &UiInput,
    active_slider_id: &mut u8,
    slider_id: u8,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    title: &str,
    value_text: &str,
    ratio: f32,
    fill_col: [f32; 4],
    scale: f32,
) -> (Option<f32>, bool) {
    let hover_row = hit_rect(inp, x, y, w, h);
    let is_dragging = *active_slider_id == slider_id && inp.mouse_down;
    hud.rounded_btn_px(
        x,
        y,
        w,
        h,
        8.0 * scale,
        if hover_row || is_dragging { [0.18, 0.145, 0.112, 0.92] } else { PANEL_INNER },
        if is_dragging { GOLD } else if hover_row { GOLD_SOFT } else { [BRONZE[0], BRONZE[1], BRONZE[2], 0.42] },
    );

    let tpx = (1.30 * scale).round().max(1.06);
    draw_text(hud, x + 14.0 * scale, y + (h - 7.5 * tpx) * 0.5, tpx, title, CREAM);

    let val_w = (88.0 * scale).round();
    let track_w = (w * 0.42).clamp(130.0 * scale, 230.0 * scale).round();
    let track_x = x + w - val_w - track_w - 14.0 * scale;
    let track_h = (10.0 * scale).round().max(8.0);
    let track_y = y + (h - track_h) * 0.5;

    let hit_track = hit_rect(inp, track_x - 10.0, y + 2.0, track_w + 20.0, h - 4.0);
    if inp.mouse_clicked && hit_track {
        *active_slider_id = slider_id;
    }
    let mut new_ratio = None;
    if (*active_slider_id == slider_id && inp.mouse_down) || (inp.mouse_clicked && hit_track) {
        let r = ((inp.mouse_x - track_x) / track_w.max(1.0)).clamp(0.0, 1.0);
        new_ratio = Some(r);
    }
    let shown_r = new_ratio.unwrap_or(ratio).clamp(0.0, 1.0);

    hud.rounded_btn_px(track_x, track_y, track_w, track_h, track_h * 0.5, [0.07, 0.055, 0.045, 0.96], [BRONZE[0], BRONZE[1], BRONZE[2], 0.55]);
    let fw = ((track_w - 2.0) * shown_r).round();
    if fw > 2.0 {
        hud.rounded_btn_px(track_x + 1.0, track_y + 1.0, fw, track_h - 2.0, (track_h - 2.0) * 0.5, fill_col, [0.0; 4]);
    }
    let thumb_d = (18.0 * scale).round();
    let tx = track_x + shown_r * track_w - thumb_d * 0.5;
    let ty = y + (h - thumb_d) * 0.5;
    hud.rounded_btn_px(
        tx,
        ty,
        thumb_d,
        thumb_d,
        thumb_d * 0.5,
        if is_dragging || hit_track { GOLD } else { CREAM },
        if is_dragging { CREAM } else { BRONZE },
    );

    let vpx = (1.16 * scale).max(1.0);
    draw_text(
        hud,
        x + w - val_w - 4.0 * scale,
        y + (h - 7.5 * vpx) * 0.5,
        vpx,
        value_text,
        GOLD,
    );
    (new_ratio, hover_row || is_dragging)
}

/// Linha de pílulas clicáveis (substitui setinhas "< >" no Hero Create!)
pub(super) fn draw_chip_group(
    hud: &mut HudBuilder,
    inp: &UiInput,
    x: f32,
    y: f32,
    w: f32,
    label: &str,
    items: &[&str],
    selected: usize,
    scale: f32,
) -> Option<usize> {
    draw_text(hud, x, y, (1.16 * scale).max(1.0), label, GOLD_SOFT);
    let cy = y + 17.0 * scale;
    let gap = (6.0 * scale).round();
    let n = items.len().max(1);
    let cw = ((w - gap * (n as f32 - 1.0)) / n as f32).floor();
    let ch = (28.0 * scale).round();
    let px = (1.0 * scale).max(0.92);
    let mut picked = None;
    for (i, item) in items.iter().enumerate() {
        let ix = x + i as f32 * (cw + gap);
        let is_sel = i == selected;
        let hover = hit_rect(inp, ix, cy, cw, ch);
        hud.rounded_btn_px(
            ix,
            cy,
            cw,
            ch,
            7.0 * scale,
            if is_sel { BTN_PRIMARY } else if hover { BTN_HOVER } else { PANEL_INNER },
            if is_sel { GOLD } else if hover { GOLD_SOFT } else { [BRONZE[0], BRONZE[1], BRONZE[2], 0.42] },
        );
        draw_text_centered(
            hud,
            ix + cw * 0.5,
            cy + (ch - 7.5 * px) * 0.5,
            px,
            item,
            if is_sel { GOLD } else if hover { CREAM } else { MUTED },
        );
        if hover && inp.mouse_clicked {
            picked = Some(i);
        }
    }
    picked
}

pub(super) fn draw_divider(hud: &mut HudBuilder, x: f32, y: f32, w: f32, scale: f32) {
    hud.rect_px(x, y, w, 1.0, [0.95, 0.80, 0.46, 0.28]);
    let d = (4.0 * scale).round().max(3.0);
    hud.rect_px(x + (w - d) * 0.5, y - d * 0.5 + 0.5, d, d, [0.99, 0.84, 0.46, 0.82]);
}

/// Emblema 16x16 da classe (Atlas GPU nítido) dentro de um badge arredondado em vidro escuro!
pub(super) fn draw_class_emblem(hud: &mut HudBuilder, x: f32, y: f32, size: f32, cls: HeroClass) {
    let ac = cls.accent_rgb();
    let accent = [ac[0], ac[1], ac[2], 0.88];
    hud.rounded_btn_px(x, y, size, size, 9.0, [0.06, 0.07, 0.11, 0.90], accent);
    let icon = match cls {
        HeroClass::Warrior => IconId::Sword,
        HeroClass::Rogue => IconId::Bow,
        HeroClass::Mage => IconId::Staff,
        HeroClass::Summoner => IconId::Orb,
    };
    let pad = (size * 0.16).round();
    hud.icon_px(x + pad, y + pad, size - pad * 2.0, size - pad * 2.0, icon, [1.0; 4]);
}

pub(super) fn draw_button_styled(
    hud: &mut HudBuilder,
    inp: &UiInput,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    label: &str,
    px: f32,
    primary: bool,
    danger: bool,
) -> bool {
    let hover = hit_rect(inp, x, y, w, h);
    let bg = if danger {
        if hover { BTN_DANGER_HOVER } else { BTN_DANGER }
    } else if primary {
        if hover { BTN_PRIMARY_HOVER } else { BTN_PRIMARY }
    } else if hover {
        BTN_HOVER
    } else {
        BTN_IDLE
    };
    let border = if danger {
        if hover { [1.0, 0.52, 0.56, 1.0] } else { [0.88, 0.34, 0.38, 0.72] }
    } else if hover {
        GOLD
    } else if primary {
        [0.94, 0.76, 0.40, 0.84]
    } else {
        [0.72, 0.74, 0.84, 0.28]
    };

    hud.rounded_btn_px(x, y, w, h, (h * 0.24).clamp(6.0, 12.0), bg, border);

    let text_col = if hover {
        [1.0, 0.99, 0.94, 1.0]
    } else if danger {
        [1.0, 0.80, 0.82, 1.0]
    } else if primary {
        GOLD
    } else {
        CREAM
    };
    let ty = y + (h - 7.5 * px) * 0.5;
    draw_text_centered(hud, x + w * 0.5, ty, px, label, text_col);
    hover && inp.mouse_clicked
}

/// Botão flutuante elegante em vidro translúcido com ícone 16x16 para o Main Menu sem caixa pesada!
pub(super) fn draw_main_menu_btn(
    hud: &mut HudBuilder,
    inp: &UiInput,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    label: &str,
    icon: Option<IconId>,
    scale: f32,
    primary: bool,
) -> bool {
    let hover = hit_rect(inp, x, y, w, h);
    let shift = if hover { 6.0 * scale } else { 0.0 };
    let bx = x + shift;
    let bg = if primary {
        if hover { [0.38, 0.26, 0.14, 0.88] } else { [0.22, 0.16, 0.11, 0.74] }
    } else if hover {
        [0.14, 0.16, 0.23, 0.84]
    } else {
        [0.06, 0.07, 0.11, 0.58]
    };
    let border = if hover {
        GOLD
    } else if primary {
        [0.94, 0.78, 0.42, 0.78]
    } else {
        [0.80, 0.82, 0.90, 0.24]
    };
    hud.rounded_btn_px(bx, y, w, h, 11.0 * scale, bg, border);
    if hover || primary {
        hud.rect_px(bx + 4.0, y + 9.0 * scale, 3.0 * scale, h - 18.0 * scale, if primary { GOLD } else { CYAN });
    }
    let mut tx = bx + 20.0 * scale;
    if let Some(ic) = icon {
        let isz = (22.0 * scale).round();
        hud.icon_px(tx, y + (h - isz) * 0.5, isz, isz, ic, if hover { [1.0; 4] } else { [0.92, 0.94, 0.98, 0.92] });
        tx += isz + 12.0 * scale;
    }
    let px = (2.1 * scale).round().max(1.5);
    let ty = y + (h - 7.0 * px) * 0.5;
    let col = if hover { [1.0, 0.98, 0.92, 1.0] } else if primary { GOLD } else { CREAM };
    draw_text(hud, tx + 1.0, ty + 1.0, px, label, [0.0, 0.0, 0.0, 0.55]);
    draw_text(hud, tx, ty, px, label, col);
    hover && inp.mouse_clicked
}

pub(super) fn draw_button(
    hud: &mut HudBuilder,
    inp: &UiInput,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    label: &str,
    px: f32,
    primary: bool,
) -> bool {
    draw_button_styled(hud, inp, x, y, w, h, label, px, primary, false)
}

pub(super) fn draw_stat_bar(
    hud: &mut HudBuilder,
    x: f32,
    y: f32,
    w: f32,
    label: &str,
    ratio: f32,
    col: [f32; 4],
    scale: f32,
) {
    let px = (1.35 * scale).round().max(1.0);
    let lbl_w = (68.0 * scale).round();
    draw_text(hud, x, y, px, label, MUTED);
    let bx = x + lbl_w;
    let bw = (w - lbl_w).max(40.0);
    let bh = (9.0 * scale).round().max(6.0);
    let by = y + (7.0 * px - bh) * 0.5;
    hud.rect_px(bx, by, bw, bh, [0.06, 0.05, 0.08, 0.92]);
    let fw = (bw * ratio.clamp(0.0, 1.0)).round();
    if fw > 0.0 {
        hud.rect_px(bx, by, fw, bh, col);
        hud.rect_px(bx, by, fw, 2.0, [1.0, 1.0, 1.0, 0.28]);
    }
    hud.border_px(bx, by, bw, bh, 1.0, [0.70, 0.58, 0.34, 0.55]);
}

/// Painel flutuante direito de vitrine do Herói 3D (Nome no topo + Turntable + Stats da Classe embaixo!)
pub(super) fn gear_slot_icon(slot: GearSlot, cls: HeroClass) -> IconId {
    match slot {
        GearSlot::Weapon => match cls {
            HeroClass::Warrior => IconId::Sword,
            HeroClass::Rogue => IconId::Bow,
            HeroClass::Mage => IconId::Staff,
            HeroClass::Summoner => IconId::Orb,
        },
        GearSlot::Helm => IconId::Crown,
        GearSlot::Chest => IconId::Shield,
        GearSlot::Accessory => IconId::Relic,
        GearSlot::Wings => IconId::Sparkle,
        GearSlot::Pickaxe => IconId::Pickaxe,
    }
}

pub(super) fn gear_slot_full_name(slot: GearSlot) -> &'static str {
    match slot {
        GearSlot::Weapon => "WEAPON",
        GearSlot::Helm => "HELMET",
        GearSlot::Chest => "ARMOR",
        GearSlot::Accessory => "RELIC",
        GearSlot::Wings => "WINGS",
        GearSlot::Pickaxe => "PICKAXE",
    }
}

pub(super) fn truncate_upper(s: &str, max_chars: usize) -> String {
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i + 2 >= max_chars && s.chars().count() > max_chars {
            out.push_str("..");
            break;
        }
        out.push(ch);
    }
    out
}


pub(super) fn draw_swatch_row(
    hud: &mut HudBuilder,
    inp: &UiInput,
    x: f32,
    y: f32,
    w: f32,
    label: &str,
    colors: &[[f32; 3]],
    selected: usize,
    first_is_auto: bool,
    scale: f32,
) -> Option<usize> {
    let lbl_px = (1.45 * scale).round().max(1.0);
    draw_text(hud, x, y, lbl_px, label, MUTED);

    let sy = y + 16.0 * scale;
    let gap = (6.0 * scale).round();
    let count = colors.len();
    let sw = ((w - gap * (count as f32 - 1.0)) / count as f32).min(38.0 * scale).floor();
    let sh = (24.0 * scale).round();
    let mut picked = None;

    for (i, rgb) in colors.iter().enumerate() {
        let sx = x + i as f32 * (sw + gap);
        let sel = i == selected;
        let hover = hit_rect(inp, sx, sy, sw, sh);
        hud.rect_px(sx, sy, sw, sh, [rgb[0], rgb[1], rgb[2], 1.0]);
        if first_is_auto && i == 0 {
            draw_text_centered(
                hud,
                sx + sw * 0.5,
                sy + (sh - 7.0 * (1.1 * scale).max(1.0)) * 0.5,
                (1.1 * scale).max(1.0),
                "CLS",
                CREAM,
            );
        }
        hud.border_px(
            sx - if sel { 1.0 } else { 0.0 },
            sy - if sel { 1.0 } else { 0.0 },
            sw + if sel { 2.0 } else { 0.0 },
            sh + if sel { 2.0 } else { 0.0 },
            if sel { 2.5 } else if hover { 2.0 } else { 1.0 },
            if sel { GOLD } else if hover { CREAM } else { [0.25, 0.22, 0.28, 0.9] },
        );
        if hover && inp.mouse_clicked {
            picked = Some(i);
        }
    }
    picked
}

pub(super) fn draw_text_field(
    hud: &mut HudBuilder,
    inp: &UiInput,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    label: &str,
    value: &str,
    focused: bool,
    scale: f32,
) -> bool {
    let lbl_px = (1.5 * scale).round().max(1.0);
    let val_px = (2.0 * scale).round().max(1.5);
    draw_text(hud, x, y - 17.0 * scale, lbl_px, label, MUTED);

    let hover = hit_rect(inp, x, y, w, h);
    hud.rounded_btn_px(
        x,
        y,
        w,
        h,
        8.0 * scale,
        [0.05, 0.06, 0.09, 0.86],
        if focused { CYAN } else if hover { GOLD } else { GOLD_SOFT },
    );

    let cursor_vis = focused && ((inp.time_sec * 2.4) as u32 % 2 == 0);
    let shown = if cursor_vis {
        format!("{}_", value)
    } else if value.is_empty() && !focused {
        "CLICK TO TYPE...".to_string()
    } else {
        value.to_string()
    };
    let col = if value.is_empty() && !focused { MUTED } else { CREAM };
    draw_text(hud, x + 12.0 * scale, y + (h - 7.0 * val_px) * 0.5, val_px, &shown, col);
    hover && inp.mouse_clicked
}

