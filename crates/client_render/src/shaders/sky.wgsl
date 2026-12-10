// Céu procedural Cozy Voxel com Early-Z:
// Gradiente pastel quente + Pôr-do-Sol dourado/pêssego + Sol HDR com halo (Bloom) + Nuvens fofas em camadas + Estrelas.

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

struct SkyOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};

@vertex
fn vs_sky(@builtin(vertex_index) idx: u32) -> SkyOut {
    var pos = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 3.0, -1.0),
        vec2<f32>(-1.0,  3.0),
    );
    var out: SkyOut;
    out.clip_pos = vec4<f32>(pos[idx], 1.0, 1.0);
    out.ndc = pos[idx];
    return out;
}

fn hash2(p: vec2<f32>) -> f32 {
    var p3 = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

fn cloud_noise(cell: vec2<f32>) -> f32 {
    let macro_c = floor(cell * 0.22);
    let a = hash2(macro_c);
    let b = hash2(macro_c + vec2<f32>(1.0, 0.0));
    let c = hash2(macro_c + vec2<f32>(0.0, 1.0));
    let d = hash2(macro_c + vec2<f32>(1.0, 1.0));
    let f = fract(cell * 0.22);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

@fragment
fn fs_sky(in: SkyOut) -> @location(0) vec4<f32> {
    let far_clip = vec4<f32>(in.ndc, 1.0, 1.0);
    let far_world = frame.inv_view_proj * far_clip;
    let dir = normalize(far_world.xyz / far_world.w - frame.camera_pos.xyz);

    let day = frame.sun_dir.w;
    let sun_dir = normalize(frame.sun_dir.xyz);
    let up = clamp(dir.y, 0.0, 1.0);
    let sunset = clamp(1.0 - abs(day - 0.46) * 3.1, 0.0, 1.0);

    // Céu azul vivo Wind Waker / Cube World de dia, dourado/pêssego no pôr-do-sol, e safira enluarada legível à noite!
    let zenith_day = vec3<f32>(0.14, 0.48, 0.96);
    let zenith_sunset = vec3<f32>(0.34, 0.26, 0.60);
    let zenith_night = vec3<f32>(0.032, 0.052, 0.135);
    let zenith = mix(zenith_night, mix(zenith_day, zenith_sunset, sunset * 0.65), day);

    let horizon = frame.sky_color.rgb;
    var col = mix(horizon, zenith, pow(up, 0.46));

    // Halo atmosférico dourado + feixes suaves de sol (God-Rays radiais estilo Zelda BoTW / Valheim!)
    let sun_dot = dot(dir, sun_dir);
    let glow_warm = mix(vec3<f32>(0.98, 0.84, 0.54), vec3<f32>(1.22, 0.56, 0.26), sunset);
    col += glow_warm * pow(max(sun_dot, 0.0), 5.0) * (0.24 + sunset * 0.52) * day;
    col += vec3<f32>(1.05, 0.64, 0.38) * (1.0 - smoothstep(0.0, 0.20, up)) * sunset * 0.24;
    if (day > 0.22 && sun_dot > 0.45) {
        let up_r = vec3<f32>(0.0, 1.0, 0.0);
        let sr = normalize(cross(up_r, sun_dir));
        let su = cross(sun_dir, sr);
        let ang = atan2(dot(dir, su), dot(dir, sr));
        let rays = pow(0.5 + 0.5 * sin(ang * 7.0 + frame.flags.w * 0.18), 3.0)
            * pow(0.5 + 0.5 * cos(ang * 11.0 - frame.flags.w * 0.12), 2.0);
        let ray_mask = smoothstep(0.45, 0.96, sun_dot) * (1.0 - smoothstep(0.95, 0.995, sun_dot));
        col += glow_warm * (rays * ray_mask * (0.26 + sunset * 0.22) * day);
    }

    // Sol quadrado estilo Voxel em HDR (> 2.2 para Bloom dourado!)
    if (day > 0.20 && sun_dot > 0.94) {
        let up_ref = vec3<f32>(0.0, 1.0, 0.0);
        let right = normalize(cross(up_ref, sun_dir));
        let local_up = cross(sun_dir, right);
        let sq = max(abs(dot(dir - sun_dir, right)), abs(dot(dir - sun_dir, local_up)));
        if (sq < 0.058) {
            col = vec3<f32>(2.40, 2.05, 1.35);
        } else if (sq < 0.13) {
            let halo = 1.0 - (sq - 0.058) / 0.072;
            col += vec3<f32>(1.45, 0.98, 0.48) * (halo * halo) * 0.85;
        }
    }

    // Lua luminosa + Estrelas cintilantes à noite
    let night_vis = clamp(1.0 - day * 1.40, 0.0, 1.0);
    if (night_vis > 0.02 && dir.y > 0.02) {
        let moon_dir = normalize(vec3<f32>(-sun_dir.x, max(sun_dir.y, 0.44), -sun_dir.z));
        let moon_dot = dot(dir, moon_dir);
        if (moon_dot > 0.96) {
            let right = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), moon_dir));
            let local_up = cross(moon_dir, right);
            let sq = max(abs(dot(dir - moon_dir, right)), abs(dot(dir - moon_dir, local_up)));
            if (sq < 0.048) {
                col = mix(col, vec3<f32>(1.55, 1.48, 1.24), night_vis);
            } else if (sq < 0.095) {
                let h_m = 1.0 - (sq - 0.048) / 0.047;
                col += vec3<f32>(0.42, 0.52, 0.82) * h_m * night_vis * 0.5;
            }
        }
        let sky_uv = floor((dir.xz / max(dir.y + 0.18, 0.18)) * 56.0);
        let s = hash2(sky_uv);
        if (s > 0.990) {
            let twinkle = 0.55 + 0.45 * sin(frame.flags.w * 2.8 + s * 220.0);
            let star_col = select(vec3<f32>(1.3, 1.35, 1.5), vec3<f32>(1.4, 1.15, 0.85), s > 0.996);
            col += star_col * night_vis * twinkle * smoothstep(0.05, 0.32, dir.y);
        }
    }

    // Nuvens Voxel fofas com topo creme e sombra pêssego/lavanda
    if (dir.y > 0.05) {
        let cloud_plane = (dir.xz / dir.y) * 13.0 + vec2<f32>(frame.flags.w * 0.16, frame.flags.w * 0.05);
        let cell = floor(cloud_plane);
        let n = cloud_noise(cell);
        if (n > 0.56) {
            let fade_h = smoothstep(0.05, 0.26, dir.y);
            let day_cloud = vec3<f32>(1.04, 1.01, 0.96);
            let sunset_cloud = vec3<f32>(1.18, 0.78, 0.56);
            let night_cloud = vec3<f32>(0.14, 0.16, 0.28);
            let cloud_top = mix(night_cloud, mix(day_cloud, sunset_cloud, sunset * 0.72), day);
            let cloud_bot = mix(vec3<f32>(0.08, 0.10, 0.18), mix(vec3<f32>(0.82, 0.84, 0.94), vec3<f32>(0.86, 0.54, 0.58), sunset * 0.75), day);
            let puff = smoothstep(0.56, 0.70, n);
            let cloud_col = mix(cloud_bot, cloud_top, puff);
            // Borda dourada quando a nuvem passa perto do sol
            let sun_rim = pow(max(sun_dot, 0.0), 6.0) * day * 0.35;
            col = mix(col, cloud_col + vec3<f32>(1.0, 0.82, 0.50) * sun_rim, 0.86 * fade_h);
        }
    }

    return vec4<f32>(col, 1.0);
}
