//! Tipografia Anti-Aliased GPU (Candara Bold + numerais alinhados) em 1 quad por glifo.
//! Zero dependência de fontes do sistema em runtime (atlas `assets/ui/font_atlas.rle` embarcado no binário).

use crate::hud::HudBuilder;

const COLS: u32 = 16;
const ROWS: u32 = 6;
const CELL_W: f32 = 32.0;
const CELL_H: f32 = 40.0;
const ATLAS_W: f32 = COLS as f32 * CELL_W;
const ATLAS_H: f32 = ROWS as f32 * CELL_H;

/// Avanço horizontal por glifo ASCII `32..=127` (medido na rasterização 26pt).
const ADVANCES: [f32; 96] = [
    7.0, 7.0, 12.0, 13.0, 12.0, 13.0, 18.0, 7.0, 9.0, 9.0, 13.0, 13.0, 7.0, 7.0, 7.0, 7.0,
    13.0, 13.0, 13.0, 13.0, 13.0, 13.0, 13.0, 13.0, 13.0, 13.0, 7.0, 7.0, 13.0, 13.0, 13.0, 9.0,
    26.0, 16.0, 16.0, 14.0, 17.0, 14.0, 13.0, 16.0, 17.0, 7.0, 10.0, 15.0, 13.0, 22.0, 17.0, 18.0,
    14.0, 18.0, 15.0, 14.0, 14.0, 17.0, 15.0, 24.0, 15.0, 14.0, 13.0, 9.0, 7.0, 9.0, 13.0, 13.0,
    7.0, 13.0, 14.0, 12.0, 14.0, 13.0, 9.0, 14.0, 14.0, 7.0, 7.0, 13.0, 7.0, 22.0, 14.0, 15.0,
    15.0, 14.0, 10.0, 11.0, 9.0, 14.0, 13.0, 20.0, 13.0, 13.0, 11.0, 9.0, 7.0, 9.0, 13.0, 7.0,
];

#[inline]
fn fold_ascii(ch: char) -> u8 {
    let mapped = match ch {
        'Á' | 'À' | 'Â' | 'Ã' | 'Ä' => 'A',
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'É' | 'È' | 'Ê' | 'Ë' => 'E',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'Í' | 'Ì' | 'Î' | 'Ï' => 'I',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => 'O',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'Ú' | 'Ù' | 'Û' | 'Ü' => 'U',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'Ç' => 'C',
        'ç' => 'c',
        '—' | '–' => '-',
        '×' => 'x',
        other => other,
    };
    let code = mapped as u32;
    if (32..=126).contains(&code) {
        code as u8
    } else {
        b'?'
    }
}

/// Fator de conversão do parâmetro legado `px` (altura cap ~7.8*px) para o atlas 32x40.
#[inline]
fn font_scale(px: f32) -> f32 {
    (px * 0.42).max(0.32)
}

pub fn measure_text_px(text: &str, px: f32) -> f32 {
    let s = font_scale(px);
    let mut w = 0.0f32;
    for ch in text.chars() {
        let code = fold_ascii(ch);
        let idx = (code - 32) as usize;
        w += ADVANCES[idx] * s * 0.96;
    }
    w
}

pub fn draw_text(hud: &mut HudBuilder, x: f32, y: f32, px: f32, text: &str, color: [f32; 4]) {
    let s = font_scale(px);
    let mut cx = x;
    let cell_w_px = CELL_W * s;
    let cell_h_px = CELL_H * s;
    // Alinha o topo das letras maiúsculas com `y` (mantendo 100% de compatibilidade com todos os botões/cards)
    let gy = y - 10.2 * s;

    for ch in text.chars() {
        let code = fold_ascii(ch);
        let idx = (code - 32) as usize;
        if code != b' ' {
            let col = (idx as u32) % COLS;
            let row = (idx as u32) / COLS;
            // Pequena margem interna de 0.25 texel evita sangramento bilinear nas bordas de célula
            let u0 = (col as f32 * CELL_W + 0.25) / ATLAS_W;
            let v0 = (row as f32 * CELL_H + 0.25) / ATLAS_H;
            let u1 = ((col + 1) as f32 * CELL_W - 0.25) / ATLAS_W;
            let v1 = ((row + 1) as f32 * CELL_H - 0.25) / ATLAS_H;
            hud.glyph_px(cx - 2.6 * s, gy, cell_w_px, cell_h_px, [u0, v0, u1, v1], color);
        }
        cx += ADVANCES[idx] * s * 0.96;
    }
}

pub fn draw_text_centered(
    hud: &mut HudBuilder,
    center_x: f32,
    y: f32,
    px: f32,
    text: &str,
    color: [f32; 4],
) {
    let w = measure_text_px(text, px);
    draw_text(hud, center_x - w * 0.5, y, px, text, color);
}
