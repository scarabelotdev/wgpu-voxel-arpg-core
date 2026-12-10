// Pós-Processamento Cozy Filmic Nítido — Voxel ARPG Core:
// Bloom seletivo (só fontes reais de luz/sol acima de 1.18), filtro subaquático, ACES Filmic com contraste rico!

struct PostUniforms {
    params: vec4<f32>, // x = texel_w, y = texel_h, z = bloom_strength, w = underwater_factor
};

@group(0) @binding(0)
var src_tex: texture_2d<f32>;

@group(0) @binding(1)
var bloom_tex: texture_2d<f32>;

@group(0) @binding(2)
var linear_sampler: sampler;

@group(0) @binding(3)
var<uniform> post: PostUniforms;

struct PostOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_post(@builtin(vertex_index) idx: u32) -> PostOut {
    var pos = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 3.0, -1.0),
        vec2<f32>(-1.0,  3.0),
    );
    var out: PostOut;
    out.clip_pos = vec4<f32>(pos[idx], 0.0, 1.0);
    out.uv = vec2<f32>(pos[idx].x * 0.5 + 0.5, 0.5 - pos[idx].y * 0.5);
    return out;
}

@fragment
fn fs_bloom_extract(in: PostOut) -> @location(0) vec4<f32> {
    let dx = post.params.x * 0.5;
    let dy = post.params.y * 0.5;
    let c0 = textureSample(src_tex, linear_sampler, in.uv + vec2<f32>(-dx, -dy)).rgb;
    let c1 = textureSample(src_tex, linear_sampler, in.uv + vec2<f32>( dx, -dy)).rgb;
    let c2 = textureSample(src_tex, linear_sampler, in.uv + vec2<f32>(-dx,  dy)).rgb;
    let c3 = textureSample(src_tex, linear_sampler, in.uv + vec2<f32>( dx,  dy)).rgb;
    let col = (c0 + c1 + c2 + c3) * 0.25;

    // Threshold 1.14 acende Bloom quente em tochas, cristais, sol, golpes 3D e magia sem vazar na grama/pedra!
    let brightness = max(col.r, max(col.g, col.b));
    let threshold = 1.14;
    let knee = 0.30;
    let soft = clamp(brightness - threshold + knee, 0.0, 2.0 * knee);
    let contrib = max(brightness - threshold, (soft * soft) / (4.0 * knee + 0.0001)) / max(brightness, 0.0001);
    return vec4<f32>(col * max(contrib, 0.0), 1.0);
}

@fragment
fn fs_bloom_blur_h(in: PostOut) -> @location(0) vec4<f32> {
    let tx = post.params.x;
    var acc = textureSample(src_tex, linear_sampler, in.uv).rgb * 0.227027;
    acc += textureSample(src_tex, linear_sampler, in.uv + vec2<f32>( tx * 1.3846, 0.0)).rgb * 0.316216;
    acc += textureSample(src_tex, linear_sampler, in.uv + vec2<f32>(-tx * 1.3846, 0.0)).rgb * 0.316216;
    acc += textureSample(src_tex, linear_sampler, in.uv + vec2<f32>( tx * 3.2308, 0.0)).rgb * 0.070270;
    acc += textureSample(src_tex, linear_sampler, in.uv + vec2<f32>(-tx * 3.2308, 0.0)).rgb * 0.070270;
    return vec4<f32>(acc, 1.0);
}

@fragment
fn fs_bloom_blur_v(in: PostOut) -> @location(0) vec4<f32> {
    let ty = post.params.y;
    var acc = textureSample(src_tex, linear_sampler, in.uv).rgb * 0.227027;
    acc += textureSample(src_tex, linear_sampler, in.uv + vec2<f32>(0.0,  ty * 1.3846)).rgb * 0.316216;
    acc += textureSample(src_tex, linear_sampler, in.uv + vec2<f32>(0.0, -ty * 1.3846)).rgb * 0.316216;
    acc += textureSample(src_tex, linear_sampler, in.uv + vec2<f32>(0.0,  ty * 3.2308)).rgb * 0.070270;
    acc += textureSample(src_tex, linear_sampler, in.uv + vec2<f32>(0.0, -ty * 3.2308)).rgb * 0.070270;
    return vec4<f32>(acc, 1.0);
}

fn aces_filmic(x: vec3<f32>) -> vec3<f32> {
    let a = 2.51;
    let b = 0.03;
    let c = 2.43;
    let d = 0.59;
    let e = 0.14;
    return clamp((x * (a * x + b)) / (x * (c * x + d) + e), vec3<f32>(0.0), vec3<f32>(1.0));
}

@fragment
fn fs_composite(in: PostOut) -> @location(0) vec4<f32> {
    var hdr = textureSample(src_tex, linear_sampler, in.uv).rgb;
    let bloom = textureSample(bloom_tex, linear_sampler, in.uv).rgb;
    hdr += bloom * post.params.z;

    let uw = clamp(post.params.w, 0.0, 1.0);
    if (uw > 0.01) {
        let uw_tint = vec3<f32>(0.34, 0.80, 0.94);
        hdr = mix(hdr, hdr * uw_tint + vec3<f32>(0.03, 0.14, 0.22), uw * 0.72);
    }

    // Exposição solar vibrante + ACES Filmic (luz, vida e contraste nítido no LOW e HIGH!)
    var col = aces_filmic(hdr * 1.08);

    // Saturação rica e contraste vivo de conto de fadas
    let luma = dot(col, vec3<f32>(0.2126, 0.7152, 0.0722));
    col = mix(vec3<f32>(luma), col, 1.18);
    col = clamp((col - 0.5) * 1.07 + 0.5, vec3<f32>(0.0), vec3<f32>(1.0));

    let centered = in.uv * 2.0 - vec2<f32>(1.0, 1.0);
    let vig = 1.0 - dot(centered, centered) * 0.065;
    col *= clamp(vig, 0.86, 1.0);

    return vec4<f32>(col, 1.0);
}
