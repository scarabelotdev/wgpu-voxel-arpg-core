// Shader de Entidades Micro-Voxel (Herói atlético, armadura, capa, espada nas costas, glider, fauna, partículas).
// Inclui iluminação Cozy quente, brilho especular sutil na armadura/aço, Rim-Light dourado (Fresnel) e HDR para Bloom!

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

@group(0) @binding(0)
var<uniform> frame: FrameUniforms;

@group(0) @binding(1)
var shadow_map: texture_depth_2d;

@group(0) @binding(2)
var shadow_sampler: sampler_comparison;

struct EntityIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec3<f32>,
    @location(3) emissive: f32,
};

struct EntityOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec3<f32>,
    @location(3) emissive: f32,
};

@vertex
fn vs_entity(in: EntityIn) -> EntityOut {
    var out: EntityOut;
    out.clip_pos = frame.view_proj * vec4<f32>(in.pos, 1.0);
    out.world_pos = in.pos;
    out.normal = in.normal;
    out.color = in.color;
    out.emissive = in.emissive;
    return out;
}

fn sample_entity_shadow(world_pos: vec3<f32>, normal: vec3<f32>) -> f32 {
    let biased = world_pos + normal * 0.12 + frame.sun_dir.xyz * 0.10;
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
            vis += textureSampleCompare(shadow_map, shadow_sampler, uv + offset, ndc.z - 0.0028);
        }
    }
    return vis / 9.0;
}

@fragment
fn fs_entity(in: EntityOut) -> @location(0) vec4<f32> {
    let n = normalize(in.normal);
    let sun = normalize(frame.sun_dir.xyz);
    let day = frame.sun_dir.w;
    let view_vec = frame.camera_pos.xyz - in.world_pos;
    let dist = length(view_vec);
    let view_dir = view_vec / max(dist, 0.001);

    let sunset = clamp(1.0 - abs(day - 0.50) * 2.5, 0.0, 1.0);
    let ndl_raw = dot(n, sun);
    let ndl = max(ndl_raw, 0.0);
    let wrap_ndl = clamp(ndl_raw * 0.5 + 0.5, 0.0, 1.0);
    let hemi = mix(0.56, 1.06, n.y * 0.5 + 0.5);
    // Escultura limpa de faces micro-voxel + leve aterramento perto dos pés (acaba com cara de "boneco colado"!)
    let face_sculpt = select(select(0.93, 0.85, abs(n.x) > 0.5), 1.04, n.y > 0.5);
    let d_player_xz = length(in.world_pos.xz - frame.player_pos.xz);
    let foot_h = clamp((in.world_pos.y - frame.player_pos.y) / 1.45, 0.0, 1.0);
    let ground_ao = select(1.0, mix(0.76, 1.0, foot_h), d_player_xz < 2.2);

    // Sombra REAL das copas das árvores, montanhas e construções (idêntica à do terreno voxel.wgsl!)
    var shadow = 1.0;
    if (frame.flags.x > 0.5 && day > 0.14) {
        shadow = mix(0.16, 1.0, sample_entity_shadow(in.world_pos, n));
    }

    // Preenchimento celeste colorido pela atmosfera do bioma (mesma paleta rica da floresta/montanha ao redor!)
    let atmo_fill = mix(vec3<f32>(0.42, 0.62, 0.92), frame.biome_atmo.rgb * 0.95 + vec3<f32>(0.08, 0.10, 0.16), 0.45);
    let sky_fill = mix(vec3<f32>(0.16, 0.22, 0.40), atmo_fill, day) * (0.38 * hemi);
    let sun_col = mix(
        vec3<f32>(0.34, 0.48, 0.78),
        mix(vec3<f32>(1.26, 1.14, 0.94), vec3<f32>(1.44, 0.84, 0.44), sunset * 0.72),
        day,
    );
    let sun_lit = sun_col * ((0.82 * ndl + 0.16 * wrap_ndl * wrap_ndl) * shadow * max(day, 0.26));

    // Especular contido e condicionado à luz solar direta (não brilha artificialmente na sombra!)
    let half_v = normalize(sun + view_dir);
    let spec = pow(max(dot(n, half_v), 0.0), 30.0) * day * shadow * 0.26;

    // Rim-Light elegante que respeita a sombra da floresta (silhueta nítida sem virar plástico brilhante!)
    let fresnel = pow(1.0 - max(dot(n, view_dir), 0.0), 3.0);
    let rim_tint = mix(atmo_fill * 0.9, mix(vec3<f32>(1.10, 0.94, 0.68), vec3<f32>(1.28, 0.76, 0.42), sunset), day * shadow);
    let rim = rim_tint * (fresnel * mix(0.14, 0.34, shadow) * (0.45 + 0.55 * max(dot(-view_dir, sun), 0.0)));

    var dyn_glow = frame.held_light_color.rgb * (frame.held_light_color.w * 0.34);
    if (frame.dyn_lights_col[0].w > 0.01) {
        for (var li = 0; li < 3; li = li + 1) {
            let lcol = frame.dyn_lights_col[li];
            if (lcol.w > 0.01) {
                let lpos = frame.dyn_lights_pos[li];
                let d = distance(lpos.xyz, in.world_pos);
                let r = max(lpos.w, 1.0);
                if (d < r) {
                    let att = 1.0 - d / r;
                    dyn_glow += lcol.rgb * (att * att * lcol.w * 0.75);
                }
            }
        }
    }
    let base = (in.color * face_sculpt * ground_ao) * (sky_fill + sun_lit + dyn_glow) + sun_col * spec + rim;

    // Emissivos saem em HDR (~2.0) para acionar o Bloom suave!
    let em = clamp(in.emissive, 0.0, 1.0);
    var lit = mix(base, in.color * 2.05, em);

    // Neblina atmosférica sutil para entidades distantes
    let fog_start = frame.flags.z;
    let fog_end = frame.sky_color.w;
    let fog_t = clamp((dist - fog_start) / max(fog_end - fog_start, 1.0), 0.0, 1.0);
    let fog_smooth = fog_t * fog_t * (3.0 - 2.0 * fog_t);
    lit = mix(lit, frame.sky_color.rgb, fog_smooth * 0.85);

    return vec4<f32>(lit, 1.0);
}
