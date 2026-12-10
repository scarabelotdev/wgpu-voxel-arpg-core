// Água Cristalina estilo Wind Waker / Cozy Voxel:
// Gradiente real de profundidade (raso turquesa -> fundo safira), espuma branca orgânica nas margens,
// caustics cintilantes, reflexo solar glitter, pingos de chuva animados na superfície e 4 luzes dinâmicas!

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

@group(1) @binding(0)
var<uniform> chunk: ChunkUniforms;

struct VertexIn {
    @location(0) word0: u32,
    @location(1) word1: u32,
};

struct WaterOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) sky: f32,
    @location(2) wave: f32,
    @location(3) is_waterfall: f32,
    @location(4) shore_depth: vec2<f32>, // x = shore_contact (0=open, 1=bank), y = depth_norm (0=shallow, 1=deep)
};

fn hash2w(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

@vertex
fn vs_water(in: VertexIn) -> WaterOut {
    let lx = f32(in.word0 & 63u);
    let ly = f32((in.word0 >> 6u) & 63u);
    let lz = f32((in.word0 >> 12u) & 63u);
    let normal_dir = (in.word0 >> 18u) & 7u;
    let ao_bits = (in.word0 >> 21u) & 3u;
    let depth_raw = f32((in.word0 >> 24u) & 255u);
    let sky = f32((in.word1 >> 12u) & 15u) / 15.0;

    var world_pos = chunk.origin.xyz + vec3<f32>(lx, ly, lz);
    let is_wf = select(1.0, 0.0, normal_dir == 2u);
    if (is_wf < 0.5) {
        // Superfície 100% coplanar entre quads greedy de qualquer tamanho e entre chunks (ZERO fendas/rachaduras T-junction!)
        // Todas as ondas, ripples e caustics são calculados continuamente por pixel no fragment shader!
        world_pos.y = world_pos.y - 0.12;
    }

    // ao_bits: 0 = quina encostada em 2 margens, 1-2 = encostado em margem, 3 = água aberta
    let shore_contact = clamp(1.0 - f32(ao_bits) / 3.0, 0.0, 1.0);
    let depth_norm = clamp((depth_raw - 1.0) / 5.0, 0.0, 1.0);

    var out: WaterOut;
    out.clip_pos = frame.view_proj * vec4<f32>(world_pos, 1.0);
    out.world_pos = world_pos;
    out.sky = sky;
    out.wave = smoothstep(0.0, 1.0, chunk.origin.w);
    out.is_waterfall = is_wf;
    out.shore_depth = vec2<f32>(shore_contact, depth_norm);
    return out;
}

fn eval_point_light(lpos: vec4<f32>, lcol: vec4<f32>, wpos: vec3<f32>) -> vec3<f32> {
    if (lcol.w <= 0.01) {
        return vec3<f32>(0.0);
    }
    let d = distance(lpos.xyz, wpos);
    let r = max(lpos.w, 1.0);
    if (d < r) {
        let att = 1.0 - d / r;
        return lcol.rgb * (att * att * lcol.w * 0.95);
    }
    return vec3<f32>(0.0);
}

@fragment
fn fs_water(in: WaterOut) -> @location(0) vec4<f32> {
    let day = frame.sun_dir.w;
    let sun = normalize(frame.sun_dir.xyz);
    let view_vec = frame.camera_pos.xyz - in.world_pos;
    let dist = length(view_vec);
    let view_dir = view_vec / max(dist, 0.001);
    let t = frame.flags.w;
    let rain = frame.player_pos.w;
    let sunset = clamp(1.0 - abs(day - 0.46) * 3.1, 0.0, 1.0);

    var col: vec3<f32>;
    var alpha: f32;

    if (in.is_waterfall > 0.5) {
        // Cachoeira cintilante caindo com listras vivas de espuma branca e spray!
        let streak1 = sin((in.world_pos.y * 2.5 + t * 11.0) + sin(in.world_pos.x * 3.4 + in.world_pos.z * 3.4)) * 0.5 + 0.5;
        let streak2 = sin((in.world_pos.y * 5.2 + t * 15.5) - in.world_pos.x * 2.1) * 0.5 + 0.5;
        let foam = smoothstep(0.48, 0.92, streak1 * 0.65 + streak2 * 0.35);
        let wf_base = mix(vec3<f32>(0.18, 0.78, 0.92), vec3<f32>(0.96, 0.99, 1.06), foam * 0.86);
        col = wf_base * (0.42 + 0.72 * day * in.sky);
        alpha = mix(0.66, 0.94, foam);
    } else {
        let shore = in.shore_depth.x;
        let depth = in.shore_depth.y;

        // Ondas analíticas contínuas em world-space (100% sem costuras entre chunks ou quads greedy!)
        let w1 = sin(in.world_pos.x * 0.68 + t * 2.2) * cos(in.world_pos.z * 0.58 + t * 1.8);
        let w2 = sin((in.world_pos.x + in.world_pos.z) * 1.35 - t * 3.1) * 0.35;
        let pix_wave = w1 + w2;

        // Normais animadas multi-escala + anéis de gotas de chuva quando chove!
        var nx = cos(in.world_pos.x * 1.25 + t * 2.5) * 0.11 + sin(in.world_pos.z * 2.4 - t * 1.9) * 0.05;
        var nz = sin(in.world_pos.z * 1.25 + t * 2.1) * 0.11 + cos(in.world_pos.x * 2.2 + t * 1.7) * 0.05;
        var rain_ring_foam = 0.0;
        if (rain > 0.15) {
            let cell = floor(in.world_pos.xz * 0.85);
            let local = fract(in.world_pos.xz * 0.85) - vec2<f32>(0.5);
            let h = hash2w(cell);
            let cycle = fract(t * 1.4 + h * 7.0);
            let r_dist = length(local);
            let ring = smoothstep(0.06, 0.0, abs(r_dist - cycle * 0.45)) * (1.0 - cycle) * rain;
            nx += local.x * ring * 0.6;
            nz += local.y * ring * 0.6;
            rain_ring_foam = ring * 0.35;
        }
        let n = normalize(vec3<f32>(nx, 1.0, nz));

        let half_v = normalize(sun + view_dir);
        // Brilho solar cristalino (glitter em 2 camadas: amplo + estrelinhas agudas!)
        let spec_soft = pow(max(dot(n, half_v), 0.0), 42.0) * day * 1.15;
        let spec_glint = pow(max(dot(n, half_v), 0.0), 190.0) * day * 2.6;
        let fresnel = pow(1.0 - max(dot(n, view_dir), 0.0), 3.2);

        // Gradiente Cristalino Profundo (turquesa vivo raso -> azul safira -> azul-marinho profundo, tingido suavemente pelo bioma!)
        let atmo_tint = mix(vec3<f32>(0.24, 0.80, 0.88), frame.biome_atmo.rgb, 0.22);
        let shallow_col = mix(vec3<f32>(0.14, 0.82, 0.84), atmo_tint, 0.35);
        let mid_col = vec3<f32>(0.07, 0.50, 0.78);
        let deep_col = vec3<f32>(0.03, 0.19, 0.46);
        var water_rgb = mix(shallow_col, mid_col, smoothstep(0.0, 0.42, depth));
        water_rgb = mix(water_rgb, deep_col, smoothstep(0.34, 1.0, depth));

        // Caustics estilizados (malha luminosa dançando na água rasa!)
        let c1 = sin(in.world_pos.x * 2.4 + t * 2.0 + sin(in.world_pos.z * 1.9 - t * 1.4));
        let c2 = cos(in.world_pos.z * 2.7 - t * 1.8 + cos(in.world_pos.x * 2.1 + t * 1.6));
        let caustic = smoothstep(0.50, 0.94, (c1 * c2) * 0.5 + 0.5) * (1.0 - depth * 0.65) * day * in.sky;
        water_rgb += vec3<f32>(0.28, 0.48, 0.48) * caustic * 0.65;

        // Espuma branca animada nas margens (encostando em bancos de areia/pedra/ilhas!)
        let foam_wave = sin(in.world_pos.x * 2.6 + in.world_pos.z * 2.1 - t * 3.4) * 0.14;
        let shore_foam = smoothstep(0.24, 0.64, shore + foam_wave) * 0.92;
        let crest_foam = smoothstep(0.90, 1.28, pix_wave) * 0.20 * day;
        let total_foam = clamp(shore_foam + crest_foam + rain_ring_foam, 0.0, 1.0);

        let lit_water = water_rgb * (0.24 + 0.84 * day * in.sky);
        let foam_col = mix(vec3<f32>(0.42, 0.52, 0.68), vec3<f32>(0.98, 1.00, 1.04), day) * (0.55 + 0.55 * in.sky);
        let spec_col = mix(vec3<f32>(1.28, 1.14, 0.90), vec3<f32>(1.48, 0.84, 0.46), sunset);

        col = mix(lit_water, frame.sky_color.rgb * 1.02, fresnel * (0.46 + depth * 0.24));
        col = mix(col, foam_col, total_foam * 0.88) + spec_col * (spec_soft + spec_glint) * (1.0 - rain * 0.55);

        // Água rasa é mais transparente (dá pra ver o fundo!), água profunda e espuma são mais opacas!
        let base_alpha = mix(0.52, 0.86, depth);
        alpha = clamp(mix(base_alpha, 0.94, fresnel * 0.7) + total_foam * 0.22, 0.48, 0.96);
    }

    // 4 Luzes Dinâmicas (Lanterna/Tocha + 3 Projéteis Mágicos refletindo na água!)
    col += eval_point_light(frame.held_light_pos, frame.held_light_color, in.world_pos);
    if (frame.dyn_lights_col[0].w > 0.01) {
        for (var i = 0; i < 3; i = i + 1) {
            col += eval_point_light(frame.dyn_lights_pos[i], frame.dyn_lights_col[i], in.world_pos);
        }
    }

    let fog_start = frame.flags.z;
    let fog_end = frame.sky_color.w;
    let fog_t = clamp((dist - fog_start) / max(fog_end - fog_start, 1.0), 0.0, 1.0);
    let fog_smooth = fog_t * fog_t;
    let sun_scatter = pow(max(dot(-view_dir, sun), 0.0), 5.0) * day;
    let fog_warm = mix(frame.sky_color.rgb, vec3<f32>(1.04, 0.78, 0.52), sun_scatter * (0.35 + sunset * 0.35));
    let chunk_fade = in.wave;
    let final_rgb = mix(fog_warm, mix(col, fog_warm, fog_smooth), chunk_fade);

    return vec4<f32>(final_rgb, alpha * chunk_fade);
}
