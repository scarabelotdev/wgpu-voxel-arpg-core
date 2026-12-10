use crate::hud::HudVertex;
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3, Vec4};
use std::collections::HashMap;
use std::sync::Arc;
use voxel_mesh::vertex::{ChunkMeshData, EntityVertex, FloraVertex, PackedVoxelVertex};
use wgpu::util::DeviceExt;
use winit::window::Window;
use world_sim::chunk::{ChunkCoord, CHUNK_SIZE_I32};

const MAX_DRAWN_CHUNKS: usize = 2048;
const CHUNK_UNIFORM_STRIDE: usize = 256;
const SHADOW_MAP_SIZE: u32 = 2048;
const HDR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphicsPreset {
    Potato, // Sem GPU / Software fallback / Netbook extremo (raio 3, sem subsolo invisível)
    Low,    // Intel HD 630 / 8 GB RAM: Vertex Color + Corner AO + Luz Voxel RGB + Fog
    High,   // GTX 1060+ / 16 GB RAM: + Shadow Map PCF 3x3 + Emissivo Boost + Raio maior
}

impl GraphicsPreset {
    pub const fn name(self) -> &'static str {
        match self {
            GraphicsPreset::Potato => "POTATO (CPU/UltraLow)",
            GraphicsPreset::Low => "LOW (HD 630)",
            GraphicsPreset::High => "HIGH (GTX 1060+)",
        }
    }

    #[allow(dead_code)]
    pub const fn chunk_radius_xz(self) -> i32 {
        match self {
            GraphicsPreset::Potato => 3,
            GraphicsPreset::Low => 5,
            GraphicsPreset::High => 7,
        }
    }

    #[allow(dead_code)]
    pub const fn fog_range(self) -> (f32, f32) {
        match self {
            GraphicsPreset::Potato => (55.0, 96.0),
            GraphicsPreset::Low => (95.0, 165.0),
            GraphicsPreset::High => (145.0, 235.0),
        }
    }

    pub const fn toggle(self) -> Self {
        match self {
            GraphicsPreset::Potato => GraphicsPreset::Low,
            GraphicsPreset::Low => GraphicsPreset::High,
            GraphicsPreset::High => GraphicsPreset::Potato,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct FrameUniforms {
    pub view_proj: [[f32; 4]; 4],
    pub inv_view_proj: [[f32; 4]; 4],
    pub light_view_proj: [[f32; 4]; 4],
    pub camera_pos: [f32; 4],
    pub sun_dir: [f32; 4],
    pub sky_color: [f32; 4],
    pub flags: [f32; 4],
    pub held_light_pos: [f32; 4],
    pub held_light_color: [f32; 4],
    pub player_pos: [f32; 4],
    pub dyn_lights_pos: [[f32; 4]; 3],
    pub dyn_lights_col: [[f32; 4]; 3],
    pub biome_atmo: [f32; 4], // rgb = atmosfera do bioma, w = boost de bruma atmosférica
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct PostUniforms {
    params: [f32; 4], // x = bloom_texel_w, y = bloom_texel_h, z = bloom_strength, w = underwater_factor
}

pub struct GpuChunkMesh {
    pub opaque_vb: Option<wgpu::Buffer>,
    pub opaque_ib: Option<wgpu::Buffer>,
    pub opaque_index_count: u32,
    pub water_vb: Option<wgpu::Buffer>,
    pub water_ib: Option<wgpu::Buffer>,
    pub water_index_count: u32,
    pub flora_vb: Option<wgpu::Buffer>,
    pub flora_ib: Option<wgpu::Buffer>,
    pub flora_index_count: u32,
    pub gpu_bytes: usize,
    pub upload_time: f32,
}

pub struct FrameRenderStats {
    pub drawn_chunks: usize,
    pub drawn_triangles: usize,
}

pub struct VoxelRenderer {
    pub adapter_name: String,
    pub backend_name: String,
    pub preset: GraphicsPreset,

    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    depth_view: wgpu::TextureView,
    shadow_view: wgpu::TextureView,

    hdr_view: wgpu::TextureView,
    bloom_a_view: wgpu::TextureView,
    bloom_b_view: wgpu::TextureView,
    post_sampler: wgpu::Sampler,
    post_bgl: wgpu::BindGroupLayout,
    post_buf: wgpu::Buffer,
    post_extract_bg: wgpu::BindGroup,
    post_blur_h_bg: wgpu::BindGroup,
    post_blur_v_bg: wgpu::BindGroup,
    post_composite_bg: wgpu::BindGroup,
    bloom_extract_pipeline: wgpu::RenderPipeline,
    bloom_blur_h_pipeline: wgpu::RenderPipeline,
    bloom_blur_v_pipeline: wgpu::RenderPipeline,
    post_composite_pipeline: wgpu::RenderPipeline,

    frame_buf: wgpu::Buffer,
    frame_bind_group: wgpu::BindGroup,
    shadow_frame_bind_group: wgpu::BindGroup,

    chunk_origin_buf: wgpu::Buffer,
    chunk_origin_bind_group: wgpu::BindGroup,
    chunk_origin_staging: Vec<u8>,

    sky_pipeline: wgpu::RenderPipeline,
    voxel_pipeline: wgpu::RenderPipeline,
    flora_pipeline: wgpu::RenderPipeline,
    water_pipeline: wgpu::RenderPipeline,
    shadow_pipeline: wgpu::RenderPipeline,
    entity_shadow_pipeline: wgpu::RenderPipeline,
    entity_pipeline: wgpu::RenderPipeline,
    hud_pipeline: wgpu::RenderPipeline,
    hud_bind_group: wgpu::BindGroup,

    entity_vb: wgpu::Buffer,
    entity_ib: wgpu::Buffer,
    entity_vb_cap: usize,
    entity_ib_cap: usize,

    hud_vb: wgpu::Buffer,
    hud_ib: wgpu::Buffer,
    hud_vb_cap: usize,
    hud_ib_cap: usize,

    pub chunk_meshes: HashMap<ChunkCoord, GpuChunkMesh>,
    last_time_sec: f32,
}

impl VoxelRenderer {
    pub fn new(window: Arc<Window>) -> Self {
        let size = window.inner_size();
        let width = size.width.max(1);
        let height = size.height.max(1);

        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::DX12 | wgpu::Backends::VULKAN | wgpu::Backends::GL,
            ..Default::default()
        });
        let surface = instance
            .create_surface(window)
            .expect("Failed to create wgpu surface");

        let mut candidates = Vec::new();
        for adapter in instance.enumerate_adapters(wgpu::Backends::all()) {
            let info = adapter.get_info();
            let compatible = adapter.is_surface_supported(&surface);
            println!(
                "[GPU Probe] {} | {:?} | {:?} | surface_ok={}",
                info.name, info.backend, info.device_type, compatible
            );
            if compatible {
                let type_score: i32 = match info.device_type {
                    wgpu::DeviceType::DiscreteGpu => 400,
                    wgpu::DeviceType::IntegratedGpu => 300,
                    wgpu::DeviceType::VirtualGpu => 200,
                    wgpu::DeviceType::Other => 100,
                    wgpu::DeviceType::Cpu => 0,
                };
                let backend_score: i32 = match info.backend {
                    wgpu::Backend::Vulkan => 30,
                    wgpu::Backend::Dx12 => 25,
                    wgpu::Backend::Metal => 30,
                    wgpu::Backend::Gl => 10,
                    _ => 0,
                };
                let soft_penalty = if info.name.to_lowercase().contains("basic render") {
                    -500
                } else {
                    0
                };
                candidates.push((type_score + backend_score + soft_penalty, adapter));
            }
        }
        candidates.sort_by_key(|(score, _)| -*score);
        let adapter = candidates
            .into_iter()
            .next()
            .map(|(_, a)| a)
            .or_else(|| {
                pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                    power_preference: wgpu::PowerPreference::HighPerformance,
                    compatible_surface: Some(&surface),
                    force_fallback_adapter: false,
                }))
            })
            .expect("No compatible GPU adapter found");

        let info = adapter.get_info();
        let adapter_name = info.name.clone();
        let backend_name = format!("{:?}", info.backend);

        let lower = adapter_name.to_lowercase();
        let preset = if info.device_type == wgpu::DeviceType::Cpu || lower.contains("basic render") {
            GraphicsPreset::Potato
        } else if info.device_type == wgpu::DeviceType::DiscreteGpu
            || lower.contains("nvidia")
            || lower.contains("gtx")
            || lower.contains("rtx")
            || lower.contains("radeon rx")
        {
            GraphicsPreset::High
        } else {
            GraphicsPreset::Low
        };

        let limits = wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits());
        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("VoxelCore_device"),
                required_features: wgpu::Features::empty(),
                required_limits: limits,
                memory_hints: wgpu::MemoryHints::MemoryUsage,
            },
            None,
        ))
        .expect("Failed to create wgpu device");

        let caps = surface.get_capabilities(&adapter);
        let surface_format = caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(caps.formats[0]);

        let present_mode = if caps.present_modes.contains(&wgpu::PresentMode::Mailbox) {
            wgpu::PresentMode::Mailbox
        } else if caps.present_modes.contains(&wgpu::PresentMode::Immediate) {
            wgpu::PresentMode::Immediate
        } else {
            wgpu::PresentMode::Fifo
        };

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width,
            height,
            present_mode,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        let depth_view = create_depth_texture(&device, width, height);
        let (shadow_view, shadow_sampler) = create_shadow_resources(&device);
        let (hdr_view, bloom_a_view, bloom_b_view) = create_hdr_bloom_textures(&device, width, height);
        let post_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("post_linear_sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let init_post = PostUniforms {
            params: [1.0 / ((width / 2).max(1) as f32), 1.0 / ((height / 2).max(1) as f32), 0.34, 0.0],
        };
        let post_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("post_uniform_buf"),
            contents: bytemuck::bytes_of(&init_post),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let post_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("post_bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let (post_extract_bg, post_blur_h_bg, post_blur_v_bg, post_composite_bg) =
            create_post_bind_groups(
                &device,
                &post_bgl,
                &hdr_view,
                &bloom_a_view,
                &bloom_b_view,
                &post_sampler,
                &post_buf,
            );

        let init_frame = FrameUniforms {
            view_proj: Mat4::IDENTITY.to_cols_array_2d(),
            inv_view_proj: Mat4::IDENTITY.to_cols_array_2d(),
            light_view_proj: Mat4::IDENTITY.to_cols_array_2d(),
            camera_pos: [0.0; 4],
            sun_dir: [0.5, 0.8, 0.3, 1.0],
            sky_color: [0.64, 0.84, 0.98, 165.0],
            flags: [0.0, 0.0, 95.0, 0.0],
            held_light_pos: [0.0; 4],
            held_light_color: [0.0; 4],
            player_pos: [0.0; 4],
            dyn_lights_pos: [[0.0; 4]; 3],
            dyn_lights_col: [[0.0; 4]; 3],
            biome_atmo: [0.36, 0.76, 1.00, 0.0],
        };
        let frame_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("frame_uniform_buf"),
            contents: bytemuck::bytes_of(&init_frame),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let frame_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("frame_bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Depth,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                    count: None,
                },
            ],
        });

        let frame_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("frame_bg"),
            layout: &frame_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: frame_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&shadow_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&shadow_sampler),
                },
            ],
        });

        let shadow_frame_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("shadow_frame_bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let shadow_frame_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("shadow_frame_bg"),
            layout: &shadow_frame_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: frame_buf.as_entire_binding(),
            }],
        });

        let chunk_origin_staging = vec![0u8; MAX_DRAWN_CHUNKS * CHUNK_UNIFORM_STRIDE];
        let chunk_origin_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("chunk_origin_dynamic_buf"),
            size: chunk_origin_staging.len() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let chunk_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("chunk_bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: wgpu::BufferSize::new(16),
                },
                count: None,
            }],
        });

        let chunk_origin_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("chunk_bg"),
            layout: &chunk_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &chunk_origin_buf,
                    offset: 0,
                    size: wgpu::BufferSize::new(16),
                }),
            }],
        });

        let sky_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("sky_wgsl"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/sky.wgsl").into()),
        });
        let voxel_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("voxel_wgsl"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/voxel.wgsl").into()),
        });
        let flora_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("flora_wgsl"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/flora.wgsl").into()),
        });
        let water_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("water_wgsl"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/water.wgsl").into()),
        });
        let shadow_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("shadow_wgsl"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/shadow.wgsl").into()),
        });
        let entity_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("entity_wgsl"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/entity.wgsl").into()),
        });
        let hud_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("hud_wgsl"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/hud.wgsl").into()),
        });
        let post_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("post_wgsl"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/post.wgsl").into()),
        });

        let voxel_vertex_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<PackedVoxelVertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute {
                    offset: 0,
                    shader_location: 0,
                    format: wgpu::VertexFormat::Uint32,
                },
                wgpu::VertexAttribute {
                    offset: 4,
                    shader_location: 1,
                    format: wgpu::VertexFormat::Uint32,
                },
            ],
        };

        // 1) Sky Pipeline (Fullscreen triangle, depth write OFF)
        let sky_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("sky_pl"),
            bind_group_layouts: &[&shadow_frame_bgl],
            push_constant_ranges: &[],
        });
        let sky_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("sky_pipeline"),
            layout: Some(&sky_pl),
            vertex: wgpu::VertexState {
                module: &sky_shader,
                entry_point: Some("vs_sky"),
                buffers: &[],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &sky_shader,
                entry_point: Some("fs_sky"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: HDR_FORMAT,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: false,
                depth_compare: wgpu::CompareFunction::LessEqual,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        // 2) Voxel Opaque Pipeline
        let voxel_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("voxel_pl"),
            bind_group_layouts: &[&frame_bgl, &chunk_bgl],
            push_constant_ranges: &[],
        });
        let voxel_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("voxel_pipeline"),
            layout: Some(&voxel_pl),
            vertex: wgpu::VertexState {
                module: &voxel_shader,
                entry_point: Some("vs_main"),
                buffers: &[voxel_vertex_layout.clone()],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &voxel_shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: HDR_FORMAT,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        // 2b) Flora & Ground Props Pipeline (tufos de grama, flores, pedrinhas, cristais com vento)
        let flora_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("flora_pl"),
            bind_group_layouts: &[&shadow_frame_bgl, &chunk_bgl],
            push_constant_ranges: &[],
        });
        let flora_vertex_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<FloraVertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute { offset: 0, shader_location: 0, format: wgpu::VertexFormat::Float32x3 },
                wgpu::VertexAttribute { offset: 12, shader_location: 1, format: wgpu::VertexFormat::Float32x3 },
                wgpu::VertexAttribute { offset: 24, shader_location: 2, format: wgpu::VertexFormat::Float32 },
                wgpu::VertexAttribute { offset: 28, shader_location: 3, format: wgpu::VertexFormat::Float32 },
            ],
        };
        let flora_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("flora_pipeline"),
            layout: Some(&flora_pl),
            vertex: wgpu::VertexState {
                module: &flora_shader,
                entry_point: Some("vs_flora"),
                buffers: &[flora_vertex_layout],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &flora_shader,
                entry_point: Some("fs_flora"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: HDR_FORMAT,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        // 3) Water Translucent Pipeline (Alpha blending + ondas leves)
        let water_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("water_pl"),
            bind_group_layouts: &[&shadow_frame_bgl, &chunk_bgl],
            push_constant_ranges: &[],
        });
        let water_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("water_pipeline"),
            layout: Some(&water_pl),
            vertex: wgpu::VertexState {
                module: &water_shader,
                entry_point: Some("vs_water"),
                buffers: &[voxel_vertex_layout.clone()],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &water_shader,
                entry_point: Some("fs_water"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: HDR_FORMAT,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: false,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        // 4) Shadow Map Depth-Only Pipeline (Preset HIGH)
        let shadow_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("shadow_pl"),
            bind_group_layouts: &[&shadow_frame_bgl, &chunk_bgl],
            push_constant_ranges: &[],
        });
        let shadow_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("shadow_pipeline"),
            layout: Some(&shadow_pl),
            vertex: wgpu::VertexState {
                module: &shadow_shader,
                entry_point: Some("vs_shadow"),
                buffers: &[voxel_vertex_layout],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: None,
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Front),
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::LessEqual,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState {
                    constant: 2,
                    slope_scale: 2.0,
                    clamp: 0.0,
                },
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        // 4b) Shadow Map Depth-Only Pipeline para Entidades 3D (Herói, Bosses, Mobs, Fauna & Pedestal projetam sombra REAL!)
        let entity_shadow_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("entity_shadow_pl"),
            bind_group_layouts: &[&shadow_frame_bgl],
            push_constant_ranges: &[],
        });
        let entity_shadow_vlayout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<EntityVertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[wgpu::VertexAttribute {
                offset: 0,
                shader_location: 0,
                format: wgpu::VertexFormat::Float32x3,
            }],
        };
        let entity_shadow_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("entity_shadow_pipeline"),
            layout: Some(&entity_shadow_pl),
            vertex: wgpu::VertexState {
                module: &shadow_shader,
                entry_point: Some("vs_entity_shadow"),
                buffers: &[entity_shadow_vlayout],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: None,
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::LessEqual,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState {
                    constant: 3,
                    slope_scale: 2.4,
                    clamp: 0.0,
                },
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        // 5) Micro-Voxel Entity Pipeline
        let entity_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("entity_pl"),
            bind_group_layouts: &[&frame_bgl],
            push_constant_ranges: &[],
        });
        let entity_vertex_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<EntityVertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute { offset: 0, shader_location: 0, format: wgpu::VertexFormat::Float32x3 },
                wgpu::VertexAttribute { offset: 12, shader_location: 1, format: wgpu::VertexFormat::Float32x3 },
                wgpu::VertexAttribute { offset: 24, shader_location: 2, format: wgpu::VertexFormat::Float32x3 },
                wgpu::VertexAttribute { offset: 36, shader_location: 3, format: wgpu::VertexFormat::Float32 },
            ],
        };
        let entity_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("entity_pipeline"),
            layout: Some(&entity_pl),
            vertex: wgpu::VertexState {
                module: &entity_shader,
                entry_point: Some("vs_entity"),
                buffers: &[entity_vertex_layout],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &entity_shader,
                entry_point: Some("fs_entity"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: HDR_FORMAT,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        // 6) HUD 2D Overlay Pipeline (SDF Glass + Logo Ilustrado + Atlas de Ícones 16x16!)
        let (logo_w, logo_h, logo_rgba) = crate::ui_assets::decode_logo_rgba();
        let logo_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("ui_logo_tex"),
            size: wgpu::Extent3d {
                width: logo_w.max(1),
                height: logo_h.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &logo_tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &logo_rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * logo_w.max(1)),
                rows_per_image: Some(logo_h.max(1)),
            },
            wgpu::Extent3d {
                width: logo_w.max(1),
                height: logo_h.max(1),
                depth_or_array_layers: 1,
            },
        );
        let logo_view = logo_tex.create_view(&wgpu::TextureViewDescriptor::default());

        let icon_rgba = crate::ui_assets::build_icon_atlas_rgba();
        let icon_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("ui_icon_atlas_tex"),
            size: wgpu::Extent3d {
                width: crate::ui_assets::ATLAS_W,
                height: crate::ui_assets::ATLAS_H,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &icon_tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &icon_rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * crate::ui_assets::ATLAS_W),
                rows_per_image: Some(crate::ui_assets::ATLAS_H),
            },
            wgpu::Extent3d {
                width: crate::ui_assets::ATLAS_W,
                height: crate::ui_assets::ATLAS_H,
                depth_or_array_layers: 1,
            },
        );
        let icon_view = icon_tex.create_view(&wgpu::TextureViewDescriptor::default());

        let (font_w, font_h, font_rgba) = crate::ui_assets::decode_font_atlas_rgba();
        let font_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("ui_font_atlas_tex"),
            size: wgpu::Extent3d {
                width: font_w,
                height: font_h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            // Rgba8Unorm linear preserva a rampa exata de anti-aliasing e sombra suave da fonte!
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &font_tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &font_rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * font_w),
                rows_per_image: Some(font_h),
            },
            wgpu::Extent3d {
                width: font_w,
                height: font_h,
                depth_or_array_layers: 1,
            },
        );
        let font_view = font_tex.create_view(&wgpu::TextureViewDescriptor::default());

        let ui_nearest_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("ui_nearest_sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });
        let hud_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("hud_bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
            ],
        });
        let hud_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("hud_bg"),
            layout: &hud_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&logo_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&icon_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&post_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&ui_nearest_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(&font_view),
                },
            ],
        });
        let hud_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("hud_pl"),
            bind_group_layouts: &[&hud_bgl],
            push_constant_ranges: &[],
        });
        let hud_vertex_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<HudVertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute { offset: 0, shader_location: 0, format: wgpu::VertexFormat::Float32x2 },
                wgpu::VertexAttribute { offset: 8, shader_location: 1, format: wgpu::VertexFormat::Float32x2 },
                wgpu::VertexAttribute { offset: 16, shader_location: 2, format: wgpu::VertexFormat::Float32x4 },
                wgpu::VertexAttribute { offset: 32, shader_location: 3, format: wgpu::VertexFormat::Float32x4 },
                wgpu::VertexAttribute { offset: 48, shader_location: 4, format: wgpu::VertexFormat::Float32x4 },
            ],
        };
        let hud_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("hud_pipeline"),
            layout: Some(&hud_pl),
            vertex: wgpu::VertexState {
                module: &hud_shader,
                entry_point: Some("vs_hud"),
                buffers: &[hud_vertex_layout],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &hud_shader,
                entry_point: Some("fs_hud"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: surface_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        // 7) Pipelines de Pós-Processamento HDR Bloom + ACES Filmic Tone Mapping
        let post_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("post_pl"),
            bind_group_layouts: &[&post_bgl],
            push_constant_ranges: &[],
        });
        let make_post_pipeline = |label: &str, entry: &str, target_fmt: wgpu::TextureFormat| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&post_pl),
                vertex: wgpu::VertexState {
                    module: &post_shader,
                    entry_point: Some("vs_post"),
                    buffers: &[],
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &post_shader,
                    entry_point: Some(entry),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: target_fmt,
                        blend: Some(wgpu::BlendState::REPLACE),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                }),
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    ..Default::default()
                },
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview: None,
                cache: None,
            })
        };
        let bloom_extract_pipeline = make_post_pipeline("bloom_extract_pl", "fs_bloom_extract", HDR_FORMAT);
        let bloom_blur_h_pipeline = make_post_pipeline("bloom_blur_h_pl", "fs_bloom_blur_h", HDR_FORMAT);
        let bloom_blur_v_pipeline = make_post_pipeline("bloom_blur_v_pl", "fs_bloom_blur_v", HDR_FORMAT);
        let post_composite_pipeline = make_post_pipeline("post_composite_pl", "fs_composite", surface_format);

        let entity_vb_cap = 2048;
        let entity_ib_cap = 4096;
        let entity_vb = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("entity_vb"),
            size: (entity_vb_cap * std::mem::size_of::<EntityVertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let entity_ib = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("entity_ib"),
            size: (entity_ib_cap * std::mem::size_of::<u32>()) as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let hud_vb_cap = 1024;
        let hud_ib_cap = 2048;
        let hud_vb = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("hud_vb"),
            size: (hud_vb_cap * std::mem::size_of::<HudVertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let hud_ib = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("hud_ib"),
            size: (hud_ib_cap * std::mem::size_of::<u32>()) as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Self {
            adapter_name,
            backend_name,
            preset,
            surface,
            device,
            queue,
            config,
            depth_view,
            shadow_view,
            hdr_view,
            bloom_a_view,
            bloom_b_view,
            post_sampler,
            post_bgl,
            post_buf,
            post_extract_bg,
            post_blur_h_bg,
            post_blur_v_bg,
            post_composite_bg,
            bloom_extract_pipeline,
            bloom_blur_h_pipeline,
            bloom_blur_v_pipeline,
            post_composite_pipeline,
            frame_buf,
            frame_bind_group,
            shadow_frame_bind_group,
            chunk_origin_buf,
            chunk_origin_bind_group,
            chunk_origin_staging,
            sky_pipeline,
            voxel_pipeline,
            flora_pipeline,
            water_pipeline,
            shadow_pipeline,
            entity_shadow_pipeline,
            entity_pipeline,
            hud_pipeline,
            hud_bind_group,
            entity_vb,
            entity_ib,
            entity_vb_cap,
            entity_ib_cap,
            hud_vb,
            hud_ib,
            hud_vb_cap,
            hud_ib_cap,
            chunk_meshes: HashMap::new(),
            last_time_sec: 0.0,
        }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
        self.depth_view = create_depth_texture(&self.device, width, height);
        let (hdr_view, bloom_a_view, bloom_b_view) = create_hdr_bloom_textures(&self.device, width, height);
        let (extract_bg, blur_h_bg, blur_v_bg, comp_bg) = create_post_bind_groups(
            &self.device,
            &self.post_bgl,
            &hdr_view,
            &bloom_a_view,
            &bloom_b_view,
            &self.post_sampler,
            &self.post_buf,
        );
        self.hdr_view = hdr_view;
        self.bloom_a_view = bloom_a_view;
        self.bloom_b_view = bloom_b_view;
        self.post_extract_bg = extract_bg;
        self.post_blur_h_bg = blur_h_bg;
        self.post_blur_v_bg = blur_v_bg;
        self.post_composite_bg = comp_bg;
    }

    pub fn size(&self) -> (u32, u32) {
        (self.config.width, self.config.height)
    }

    pub fn aspect(&self) -> f32 {
        self.config.width as f32 / self.config.height.max(1) as f32
    }

    pub fn upload_chunk_mesh(&mut self, coord: ChunkCoord, mesh: &ChunkMeshData) {
        if mesh.is_empty() {
            self.chunk_meshes.remove(&coord);
            return;
        }
        let (opaque_vb, opaque_ib, opaque_index_count) = if !mesh.indices.is_empty() {
            (
                Some(self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("chunk_vb"),
                    contents: bytemuck::cast_slice(&mesh.vertices),
                    usage: wgpu::BufferUsages::VERTEX,
                })),
                Some(self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("chunk_ib"),
                    contents: bytemuck::cast_slice(&mesh.indices),
                    usage: wgpu::BufferUsages::INDEX,
                })),
                mesh.indices.len() as u32,
            )
        } else {
            (None, None, 0)
        };

        let (water_vb, water_ib, water_index_count) = if !mesh.water_indices.is_empty() {
            (
                Some(self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("chunk_water_vb"),
                    contents: bytemuck::cast_slice(&mesh.water_vertices),
                    usage: wgpu::BufferUsages::VERTEX,
                })),
                Some(self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("chunk_water_ib"),
                    contents: bytemuck::cast_slice(&mesh.water_indices),
                    usage: wgpu::BufferUsages::INDEX,
                })),
                mesh.water_indices.len() as u32,
            )
        } else {
            (None, None, 0)
        };

        let (flora_vb, flora_ib, flora_index_count) = if !mesh.flora_indices.is_empty() {
            (
                Some(self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("chunk_flora_vb"),
                    contents: bytemuck::cast_slice(&mesh.flora_vertices),
                    usage: wgpu::BufferUsages::VERTEX,
                })),
                Some(self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("chunk_flora_ib"),
                    contents: bytemuck::cast_slice(&mesh.flora_indices),
                    usage: wgpu::BufferUsages::INDEX,
                })),
                mesh.flora_indices.len() as u32,
            )
        } else {
            (None, None, 0)
        };

        let prev_upload = self.chunk_meshes.get(&coord).map(|m| m.upload_time);
        let upload_time = prev_upload.unwrap_or_else(|| {
            if self.last_time_sec > 0.35 {
                self.last_time_sec
            } else {
                -2.0
            }
        });
        self.chunk_meshes.insert(
            coord,
            GpuChunkMesh {
                opaque_vb,
                opaque_ib,
                opaque_index_count,
                water_vb,
                water_ib,
                water_index_count,
                flora_vb,
                flora_ib,
                flora_index_count,
                gpu_bytes: mesh.gpu_bytes(),
                upload_time,
            },
        );
    }

    pub fn total_gpu_mesh_bytes(&self) -> usize {
        self.chunk_meshes.values().map(|m| m.gpu_bytes).sum()
    }

    pub fn retain_chunks<F>(&mut self, mut keep: F)
    where
        F: FnMut(ChunkCoord) -> bool,
    {
        self.chunk_meshes.retain(|&c, _| keep(c));
    }

    #[allow(clippy::too_many_arguments)]
    pub fn render(
        &mut self,
        view_proj: Mat4,
        camera_pos: Vec3,
        player_pos: Vec3,
        day_time: f32,
        time_sec: f32,
        underwater_factor: f32,
        weather_rain: f32,
        weather_mist: f32,
        view_distance_chunks: i32,
        shadows_enabled: bool,
        bloom_level: u8,
        held_light_pos: [f32; 4],
        held_light_color: [f32; 4],
        dyn_lights_pos: [[f32; 4]; 3],
        dyn_lights_col: [[f32; 4]; 3],
        biome_atmo: [f32; 4],
        entity_verts: &[EntityVertex],
        entity_indices: &[u32],
        hud_verts: &[HudVertex],
        hud_indices: &[u32],
    ) -> Result<FrameRenderStats, wgpu::SurfaceError> {
        self.last_time_sec = time_sec;
        let output = self.surface.get_current_texture()?;
        let color_view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let sun_angle = day_time * std::f32::consts::TAU;
        // Sol diagonal dramático (estilo Hytale / Zelda BoTW / Valheim): mesmo ao meio-dia mantém inclinação X/Z para projetar sombras longas de árvores e colinas!
        let sun_elev = (sun_angle.sin() * 0.62).clamp(0.20, 0.66);
        let sun_dir = Vec3::new(sun_angle.cos() * 0.78 + 0.44, sun_elev, 0.56).normalize();
        let day_factor = ((sun_angle.sin() + 0.25) / 1.25).clamp(0.10, 1.0);

        // Céu vivo com paleta atmosférica dinâmica por bioma (Pântano místico, Outono âmbar, Vulcão cinza-brasa, Campos celeste!)
        let base_day_sky = Vec3::new(0.36, 0.76, 1.00);
        let biome_sky = Vec3::new(biome_atmo[0], biome_atmo[1], biome_atmo[2]);
        let day_sky = base_day_sky.lerp(biome_sky, 0.56);
        let sunset_sky = Vec3::new(0.98, 0.56, 0.34).lerp(biome_sky * 0.85, 0.20);
        let night_sky = Vec3::new(0.065, 0.105, 0.22).lerp(biome_sky * 0.24, 0.35);
        let rain_sky = Vec3::new(0.36, 0.45, 0.56);
        let sunset_w = (1.0 - (day_factor - 0.46).abs() * 3.1).clamp(0.0, 1.0);
        let sky_rgb = night_sky
            .lerp(day_sky, day_factor)
            .lerp(sunset_sky, sunset_w * 0.48)
            .lerp(rain_sky, weather_rain * 0.62 * day_factor);

        // Neblina acompanha dinamicamente a Distância de Visão e a bruma sutil de biomas místicos (Pântano/Vulcão)!
        let vd_meters = (view_distance_chunks.clamp(3, 12) as f32) * 32.0;
        let atmo_mist = biome_atmo[3].clamp(0.0, 0.35);
        let fog_end = ((vd_meters - 10.0) * (1.0 - weather_mist * 0.34 - weather_rain * 0.16 - atmo_mist * 0.24)).max(72.0);
        let fog_start = (fog_end * (0.64 - weather_mist * 0.24 - atmo_mist * 0.18)).max(36.0);

        let shadow_center = Vec3::new(
            (camera_pos.x / 2.0).floor() * 2.0,
            (camera_pos.y / 2.0).floor() * 2.0,
            (camera_pos.z / 2.0).floor() * 2.0,
        );
        let shadow_span = if self.preset == GraphicsPreset::High { 88.0 } else { 56.0 };
        let light_view = Mat4::look_at_rh(shadow_center + sun_dir * 120.0, shadow_center, Vec3::Y);
        let light_proj = Mat4::orthographic_rh(
            -shadow_span,
            shadow_span,
            -shadow_span,
            shadow_span,
            1.0,
            260.0,
        );
        let light_view_proj = light_proj * light_view;

        let shadows_on = shadows_enabled && self.preset != GraphicsPreset::Potato && day_factor > 0.14;
        let frame_uniforms = FrameUniforms {
            view_proj: view_proj.to_cols_array_2d(),
            inv_view_proj: view_proj.inverse().to_cols_array_2d(),
            light_view_proj: light_view_proj.to_cols_array_2d(),
            camera_pos: [camera_pos.x, camera_pos.y, camera_pos.z, 0.0],
            sun_dir: [sun_dir.x, sun_dir.y, sun_dir.z, day_factor],
            sky_color: [sky_rgb.x, sky_rgb.y, sky_rgb.z, fog_end],
            flags: [
                if shadows_on { 1.0 } else { 0.0 },
                if self.preset == GraphicsPreset::High { 1.0 } else { 0.0 },
                fog_start,
                time_sec,
            ],
            held_light_pos,
            held_light_color,
            player_pos: [player_pos.x, player_pos.y, player_pos.z, weather_rain],
            dyn_lights_pos,
            dyn_lights_col,
            biome_atmo,
        };
        self.queue
            .write_buffer(&self.frame_buf, 0, bytemuck::bytes_of(&frame_uniforms));

        let bloom_on = bloom_level > 0 && self.preset != GraphicsPreset::Potato;
        let bloom_w = (self.config.width / 2).max(1) as f32;
        let bloom_h = (self.config.height / 2).max(1) as f32;
        let bloom_strength = if !bloom_on {
            0.0
        } else if bloom_level == 1 {
            0.28
        } else {
            0.42
        };
        let post_uniforms = PostUniforms {
            params: [1.0 / bloom_w, 1.0 / bloom_h, bloom_strength, underwater_factor],
        };
        self.queue
            .write_buffer(&self.post_buf, 0, bytemuck::bytes_of(&post_uniforms));

        // Atualiza buffers de Entidades e HUD
        if entity_verts.len() > self.entity_vb_cap {
            self.entity_vb_cap = (entity_verts.len() * 2).max(2048);
            self.entity_vb = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("entity_vb"),
                size: (self.entity_vb_cap * std::mem::size_of::<EntityVertex>()) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        if entity_indices.len() > self.entity_ib_cap {
            self.entity_ib_cap = (entity_indices.len() * 2).max(4096);
            self.entity_ib = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("entity_ib"),
                size: (self.entity_ib_cap * std::mem::size_of::<u32>()) as u64,
                usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        if !entity_verts.is_empty() {
            self.queue.write_buffer(&self.entity_vb, 0, bytemuck::cast_slice(entity_verts));
        }
        if !entity_indices.is_empty() {
            self.queue.write_buffer(&self.entity_ib, 0, bytemuck::cast_slice(entity_indices));
        }

        if hud_verts.len() > self.hud_vb_cap {
            self.hud_vb_cap = (hud_verts.len() * 2).max(1024);
            self.hud_vb = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("hud_vb"),
                size: (self.hud_vb_cap * std::mem::size_of::<HudVertex>()) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        if hud_indices.len() > self.hud_ib_cap {
            self.hud_ib_cap = (hud_indices.len() * 2).max(2048);
            self.hud_ib = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("hud_ib"),
                size: (self.hud_ib_cap * std::mem::size_of::<u32>()) as u64,
                usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        if !hud_verts.is_empty() {
            self.queue.write_buffer(&self.hud_vb, 0, bytemuck::cast_slice(hud_verts));
        }
        if !hud_indices.is_empty() {
            self.queue.write_buffer(&self.hud_ib, 0, bytemuck::cast_slice(hud_indices));
        }

        // Frustum culling + culling subterrâneo inteligente
        let frustum = extract_frustum_planes(view_proj);
        let mut draw_list: Vec<(ChunkCoord, u32)> = Vec::with_capacity(self.chunk_meshes.len());
        let mut flora_list: Vec<(ChunkCoord, u32)> = Vec::new();
        let mut water_list: Vec<(ChunkCoord, u32)> = Vec::new();
        let mut shadow_list: Vec<(ChunkCoord, u32)> = Vec::new();
        let mut slot = 0usize;

        let draw_max_dist_sq = (fog_end + 36.0) * (fog_end + 36.0);
        let flora_max_dist_sq = match self.preset {
            GraphicsPreset::Potato => 54.0 * 54.0,
            GraphicsPreset::Low => 86.0 * 86.0,
            GraphicsPreset::High => 125.0 * 125.0,
        };
        let player_cy = (player_pos.y.floor() as i32).div_euclid(CHUNK_SIZE_I32);

        for (&coord, mesh) in &self.chunk_meshes {
            if slot >= MAX_DRAWN_CHUNKS {
                break;
            }
            if self.preset != GraphicsPreset::High && player_pos.y > 4.0 && coord.y < 0 {
                continue;
            }
            if (coord.y - player_cy).abs() > 2 {
                continue;
            }
            let origin = coord.world_origin();
            let center = Vec3::new(
                origin[0] as f32 + (CHUNK_SIZE_I32 as f32 * 0.5),
                origin[1] as f32 + (CHUNK_SIZE_I32 as f32 * 0.5),
                origin[2] as f32 + (CHUNK_SIZE_I32 as f32 * 0.5),
            );
            if center.distance_squared(camera_pos) > draw_max_dist_sq {
                continue;
            }
            let in_view = sphere_in_frustum(&frustum, center, 28.0);
            let shadow_dist_sq = if self.preset == GraphicsPreset::High { 115.0 * 115.0 } else { 80.0 * 80.0 };
            let in_shadow = shadows_on && center.distance_squared(player_pos) < shadow_dist_sq;

            if !in_view && !in_shadow {
                continue;
            }

            let offset = (slot * CHUNK_UNIFORM_STRIDE) as u32;
            let fade = ((time_sec - mesh.upload_time) / 0.55).clamp(0.0, 1.0);
            let raw = [origin[0] as f32, origin[1] as f32, origin[2] as f32, fade];
            self.chunk_origin_staging[slot * CHUNK_UNIFORM_STRIDE..slot * CHUNK_UNIFORM_STRIDE + 16]
                .copy_from_slice(bytemuck::bytes_of(&raw));
            slot += 1;

            if in_view {
                if mesh.opaque_index_count > 0 {
                    draw_list.push((coord, offset));
                }
                if mesh.flora_index_count > 0 && center.distance_squared(player_pos) <= flora_max_dist_sq {
                    flora_list.push((coord, offset));
                }
                if mesh.water_index_count > 0 {
                    water_list.push((coord, offset));
                }
            }
            if in_shadow && mesh.opaque_index_count > 0 {
                shadow_list.push((coord, offset));
            }
        }

        if slot > 0 {
            self.queue.write_buffer(
                &self.chunk_origin_buf,
                0,
                &self.chunk_origin_staging[..slot * CHUNK_UNIFORM_STRIDE],
            );
        }

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("frame_encoder"),
            });

        // Passada 1 (Sombras Reais): Shadow Map Depth-Only (Terreno + Herói/Bosses/Mobs/Pedestal!)
        if shadows_on && (!shadow_list.is_empty() || !entity_indices.is_empty()) {
            let mut sp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("shadow_pass"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.shadow_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            if !shadow_list.is_empty() {
                sp.set_pipeline(&self.shadow_pipeline);
                sp.set_bind_group(0, &self.shadow_frame_bind_group, &[]);
                for &(coord, offset) in &shadow_list {
                    if let Some(gpu_mesh) = self.chunk_meshes.get(&coord) {
                        if let (Some(vb), Some(ib)) = (&gpu_mesh.opaque_vb, &gpu_mesh.opaque_ib) {
                            sp.set_bind_group(1, &self.chunk_origin_bind_group, &[offset]);
                            sp.set_vertex_buffer(0, vb.slice(..));
                            sp.set_index_buffer(ib.slice(..), wgpu::IndexFormat::Uint32);
                            sp.draw_indexed(0..gpu_mesh.opaque_index_count, 0, 0..1);
                        }
                    }
                }
            }
            if !entity_indices.is_empty() {
                sp.set_pipeline(&self.entity_shadow_pipeline);
                sp.set_bind_group(0, &self.shadow_frame_bind_group, &[]);
                sp.set_vertex_buffer(0, self.entity_vb.slice(..));
                sp.set_index_buffer(self.entity_ib.slice(..), wgpu::IndexFormat::Uint32);
                sp.draw_indexed(0..entity_indices.len() as u32, 0, 0..1);
            }
        }

        // Passada 2: Cena 3D em HDR Rgba16Float (Terreno -> Flora Viva -> Herói -> Céu -> Água)
        let mut drawn_triangles = 0usize;
        {
            let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("hdr_scene_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.hdr_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: sky_rgb.x as f64,
                            g: sky_rgb.y as f64,
                            b: sky_rgb.z as f64,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            // 2a) Terreno Opaco (preenche depth buffer primeiro para Early-Z rejeitar pixels do céu!)
            rp.set_pipeline(&self.voxel_pipeline);
            rp.set_bind_group(0, &self.frame_bind_group, &[]);
            for &(coord, offset) in &draw_list {
                if let Some(gpu_mesh) = self.chunk_meshes.get(&coord) {
                    if let (Some(vb), Some(ib)) = (&gpu_mesh.opaque_vb, &gpu_mesh.opaque_ib) {
                        rp.set_bind_group(1, &self.chunk_origin_bind_group, &[offset]);
                        rp.set_vertex_buffer(0, vb.slice(..));
                        rp.set_index_buffer(ib.slice(..), wgpu::IndexFormat::Uint32);
                        rp.draw_indexed(0..gpu_mesh.opaque_index_count, 0, 0..1);
                        drawn_triangles += (gpu_mesh.opaque_index_count / 3) as usize;
                    }
                }
            }

            // 2a-bis) Flora & Ground Props (tufos de grama, flores, pedrinhas, cristais balançando no vento)
            if !flora_list.is_empty() {
                rp.set_pipeline(&self.flora_pipeline);
                rp.set_bind_group(0, &self.shadow_frame_bind_group, &[]);
                for &(coord, offset) in &flora_list {
                    if let Some(gpu_mesh) = self.chunk_meshes.get(&coord) {
                        if let (Some(vb), Some(ib)) = (&gpu_mesh.flora_vb, &gpu_mesh.flora_ib) {
                            rp.set_bind_group(1, &self.chunk_origin_bind_group, &[offset]);
                            rp.set_vertex_buffer(0, vb.slice(..));
                            rp.set_index_buffer(ib.slice(..), wgpu::IndexFormat::Uint32);
                            rp.draw_indexed(0..gpu_mesh.flora_index_count, 0, 0..1);
                            drawn_triangles += (gpu_mesh.flora_index_count / 3) as usize;
                        }
                    }
                }
            }

            // 2b) Herói Micro-Voxel + Item na Mão + Glider + Highlight + Partículas Zero-GC
            if !entity_indices.is_empty() {
                rp.set_pipeline(&self.entity_pipeline);
                rp.set_bind_group(0, &self.frame_bind_group, &[]);
                rp.set_vertex_buffer(0, self.entity_vb.slice(..));
                rp.set_index_buffer(self.entity_ib.slice(..), wgpu::IndexFormat::Uint32);
                rp.draw_indexed(0..entity_indices.len() as u32, 0, 0..1);
                drawn_triangles += entity_indices.len() / 3;
            }

            // 2c) Céu procedural com Early-Z (só executa nos pixels onde depth == 1.0!)
            rp.set_pipeline(&self.sky_pipeline);
            rp.set_bind_group(0, &self.shadow_frame_bind_group, &[]);
            rp.draw(0..3, 0..1);

            // 2d) Água Translúcida Animada
            if !water_list.is_empty() {
                rp.set_pipeline(&self.water_pipeline);
                rp.set_bind_group(0, &self.shadow_frame_bind_group, &[]);
                for &(coord, offset) in &water_list {
                    if let Some(gpu_mesh) = self.chunk_meshes.get(&coord) {
                        if let (Some(vb), Some(ib)) = (&gpu_mesh.water_vb, &gpu_mesh.water_ib) {
                            rp.set_bind_group(1, &self.chunk_origin_bind_group, &[offset]);
                            rp.set_vertex_buffer(0, vb.slice(..));
                            rp.set_index_buffer(ib.slice(..), wgpu::IndexFormat::Uint32);
                            rp.draw_indexed(0..gpu_mesh.water_index_count, 0, 0..1);
                            drawn_triangles += (gpu_mesh.water_index_count / 3) as usize;
                        }
                    }
                }
            }
        }

        // Passada 3: Half-Res HDR Bloom (Extract -> Blur H -> Blur V)
        if bloom_on {
            {
                let mut bp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("bloom_extract_pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &self.bloom_a_view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
                bp.set_pipeline(&self.bloom_extract_pipeline);
                bp.set_bind_group(0, &self.post_extract_bg, &[]);
                bp.draw(0..3, 0..1);
            }
            {
                let mut bp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("bloom_blur_h_pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &self.bloom_b_view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
                bp.set_pipeline(&self.bloom_blur_h_pipeline);
                bp.set_bind_group(0, &self.post_blur_h_bg, &[]);
                bp.draw(0..3, 0..1);
            }
            {
                let mut bp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("bloom_blur_v_pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &self.bloom_a_view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
                bp.set_pipeline(&self.bloom_blur_v_pipeline);
                bp.set_bind_group(0, &self.post_blur_v_bg, &[]);
                bp.draw(0..3, 0..1);
            }
        }

        // Passada 4: Composite ACES Filmic + Bloom + HUD 2D nítido no Swapchain
        {
            let mut fp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("composite_and_hud_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &color_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            fp.set_pipeline(&self.post_composite_pipeline);
            fp.set_bind_group(0, &self.post_composite_bg, &[]);
            fp.draw(0..3, 0..1);

            if !hud_indices.is_empty() {
                fp.set_pipeline(&self.hud_pipeline);
                fp.set_bind_group(0, &self.hud_bind_group, &[]);
                fp.set_vertex_buffer(0, self.hud_vb.slice(..));
                fp.set_index_buffer(self.hud_ib.slice(..), wgpu::IndexFormat::Uint32);
                fp.draw_indexed(0..hud_indices.len() as u32, 0, 0..1);
            }
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();

        Ok(FrameRenderStats {
            drawn_chunks: draw_list.len(),
            drawn_triangles,
        })
    }
}

fn create_hdr_bloom_textures(
    device: &wgpu::Device,
    width: u32,
    height: u32,
) -> (wgpu::TextureView, wgpu::TextureView, wgpu::TextureView) {
    let make = |label: &str, w: u32, h: u32| {
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: w.max(1),
                height: h.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: HDR_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        tex.create_view(&wgpu::TextureViewDescriptor::default())
    };
    let bw = (width / 2).max(1);
    let bh = (height / 2).max(1);
    (
        make("hdr_scene_tex", width, height),
        make("bloom_a_tex", bw, bh),
        make("bloom_b_tex", bw, bh),
    )
}

fn create_post_bind_groups(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    hdr_view: &wgpu::TextureView,
    bloom_a_view: &wgpu::TextureView,
    bloom_b_view: &wgpu::TextureView,
    sampler: &wgpu::Sampler,
    post_buf: &wgpu::Buffer,
) -> (wgpu::BindGroup, wgpu::BindGroup, wgpu::BindGroup, wgpu::BindGroup) {
    let make_bg = |label: &str, src: &wgpu::TextureView, bloom: &wgpu::TextureView| {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(label),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(src),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(bloom),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: post_buf.as_entire_binding(),
                },
            ],
        })
    };
    (
        make_bg("post_extract_bg", hdr_view, bloom_b_view),
        make_bg("post_blur_h_bg", bloom_a_view, hdr_view),
        make_bg("post_blur_v_bg", bloom_b_view, hdr_view),
        make_bg("post_composite_bg", hdr_view, bloom_a_view),
    )
}

fn create_depth_texture(device: &wgpu::Device, width: u32, height: u32) -> wgpu::TextureView {
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("depth_tex"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    tex.create_view(&wgpu::TextureViewDescriptor::default())
}

fn create_shadow_resources(device: &wgpu::Device) -> (wgpu::TextureView, wgpu::Sampler) {
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("shadow_map_tex"),
        size: wgpu::Extent3d {
            width: SHADOW_MAP_SIZE,
            height: SHADOW_MAP_SIZE,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("shadow_sampler"),
        address_mode_u: wgpu::AddressMode::ClampToEdge,
        address_mode_v: wgpu::AddressMode::ClampToEdge,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        compare: Some(wgpu::CompareFunction::LessEqual),
        ..Default::default()
    });
    (view, sampler)
}

fn extract_frustum_planes(vp: Mat4) -> [Vec4; 6] {
    let r0 = vp.row(0);
    let r1 = vp.row(1);
    let r2 = vp.row(2);
    let r3 = vp.row(3);
    let mut planes = [
        r3 + r0,
        r3 - r0,
        r3 + r1,
        r3 - r1,
        r2,
        r3 - r2,
    ];
    for p in &mut planes {
        let len = Vec3::new(p.x, p.y, p.z).length();
        if len > 0.0 {
            *p /= len;
        }
    }
    planes
}

fn sphere_in_frustum(planes: &[Vec4; 6], center: Vec3, radius: f32) -> bool {
    for p in planes {
        let dist = p.x * center.x + p.y * center.y + p.z * center.z + p.w;
        if dist < -radius {
            return false;
        }
    }
    true
}
