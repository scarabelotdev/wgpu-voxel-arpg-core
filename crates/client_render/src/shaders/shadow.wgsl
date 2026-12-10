// Passada Depth-Only para Shadow Map no Preset HIGH (GTX 1060+).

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

@vertex
fn vs_shadow(in: VertexIn) -> @builtin(position) vec4<f32> {
    let lx = f32(in.word0 & 63u);
    let ly = f32((in.word0 >> 6u) & 63u);
    let lz = f32((in.word0 >> 12u) & 63u);
    let world_pos = chunk.origin.xyz + vec3<f32>(lx, ly, lz);
    return frame.light_view_proj * vec4<f32>(world_pos, 1.0);
}

struct EntityShadowIn {
    @location(0) pos: vec3<f32>,
};

@vertex
fn vs_entity_shadow(in: EntityShadowIn) -> @builtin(position) vec4<f32> {
    return frame.light_view_proj * vec4<f32>(in.pos, 1.0);
}
