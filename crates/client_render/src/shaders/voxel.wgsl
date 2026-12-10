// Shader de Terreno Cozy Pixel-Art 8x8 — Voxel ARPG Core (8 bytes/vértice, zero arquivo de textura!).
// Texturas pixel-art 8x8 procedurais estilo Minecraft/Terraria (grama fofa, terra com pedrinhas,
// pedra com tijolos/fissuras, musgo, casca de árvore, folhas com profundidade, chapéu de cogumelo com pintinhas,
// minérios cintilantes), sombra de contato, Shadow Map PCF 3x3, Rim-Light dourado e neblina limpa!

struct FrameUniforms {
    view_proj: mat4x4<f32>,
    inv_view_proj: mat4x4<f32>,
    light_view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
    sun_dir: vec4<f32>,
    sky_color: vec4<f32>,
    flags: vec4<f32>,
    held_light_pos: vec4<f32>,
    held_light_color: vec4<f32>,
    player_pos: vec4<f32>,
    dyn_lights_pos: array<vec4<f32>, 3>,
    dyn_lights_col: array<vec4<f32>, 3>,
    biome_atmo: vec4<f32>,
};

struct ChunkUniforms {
    origin: vec4<f32>,
};

@group(0) @binding(0)
var<uniform> frame: FrameUniforms;

@group(0) @binding(1)
var shadow_map: texture_depth_2d;

@group(0) @binding(2)
var shadow_sampler: sampler_comparison;

@group(1) @binding(0)
var<uniform> chunk: ChunkUniforms;

struct VertexIn {
    @location(0) word0: u32,
    @location(1) word1: u32,
};

struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec3<f32>,
    @location(3) voxel_rgb: vec3<f32>,
    @location(4) sky_ao_em_tag: vec4<f32>, // x = sky, y = ao, z = emissive, w = material_tag
    @location(5) chunk_fade: f32,
};

fn decode_normal(dir: u32) -> vec3<f32> {
    switch dir {
        case 0u: { return vec3<f32>( 1.0,  0.0,  0.0); }
        case 1u: { return vec3<f32>(-1.0,  0.0,  0.0); }
        case 2u: { return vec3<f32>( 0.0,  1.0,  0.0); }
        case 3u: { return vec3<f32>( 0.0, -1.0,  0.0); }
        case 4u: { return vec3<f32>( 0.0,  0.0,  1.0); }
        default: { return vec3<f32>( 0.0,  0.0, -1.0); }
    }
}

fn unpack_rgb565(packed: u32) -> vec3<f32> {
    let r = f32((packed >> 11u) & 31u) / 31.0;
    let g = f32((packed >> 5u) & 63u) / 63.0;
    let b = f32(packed & 31u) / 31.0;
    return vec3<f32>(r, g, b);
}

