// Shader de Flora Viva Micro-Voxel (grama alta que ABAIXA/SE ABRE ao passar andando + ondas de vento + luz quente!).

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

struct FloraIn {
    @location(0) pos: vec3<f32>,
    @location(1) color: vec3<f32>,
    @location(2) wind: f32,
    @location(3) emissive: f32,
};

struct FloraOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) color: vec3<f32>,
    @location(2) emissive: f32,
    @location(3) tip_factor: f32,
    @location(4) chunk_fade: f32,
};

@vertex
fn vs_flora(in: FloraIn) -> FloraOut {
    var wp = chunk.origin.xyz + in.pos;
    if (in.wind > 0.01) {
        let t = frame.flags.w;
        // Rajadas diagonais de vento Ghibli varrendo toda a pradaria em ondas suaves + tremulação individual!
        let gust_phase = wp.x * 0.16 + wp.z * 0.11 - t * 1.85;
        let gust = smoothstep(-0.2, 0.95, sin(gust_phase));
        let wave = sin(wp.x * 0.28 + wp.z * 0.20 - t * 2.4) * 0.65 + gust * 1.15;
        let flutter = sin(wp.x * 1.35 - wp.z * 1.05 + t * 4.4) * 0.28;
        wp.x += (wave + flutter) * 0.13 * in.wind;
        wp.z += (gust * 0.75 + cos(wp.z * 0.36 + wp.x * 0.22 - t * 2.0) * 0.45) * 0.09 * in.wind;
        wp.y -= gust * 0.055 * in.wind;

        // Interação física com o Herói: a grama se abre e abaixa ao redor dos pés!
        let to_blade = wp.xz - frame.player_pos.xz;
        let dy = abs(wp.y - (frame.player_pos.y + 0.35));
        let d2 = dot(to_blade, to_blade);
        let radius = 1.55;
        if (dy < 1.35 && d2 < radius * radius) {
            let d = sqrt(max(d2, 0.0004));
            let push = (1.0 - d / radius);
            let push_s = push * push;
            let dir = to_blade / d;
            wp.x += dir.x * push_s * 0.60 * in.wind;
            wp.z += dir.y * push_s * 0.60 * in.wind;
            wp.y -= push_s * 0.32 * in.wind;
        }
    }

    var out: FloraOut;
    out.clip_pos = frame.view_proj * vec4<f32>(wp, 1.0);
    out.world_pos = wp;
    out.color = in.color;
    out.emissive = in.emissive;
    out.tip_factor = in.wind;
    out.chunk_fade = smoothstep(0.0, 1.0, chunk.origin.w);
    return out;
}

@fragment
fn fs_flora(in: FloraOut) -> @location(0) vec4<f32> {
    let day = frame.sun_dir.w;
    let sun_dir = normalize(frame.sun_dir.xyz);
    let view_vec = frame.camera_pos.xyz - in.world_pos;
    let dist = length(view_vec);
    let view_dir = view_vec / max(dist, 0.001);

    let sunset = clamp(1.0 - abs(day - 0.52) * 2.4, 0.0, 1.0);
    let warm_day = mix(vec3<f32>(0.96, 0.94, 0.84), vec3<f32>(1.18, 0.82, 0.50), sunset * 0.68);
    let moon_night = vec3<f32>(0.22, 0.30, 0.48);
    let ambient = mix(moon_night, warm_day, day);

    // Brilho solar dourado suave nas pontas quando a rajada passa + translucidez natural sem estourar amarelo!
    let gust_sheen = smoothstep(0.45, 0.98, sin(in.world_pos.x * 0.16 + in.world_pos.z * 0.11 - frame.flags.w * 1.85)) * in.tip_factor * day;
    let backlit = pow(max(dot(-view_dir, sun_dir), 0.0), 3.0) * in.tip_factor * day;
    let sss = vec3<f32>(0.92, 0.86, 0.40) * (backlit * 0.28 + gust_sheen * 0.16);

    // Sombra sutil sob o herói nas folhas de grama pisadas
    let d_player = length(in.world_pos.xz - frame.player_pos.xz);
    let dy_p = abs(in.world_pos.y - frame.player_pos.y);
    let foot_shade = select(1.0, 1.0 - smoothstep(0.95, 0.15, d_player) * 0.35, dy_p < 1.2);

    var held_rgb = vec3<f32>(0.0);
    if (frame.held_light_color.w > 0.01) {
        let d = distance(frame.held_light_pos.xyz, in.world_pos);
        let r = max(frame.held_light_pos.w, 1.0);
        if (d < r) {
            let att = 1.0 - d / r;
            held_rgb += frame.held_light_color.rgb * (att * att * frame.held_light_color.w * 0.65);
        }
    }
    if (frame.dyn_lights_col[0].w > 0.01) {
        for (var li = 0; li < 3; li = li + 1) {
            let lcol = frame.dyn_lights_col[li];
            if (lcol.w > 0.01) {
                let lpos = frame.dyn_lights_pos[li];
                let d = distance(lpos.xyz, in.world_pos);
                let r = max(lpos.w, 1.0);
                if (d < r) {
                    let att = 1.0 - d / r;
                    held_rgb += lcol.rgb * (att * att * lcol.w * 1.15);
                }
            }
        }
    }

    var lit = (in.color * (ambient + held_rgb) + sss) * foot_shade;
    if (in.emissive > 0.05) {
        let pulse = 1.08 + 0.18 * sin(frame.flags.w * 3.6 + in.world_pos.x + in.world_pos.z);
        lit = max(lit, in.color * (1.75 * pulse) * in.emissive);
    }

    // Neblina atmosférica limpa só no horizonte (idêntica ao terreno!)
    let fog_start = frame.flags.z;
    let fog_end = frame.sky_color.w;
    let fog_t = clamp((dist - fog_start) / max(fog_end - fog_start, 1.0), 0.0, 1.0);
    let fog_smooth = fog_t * fog_t;
    let sun_scatter = pow(max(dot(-view_dir, sun_dir), 0.0), 4.0) * day;
    let fog_warm = mix(frame.sky_color.rgb, vec3<f32>(1.08, 0.78, 0.52), sun_scatter * (0.45 + sunset * 0.40));
    let final_rgb = mix(fog_warm, mix(lit, fog_warm, fog_smooth), in.chunk_fade);

    return vec4<f32>(final_rgb, 1.0);
}
