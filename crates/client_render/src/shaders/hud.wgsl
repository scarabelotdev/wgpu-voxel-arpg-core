// UI & HUD 2D AAA na GPU (Vidro Escuro Translúcido SDF + Filetes Dourados + Logo Ilustrado + Atlas de Ícones 16x16).

@group(0) @binding(0)
var logo_tex: texture_2d<f32>;
@group(0) @binding(1)
var icon_tex: texture_2d<f32>;
@group(0) @binding(2)
var linear_sampler: sampler;
@group(0) @binding(3)
var nearest_sampler: sampler;
@group(0) @binding(4)
var font_tex: texture_2d<f32>;

struct HudIn {
    @location(0) pos: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
    @location(3) border_color: vec4<f32>,
    @location(4) params: vec4<f32>, // x = mode (0=grad/flat, 1=glass panel SDF, 2=logo, 3=icon, 4=pill/slot SDF), y=w_px, z=h_px, w=radius_px
};

struct HudOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) border_color: vec4<f32>,
    @location(3) params: vec4<f32>,
};

@vertex
fn vs_hud(in: HudIn) -> HudOut {
    var out: HudOut;
    out.clip_pos = vec4<f32>(in.pos, 0.0, 1.0);
    out.uv = in.uv;
    out.color = in.color;
    out.border_color = in.border_color;
    out.params = in.params;
    return out;
}

fn sd_rounded_box(p: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - b + vec2<f32>(r, r);
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2<f32>(0.0, 0.0))) - r;
}

fn ui_grain(p: vec2<f32>) -> f32 {
    let h = fract(sin(dot(floor(p), vec2<f32>(12.9898, 78.233))) * 43758.5453);
    return (h - 0.5) * 0.022;
}

@fragment
fn fs_hud(in: HudOut) -> @location(0) vec4<f32> {
    let mode = i32(in.params.x + 0.5);

    // Modo 0: Retângulo flat ou gradiente vertical suave (barras de vida/mana, fonte, scrim lateral)
    if (mode == 0) {
        return mix(in.color, in.border_color, clamp(in.uv.y, 0.0, 1.0));
    }

    // Modo 2: Logo ilustrado VoxelCore flutuando limpo com transparência real
    if (mode == 2) {
        let s = textureSample(logo_tex, linear_sampler, in.uv);
        return vec4<f32>(s.rgb * in.color.rgb, s.a * in.color.a);
    }

    // Modo 3: Atlas de ícones pixel-art 16x16 ultra-nítidos (nearest)
    if (mode == 3) {
        let s = textureSample(icon_tex, nearest_sampler, in.uv);
        return vec4<f32>(s.rgb * in.color.rgb, s.a * in.color.a);
    }

    // Modo 5: Atlas de Tipografia Anti-Aliased GPU (Candara Bold + sombra/halo limpo em 1 quad por letra!)
    if (mode == 5) {
        let s = textureSample(font_tex, linear_sampler, in.uv);
        let fill_a = s.r;
        let shadow_a = s.a * 0.86;
        let combined_a = clamp(fill_a + shadow_a * (1.0 - fill_a), 0.0, 1.0);
        let out_a = combined_a * in.color.a;
        if (out_a <= 0.005) {
            discard;
        }
        let sh_rgb = vec3<f32>(0.04, 0.026, 0.016);
        let t = clamp(fill_a / max(combined_a, 0.001), 0.0, 1.0);
        let out_rgb = mix(sh_rgb, in.color.rgb, t);
        return vec4<f32>(out_rgb, out_a);
    }

    // Modos 1 (Painel Vidro Fantasia SDF) & 4 (Botão/Slot arredondado SDF)
    let size = max(in.params.yz, vec2<f32>(4.0, 4.0));
    let shadow_pad = select(4.0, 10.0, mode == 1);
    let total_size = size + vec2<f32>(shadow_pad * 2.0, shadow_pad * 2.0);
    let local_px = (in.uv - vec2<f32>(0.5, 0.5)) * total_size;
    let half_box = size * 0.5;
    let radius = clamp(in.params.w, 2.0, min(half_box.x, half_box.y) - 0.5);

    let d = sd_rounded_box(local_px, half_box, radius);
    let d_shadow = sd_rounded_box(local_px - vec2<f32>(0.0, select(2.0, 5.0, mode == 1)), half_box, radius);

    // Sombra suave projetada fora do painel/botão
    let shadow_spread = select(4.0, 10.0, mode == 1);
    let shadow_alpha = (1.0 - smoothstep(-1.0, shadow_spread, d_shadow)) * select(0.32, 0.46, mode == 1);

    // Máscara anti-aliased do corpo principal
    let body_mask = 1.0 - smoothstep(-0.75, 0.75, d);
    if (body_mask <= 0.001 && shadow_alpha <= 0.001) {
        discard;
    }

    // Coordenada normalizada 0..1 dentro da caixa
    let ny = clamp((local_px.y + half_box.y) / size.y, 0.0, 1.0);
    let nx = clamp((local_px.x + half_box.x) / size.x, 0.0, 1.0);

    // Gradiente Warm Fantasy Craft (madeira escura / obsidiana quente + brilho dourado diagonal sutil + micro-textura)
    let top_lift = (1.0 - ny) * select(0.072, 0.068, mode == 1);
    let diag_sheen = smoothstep(0.70, 0.0, abs((nx * 0.72 + ny * 0.48) - 0.34)) * select(0.038, 0.032, mode == 1);
    let grain = ui_grain(local_px + half_box);
    var fill_rgb = in.color.rgb
        + vec3<f32>(top_lift * 1.06, top_lift * 0.94, top_lift * 0.78)
        + vec3<f32>(diag_sheen * 1.10, diag_sheen * 0.94, diag_sheen * 0.68)
        + vec3<f32>(grain);

    // Chanfro luminoso quente no topo interno + filete interno bronze para painéis (mode == 1)
    let inner_bevel = smoothstep(-3.0, -1.0, d) * (1.0 - smoothstep(-1.0, 0.0, d)) * (1.0 - ny);
    fill_rgb += vec3<f32>(1.0, 0.88, 0.62) * inner_bevel * select(0.18, 0.20, mode == 1);
    if (mode == 1) {
        let inner_ring = smoothstep(-6.2, -5.2, d) * (1.0 - smoothstep(-5.2, -4.2, d));
        fill_rgb = mix(fill_rgb, in.border_color.rgb * 0.65, inner_ring * 0.24 * in.border_color.a);
    }

    // Borda fina anti-aliased com brilho metálico bronze/dourado
    let border_w = select(1.45, 1.85, mode == 1);
    let rim = smoothstep(-(border_w + 0.9), -border_w, d) * body_mask;
    let rim_col = in.border_color.rgb * (0.84 + 0.28 * (1.0 - ny));
    let final_rgb = mix(fill_rgb, rim_col, rim * in.border_color.a);
    let final_a = clamp(in.color.a + rim * 0.25 * in.border_color.a, 0.0, 1.0);

    // Compõe corpo sobre sombra projetada
    let out_a = final_a * body_mask + shadow_alpha * (1.0 - final_a * body_mask);
    let out_rgb = (final_rgb * final_a * body_mask) / max(out_a, 0.0001);
    return vec4<f32>(out_rgb, out_a);
}