fn hash3(p: vec3<f32>) -> f32 {
    var q = fract(p * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

fn hash2(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

@vertex
fn vs_main(in: VertexIn) -> VertexOut {
    let lx = f32(in.word0 & 63u);
    let ly = f32((in.word0 >> 6u) & 63u);
    let lz = f32((in.word0 >> 12u) & 63u);
    let normal_dir = (in.word0 >> 18u) & 7u;
    let ao_bits = (in.word0 >> 21u) & 3u;
    let emissive = f32((in.word0 >> 23u) & 1u);
    let mat_tag = f32((in.word0 >> 24u) & 255u);

    let light_r = f32(in.word1 & 15u) / 15.0;
    let light_g = f32((in.word1 >> 4u) & 15u) / 15.0;
    let light_b = f32((in.word1 >> 8u) & 15u) / 15.0;
    let sky = f32((in.word1 >> 12u) & 15u) / 15.0;
    let color = unpack_rgb565((in.word1 >> 16u) & 65535u);

    // Ambient Occlusion esculpida (cria volume 3D real nos cantos, degraus e copas sem nunca ficar preto!)
    var ao = 1.0;
    if (ao_bits == 0u) { ao = 0.54; }
    else if (ao_bits == 1u) { ao = 0.74; }
    else if (ao_bits == 2u) { ao = 0.90; }

    let world_pos = chunk.origin.xyz + vec3<f32>(lx, ly, lz);
    let normal = decode_normal(normal_dir);

    var out: VertexOut;
    out.clip_pos = frame.view_proj * vec4<f32>(world_pos, 1.0);
    out.world_pos = world_pos;
    out.normal = normal;
    out.color = color;
    out.voxel_rgb = vec3<f32>(light_r, light_g, light_b);
    out.sky_ao_em_tag = vec4<f32>(sky, ao, emissive, mat_tag);
    out.chunk_fade = smoothstep(0.0, 1.0, chunk.origin.w);
    return out;
}

fn sample_shadow(world_pos: vec3<f32>, normal: vec3<f32>) -> f32 {
    let biased = world_pos + normal * 0.08 + frame.sun_dir.xyz * 0.06;
    let lpos = frame.light_view_proj * vec4<f32>(biased, 1.0);
    let ndc = lpos.xyz / lpos.w;
    let uv = vec2<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
    if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0 || ndc.z < 0.0 || ndc.z > 1.0) {
        return 1.0;
    }
    let texel = 1.0 / 2048.0;
    var vis = 0.0;
    for (var dx = -1; dx <= 1; dx = dx + 1) {
        for (var dy = -1; dy <= 1; dy = dy + 1) {
            let offset = vec2<f32>(f32(dx), f32(dy)) * texel;
            vis += textureSampleCompare(shadow_map, shadow_sampler, uv + offset, ndc.z - 0.0014);
        }
    }
    return vis / 9.0;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let n = normalize(in.normal);
    let sun_dir = normalize(frame.sun_dir.xyz);
    let day_factor = frame.sun_dir.w;
    let view_vec = frame.camera_pos.xyz - in.world_pos;
    let dist = length(view_vec);
    let view_dir = view_vec / max(dist, 0.001);

    let sky = in.sky_ao_em_tag.x;
    let ao = in.sky_ao_em_tag.y;
    let emissive = in.sky_ao_em_tag.z;
    let mat_tag = u32(in.sky_ao_em_tag.w + 0.5);

    // === CUBE WORLD MODERN VOXEL SHADING (limpo, vibrante, variação tonal por voxel + micro-bevel macio) ===
    let p_in = in.world_pos - n * 0.015;
    let vcoord = floor(p_in);
    let local_p = fract(p_in);
    var face_uv: vec2<f32>;
    if (abs(n.y) > 0.5) {
        face_uv = local_p.xz;
    } else if (abs(n.x) > 0.5) {
        face_uv = vec2<f32>(local_p.z, local_p.y);
    } else {
        face_uv = vec2<f32>(local_p.x, local_p.y);
    }

    // Grade Pixel-Art Hytale 16x16 artesanal (Early-Z 100% preservado na HD 630!)
    let cell4 = floor(face_uv * 4.0);
    let cell16 = floor(face_uv * 16.0);
    let blk_h = hash3(vcoord);
    let blk_h2 = hash3(vcoord + vec3<f32>(19.3, 7.1, 31.7));
    let px16 = hash2(cell16 + vcoord.xz * 13.0 + vec2<f32>(vcoord.y * 7.0, vcoord.y * 11.0));
    let px16_b = hash2(cell16 * 0.5 + vcoord.xz * 5.0 + vec2<f32>(3.1, 9.7));

    // Micro-bevel Hytale nas bordas de cada voxel (highlight fino no topo, vinco limpo na base)
    let edge_d = min(min(face_uv.x, 1.0 - face_uv.x), min(face_uv.y, 1.0 - face_uv.y));
    let bevel_mask = 1.0 - smoothstep(0.02, 0.085, edge_d);
    let bevel_dir = select(-0.075, 0.048, (face_uv.y > 0.5 || face_uv.x < 0.12));

    var albedo = in.color;
    // Variação tonal orgânica por bloco + granulação artesanal 16x16
    var shade = 0.93 + 0.10 * blk_h + (px16 - 0.5) * 0.07 + bevel_mask * bevel_dir;

    if (mat_tag == 1u) {
        // 1) GRAMA HYTALE 16x16: esmeralda profundo e vivo (ZERO verde-limão lavado!), tufinhos 16x16 no topo e franja irregular na lateral!
        let meadow = sin(in.world_pos.x * 0.032 + in.world_pos.z * 0.018) * cos(in.world_pos.z * 0.032) * 0.5 + 0.5;
        let wind_patch = sin(in.world_pos.x * 0.12 + in.world_pos.z * 0.08 - frame.flags.w * 1.15) * 0.5 + 0.5;
        let g_base = mix(vec3<f32>(0.21, 0.54, 0.22), vec3<f32>(0.36, 0.66, 0.23), meadow);
        let blade_fleck = select(select(1.0, 0.88, px16 < 0.22), 1.12, px16 > 0.80);
        let g_wind = mix(g_base, g_base * vec3<f32>(1.12, 1.08, 0.90), smoothstep(0.60, 0.98, wind_patch) * 0.34);
        if (n.y > 0.5) {
            albedo = g_wind * blade_fleck * (0.95 + 0.08 * blk_h2);
        } else if (abs(n.y) < 0.5) {
            // Franja pixel-art 16x16 irregular pendendo sobre terra artesanal com pedrinhas!
            let col_h = hash2(vec2<f32>(cell16.x + vcoord.x * 16.0 + vcoord.z * 23.0, vcoord.y));
            let lip = 0.62 + floor(col_h * 4.0) * 0.0625;
            if (face_uv.y >= lip) {
                let edge_dark = select(1.0, 0.84, face_uv.y < lip + 0.065);
                albedo = g_base * blade_fleck * edge_dark;
            } else {
                let pebble = select(1.0, 1.24, px16 > 0.90 && px16_b > 0.55);
                let clod = select(1.0, 0.85, px16 < 0.18);
                let soil_band = mix(0.86, 1.04, smoothstep(0.0, 0.62, face_uv.y));
                albedo = vec3<f32>(0.48, 0.31, 0.19) * soil_band * pebble * clod;
            }
        } else {
            albedo = vec3<f32>(0.40, 0.26, 0.16);
        }
    } else if (mat_tag == 2u) {
        // 2) NEVE ALPINA HYTALE 16x16: cobertura pixel-art sobre rocha azulada
        if (abs(n.y) < 0.5) {
            let col_h = hash2(vec2<f32>(cell16.x + vcoord.x * 16.0, vcoord.z * 7.0));
            let lip = 0.64 + floor(col_h * 4.0) * 0.0625;
            if (face_uv.y >= lip) {
                albedo = vec3<f32>(0.90, 0.94, 0.99) * select(1.0, 1.06, px16 > 0.82);
            } else {
                albedo = vec3<f32>(0.44, 0.49, 0.58) * (0.92 + 0.12 * px16);
            }
        } else {
            let sparkle = select(1.0, 1.08, px16 > 0.92);
            albedo = vec3<f32>(0.90, 0.95, 1.0) * sparkle;
        }
    } else if (mat_tag == 3u) {
        // 3) FOLHAS HYTALE 16x16: clusters folhosos desenhados em 3 tons de profundidade (zero cubo liso!)
        let canopy_wave = sin(vcoord.x * 0.22 + vcoord.z * 0.19 + vcoord.y * 0.28) * 0.5 + 0.5;
        let leaf_base = mix(vec3<f32>(0.15, 0.48, 0.20), vec3<f32>(0.34, 0.66, 0.22), canopy_wave);
        let cluster = floor(hash2(floor(face_uv * 8.0) + vcoord.xz * 7.0 + vec2<f32>(vcoord.y * 5.0, 0.0)) * 3.0);
        let c_mul = select(select(0.80, 1.00, cluster > 0.5), 1.16, cluster > 1.5);
        let top_warm = select(1.0, 1.10, n.y > 0.5);
        let bot_cool = select(1.0, 0.78, n.y < -0.5);
        albedo = leaf_base * c_mul * top_warm * bot_cool;
    } else if (mat_tag == 4u) {
        // 4) TERRA HYTALE 16x16 com torrões e pedrinhas
        let pebble = select(1.0, 1.22, px16 > 0.91);
        let clod = select(1.0, 0.84, px16 < 0.20);
        albedo = vec3<f32>(0.47, 0.31, 0.19) * pebble * clod;
    } else if (mat_tag == 5u) {
        // 5) ROCHA NATURAL ESTRATIFICADA DE MONTANHA & RAVINA 16x16 (camadas geológicas + fraturas naturais — ZERO parede de tijolinho!)
        let strata_wave = in.world_pos.y * 0.42
            + sin(in.world_pos.x * 0.085 + in.world_pos.z * 0.065) * 1.15
            + cos(in.world_pos.z * 0.11 - in.world_pos.x * 0.045) * 0.65;
        let band_i = i32(floor(strata_wave)) & 3;
        var rock_tint = vec3<f32>(0.50, 0.52, 0.56);
        if (band_i == 1) {
            rock_tint = vec3<f32>(0.44, 0.46, 0.51);
        } else if (band_i == 2) {
            rock_tint = vec3<f32>(0.56, 0.55, 0.54);
        } else if (band_i == 3) {
            rock_tint = vec3<f32>(0.40, 0.43, 0.48);
        }
        // Fraturas diagonais sutis + granulação mineral 16x16
        let crack_p = fract((cell16.x * 0.08 + cell16.y * 0.14) + blk_h * 3.7);
        let crack = select(1.0, 0.78, crack_p < 0.09 && px16 < 0.55);
        let mineral = select(select(1.0, 0.88, px16 < 0.22), 1.12, px16 > 0.84);
        let top_weath = select(vec3<f32>(1.0), vec3<f32>(1.05, 1.07, 1.02), n.y > 0.5);
        albedo = rock_tint * top_weath * crack * mineral;
    } else if (mat_tag == 6u) {
        // 6) AREIA DOURADA 16x16: ondas suaves + grãos brilhantes
        let ripple = sin((in.world_pos.x + in.world_pos.z * 0.55) * 1.9 + floor(face_uv.y * 8.0) * 0.35) * 0.045;
        let grain = select(1.0, 1.09, px16 > 0.88);
        albedo = in.color * (0.95 + 0.06 * blk_h2 + ripple) * grain;
    } else if (mat_tag == 7u) {
        // 7) MADEIRA / CASCA HYTALE 16x16: fibras verticais esculpidas em casca real (ZERO bolinhas de queijo suíço!)
        if (abs(n.y) > 0.5) {
            let d_ring = max(abs(face_uv.x - 0.5), abs(face_uv.y - 0.5));
            let ring_i = u32(floor(d_ring * 14.0)) % 2u;
            let ring = select(0.88, 1.06, ring_i == 0u);
            albedo = in.color * vec3<f32>(1.10, 0.98, 0.82) * ring;
        } else {
            let col_s = hash2(vec2<f32>(cell16.x + vcoord.x * 16.0 + vcoord.z * 9.0, floor(cell16.y / 4.0) + vcoord.y * 4.0));
            let groove = select(select(1.00, 0.76, col_s < 0.26), 1.12, col_s > 0.76);
            let streak = select(1.0, 0.86, (u32(cell16.x) % 4u) == 0u && px16 < 0.55);
            albedo = in.color * vec3<f32>(0.90, 0.82, 0.72) * groove * streak;
        }
    } else if (mat_tag == 8u) {
        // 8) PEDRA MUSGOSA DE CASTELO/RUÍNA 16x16: alvenaria com musgo esmeralda descendo das quinas!
        let row4 = u32(floor(cell16.y / 4.0));
        let bx16 = (u32(cell16.x) + (row4 % 2u) * 4u) % 8u;
        let by16 = u32(cell16.y) % 4u;
        let is_mortar = (by16 == 0u || bx16 == 0u);
        let stone_c = vec3<f32>(0.50, 0.51, 0.49) * select(0.96 + 0.08 * px16, 0.72, is_mortar);
        let moss_col = hash2(vec2<f32>(cell16.x + vcoord.x * 16.0, vcoord.z * 7.0));
        let moss_mask = select(0.0, 1.0, face_uv.y > 0.52 + moss_col * 0.34 || (is_mortar && px16 > 0.45));
        let moss_c = vec3<f32>(0.24, 0.54, 0.25) * (0.90 + 0.18 * px16);
        albedo = mix(stone_c, moss_c, moss_mask * 0.85);
    } else if (mat_tag == 9u) {
        // 9) CEREJEIRA SAKURA HYTALE 16x16: flores rosa em clusters desenhados!
        let sw = sin(vcoord.x * 0.25 + vcoord.z * 0.22 + vcoord.y * 0.30) * 0.5 + 0.5;
        let blossom_c = mix(vec3<f32>(0.80, 0.38, 0.56), vec3<f32>(0.98, 0.68, 0.80), sw);
        let cl = select(select(0.86, 1.0, px16_b > 0.3), 1.12, px16 > 0.75);
        albedo = blossom_c * cl * select(1.0, 1.06, n.y > 0.5) * select(1.0, 0.82, n.y < -0.5);
    } else if (mat_tag == 10u) {
        // 10) CHAPÉU DE COGUMELO GIGANTE: magenta aveludado com bolinhas creme limpas!
        let spot_d = length(face_uv - vec2<f32>(0.34, 0.36));
        let spot_d2 = length(face_uv - vec2<f32>(0.74, 0.70));
        if (spot_d < 0.16 || spot_d2 < 0.13) {
            albedo = vec3<f32>(0.96, 0.91, 0.85);
        } else {
            albedo = in.color * (0.96 + 0.08 * blk_h2);
        }
    } else if (mat_tag == 11u) {
        // 11) MUSGO DO BOSQUE DE COGUMELOS: turquesa suave com borda limpa
        if (abs(n.y) < 0.5 && face_uv.y < 0.66) {
            albedo = vec3<f32>(0.38, 0.30, 0.28) * (0.95 + 0.08 * blk_h2);
        } else {
            albedo = in.color * (0.95 + 0.10 * blk_h2);
        }
    } else if (mat_tag == 12u) {
        // 12) MINÉRIOS (Cobre / Ferro): cristais metálicos limpos incrustados em rocha suave!
        let c1 = length(face_uv - vec2<f32>(0.32, 0.38));
        let c2 = length(face_uv - vec2<f32>(0.68, 0.64));
        let is_vein = (c1 < 0.17 || c2 < 0.14);
        albedo = select(vec3<f32>(0.52, 0.54, 0.58) * (0.95 + 0.08 * blk_h), in.color * 1.18, is_vein);
    } else if (mat_tag == 13u) {
        // 13) OBSIDIANA / OURO RÚNICO: blocos lapidados com moldura chanfrada brilhante!
        albedo = in.color * (0.96 + 0.08 * blk_h2 - bevel_mask * 0.08);
    } else if (mat_tag == 14u) {
        // 14) GRAMA DE OUTONO CUBE WORLD: dourado-âmbar limpo com franja em degrau!
        let meadow = sin(in.world_pos.x * 0.042) * cos(in.world_pos.z * 0.042) * 0.5 + 0.5;
        let a_base = mix(vec3<f32>(0.80, 0.55, 0.20), vec3<f32>(0.92, 0.68, 0.26), meadow);
        if (n.y > 0.5) {
            albedo = a_base * (0.97 + 0.06 * blk_h2);
        } else if (abs(n.y) < 0.5) {
            let lip = 0.68 + floor(hash2(vec2<f32>(cell4.x + vcoord.x * 3.0, vcoord.z)) * 2.0) * 0.08;
            if (face_uv.y >= lip) {
                albedo = a_base;
            } else {
                albedo = vec3<f32>(0.50, 0.34, 0.22);
            }
        } else {
            albedo = vec3<f32>(0.46, 0.31, 0.20);
        }
    } else if (mat_tag == 15u) {
        // 15) FOLHAS DE OUTONO (Maple): carmesim, laranja e ouro limpos em degradê!
        let shift = sin(vcoord.x * 0.26 + vcoord.z * 0.22 + vcoord.y * 0.32) * 0.5 + 0.5;
        let maple_c = mix(vec3<f32>(0.86, 0.28, 0.16), vec3<f32>(0.98, 0.64, 0.18), shift);
        albedo = maple_c * select(1.0, 1.07, n.y > 0.5) * select(1.0, 0.85, n.y < -0.5);
    } else if (mat_tag == 16u) {
        // 16) BAMBU JADE LIMPO: colmo liso com anel de nó elegante!
        if (abs(n.y) > 0.5) {
            albedo = vec3<f32>(0.46, 0.76, 0.36);
        } else {
            let is_node = (face_uv.y < 0.12 || face_uv.y > 0.88);
            albedo = select(vec3<f32>(0.34, 0.68, 0.30) * (0.96 + 0.08 * blk_h2), vec3<f32>(0.62, 0.80, 0.44), is_node);
        }
    } else if (mat_tag == 17u) {
        // 17) TORII VERMELHO LAQUEADO LIMPO
        albedo = vec3<f32>(0.80, 0.18, 0.16) * (0.96 + 0.06 * blk_h2);
    } else if (mat_tag == 18u) {
        // 18) PALHA / TELHADO QUENTE: listras sutis de telha/palha
        let weave = select(0.95, 1.05, (u32(cell4.y) % 2u) == 0u);
        albedo = in.color * weave * (0.96 + 0.06 * blk_h2);
    } else if (mat_tag == 19u) {
        // 19) MUSGO DE PÂNTANO & SELVA HYTALE: manchas orgânicas de turfa úmida + musgo esmeralda + ondas de vento!
        let moss_patch = sin(in.world_pos.x * 0.075 + in.world_pos.z * 0.055) * cos(in.world_pos.z * 0.065 - in.world_pos.x * 0.03) * 0.5 + 0.5;
        let wind_p = sin(in.world_pos.x * 0.13 + in.world_pos.z * 0.09 - frame.flags.w * 1.1) * 0.5 + 0.5;
        let dark_peat = in.color * vec3<f32>(0.68, 0.72, 0.62);
        let lush_moss = in.color * vec3<f32>(1.08, 1.16, 0.92);
        var g_col = mix(dark_peat, lush_moss, smoothstep(0.22, 0.78, moss_patch));
        g_col = mix(g_col, g_col * vec3<f32>(1.10, 1.08, 0.88), smoothstep(0.62, 0.98, wind_p) * 0.32);
        if (n.y > 0.5) {
            albedo = g_col * (0.93 + 0.12 * blk_h2);
        } else if (abs(n.y) < 0.5) {
            let lip = 0.64 + floor(hash2(vec2<f32>(cell4.x + vcoord.x * 3.0, vcoord.z)) * 2.0) * 0.09;
            if (face_uv.y >= lip) {
                albedo = g_col * 0.94;
            } else {
                let mud_band = mix(0.84, 1.06, smoothstep(0.0, 0.65, face_uv.y));
                albedo = vec3<f32>(0.34, 0.25, 0.18) * mud_band;
            }
        } else {
            albedo = vec3<f32>(0.30, 0.22, 0.16);
        }
    } else if (mat_tag == 20u) {
        // 20) GELO GLACIAL CRISTALINO: brilho diagonal suave e vítreo
        let sheen = smoothstep(0.08, 0.0, abs(fract(face_uv.x + face_uv.y * 0.8) - 0.5));
        albedo = in.color * (0.96 + 0.16 * sheen + 0.05 * blk_h2);
    } else if (mat_tag == 21u) {
        // 21) TERRACOTA ESTRATIFICADA LIMPA: camadas horizontais de cânion!
        let band = i32(floor(in.world_pos.y * 0.45)) % 4;
        var strata = in.color;
        if (band == 1 || band == -3) { strata = vec3<f32>(0.88, 0.56, 0.32); }
        else if (band == 2 || band == -2) { strata = vec3<f32>(0.68, 0.30, 0.22); }
        else if (band == 3 || band == -1) { strata = vec3<f32>(0.84, 0.70, 0.46); }
        albedo = strata * (0.96 + 0.06 * blk_h2);
    } else {
        albedo = in.color * (0.96 + 0.07 * blk_h2);
    }

    let base_color = albedo * shade;
    let rain = frame.player_pos.w;

    // === ILUMINAÇÃO SOLAR DIAGONAL (Hytale × Zelda BoTW × Valheim — sombras longas reais, ZERO estouro branco-menta!) ===
    let ndl_raw = dot(n, sun_dir);
    let ndl = max(ndl_raw, 0.0);
    let wrap_ndl = clamp(ndl_raw * 0.5 + 0.5, 0.0, 1.0);
    var shadow = 1.0;
    if (frame.flags.x > 0.5 && ndl > 0.01 && day_factor > 0.14) {
        // Sombra REAL das copas e colinas (0.08 na sombra -> só luz celeste fria ilumina dentro da sombra, criando volume épico!)
        shadow = mix(0.08, 1.0, sample_shadow(in.world_pos, n));
    }

    // Sombras suaves das nuvens 3D deslizando pelo terreno ensolarado!
    if (day_factor > 0.25 && sky > 0.55) {
        let cp = in.world_pos.xz * 0.015 + vec2<f32>(frame.flags.w * 0.030, frame.flags.w * 0.010);
        let cw = sin(cp.x) * cos(cp.y);
        let cloud_sh = smoothstep(0.32, 0.84, cw) * (0.20 + rain * 0.14) * day_factor;
        shadow *= (1.0 - cloud_sh);
    }

    // Sombra de contato circular suave ("blob shadow") sob o herói (funciona tanto no LOW quanto no HIGH!)
    var contact_shadow = 1.0;
    if (n.y > 0.5) {
        let dy = frame.player_pos.y - in.world_pos.y;
        if (dy > -0.25 && dy < 7.5) {
            let d_xz = length(in.world_pos.xz - frame.player_pos.xz);
            let r = 0.98 + max(dy, 0.0) * 0.10;
            let height_fade = clamp(1.0 - max(dy, 0.0) / 9.0, 0.0, 1.0);
            let blob = smoothstep(r, r * 0.14, d_xz) * height_fade * 0.44;
            contact_shadow = 1.0 - blob;
        }
    }

    let sunset = clamp(1.0 - abs(day_factor - 0.50) * 2.5, 0.0, 1.0);
    let night_w = clamp(1.0 - (day_factor - 0.10) * 2.2, 0.0, 1.0);
    let hemi = mix(0.56, 1.06, n.y * 0.5 + 0.5);
    // Escultura direcional nítida (diferencia topo, faces X e faces Z mesmo na sombra!)
    let face_sculpt = select(select(0.91, 0.82, abs(n.x) > 0.5), 1.05, n.y > 0.5);

    // Preenchimento celeste colorido pela atmosfera do bioma (sombra fria e rica que NUNCA fica preta nem cinza-lavada!)
    let moon_dir = normalize(vec3<f32>(-sun_dir.x, 0.62, -sun_dir.z));
    let moon_ndl = clamp(dot(n, moon_dir) * 0.5 + 0.5, 0.0, 1.0);
    let atmo_fill = mix(vec3<f32>(0.42, 0.62, 0.92), frame.biome_atmo.rgb * 0.95 + vec3<f32>(0.08, 0.10, 0.16), 0.42);
    let ambient_base = mix(vec3<f32>(0.10, 0.14, 0.25), vec3<f32>(0.05, 0.07, 0.12), day_factor) * hemi;
    let moon_key = vec3<f32>(0.24, 0.35, 0.58) * (0.38 + 0.62 * moon_ndl) * (sky * night_w * 0.78);

    let sky_fill = mix(vec3<f32>(0.15, 0.23, 0.42), atmo_fill, day_factor) * (0.36 * hemi);
    let sun_day = vec3<f32>(1.26, 1.12, 0.88);
    let sun_gold = vec3<f32>(1.44, 0.84, 0.40);
    let sun_tint = mix(sun_day, sun_gold, sunset * 0.70);
    let sun_key = sun_tint * ((1.04 * ndl * shadow + 0.05 * wrap_ndl * shadow) * (1.0 - rain * 0.28));
    let sky_light = (sky_fill + sun_key) * (sky * day_factor) + moon_key;

    // REGRA DE OURO ANTI-ESTOURO: luz local (tochas/lanternas/cristais) domina 100% na sombra/caverna/noite,
    // mas recua suavemente sob sol direto (evita somar 1.5+1.5=3.0 branco-menta estourado no chão de dia!).
    let sun_direct_occ = clamp(sky * day_factor * (0.32 + 0.68 * ndl * shadow), 0.0, 1.0);
    let local_day_damp = mix(1.0, 0.18, sun_direct_occ);
    let l_raw = in.voxel_rgb;
    let l_peak = max(l_raw.r, max(l_raw.g, l_raw.b));
    let l_warm = vec3<f32>(l_peak * 1.00, l_peak * 0.88, l_peak * 0.68);
    let l_clean = mix(l_raw, l_warm, 0.16);
    let local_rgb = pow(max(l_clean, vec3<f32>(0.0)), vec3<f32>(1.25)) * (1.58 * local_day_damp);

    // 4 Luzes Dinâmicas (Slot 0: Lanterna do Cinto / Tocha; Slots 1..3: Projéteis Mágicos voando!)
    var dyn_rgb = vec3<f32>(0.0);
    if (frame.held_light_color.w > 0.01) {
        let to_light = frame.held_light_pos.xyz - in.world_pos;
        let ldist = length(to_light);
        let radius = max(frame.held_light_pos.w, 1.0);
        if (ldist < radius) {
            let att = 1.0 - (ldist / radius);
            let wrap = max(dot(n, to_light / max(ldist, 0.001)), 0.0) * 0.60 + 0.40;
            let flicker = 0.95 + 0.05 * sin(frame.flags.w * 12.0);
            dyn_rgb += frame.held_light_color.rgb * (att * att * wrap * frame.held_light_color.w * mix(1.12, 0.42, sun_direct_occ) * flicker);
        }
    }
    // Uniform-coherent early out: zero custo na HD 630 quando não há projéteis voando!
    if (frame.dyn_lights_col[0].w > 0.01) {
        for (var li = 0; li < 3; li = li + 1) {
            let lcol = frame.dyn_lights_col[li];
            if (lcol.w > 0.01) {
                let lpos = frame.dyn_lights_pos[li];
                let to_light = lpos.xyz - in.world_pos;
                let ldist = length(to_light);
                let radius = max(lpos.w, 1.0);
                if (ldist < radius) {
                    let att = 1.0 - (ldist / radius);
                    let wrap = max(dot(n, to_light / max(ldist, 0.001)), 0.0) * 0.60 + 0.40;
                    dyn_rgb += lcol.rgb * (att * att * wrap * lcol.w * 1.18);
                }
            }
        }
    }

    // Rim-light dourado vivo nas silhuetas contra o sol
    let fresnel = pow(1.0 - max(dot(n, view_dir), 0.0), 3.2);
    let back_sun = pow(max(dot(-view_dir, sun_dir), 0.0), 2.2) * 0.70 + 0.25;
    let rim_col = mix(vec3<f32>(1.08, 0.94, 0.66), vec3<f32>(1.26, 0.76, 0.40), sunset);
    let rim = rim_col * (fresnel * back_sun * sky * day_factor * shadow * 0.24 * (1.0 - rain * 0.55));

    // Leve escurecimento "molhado" quando chove
    let wet_mul = 1.0 - rain * 0.09;
    var lit = (base_color * face_sculpt * wet_mul) * (ambient_base + sky_light + local_rgb + dyn_rgb) * ao * contact_shadow + rim;

    // Emissivos REAIS (Tochas, Cristais, Wisp Blossom, Magma): preserva a cor mágica viva sem virar cubo branco sólido de dia!
    if (emissive > 0.5) {
        let pulse = 1.03 + 0.08 * sin(frame.flags.w * 3.0 + vcoord.x * 0.5 + vcoord.z * 0.5);
        let boost = mix(1.16, 1.52, max(night_w, frame.flags.y * 0.45));
        lit = mix(lit * 0.45, in.color * pulse * boost, 0.85);
    }

    // Neblina atmosférica limpa SÓ no horizonte distante (meio-campo 100% nítido e vivo!)
    let fog_start = frame.flags.z;
    let fog_end = frame.sky_color.w;
    let fog_t = clamp((dist - fog_start) / max(fog_end - fog_start, 1.0), 0.0, 1.0);
    let fog_smooth = fog_t * fog_t;
    let sun_scatter = pow(max(dot(-view_dir, sun_dir), 0.0), 4.5) * day_factor;
    let fog_warm = mix(frame.sky_color.rgb, vec3<f32>(1.04, 0.78, 0.52), sun_scatter * (0.36 + sunset * 0.36));
    let final_rgb = mix(fog_warm, mix(lit, fog_warm, fog_smooth), in.chunk_fade);

    return vec4<f32>(final_rgb, 1.0);
}
