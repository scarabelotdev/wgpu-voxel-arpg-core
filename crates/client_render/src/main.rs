mod audio;
mod clouds;
mod combat;
mod coop;
mod events;
mod fauna;
mod font;
mod gamepad;
mod hud;
mod landmarks_fx;
mod mem_stats;
mod menu_ui;
mod particles;
mod projectiles;
mod renderer;
mod ui_assets;
mod world_map;

use audio::{AudioCmd, AudioEngine, SurfaceKind};
use clouds::append_voxel_clouds;
use combat::{append_boss_showcase_mesh, BossKind, CombatSystem, EnemyKind, LootKind, LootRarity, ResourceKind};
use coop::{build_local_motion, CoopEvent, CoopManager, HostJoinSnapshot, RemotePeer};
use crossbeam_channel::{bounded, Receiver, Sender};
use events::{WorldEventKind, WorldEventSystem};
use fauna::FaunaSystem;
use gamepad::GamepadManager;
use glam::{Mat4, Vec3};
use hud::{build_hud_mesh, HudContext};
use landmarks_fx::{chest_key, update_and_append_landmarks_fx};
use menu_ui::{
    build_menu_ui, AppScreen, ConfirmModal, MenuState, ReturnTarget, TextFieldFocus, UiAction,
    UiInput,
};
use net_proto::{ClientMessage, ServerMessage, VoxelEdit, DEFAULT_COOP_PORT};
use particles::ParticlePool;
use projectiles::ProjectilePool;
use renderer::{GraphicsPreset, VoxelRenderer};
use world_map::{WorldMapState, MAP_GRID};
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Instant;
use voxel_mesh::greedy::mesh_chunk_binary_greedy;
use voxel_mesh::micro_voxel::{
    append_runic_pedestal, build_player_with_gear_mesh, HeldTool, HeroVisualGear,
};
use voxel_mesh::vertex::ChunkMeshData;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{DeviceEvent, DeviceId, ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, KeyCode, NamedKey, PhysicalKey};
use winit::window::{CursorGrabMode, Fullscreen, Window, WindowId};
use world_sim::blocks::*;
use world_sim::chunk::{ChunkCoord, ChunkSnapshot};
use world_sim::physics::{MovementMode, PlayerInput};
use world_sim::profile::{
    parse_seed_str, EquippedGear, HeroAppearance, HeroClass, HeroSubclass, ItemKind, ProfileStore,
    UserSettings, WorldSaveData, HERO_TITLES, MAT_AETHER, MAT_ESSENCE, MAT_RUNIC_GOLD,
};
use world_sim::raycast::{raycast_voxel, VoxelHit};
use world_sim::world_gen::{
    danger_level_at, nearby_animated_landmarks, nearby_dungeons, nearby_poi_encounters,
    sample_surface_height, sample_thermal_updraft, AnimatedLandmarkKind, Biome, DungeonLayout,
    PoiEncounterKind, WorldConfig, WorldSize,
};
use world_sim::WorldSim;

const SAVES_DIR: &str = "saves";

struct MeshJob {
    snap: ChunkSnapshot,
}

#[derive(Clone, Copy)]
struct ActiveDungeonState {
    layout: DungeonLayout,
    rooms_triggered: [bool; 3],
    rooms_cleared: [bool; 3],
    boss_awakened: bool,
}

struct MeshResult {
    coord: ChunkCoord,
    mesh: ChunkMeshData,
    elapsed_us: u64,
}

struct VoxelCoreApp {
    smoke_frames_limit: Option<u32>,
    force_preset: Option<GraphicsPreset>,

    window: Option<Arc<Window>>,
    renderer: Option<VoxelRenderer>,
    registry: BlockRegistry,
    sim: WorldSim,
    loaded_seed: u64,
    loaded_world_id: u64,
    loaded_hero_id: u64,
    autosave_accum: f32,

    profiles: ProfileStore,
    settings: UserSettings,
    menu: MenuState,
    active_hero_class: HeroClass,
    active_hero_appearance: HeroAppearance,

    mesh_tx: Sender<MeshJob>,
    mesh_rx: Receiver<MeshResult>,
    in_flight_meshes: HashSet<ChunkCoord>,

    // Câmera 3ª pessoa sobre o ombro com amortecimento suave
    cam_yaw: f32,
    cam_pitch: f32,
    cam_dist: f32,
    cam_dynamic_dist: f32,
    cam_collided_dist: f32,
    cam_smooth_anchor: Vec3,
    menu_cam_pos: Vec3,
    menu_cam_target: Vec3,
    menu_cam_inited: bool,
    current_fov_deg: f32,
    cam_kick: f32,
    underwater_factor: f32,
    mouse_sens: f32,
    cursor_locked: bool,

    // Modo Cinema / Drone Livre para gravar Shorts [F3] + Clima Dinâmico [V]
    cinema_mode: bool,
    drone_pos: Vec3,
    drone_vel: Vec3,
    drone_yaw: f32,
    drone_pitch: f32,
    drone_target_yaw: f32,
    drone_target_pitch: f32,
    weather_mode: u8, // 0 = Clear, 1 = Rain/Snow, 2 = Morning Mist
    weather_rain: f32,
    weather_mist: f32,
    biome_atmo: [f32; 4], // rgb = atmosfera interpolada por bioma, w = bruma natural do bioma
    rain_accum: f32,

    // Cursor UI
    mouse_x: f32,
    mouse_y: f32,
    mouse_dx: f32,
    mouse_dy: f32,
    ui_left_clicked: bool,
    ui_right_clicked: bool,
    ui_left_down: bool,
    rmb_held: bool,

    // Input & Efeitos
    keys: HashSet<KeyCode>,
    jump_just_pressed: bool,
    dash_just_pressed: bool,
    selected_slot: usize,
    day_time: f32,
    target_day_time: f32,
    hud_visible: bool,
    particles: ParticlePool,
    projectiles: ProjectilePool,
    fauna: FaunaSystem,
    combat: CombatSystem,
    events: WorldEventSystem,
    world_map: WorldMapState,
    opened_chests: HashSet<(i32, i32, i32)>,
    triggered_pois: HashSet<(i32, i32, u8)>,
    cleared_dungeons: HashSet<(i32, i32, u8)>,
    active_dungeon: Option<ActiveDungeonState>,
    poi_scan_accum: f32,
    coop: CoopManager,
    chat_open: bool,
    chat_draft: String,
    net_player_accum: f32,
    net_world_accum: f32,
    audio: AudioEngine,
    gamepad: GamepadManager,
    hit_stop_timer: f32,
    basic_attack_cd: f32,
    basic_attack_cd_max: f32,
    was_night: bool,
    nights_count: u32,
    last_biome: Biome,
    biome_banner_timer: f32,
    step_dust_accum: f32,
    step_foot_toggle: bool,
    spark_accum: f32,
    wind_trail_accum: f32,
    updraft_vis_accum: f32,
    weather_accum: f32,
    smoke_accum: f32,
    rng_seed_counter: u64,

    // Telemetria
    start_time: Instant,
    last_frame: Instant,
    last_hud_update: Instant,
    frame_count: u32,
    hud_frames: u32,
    fps_display: f32,
    frame_times_ms: Vec<f32>,
    mesh_samples_us: Vec<u64>,
    last_drawn_tris: usize,
    last_drawn_chunks: usize,
}

impl VoxelCoreApp {
    fn new(
        smoke_frames_limit: Option<u32>,
        smoke_in_menu: bool,
        force_preset: Option<GraphicsPreset>,
    ) -> Self {
        let registry = BlockRegistry::load_or_embedded("data/blocks.ron");
        let profiles = ProfileStore::load_or_default(SAVES_DIR);
        let settings = UserSettings::load_or_default(SAVES_DIR);
        let initial_world = profiles.worlds.first().cloned();
        let initial_seed = initial_world
            .as_ref()
            .map(|w| w.seed)
            .unwrap_or_else(|| WorldConfig::default().seed);
        let initial_world_id = initial_world.as_ref().map(|w| w.id).unwrap_or(1);
        let initial_hardmode = initial_world.as_ref().map(|w| w.hardmode).unwrap_or(false);
        let initial_world_size = initial_world.as_ref().map(|w| w.size).unwrap_or(WorldSize::Medium);
        let initial_hero = profiles.heroes.first().cloned();
        let initial_hero_id = initial_hero.as_ref().map(|h| h.id).unwrap_or(1);
        let initial_class = initial_hero
            .as_ref()
            .map(|h| h.class)
            .unwrap_or(HeroClass::Warrior);
        let initial_appearance = initial_hero
            .as_ref()
            .map(|h| h.appearance)
            .unwrap_or_default();
        let initial_progress = initial_hero
            .as_ref()
            .map(|h| h.progress.clone())
            .unwrap_or_default();

        let world_save = if smoke_frames_limit.is_some() {
            WorldSaveData::default()
        } else {
            WorldSaveData::load_or_default(SAVES_DIR, initial_world_id)
        };

        let cfg = WorldConfig {
            seed: initial_seed,
            hardmode: initial_hardmode,
            size: initial_world_size,
            ..Default::default()
        };
        let mut sim = WorldSim::new(cfg, registry.clone());
        if !world_save.block_edits.is_empty() {
            sim.load_block_edits(&world_save.block_edits);
        }
        let init_spawn = sim.player.position;
        if let Some(rp) = world_save.respawn_pos {
            sim.player.position = Vec3::new(rp[0], rp[1] + 0.5, rp[2]);
        }
        let init_anchor = sim.player.eye_position();
        let mut init_world_map = WorldMapState::new(initial_seed, initial_hardmode, initial_world_size);
        if !world_save.explored_cells.is_empty() {
            init_world_map.apply_explored(&world_save.explored_cells);
        }
        let init_opened_chests: HashSet<(i32, i32, i32)> =
            world_save.opened_chests.iter().copied().collect();
        let init_day_time = world_save.day_time.unwrap_or(0.15).clamp(0.0, 1.0);
        let mut init_combat = CombatSystem::from_save(initial_class, &initial_progress, init_spawn, world_save.respawn_pos);
        init_combat.hero.hero_race = initial_appearance.race;
        init_combat.hero.recalc_derived_stats();
        init_combat.hero.hp = init_combat.hero.max_hp;
        sim.player.wings_tier = init_combat.hero.wings_tier;

        let (mesh_tx, worker_rx) = bounded::<MeshJob>(128);
        let (worker_tx, mesh_rx) = bounded::<MeshResult>(128);

        for _ in 0..2 {
            let rx = worker_rx.clone();
            let tx = worker_tx.clone();
            let reg = registry.clone();
            std::thread::spawn(move || {
                while let Ok(job) = rx.recv() {
                    let t0 = Instant::now();
                    let mesh = mesh_chunk_binary_greedy(&job.snap, &reg);
                    let elapsed_us = t0.elapsed().as_micros() as u64;
                    let _ = tx.send(MeshResult {
                        coord: job.snap.coord,
                        mesh,
                        elapsed_us,
                    });
                }
            });
        }

        let mut menu = MenuState::default();
        if smoke_frames_limit.is_some() {
            menu.screen = if smoke_in_menu { AppScreen::MainMenu } else { AppScreen::Playing };
        }

        let now = Instant::now();
        let init_sens = settings.mouse_sens;
        let init_muted = smoke_frames_limit.is_some() || settings.audio_muted;
        Self {
            smoke_frames_limit,
            force_preset,
            window: None,
            renderer: None,
            registry,
            sim,
            loaded_seed: initial_seed,
            loaded_world_id: initial_world_id,
            loaded_hero_id: initial_hero_id,
            autosave_accum: 0.0,
            profiles,
            settings,
            menu,
            active_hero_class: initial_class,
            active_hero_appearance: initial_appearance,
            mesh_tx,
            mesh_rx,
            in_flight_meshes: HashSet::new(),
            cam_yaw: 0.45,
            cam_pitch: 0.24,
            cam_dist: 8.0,
            cam_dynamic_dist: 5.8,
            cam_collided_dist: 5.8,
            cam_smooth_anchor: init_anchor,
            menu_cam_pos: Vec3::new(32.0, 26.0, 32.0),
            menu_cam_target: Vec3::new(10.0, 16.5, 10.0),
            menu_cam_inited: false,
            current_fov_deg: 62.0,
            cam_kick: 0.0,
            underwater_factor: 0.0,
            mouse_sens: init_sens,
            cursor_locked: false,
            cinema_mode: false,
            drone_pos: init_anchor + Vec3::new(0.0, 4.0, 0.0),
            drone_vel: Vec3::ZERO,
            drone_yaw: 0.45,
            drone_pitch: 0.24,
            drone_target_yaw: 0.45,
            drone_target_pitch: 0.24,
            weather_mode: 0,
            weather_rain: 0.0,
            weather_mist: 0.0,
            biome_atmo: [0.36, 0.76, 1.00, 0.0],
            rain_accum: 0.0,
            mouse_x: 0.0,
            mouse_y: 0.0,
            mouse_dx: 0.0,
            mouse_dy: 0.0,
            ui_left_clicked: false,
            ui_right_clicked: false,
            ui_left_down: false,
            rmb_held: false,
            keys: HashSet::new(),
            jump_just_pressed: false,
            dash_just_pressed: false,
            selected_slot: 0,
            day_time: init_day_time,
            target_day_time: init_day_time,
            hud_visible: true,
            particles: ParticlePool::new(),
            projectiles: ProjectilePool::new(),
            fauna: FaunaSystem::new(),
            combat: init_combat,
            events: WorldEventSystem::new(),
            world_map: init_world_map,
            opened_chests: init_opened_chests,
            triggered_pois: HashSet::new(),
            cleared_dungeons: HashSet::new(),
            active_dungeon: None,
            poi_scan_accum: 0.0,
            coop: CoopManager::new(),
            chat_open: false,
            chat_draft: String::new(),
            net_player_accum: 0.0,
            net_world_accum: 0.0,
            audio: AudioEngine::new(init_muted),
            gamepad: GamepadManager::new(),
            hit_stop_timer: 0.0,
            basic_attack_cd: 0.0,
            basic_attack_cd_max: 0.46,
            was_night: false,
            nights_count: 0,
            last_biome: Biome::VerdantForest,
            biome_banner_timer: 3.4,
            step_dust_accum: 0.0,
            step_foot_toggle: false,
            spark_accum: 0.0,
            wind_trail_accum: 0.0,
            updraft_vis_accum: 0.0,
            weather_accum: 0.0,
            smoke_accum: 0.0,
            rng_seed_counter: 0xA5A5_1337,
            start_time: now,
            last_frame: now,
            last_hud_update: now,
            frame_count: 0,
            hud_frames: 0,
            fps_display: 0.0,
            frame_times_ms: Vec::with_capacity(256),
            mesh_samples_us: Vec::with_capacity(256),
            last_drawn_tris: 0,
            last_drawn_chunks: 0,
        }
    }

    fn set_cursor_lock(&mut self, lock: bool) {
        if let Some(w) = &self.window {
            if lock {
                let res = w
                    .set_cursor_grab(CursorGrabMode::Locked)
                    .or_else(|_| w.set_cursor_grab(CursorGrabMode::Confined));
                if res.is_ok() {
                    w.set_cursor_visible(false);
                    self.cursor_locked = true;
                }
            } else {
                let _ = w.set_cursor_grab(CursorGrabMode::None);
                w.set_cursor_visible(true);
                self.cursor_locked = false;
            }
        }
    }

    /// Salva progresso completo do Herói atual (`saves/heroes.ron`) e estado do Mundo (`saves/world_<id>.ron`).
    fn save_active_session(&mut self) {
        if self.smoke_frames_limit.is_some() {
            return;
        }
        // 1) Atualiza progresso do Herói carregado (estilo Terraria: viaja entre mundos Solo e Co-op!)
        if let Some(h) = self.profiles.heroes.iter_mut().find(|h| h.id == self.loaded_hero_id) {
            h.progress = self.combat.hero.to_save(self.combat.pet.active);
        }
        self.profiles.save(SAVES_DIR);

        // 2) Salva delta de blocos, baús abertos, fog-of-war e fogueira do Mundo atual (nunca sobrescreve mundo local quando Client Co-op!)
        if self.loaded_world_id != 0 && !self.coop.is_client() {
            let mut opened: Vec<(i32, i32, i32)> = self.opened_chests.iter().copied().collect();
            opened.sort_unstable();
            let rp = self.combat.hero.respawn_pos;
            let wsave = WorldSaveData {
                world_id: self.loaded_world_id,
                block_edits: self.sim.export_block_edits(),
                opened_chests: opened,
                respawn_pos: Some([rp.x, rp.y, rp.z]),
                explored_cells: self.world_map.export_explored(),
                day_time: Some(self.day_time),
            };
            wsave.save(SAVES_DIR);
        }
    }

    fn reload_world_for_selection(&mut self) {
        // Salva sessão anterior antes de trocar de Herói ou Mundo!
        self.save_active_session();

        let hero_opt = self.profiles.heroes.get(self.menu.selected_hero_idx).cloned();
        let world_opt = self.profiles.worlds.get(self.menu.selected_world_idx).cloned();

        let hero_changed = hero_opt
            .as_ref()
            .map(|h| h.id != self.loaded_hero_id)
            .unwrap_or(false);
        let world_changed = world_opt
            .as_ref()
            .map(|w| {
                w.id != self.loaded_world_id
                    || w.seed != self.loaded_seed
                    || w.hardmode != self.sim.config.hardmode
                    || w.size != self.sim.config.size
            })
            .unwrap_or(false);

        if let Some(h) = &hero_opt {
            self.active_hero_class = h.class;
            self.active_hero_appearance = h.appearance;
            self.sim.player.pickaxe_tier = h.pickaxe_tier;
            self.loaded_hero_id = h.id;
        }

        if let Some(w) = &world_opt {
            if world_changed {
                let cfg = WorldConfig {
                    seed: w.seed,
                    hardmode: w.hardmode,
                    size: w.size,
                    ..Default::default()
                };
                let wsave = WorldSaveData::load_or_default(SAVES_DIR, w.id);
                let mut sim = WorldSim::new(cfg, self.registry.clone());
                if let Some(h) = &hero_opt {
                    sim.player.pickaxe_tier = h.pickaxe_tier;
                }
                if !wsave.block_edits.is_empty() {
                    sim.load_block_edits(&wsave.block_edits);
                }
                let default_spawn = sim.player.position;
                if let Some(rp) = wsave.respawn_pos {
                    sim.player.position = Vec3::new(rp[0], rp[1] + 0.5, rp[2]);
                }
                self.sim = sim;
                self.loaded_seed = w.seed;
                self.loaded_world_id = w.id;
                self.cam_smooth_anchor = self.sim.player.eye_position();
                let hprog = hero_opt.as_ref().map(|h| h.progress.clone()).unwrap_or_default();
                self.combat = CombatSystem::from_save(self.active_hero_class, &hprog, default_spawn, wsave.respawn_pos);
                self.combat.hero.hero_race = self.active_hero_appearance.race;
                self.combat.hero.recalc_derived_stats();
                self.combat.hero.hp = self.combat.hero.max_hp;
                self.sim.player.wings_tier = self.combat.hero.wings_tier;
                let mut wmap = WorldMapState::new(w.seed, w.hardmode, w.size);
                if !wsave.explored_cells.is_empty() {
                    wmap.apply_explored(&wsave.explored_cells);
                }
                self.world_map = wmap;
                self.opened_chests = wsave.opened_chests.into_iter().collect();
                if let Some(dt_saved) = wsave.day_time {
                    self.day_time = dt_saved.clamp(0.0, 1.0);
                    self.target_day_time = self.day_time;
                }
                self.biome_banner_timer = 3.4;
                self.in_flight_meshes.clear();
                while self.mesh_rx.try_recv().is_ok() {}
                if let Some(r) = &mut self.renderer {
                    r.chunk_meshes.clear();
                }
            } else if hero_changed {
                // Mesmo mundo, mas trocou de Herói (estilo Terraria!): carrega progresso do novo herói mantendo o mundo!
                if let Some(h) = &hero_opt {
                    let cur_respawn = self.combat.hero.respawn_pos;
                    self.combat.hero = combat::HeroCombatStats::from_save(
                        h.class,
                        &h.progress,
                        cur_respawn,
                        Some([cur_respawn.x, cur_respawn.y, cur_respawn.z]),
                    );
                    self.combat.hero.hero_race = h.appearance.race;
                    self.combat.hero.recalc_derived_stats();
                    self.combat.hero.hp = self.combat.hero.max_hp;
                    self.sim.player.wings_tier = self.combat.hero.wings_tier;
                    self.combat.pet.active = h.progress.has_fox_pet;
                    if h.progress.has_fox_pet {
                        self.combat.pet.pos = self.sim.player.position + Vec3::new(1.6, 0.0, 1.4);
                    }
                }
            }
            // Aplica Dificuldade (Peaceful / Normal / Hardmode) e Frequência de Eventos do Mundo!
            let eff_diff = if w.hardmode { 2 } else { w.difficulty };
            self.combat.peaceful_mode = eff_diff == 0;
            self.events.set_frequency(w.event_freq);
        }
    }

    fn refresh_world_summaries(&mut self) {
        self.menu.world_summaries.clear();
        let total_cells = MAP_GRID * MAP_GRID;
        for w in &self.profiles.worlds {
            let sum = WorldSaveData::read_summary(SAVES_DIR, w.id, total_cells);
            self.menu.world_summaries.insert(w.id, sum);
        }
    }

    fn begin_world_entry(&mut self, is_coop_host: bool) {
        self.settings.last_hero_id = self.loaded_hero_id;
        self.settings.last_world_id = self.loaded_world_id;
        self.settings.save(SAVES_DIR);
        self.menu.focus = TextFieldFocus::None;
        if self.smoke_frames_limit.is_some() {
            self.menu.screen = AppScreen::Playing;
            self.set_cursor_lock(true);
            return;
        }
        self.menu.loading_timer = 0.0;
        self.menu.loading_progress = 0.08;
        self.menu.loading_chunks_ready = self.renderer.as_ref().map_or(0, |r| r.chunk_meshes.len());
        self.menu.loading_chunks_target = 28;
        self.menu.loading_tip_idx = self.menu.loading_tip_idx.wrapping_add(1);
        self.menu.loading_is_coop_host = is_coop_host;
        self.menu.screen = AppScreen::LoadingWorld;
        self.set_cursor_lock(false);
    }

    fn handle_ui_action(&mut self, action: UiAction, event_loop: &ActiveEventLoop) {
        if action != UiAction::None {
            self.audio.send(AudioCmd::UiClick);
        }
        match action {
            UiAction::None => {}
            UiAction::EnterMainMenu => {
                self.menu.screen = AppScreen::MainMenu;
                self.audio.send(AudioCmd::MagicCast);
            }
            UiAction::ContinueLastSession => {
                if let Some(hi) = self.profiles.heroes.iter().position(|h| h.id == self.settings.last_hero_id) {
                    self.menu.selected_hero_idx = hi;
                }
                if let Some(wi) = self.profiles.worlds.iter().position(|w| w.id == self.settings.last_world_id) {
                    self.menu.selected_world_idx = wi;
                }
                self.handle_ui_action(UiAction::EnterWorld, event_loop);
                return;
            }
            UiAction::OpenCodex => {
                self.menu.screen = AppScreen::Codex;
                self.menu.codex_tab = 0;
                self.menu.codex_entry = 0;
                self.menu.preview_yaw_offset = 0.0;
                self.menu.preview_idle_timer = 0.0;
                self.menu.focus = TextFieldFocus::None;
            }
            UiAction::OpenCredits => {
                self.menu.screen = AppScreen::Credits;
                self.menu.focus = TextFieldFocus::None;
            }
            UiAction::SetMenuAtmosphere(mode) => {
                match mode {
                    0 => { self.target_day_time = 0.24; self.weather_mode = 0; } // Dawn
                    1 => { self.target_day_time = 0.46; self.weather_mode = 0; } // Sunset
                    2 => { self.target_day_time = 0.84; self.weather_mode = 0; } // Night
                    _ => { self.target_day_time = 0.34; self.weather_mode = 1; } // Rain
                }
            }
            UiAction::OpenHeroSelect => {
                self.menu.screen = AppScreen::HeroSelect;
                self.menu.editing_hero_idx = None;
                self.menu.preview_endgame_gear = false;
                self.menu.preview_face_zoom = false;
                self.menu.preview_yaw_offset = 0.0;
                self.menu.preview_idle_timer = 0.0;
                self.menu.preview_dragging = false;
                self.menu.hero_create_step = 0;
                self.menu.focus = TextFieldFocus::None;
                if self.menu.selected_hero_idx >= self.profiles.heroes.len() {
                    self.menu.selected_hero_idx = 0;
                }
            }
            UiAction::OpenHeroCreate => {
                self.menu.screen = AppScreen::HeroCreate;
                self.menu.editing_hero_idx = None;
                self.menu.preview_endgame_gear = false;
                self.menu.preview_face_zoom = false;
                self.menu.hero_create_step = 0;
                self.menu.draft_hero_name.clear();
                self.menu.draft_hero_title_idx = 0;
                self.menu.draft_hero_class = HeroClass::Warrior;
                self.menu.draft_hero_appearance = HeroAppearance::default();
                self.menu.preview_yaw_offset = 0.0;
                self.menu.preview_idle_timer = 0.0;
                self.menu.preview_dragging = false;
                self.menu.focus = TextFieldFocus::None;
            }
            UiAction::EditHero(idx) => {
                if let Some(h) = self.profiles.heroes.get(idx).cloned() {
                    self.menu.editing_hero_idx = Some(idx);
                    self.menu.preview_endgame_gear = false;
                    self.menu.preview_face_zoom = false;
                    self.menu.hero_create_step = 2;
                    self.menu.draft_hero_name = h.name.clone();
                    self.menu.draft_hero_title_idx = HERO_TITLES
                        .iter()
                        .position(|&t| t.eq_ignore_ascii_case(h.title.trim()))
                        .unwrap_or(0);
                    self.menu.draft_hero_class = h.class;
                    self.menu.draft_hero_appearance = h.appearance;
                    self.menu.preview_yaw_offset = 0.0;
                    self.menu.preview_idle_timer = 0.0;
                    self.menu.preview_dragging = false;
                    self.menu.focus = TextFieldFocus::None;
                    self.menu.screen = AppScreen::HeroCreate;
                }
            }
            UiAction::ConfirmCreateHero => {
                let title = HERO_TITLES[self.menu.draft_hero_title_idx % HERO_TITLES.len()].to_string();
                if let Some(edit_idx) = self.menu.editing_hero_idx.take() {
                    if let Some(h) = self.profiles.heroes.get_mut(edit_idx) {
                        let clean = self.menu.draft_hero_name.trim();
                        if !clean.is_empty() {
                            h.name = clean.to_uppercase();
                        }
                        h.title = title;
                        h.appearance = self.menu.draft_hero_appearance;
                        if self.loaded_hero_id == h.id {
                            self.active_hero_appearance = h.appearance;
                            self.combat.hero.hero_race = h.appearance.race;
                            self.combat.hero.recalc_derived_stats();
                        }
                    }
                    self.profiles.save(SAVES_DIR);
                    self.menu.selected_hero_idx = edit_idx;
                    self.menu.hero_page = edit_idx / 4;
                } else {
                    let idx = self.profiles.create_hero_with_title(
                        self.menu.draft_hero_name.clone(),
                        title,
                        self.menu.draft_hero_class,
                        self.menu.draft_hero_appearance,
                    );
                    self.profiles.save(SAVES_DIR);
                    self.menu.selected_hero_idx = idx;
                    self.menu.hero_page = idx / 4;
                    self.active_hero_class = self.menu.draft_hero_class;
                    self.active_hero_appearance = self.menu.draft_hero_appearance;
                }
                self.menu.preview_endgame_gear = false;
                self.menu.preview_face_zoom = false;
                self.menu.preview_yaw_offset = 0.0;
                self.menu.preview_idle_timer = 0.0;
                self.menu.preview_dragging = false;
                self.menu.hero_create_step = 0;
                self.menu.focus = TextFieldFocus::None;
                self.menu.screen = AppScreen::HeroSelect;
            }
            UiAction::RandomizeHeroLook => {
                let r = self.next_random_seed();
                self.menu.draft_hero_appearance = HeroAppearance::from_rng(r);
            }
            UiAction::ToggleEndgamePreview => {
                self.menu.preview_endgame_gear = !self.menu.preview_endgame_gear;
                let p = self.sim.player.position + Vec3::new(0.0, 1.15, 0.0);
                let col = if self.menu.preview_endgame_gear {
                    [1.0, 0.80, 0.24]
                } else {
                    [0.36, 0.88, 1.0]
                };
                self.particles.spawn_magic_impact(p, col, 22);
                self.audio.send(AudioCmd::MagicCast);
            }
            UiAction::ToggleFaceZoom => {
                self.menu.preview_face_zoom = !self.menu.preview_face_zoom;
            }
            UiAction::PreviewAttack => {
                self.sim.player.trigger_swing();
                let cls = self.displayed_hero_class();
                let yaw = self.sim.player.facing_yaw;
                let fwd = Vec3::new(yaw.sin(), 0.06, yaw.cos()).normalize();
                let spawn_pos = self.sim.player.held_item_world_pos() + Vec3::new(0.0, 0.25, 0.0);
                match cls {
                    HeroClass::Mage => {
                        self.projectiles.spawn_arcane_bolt(spawn_pos, fwd);
                        self.audio.send(AudioCmd::MagicCast);
                    }
                    HeroClass::Rogue => {
                        self.projectiles.spawn_arrow(spawn_pos, fwd);
                        self.audio.send(AudioCmd::BowRelease);
                    }
                    HeroClass::Summoner => {
                        self.projectiles.spawn_void_wisps(spawn_pos, fwd);
                        self.audio.send(AudioCmd::MagicCast);
                    }
                    HeroClass::Warrior => {
                        self.projectiles.spawn_ember_slash(spawn_pos, fwd);
                        self.audio.send(AudioCmd::Swing);
                    }
                }
            }
            UiAction::DeleteHero(idx) => {
                self.profiles.delete_hero(idx);
                self.profiles.save(SAVES_DIR);
                if self.menu.selected_hero_idx >= self.profiles.heroes.len() {
                    self.menu.selected_hero_idx = self.profiles.heroes.len().saturating_sub(1);
                }
            }
            UiAction::SelectHero(idx) => {
                self.menu.selected_hero_idx = idx;
                self.menu.preview_yaw_offset = 0.0;
                self.menu.preview_idle_timer = 0.0;
                self.menu.preview_dragging = false;
                if let Some(h) = self.profiles.heroes.get(idx) {
                    self.active_hero_class = h.class;
                    self.active_hero_appearance = h.appearance;
                }
            }
            UiAction::OpenWorldSelect => {
                if let Some(h) = self.profiles.heroes.get(self.menu.selected_hero_idx) {
                    self.active_hero_class = h.class;
                    self.active_hero_appearance = h.appearance;
                }
                self.refresh_world_summaries();
                self.menu.screen = AppScreen::WorldSelect;
                self.menu.focus = TextFieldFocus::None;
                if self.menu.selected_world_idx >= self.profiles.worlds.len() {
                    self.menu.selected_world_idx = 0;
                }
            }
            UiAction::OpenWorldCreate => {
                self.menu.screen = AppScreen::WorldCreate;
                self.menu.draft_world_name = format!("REALM {}", self.profiles.worlds.len() + 1);
                self.menu.draft_world_seed = format!("{:X}", self.next_random_seed() & 0xFFFF_FFFF);
                self.menu.draft_world_hardmode = false;
                self.menu.draft_world_difficulty = 1;
                self.menu.draft_world_event_freq = 1;
                self.menu.draft_world_size = WorldSize::Medium;
                self.menu.focus = TextFieldFocus::WorldName;
            }
            UiAction::RandomizeSeed => {
                let s = self.next_random_seed() & 0xFFFF_FFFF;
                self.menu.draft_world_seed = format!("{:X}", s);
            }
            UiAction::ConfirmCreateWorld => {
                let seed = parse_seed_str(&self.menu.draft_world_seed);
                let safe_size = if self.menu.draft_world_size == WorldSize::Infinite {
                    WorldSize::Medium
                } else {
                    self.menu.draft_world_size
                };
                let idx = self.profiles.create_world_custom(
                    self.menu.draft_world_name.clone(),
                    seed,
                    safe_size,
                    self.menu.draft_world_difficulty,
                    self.menu.draft_world_event_freq,
                );
                self.profiles.save(SAVES_DIR);
                self.refresh_world_summaries();
                self.menu.selected_world_idx = idx;
                self.menu.world_page = idx / 4;
                self.reload_world_for_selection();
                self.begin_world_entry(false);
            }
            UiAction::DeleteWorld(idx) => {
                if let Some(w) = self.profiles.worlds.get(idx) {
                    WorldSaveData::delete_file(SAVES_DIR, w.id);
                }
                self.profiles.delete_world(idx);
                self.profiles.save(SAVES_DIR);
                self.refresh_world_summaries();
                if self.menu.selected_world_idx >= self.profiles.worlds.len() {
                    self.menu.selected_world_idx = self.profiles.worlds.len().saturating_sub(1);
                }
            }
            UiAction::SelectWorld(idx) => {
                self.menu.selected_world_idx = idx;
            }
            UiAction::EnterWorld => {
                self.coop.stop();
                self.combat.remote_client_mode = false;
                self.reload_world_for_selection();
                self.begin_world_entry(false);
            }
            UiAction::HostCoopWorld => {
                self.coop.stop();
                self.combat.remote_client_mode = false;
                self.reload_world_for_selection();
                let world_name = self
                    .profiles
                    .worlds
                    .get(self.menu.selected_world_idx)
                    .map(|w| w.name.clone())
                    .unwrap_or_else(|| "CO-OP REALM".to_string());
                let snap = HostJoinSnapshot {
                    world_name,
                    world_config: self.sim.config.clone(),
                    day_time: self.day_time,
                    weather_mode: self.weather_mode,
                    block_edits: self.sim.export_block_edits(),
                    opened_chests: self.opened_chests.iter().copied().collect(),
                    host_name: self.active_hero_name(),
                    host_class: self.active_hero_class,
                    host_appearance: self.active_hero_appearance,
                    host_weapon_tier: self.combat.hero.weapon_tier,
                };
                match self.coop.start_host(DEFAULT_COOP_PORT, snap) {
                    Ok(port) => {
                        self.combat.spawn_floater(
                            self.sim.player.position + Vec3::new(0.0, 2.5, 0.0),
                            format!("CO-OP HOST LIVE ON :{port}!"),
                            [0.36, 0.94, 1.0, 1.0],
                            1.35,
                        );
                        self.begin_world_entry(true);
                    }
                    Err(e) => {
                        self.coop.push_chat("CO-OP", e, true);
                        self.begin_world_entry(true);
                    }
                }
            }
            UiAction::OpenJoinCoop => {
                self.menu.coop_status_msg.clear();
                self.menu.screen = AppScreen::JoinCoop;
                self.menu.focus = TextFieldFocus::CoopAddr;
            }
            UiAction::ConfirmJoinCoop => {
                self.save_active_session();
                let hero_opt = self.profiles.heroes.get(self.menu.selected_hero_idx).cloned();
                let (hname, hclass, happ, htier, hprog) = if let Some(h) = hero_opt {
                    self.loaded_hero_id = h.id;
                    self.active_hero_class = h.class;
                    self.active_hero_appearance = h.appearance;
                    (h.name, h.class, h.appearance, h.progress.weapon_tier, h.progress)
                } else {
                    ("HERO".to_string(), self.active_hero_class, self.active_hero_appearance, 0, Default::default())
                };
                self.combat = CombatSystem::from_save(hclass, &hprog, self.sim.player.position, None);
                self.combat.hero.hero_race = happ.race;
                self.combat.hero.recalc_derived_stats();
                self.combat.hero.hp = self.combat.hero.max_hp;
                self.combat.remote_client_mode = true;
                match self.coop.connect_client(&self.menu.draft_coop_addr, hname, hclass, happ, htier) {
                    Ok(()) => {
                        self.menu.coop_status_msg = "CONNECTED! LOADING HOST WORLD...".to_string();
                        self.menu.focus = TextFieldFocus::None;
                    }
                    Err(err) => {
                        self.combat.remote_client_mode = false;
                        self.menu.coop_status_msg = err;
                    }
                }
            }
            UiAction::OpenSettings(ret) => {
                self.menu.screen = AppScreen::Settings(ret);
                self.menu.focus = TextFieldFocus::None;
            }
            UiAction::CloseSettings(ret) => {
                self.settings.mouse_sens = self.mouse_sens;
                self.settings.save(SAVES_DIR);
                self.menu.screen = match ret {
                    ReturnTarget::MainMenu => AppScreen::MainMenu,
                    ReturnTarget::Paused => AppScreen::Paused,
                };
            }
            UiAction::CyclePreset => {
                if let Some(r) = &mut self.renderer {
                    let next = r.preset.toggle();
                    self.handle_ui_action(UiAction::SetPreset(next), event_loop);
                }
            }
            UiAction::SetPreset(next_preset) => {
                if let Some(r) = &mut self.renderer {
                    r.preset = next_preset;
                    match r.preset {
                        GraphicsPreset::Potato => {
                            self.settings.view_distance = 3;
                            self.settings.shadows_enabled = false;
                            self.settings.bloom_level = 0;
                        }
                        GraphicsPreset::Low => {
                            self.settings.view_distance = 5;
                            self.settings.shadows_enabled = true;
                            self.settings.bloom_level = 1;
                        }
                        GraphicsPreset::High => {
                            self.settings.view_distance = 8;
                            self.settings.shadows_enabled = true;
                            self.settings.bloom_level = 2;
                        }
                    }
                    self.settings.save(SAVES_DIR);
                }
            }
            UiAction::SetViewDist(vd) => {
                self.settings.view_distance = vd.clamp(3, 12);
                self.settings.save(SAVES_DIR);
            }
            UiAction::SetFov(fov) => {
                self.settings.fov_deg = fov.clamp(55.0, 95.0);
                self.settings.save(SAVES_DIR);
            }
            UiAction::ToggleFullscreen => {
                self.settings.fullscreen = !self.settings.fullscreen;
                if let Some(w) = &self.window {
                    if self.settings.fullscreen {
                        w.set_fullscreen(Some(Fullscreen::Borderless(None)));
                    } else {
                        w.set_fullscreen(None);
                    }
                }
                self.settings.save(SAVES_DIR);
            }
            UiAction::ToggleShowFps => {
                self.settings.show_fps = !self.settings.show_fps;
                self.settings.save(SAVES_DIR);
            }
            UiAction::SetMasterVol(v) => {
                self.settings.master_volume = v.clamp(0.0, 1.0);
                self.audio.send(AudioCmd::SetVolumes { master: self.settings.master_volume, music: self.settings.music_volume, sfx: self.settings.sfx_volume });
                self.settings.save(SAVES_DIR);
            }
            UiAction::SetMusicVol(v) => {
                self.settings.music_volume = v.clamp(0.0, 1.0);
                self.audio.send(AudioCmd::SetVolumes { master: self.settings.master_volume, music: self.settings.music_volume, sfx: self.settings.sfx_volume });
                self.settings.save(SAVES_DIR);
            }
            UiAction::SetSfxVol(v) => {
                self.settings.sfx_volume = v.clamp(0.0, 1.0);
                self.audio.send(AudioCmd::SetVolumes { master: self.settings.master_volume, music: self.settings.music_volume, sfx: self.settings.sfx_volume });
                self.settings.save(SAVES_DIR);
            }
            UiAction::ToggleGamepad => {
                self.settings.gamepad_enabled = !self.settings.gamepad_enabled;
                self.settings.save(SAVES_DIR);
            }
            UiAction::ToggleShadows => {
                self.settings.shadows_enabled = !self.settings.shadows_enabled;
                self.settings.save(SAVES_DIR);
            }
            UiAction::SetBloom(lvl) => {
                self.settings.bloom_level = lvl.min(2);
                self.settings.save(SAVES_DIR);
            }
            UiAction::ToggleAudio => {
                self.audio.toggle_mute();
                self.settings.audio_muted = self.audio.muted;
                self.settings.save(SAVES_DIR);
            }
            UiAction::ToggleAutoCycle => {
                self.settings.auto_day_cycle = !self.settings.auto_day_cycle;
                self.settings.save(SAVES_DIR);
            }
            UiAction::SetSens(sens) => {
                self.mouse_sens = sens.clamp(0.0008, 0.0080);
                self.settings.mouse_sens = self.mouse_sens;
                self.settings.save(SAVES_DIR);
            }
            UiAction::ResetSettingsDefaults => {
                let last_h = self.settings.last_hero_id;
                let last_w = self.settings.last_world_id;
                self.settings = UserSettings::default();
                self.settings.last_hero_id = last_h;
                self.settings.last_world_id = last_w;
                self.mouse_sens = self.settings.mouse_sens;
                if let Some(r) = &mut self.renderer {
                    r.preset = GraphicsPreset::Low;
                }
                if let Some(w) = &self.window {
                    w.set_fullscreen(None);
                }
                self.audio.send(AudioCmd::SetVolumes {
                    master: self.settings.master_volume,
                    music: self.settings.music_volume,
                    sfx: self.settings.sfx_volume,
                });
                self.settings.save(SAVES_DIR);
            }
            UiAction::SetTimePreset(slot) => {
                self.target_day_time = match slot {
                    0 => 0.24,
                    1 => 0.45,
                    _ => 0.78,
                };
            }
            UiAction::ResumeGame => {
                self.menu.picked_inv_slot = None;
                self.settings.last_hero_id = self.loaded_hero_id;
                self.settings.last_world_id = self.loaded_world_id;
                self.settings.save(SAVES_DIR);
                self.menu.screen = AppScreen::Playing;
                self.set_cursor_lock(true);
            }
            UiAction::ClickInventorySlot(slot_idx) => {
                if let Some(prev) = self.menu.picked_inv_slot.take() {
                    self.combat.hero.inventory.swap_or_merge(prev, slot_idx);
                    self.combat.hero.sync_counts_from_inventory();
                    self.save_active_session();
                } else if self.combat.hero.inventory.get(slot_idx).is_some() {
                    self.menu.picked_inv_slot = Some(slot_idx);
                }
            }
            UiAction::RightClickInventorySlot(slot_idx) => {
                self.menu.picked_inv_slot = None;
                if let Some(stack) = self.combat.hero.inventory.get(slot_idx) {
                    if stack.kind == ItemKind::Potion {
                        if self.combat.use_potion(self.sim.player.position, &mut self.particles) {
                            self.save_active_session();
                        }
                    } else if slot_idx < 9 {
                        // Move da Hotbar para primeiro slot livre da Mochila (9..36)
                        if let Some(dst) = (9..36).find(|&i| self.combat.hero.inventory.get(i).is_none()) {
                            self.combat.hero.inventory.swap_or_merge(slot_idx, dst);
                            self.combat.hero.sync_counts_from_inventory();
                            self.save_active_session();
                        }
                    } else {
                        // Move da Mochila para primeiro slot livre da Hotbar (0..9)
                        let dst = (0..9)
                            .find(|&i| self.combat.hero.inventory.get(i).is_none())
                            .unwrap_or(self.selected_slot);
                        self.combat.hero.inventory.swap_or_merge(slot_idx, dst);
                        self.combat.hero.sync_counts_from_inventory();
                        self.save_active_session();
                    }
                }
            }
            UiAction::EquipGear(bag_idx) => {
                if self.combat.hero.equip_gear_from_bag(bag_idx).is_some() {
                    self.sim.player.wings_tier = self.combat.hero.wings_tier;
                    let p = self.sim.player.position;
                    self.particles.spawn_magic_impact(p + Vec3::new(0.0, 1.3, 0.0), [1.0, 0.84, 0.34], 18);
                    self.audio.send(AudioCmd::UiClick);
                    self.save_active_session();
                }
            }
            UiAction::SalvageGear(bag_idx) => {
                if let Some((gold, ess)) = self.combat.hero.salvage_gear_from_bag(bag_idx) {
                    let p = self.sim.player.position;
                    let txt = if ess > 0 {
                        format!("SALVAGED! +{}G +{} ESS", gold, ess)
                    } else {
                        format!("SALVAGED! +{}G", gold)
                    };
                    self.combat.spawn_floater(p + Vec3::new(0.0, 2.2, 0.0), txt, [1.0, 0.84, 0.34, 1.0], 1.15);
                    self.audio.send(AudioCmd::UiClick);
                    self.save_active_session();
                }
            }
            UiAction::BuildBaseHearth => {
                if self.combat.hero.wood >= 6 && self.combat.hero.stone >= 6 {
                    self.combat.hero.consume_inv_item(ItemKind::Block(BLOCK_WOOD), 6);
                    self.combat.hero.consume_inv_item(ItemKind::Block(BLOCK_STONE), 6);
                    let base_c = glam::IVec3::new(
                        self.sim.player.position.x.floor() as i32,
                        self.sim.player.position.y.floor() as i32 - 1,
                        self.sim.player.position.z.floor() as i32,
                    );
                    let mut edits: Vec<(glam::IVec3, BlockId)> = Vec::with_capacity(64);
                    // Plataforma de pedra 5x5 + Fogueira/Tochas nos cantos + Bigorna de Forja + Abrigo de Madeira!
                    for dx in -2..=2 {
                        for dz in -2..=2 {
                            edits.push((base_c + glam::IVec3::new(dx, 0, dz), BLOCK_MOSSY_STONE));
                            for dy in 1..=3 {
                                edits.push((base_c + glam::IVec3::new(dx, dy, dz), BLOCK_AIR));
                            }
                        }
                    }
                    // Pilares de madeira + teto acolhedor no fundo + bigorna/forja + tochas!
                    for dy in 1..=3 {
                        edits.push((base_c + glam::IVec3::new(-2, dy, -2), BLOCK_WOOD));
                        edits.push((base_c + glam::IVec3::new(2, dy, -2), BLOCK_WOOD));
                    }
                    for dx in -2..=2 {
                        for dz in -2..=-1 {
                            edits.push((base_c + glam::IVec3::new(dx, 4, dz), BLOCK_WOOD));
                        }
                    }
                    edits.push((base_c + glam::IVec3::new(0, 1, -2), BLOCK_DEEP_SLATE)); // Bigorna / Forja
                    edits.push((base_c + glam::IVec3::new(0, 2, -2), BLOCK_EMBER_TORCH));
                    edits.push((base_c + glam::IVec3::new(-2, 1, 2), BLOCK_EMBER_TORCH));
                    edits.push((base_c + glam::IVec3::new(2, 1, 2), BLOCK_EMBER_TORCH));
                    edits.push((base_c + glam::IVec3::new(0, 1, 2), BLOCK_RUNIC_GOLD)); // Pedra de Lar!
                    self.sim.set_blocks_batch(&edits);
                    for &(tp, bid) in &edits {
                        self.sync_block_edit(tp, bid);
                    }
                    let hearth_pos = Vec3::new(base_c.x as f32 + 0.5, (base_c.y + 1) as f32 + 0.1, base_c.z as f32 + 0.5);
                    self.combat.hero.respawn_pos = hearth_pos;
                    self.combat.hero.base_stations_mask |= 1;
                    self.combat.rest_at_campfire(hearth_pos, &mut self.particles);
                    self.combat.spawn_floater(
                        hearth_pos + Vec3::new(0.0, 2.5, 0.0),
                        "BASE HEARTH BUILT! GUIDE ALDRIC ARRIVED! [H]".to_string(),
                        [0.34, 0.96, 0.56, 1.0],
                        1.35,
                    );
                    self.audio.send(AudioCmd::MagicCast);
                    self.save_active_session();
                    self.menu.screen = AppScreen::Playing;
                    self.set_cursor_lock(true);
                }
            }
            UiAction::BuildBaseForge => {
                if self.combat.hero.stone >= 10 && self.combat.hero.copper >= 4 {
                    self.combat.hero.consume_inv_item(ItemKind::Block(BLOCK_STONE), 10);
                    self.combat.hero.consume_inv_item(ItemKind::Material(world_sim::profile::MAT_COPPER), 4);
                    let b = self.combat.hero.respawn_pos;
                    let fc = glam::IVec3::new((b.x - 3.0).floor() as i32, b.y.floor() as i32 - 1, (b.z + 1.0).floor() as i32);
                    let edits = vec![
                        (fc + glam::IVec3::new(0, 0, 0), BLOCK_DEEP_SLATE),
                        (fc + glam::IVec3::new(-1, 0, 0), BLOCK_MOSSY_STONE),
                        (fc + glam::IVec3::new(1, 0, 0), BLOCK_MOSSY_STONE),
                        (fc + glam::IVec3::new(0, 1, 0), BLOCK_DEEP_SLATE),
                        (fc + glam::IVec3::new(-1, 1, 0), BLOCK_MAGMA),
                        (fc + glam::IVec3::new(-1, 2, 0), BLOCK_DEEP_SLATE),
                        (fc + glam::IVec3::new(1, 1, 0), BLOCK_EMBER_TORCH),
                    ];
                    self.sim.set_blocks_batch(&edits);
                    for &(tp, bid) in &edits {
                        self.sync_block_edit(tp, bid);
                    }
                    self.combat.hero.base_stations_mask |= 2;
                    self.particles.spawn_magic_impact(b + Vec3::new(-3.0, 1.4, 1.0), [1.0, 0.72, 0.24], 26);
                    self.combat.spawn_floater(
                        b + Vec3::new(-3.0, 2.6, 1.0),
                        "BLACKSMITH FORGE BUILT! BORIN ARRIVED!".to_string(),
                        [0.99, 0.80, 0.34, 1.0],
                        1.35,
                    );
                    self.audio.send(AudioCmd::MagicCast);
                    self.save_active_session();
                }
            }
            UiAction::BuildBaseArcaneTable => {
                if self.combat.hero.wood >= 8 && self.combat.hero.essences >= 4 && self.combat.hero.aether >= 2 {
                    self.combat.hero.consume_inv_item(ItemKind::Block(BLOCK_WOOD), 8);
                    self.combat.hero.consume_inv_item(ItemKind::Material(MAT_ESSENCE), 4);
                    self.combat.hero.consume_inv_item(ItemKind::Material(MAT_AETHER), 2);
                    let b = self.combat.hero.respawn_pos;
                    let ac = glam::IVec3::new((b.x + 3.0).floor() as i32, b.y.floor() as i32 - 1, (b.z + 2.0).floor() as i32);
                    let edits = vec![
                        (ac + glam::IVec3::new(0, 0, 0), BLOCK_MOSSY_STONE),
                        (ac + glam::IVec3::new(0, 1, 0), BLOCK_WOOD),
                        (ac + glam::IVec3::new(0, 2, 0), BLOCK_AETHER_CRYSTAL),
                        (ac + glam::IVec3::new(1, 1, 0), BLOCK_RUNIC_GOLD),
                    ];
                    self.sim.set_blocks_batch(&edits);
                    for &(tp, bid) in &edits {
                        self.sync_block_edit(tp, bid);
                    }
                    self.combat.hero.base_stations_mask |= 4;
                    self.particles.spawn_magic_impact(b + Vec3::new(3.0, 1.5, 2.0), [0.78, 0.46, 1.0], 26);
                    self.combat.spawn_floater(
                        b + Vec3::new(3.0, 2.6, 2.0),
                        "ARCANE TABLE BUILT! ALCHEMIST LYRA ARRIVED!".to_string(),
                        [0.80, 0.50, 1.0, 1.0],
                        1.35,
                    );
                    self.audio.send(AudioCmd::MagicCast);
                    self.save_active_session();
                }
            }
            UiAction::ForgeWeapon => {
                if self.combat.hero.forge_next_weapon() {
                    let p = self.sim.player.position;
                    self.particles.spawn_magic_impact(p + Vec3::new(0.0, 1.3, 0.0), [1.0, 0.84, 0.32], 20);
                    self.combat.spawn_floater(
                        p + Vec3::new(0.0, 2.3, 0.0),
                        format!("FORGED {} WEAPON!", combat::HeroCombatStats::tier_name(self.combat.hero.weapon_tier)),
                        [1.0, 0.86, 0.34, 1.0],
                        1.3,
                    );
                    self.save_active_session();
                }
            }
            UiAction::ForgePickaxe => {
                if self.combat.hero.forge_next_pickaxe() {
                    self.sim.player.pickaxe_tier = self.combat.hero.pickaxe_tier + 2;
                    let p = self.sim.player.position;
                    self.particles.spawn_magic_impact(p + Vec3::new(0.0, 1.3, 0.0), [0.36, 0.90, 1.0], 20);
                    self.combat.spawn_floater(
                        p + Vec3::new(0.0, 2.3, 0.0),
                        format!("FORGED {} PICKAXE!", combat::HeroCombatStats::tier_name(self.combat.hero.pickaxe_tier)),
                        [0.36, 0.92, 1.0, 1.0],
                        1.3,
                    );
                    self.save_active_session();
                }
            }
            UiAction::CraftTorches => {
                if self.combat.hero.craft_torches() {
                    self.save_active_session();
                }
            }
            UiAction::ForgeArmor => {
                if self.combat.hero.forge_next_armor() {
                    let p = self.sim.player.position;
                    self.particles.spawn_magic_impact(p + Vec3::new(0.0, 1.2, 0.0), [0.34, 0.92, 0.56], 20);
                    self.combat.spawn_floater(
                        p + Vec3::new(0.0, 2.3, 0.0),
                        format!("FORGED {} ARMOR!", combat::HeroCombatStats::tier_name(self.combat.hero.armor_tier)),
                        [0.34, 0.96, 0.56, 1.0],
                        1.3,
                    );
                    self.save_active_session();
                }
            }
            UiAction::ForgeWings => {
                if self.combat.hero.forge_next_wings() {
                    self.sim.player.wings_tier = self.combat.hero.wings_tier;
                    let p = self.sim.player.position;
                    self.particles.spawn_magic_impact(p + Vec3::new(0.0, 1.4, 0.0), [0.36, 0.94, 1.0], 26);
                    self.combat.spawn_floater(
                        p + Vec3::new(0.0, 2.4, 0.0),
                        format!("CRAFTED {}!", combat::HeroCombatStats::wings_name(self.combat.hero.wings_tier)),
                        [0.42, 0.96, 1.0, 1.0],
                        1.4,
                    );
                    self.save_active_session();
                }
            }
            UiAction::CraftPotion => {
                if self.combat.hero.craft_potion() {
                    self.save_active_session();
                }
            }
            UiAction::CraftBossRelic => {
                if self.combat.hero.craft_relic() {
                    self.save_active_session();
                }
            }
            UiAction::UnlockSkillNode(node_id) => {
                if self.combat.hero.unlock_skill_node(node_id as usize) {
                    let p = self.sim.player.position;
                    let tree = world_sim::profile::skill_tree_for(self.active_hero_class);
                    let nname = tree.get(node_id as usize).map_or("SKILL", |d| d.name);
                    self.particles.spawn_magic_impact(p + Vec3::new(0.0, 1.4, 0.0), [1.0, 0.84, 0.30], 24);
                    self.combat.spawn_floater(
                        p + Vec3::new(0.0, 2.4, 0.0),
                        format!("UNLOCKED: {}!", nname),
                        [1.0, 0.88, 0.34, 1.0],
                        1.35,
                    );
                    self.audio.send(AudioCmd::MagicCast);
                    self.save_active_session();
                }
            }
            UiAction::RespecSkillTree => {
                let pts = self.combat.hero.respec_skill_tree();
                if pts > 0 {
                    let p = self.sim.player.position;
                    self.particles.spawn_magic_impact(p + Vec3::new(0.0, 1.3, 0.0), [0.36, 0.92, 1.0], 20);
                    self.combat.spawn_floater(
                        p + Vec3::new(0.0, 2.3, 0.0),
                        format!("RESPEC! +{} SKILL POINTS", pts),
                        [0.36, 0.94, 1.0, 1.0],
                        1.3,
                    );
                    self.audio.send(AudioCmd::UiClick);
                    self.save_active_session();
                }
            }
            UiAction::OpenInventory => {
                self.menu.preview_yaw_offset = 0.0;
                self.menu.preview_idle_timer = 0.0;
                self.menu.preview_dragging = false;
                self.menu.screen = AppScreen::Inventory;
            }
            UiAction::OpenSkillTree => {
                self.menu.screen = AppScreen::SkillTree;
            }
            UiAction::MapZoomOut => {
                self.world_map.zoom_by(1.0 / 1.35);
            }
            UiAction::MapZoomIn => {
                self.world_map.zoom_by(1.35);
            }
            UiAction::MapPan(dcx, dcz) => {
                self.world_map.pan_by_cells(dcx, dcz);
            }
            UiAction::MapCenterPlayer => {
                self.world_map.center_on(self.sim.player.position);
            }
            UiAction::BackToMainMenu => {
                self.save_active_session();
                self.coop.stop();
                self.combat.remote_client_mode = false;
                self.chat_open = false;
                self.chat_draft.clear();
                self.set_cursor_lock(false);
                self.keys.clear();
                self.menu.screen = AppScreen::MainMenu;
                self.menu.focus = TextFieldFocus::None;
            }
            UiAction::QuitGame => {
                self.save_active_session();
                self.coop.stop();
                self.settings.save(SAVES_DIR);
                event_loop.exit();
            }
        }
    }

    fn next_random_seed(&mut self) -> u64 {
        let nanos = self.start_time.elapsed().as_nanos() as u64;
        self.rng_seed_counter = self
            .rng_seed_counter
            .wrapping_mul(6364136223846793005)
            .wrapping_add(nanos ^ 0x9E37_79B9_7F4A_7C15);
        self.rng_seed_counter
    }

    fn active_hero_name(&self) -> String {
        self.profiles
            .heroes
            .iter()
            .find(|h| h.id == self.loaded_hero_id)
            .or_else(|| self.profiles.heroes.get(self.menu.selected_hero_idx))
            .map(|h| h.name.clone())
            .unwrap_or_else(|| "HERO".to_string())
    }

    fn spawn_remote_projectile(&mut self, kind: u8, origin: Vec3, dir: Vec3) {
        match kind {
            0 => self.projectiles.spawn_arcane_bolt(origin, dir),
            1 => self.projectiles.spawn_arrow(origin, dir),
            2 => self.projectiles.spawn_void_wisps(origin, dir),
            _ => self.projectiles.spawn_ember_slash(origin, dir),
        }
    }

    fn broadcast_projectile(&self, kind: u8, origin: Vec3, dir: Vec3) {
        if !self.coop.is_online() {
            return;
        }
        let o = [origin.x, origin.y, origin.z];
        let d = [dir.x, dir.y, dir.z];
        if self.coop.is_host() {
            self.coop.host_broadcast(
                ServerMessage::BroadcastProjectile {
                    owner_id: 1,
                    kind,
                    origin: o,
                    dir: d,
                },
                None,
            );
        } else {
            self.coop.client_send(ClientMessage::CastProjectile {
                kind,
                origin: o,
                dir: d,
            });
        }
    }

    fn sync_block_edit(&self, pos: glam::IVec3, block_id: BlockId) {
        if !self.coop.is_online() {
            return;
        }
        let ed = VoxelEdit {
            wx: pos.x,
            wy: pos.y,
            wz: pos.z,
            block_id,
        };
        if self.coop.is_host() {
            self.coop.update_host_snapshot_state(
                self.day_time,
                self.weather_mode,
                self.combat.hero.weapon_tier,
                Some(ed),
                None,
            );
            self.coop
                .host_broadcast(ServerMessage::BroadcastVoxelEdit(ed), None);
        } else {
            self.coop.client_send(ClientMessage::RequestVoxelEdit(ed));
        }
    }

    fn spawn_world_event(&mut self) {
        let (kind, pos, crater_edits) =
            self.events
                .trigger_next(self.sim.player.position, self.cam_yaw, &self.sim.config);
        for (bpos, bid) in crater_edits {
            self.sim.set_block(bpos, bid);
            self.sync_block_edit(bpos, bid);
        }
        let zlv = danger_level_at(pos.x, pos.z, &self.sim.config);
        let col = kind.beam_rgb();
        let spawn_ring = |combat: &mut CombatSystem, cfg: &WorldConfig, entries: &[(EnemyKind, bool)]| {
            let n = entries.len().max(1) as f32;
            for (i, &(ek, elite)) in entries.iter().enumerate() {
                let ang = (i as f32) * (std::f32::consts::TAU / n) + 0.35;
                let r = if elite { 4.2 } else { 7.0 };
                let ex = pos.x + ang.cos() * r;
                let ez = pos.z + ang.sin() * r;
                let (sy, _) = sample_surface_height(ex.floor() as i32, ez.floor() as i32, cfg);
                let epos = Vec3::new(ex, (sy + 1) as f32, ez);
                combat.spawn_event_enemy(ek, epos, zlv, elite, col);
            }
        };
        match kind {
            WorldEventKind::MeteorShower => {
                spawn_ring(
                    &mut self.combat,
                    &self.sim.config,
                    &[
                        (EnemyKind::MagmaElemental, false),
                        (EnemyKind::MagmaElemental, false),
                        (EnemyKind::CrystalSentinel, true),
                    ],
                );
            }
            WorldEventKind::GoblinRaid => {
                spawn_ring(
                    &mut self.combat,
                    &self.sim.config,
                    &[
                        (EnemyKind::Goblin, false),
                        (EnemyKind::Goblin, false),
                        (EnemyKind::Goblin, false),
                        (EnemyKind::GoblinArcher, false),
                        (EnemyKind::GoblinArcher, false),
                        (EnemyKind::Goblin, true),
                    ],
                );
            }
            WorldEventKind::BloodMoon => {
                self.target_day_time = 0.85;
                spawn_ring(
                    &mut self.combat,
                    &self.sim.config,
                    &[
                        (EnemyKind::BogWraith, false),
                        (EnemyKind::BogWraith, false),
                        (EnemyKind::SkeletonMage, false),
                        (EnemyKind::SkeletonMage, false),
                        (EnemyKind::CorruptedSamurai, true),
                    ],
                );
            }
            WorldEventKind::SkyRiftTrial => {
                spawn_ring(
                    &mut self.combat,
                    &self.sim.config,
                    &[
                        (EnemyKind::CrystalSentinel, false),
                        (EnemyKind::CrystalSentinel, false),
                        (EnemyKind::SkeletonMage, false),
                        (EnemyKind::BogWraith, true),
                    ],
                );
            }
            WorldEventKind::WanderingCaravan => {
                self.particles
                    .spawn_magic_impact(pos + Vec3::new(0.0, 1.5, 0.0), [0.34, 0.94, 0.72], 28);
            }
        }
        self.particles
            .spawn_magic_impact(pos + Vec3::new(0.0, 2.0, 0.0), col, 32);
        self.combat.spawn_floater(
            self.sim.player.position + Vec3::new(0.0, 2.7, 0.0),
            format!("WORLD EVENT: {}!", kind.title()),
            kind.color_rgba(),
            1.45,
        );
        self.coop.push_chat(
            "EVENT",
            format!("{} BEGAN! FOLLOW THE SKY BEAM!", kind.title()),
            true,
        );
        self.audio.send(AudioCmd::MagicCast);
    }

    /// Processa todos os pacotes TCP Co-op recebidos e envia atualizações periódicas (20Hz player / 12Hz mundo).
    fn pump_coop(&mut self, dt: f32) {
        self.coop.tick(dt);
        if !self.coop.is_online() {
            return;
        }

        let events = self.coop.poll_events();
        for ev in events {
            match ev {
                CoopEvent::HostClientJoined {
                    id,
                    name,
                    class,
                    appearance,
                    weapon_tier,
                } => {
                    self.coop.peers.insert(
                        id,
                        RemotePeer::new(name.clone(), class, appearance, weapon_tier),
                    );
                    let msg = format!("{name} JOINED THE REALM!");
                    self.coop.push_chat("CO-OP", msg.clone(), true);
                    self.coop.host_broadcast(
                        ServerMessage::BroadcastChat {
                            sender: "CO-OP".to_string(),
                            text: msg,
                        },
                        None,
                    );
                }
                CoopEvent::HostClientLeft { id, name } => {
                    self.coop.peers.remove(&id);
                    let msg = format!("{name} LEFT THE REALM.");
                    self.coop.push_chat("CO-OP", msg.clone(), true);
                    self.coop.host_broadcast(
                        ServerMessage::BroadcastChat {
                            sender: "CO-OP".to_string(),
                            text: msg,
                        },
                        None,
                    );
                }
                CoopEvent::HostClientMsg {
                    from_id,
                    from_name,
                    msg,
                } => match msg {
                    ClientMessage::Join { .. } => {}
                    ClientMessage::PlayerUpdate(motion) => {
                        if let Some(peer) = self.coop.peers.get_mut(&from_id) {
                            peer.apply_motion(motion);
                        }
                        self.coop.host_broadcast(
                            ServerMessage::PeerUpdate {
                                id: from_id,
                                motion,
                            },
                            Some(from_id),
                        );
                    }
                    ClientMessage::RequestVoxelEdit(ed) => {
                        self.sim
                            .set_block(glam::IVec3::new(ed.wx, ed.wy, ed.wz), ed.block_id);
                        self.coop.update_host_snapshot_state(
                            self.day_time,
                            self.weather_mode,
                            self.combat.hero.weapon_tier,
                            Some(ed),
                            None,
                        );
                        self.coop
                            .host_broadcast(ServerMessage::BroadcastVoxelEdit(ed), Some(from_id));
                    }
                    ClientMessage::CastProjectile { kind, origin, dir } => {
                        self.spawn_remote_projectile(
                            kind,
                            Vec3::new(origin[0], origin[1], origin[2]),
                            Vec3::new(dir[0], dir[1], dir[2]),
                        );
                        self.coop.host_broadcast(
                            ServerMessage::BroadcastProjectile {
                                owner_id: from_id,
                                kind,
                                origin,
                                dir,
                            },
                            Some(from_id),
                        );
                    }
                    ClientMessage::DamageEnemy {
                        enemy_idx,
                        is_boss,
                        dmg,
                        push,
                    } => {
                        self.combat.apply_remote_damage(
                            enemy_idx,
                            is_boss,
                            dmg,
                            Vec3::new(push[0], push[1], push[2]),
                            &mut self.particles,
                            self.sim.player.position,
                        );
                    }
                    ClientMessage::OpenChest { key, pos } => {
                        if !self.opened_chests.contains(&key) {
                            self.opened_chests.insert(key);
                            let cp = Vec3::new(pos[0], pos[1], pos[2]);
                            self.combat.open_treasure_chest(cp, &mut self.particles);
                            self.coop.update_host_snapshot_state(
                                self.day_time,
                                self.weather_mode,
                                self.combat.hero.weapon_tier,
                                None,
                                Some(key),
                            );
                            self.coop.host_broadcast(
                                ServerMessage::BroadcastChestOpened { key, pos },
                                None,
                            );
                            self.coop.host_broadcast(
                                ServerMessage::ShareReward {
                                    xp: 35,
                                    gold: 25,
                                    essence: 2,
                                    potion: true,
                                    pos,
                                    reason: "TREASURE CHEST!".to_string(),
                                },
                                None,
                            );
                        }
                    }
                    ClientMessage::SummonBoss { kind, altar } => {
                        let ap = Vec3::new(altar[0], altar[1], altar[2]);
                        if !self.combat.boss.active {
                            self.combat.hero.boss_relics = self.combat.hero.boss_relics.max(1);
                            let _ = self
                                .combat
                                .summon_boss(BossKind::from_u8(kind), ap, &mut self.particles);
                        }
                    }
                    ClientMessage::CoopHealPulse { origin, amount } => {
                        let op = Vec3::new(origin[0], origin[1], origin[2]);
                        if self.sim.player.position.distance(op) <= 22.0 {
                            self.combat.hero.hp =
                                (self.combat.hero.hp + amount).min(self.combat.hero.max_hp);
                            self.combat.spawn_floater(
                                self.sim.player.position + Vec3::new(0.0, 2.3, 0.0),
                                format!("+{:.0} HP ({from_name})", amount),
                                [0.36, 0.98, 0.56, 1.0],
                                1.2,
                            );
                        }
                        self.coop.host_broadcast(
                            ServerMessage::BroadcastHeal {
                                sender: from_name,
                                origin,
                                amount,
                            },
                            Some(from_id),
                        );
                    }
                    ClientMessage::Chat(text) => {
                        self.coop.push_chat(from_name.clone(), text.clone(), false);
                        self.coop.host_broadcast(
                            ServerMessage::BroadcastChat {
                                sender: from_name,
                                text,
                            },
                            None,
                        );
                    }
                },
                CoopEvent::ClientServerMsg(msg) => match msg {
                    ServerMessage::Welcome {
                        player_id,
                        world_name,
                        world_config,
                        day_time,
                        weather_mode,
                        initial_edits,
                        opened_chests,
                    } => {
                        self.coop.local_player_id = player_id;
                        let mut sim = WorldSim::new(world_config.clone(), self.registry.clone());
                        if !initial_edits.is_empty() {
                            sim.load_block_edits(&initial_edits);
                        }
                        self.sim = sim;
                        self.loaded_seed = world_config.seed;
                        self.cam_smooth_anchor = self.sim.player.eye_position();
                        self.world_map = WorldMapState::new(world_config.seed, world_config.hardmode, world_config.size);
                        self.opened_chests = opened_chests.into_iter().collect();
                        self.day_time = day_time;
                        self.target_day_time = day_time;
                        self.weather_mode = weather_mode;
                        self.combat.hero.respawn_pos = self.sim.player.position;
                        self.combat.remote_client_mode = true;
                        self.in_flight_meshes.clear();
                        while self.mesh_rx.try_recv().is_ok() {}
                        if let Some(r) = &mut self.renderer {
                            r.chunk_meshes.clear();
                        }
                        self.coop.push_chat(
                            "CO-OP",
                            format!("JOINED WORLD '{world_name}'! PRESS [ENTER] TO CHAT"),
                            true,
                        );
                        self.menu.coop_status_msg.clear();
                        self.settings.last_hero_id = self.loaded_hero_id;
                self.settings.last_world_id = self.loaded_world_id;
                self.settings.save(SAVES_DIR);
                self.menu.screen = AppScreen::Playing;
                        self.set_cursor_lock(true);
                    }
                    ServerMessage::PeerJoined {
                        id,
                        name,
                        class,
                        appearance,
                        weapon_tier,
                    } => {
                        if id != self.coop.local_player_id {
                            self.coop.peers.insert(
                                id,
                                RemotePeer::new(name.clone(), class, appearance, weapon_tier),
                            );
                            self.coop
                                .push_chat("CO-OP", format!("{name} IS IN THIS REALM!"), true);
                        }
                    }
                    ServerMessage::PeerLeft { id } => {
                        if let Some(p) = self.coop.peers.remove(&id) {
                            self.coop
                                .push_chat("CO-OP", format!("{} DISCONNECTED.", p.name), true);
                        }
                    }
                    ServerMessage::PeerUpdate { id, motion } => {
                        if let Some(peer) = self.coop.peers.get_mut(&id) {
                            peer.apply_motion(motion);
                        }
                    }
                    ServerMessage::BroadcastVoxelEdit(ed) => {
                        self.sim
                            .set_block(glam::IVec3::new(ed.wx, ed.wy, ed.wz), ed.block_id);
                    }
                    ServerMessage::BroadcastProjectile {
                        owner_id,
                        kind,
                        origin,
                        dir,
                    } => {
                        if owner_id != self.coop.local_player_id {
                            self.spawn_remote_projectile(
                                kind,
                                Vec3::new(origin[0], origin[1], origin[2]),
                                Vec3::new(dir[0], dir[1], dir[2]),
                            );
                        }
                    }
                    ServerMessage::WorldStateSync {
                        day_time,
                        weather_mode,
                        enemies,
                        boss,
                    } => {
                        self.target_day_time = day_time;
                        self.weather_mode = weather_mode;
                        self.combat.apply_net_state(&enemies, boss.as_ref());
                    }
                    ServerMessage::ShareReward {
                        xp,
                        gold,
                        essence,
                        potion,
                        pos,
                        reason,
                    } => {
                        self.combat.receive_shared_reward(
                            xp,
                            gold,
                            essence,
                            potion,
                            Vec3::new(pos[0], pos[1], pos[2]),
                            &reason,
                            self.sim.player.position,
                            &mut self.particles,
                        );
                        self.audio.send(AudioCmd::UiClick);
                        self.save_active_session();
                    }
                    ServerMessage::BroadcastChestOpened { key, pos } => {
                        self.opened_chests.insert(key);
                        self.particles.spawn_magic_impact(
                            Vec3::new(pos[0], pos[1] + 0.6, pos[2]),
                            [1.0, 0.84, 0.34],
                            20,
                        );
                    }
                    ServerMessage::BroadcastHeal {
                        sender,
                        origin,
                        amount,
                    } => {
                        let op = Vec3::new(origin[0], origin[1], origin[2]);
                        if self.sim.player.position.distance(op) <= 22.0 {
                            self.combat.hero.hp =
                                (self.combat.hero.hp + amount).min(self.combat.hero.max_hp);
                            self.combat.spawn_floater(
                                self.sim.player.position + Vec3::new(0.0, 2.3, 0.0),
                                format!("+{:.0} HP ({sender})", amount),
                                [0.36, 0.98, 0.56, 1.0],
                                1.2,
                            );
                            self.particles.spawn_magic_impact(
                                self.sim.player.position + Vec3::new(0.0, 1.0, 0.0),
                                [0.36, 0.96, 0.56],
                                16,
                            );
                        }
                    }
                    ServerMessage::BroadcastChat { sender, text } => {
                        self.coop.push_chat(sender, text, false);
                    }
                },
                CoopEvent::ClientDisconnected(err) => {
                    self.save_active_session();
                    self.coop.stop();
                    self.combat.remote_client_mode = false;
                    self.set_cursor_lock(false);
                    self.menu.coop_status_msg = format!("DISCONNECTED: {err}");
                    self.menu.screen = AppScreen::JoinCoop;
                }
            }
        }

        // Envio imediato de hits do Client pro Host (latência zero!)
        if self.coop.is_client() && !self.combat.pending_client_hits.is_empty() {
            for (enemy_idx, is_boss, dmg, push) in self.combat.pending_client_hits.drain(..) {
                self.coop.client_send(ClientMessage::DamageEnemy {
                    enemy_idx,
                    is_boss,
                    dmg,
                    push,
                });
            }
        }

        // Envio imediato de Shared Fair Loot do Host para todos os Clients!
        if self.coop.is_host() && !self.combat.pending_shared_rewards.is_empty() {
            for (xp, gold, essence, potion, pos, reason) in
                self.combat.pending_shared_rewards.drain(..)
            {
                self.coop.host_broadcast(
                    ServerMessage::ShareReward {
                        xp,
                        gold,
                        essence,
                        potion,
                        pos: [pos.x, pos.y, pos.z],
                        reason,
                    },
                    None,
                );
            }
        }

        // Sincronização cinemática de jogador (20 Hz)
        self.net_player_accum += dt;
        if self.net_player_accum >= 0.05 {
            self.net_player_accum = 0.0;
            let motion = build_local_motion(
                &self.sim.player,
                self.combat.hero.weapon_tier,
                self.combat.hero.hp,
                self.combat.hero.max_hp,
            );
            if self.coop.is_host() {
                self.coop.host_broadcast(
                    ServerMessage::PeerUpdate { id: 1, motion },
                    None,
                );
            } else {
                self.coop.client_send(ClientMessage::PlayerUpdate(motion));
            }
        }

        // Sincronização de mundo + inimigos + Boss pelo Host (12 Hz)
        if self.coop.is_host() {
            self.net_world_accum += dt;
            if self.net_world_accum >= 0.083 {
                self.net_world_accum = 0.0;
                let (enemies, boss) = self.combat.export_net_state();
                self.coop.update_host_snapshot_state(
                    self.day_time,
                    self.weather_mode,
                    self.combat.hero.weapon_tier,
                    None,
                    None,
                );
                self.coop.host_broadcast(
                    ServerMessage::WorldStateSync {
                        day_time: self.day_time,
                        weather_mode: self.weather_mode,
                        enemies,
                        boss,
                    },
                    None,
                );
            }
        }
    }

    fn displayed_hero_class(&self) -> HeroClass {
        match self.menu.screen {
            AppScreen::HeroCreate => self.menu.draft_hero_class,
            AppScreen::Codex if self.menu.codex_tab == 0 => HeroClass::ALL[self.menu.codex_entry.min(3)],
            AppScreen::HeroSelect => self
                .profiles
                .heroes
                .get(self.menu.selected_hero_idx)
                .map(|h| h.class)
                .unwrap_or(self.active_hero_class),
            _ => self.active_hero_class,
        }
    }

    fn displayed_hero_appearance(&self) -> HeroAppearance {
        match self.menu.screen {
            AppScreen::HeroCreate => self.menu.draft_hero_appearance,
            AppScreen::HeroSelect => self
                .profiles
                .heroes
                .get(self.menu.selected_hero_idx)
                .map(|h| h.appearance)
                .unwrap_or(self.active_hero_appearance),
            _ => self.active_hero_appearance,
        }
    }

    fn displayed_hero_gear(&self) -> HeroVisualGear {
        match self.menu.screen {
            AppScreen::HeroCreate => {
                if self.menu.preview_endgame_gear {
                    let eq = EquippedGear::endgame_preview_for(self.menu.draft_hero_class);
                    HeroVisualGear::from_equipped(&eq)
                } else if let Some(edit_idx) = self.menu.editing_hero_idx {
                    if let Some(h) = self.profiles.heroes.get(edit_idx) {
                        let eq = h.progress.equipped.clone().unwrap_or_else(|| {
                            EquippedGear::starter_for(
                                h.class,
                                h.progress.weapon_tier,
                                h.progress.pickaxe_tier,
                                h.progress.armor_tier,
                                h.progress.wings_tier,
                            )
                        });
                        HeroVisualGear::from_equipped(&eq)
                    } else {
                        HeroVisualGear::default()
                    }
                } else {
                    HeroVisualGear::default()
                }
            }
            AppScreen::HeroSelect => {
                if let Some(h) = self.profiles.heroes.get(self.menu.selected_hero_idx) {
                    let eq = h.progress.equipped.clone().unwrap_or_else(|| {
                        EquippedGear::starter_for(
                            h.class,
                            h.progress.weapon_tier,
                            h.progress.pickaxe_tier,
                            h.progress.armor_tier,
                            h.progress.wings_tier,
                        )
                    });
                    HeroVisualGear::from_equipped(&eq)
                } else {
                    HeroVisualGear::default()
                }
            }
            AppScreen::Codex if self.menu.codex_tab == 0 => {
                let cls = HeroClass::ALL[self.menu.codex_entry.min(3)];
                let eq = EquippedGear::endgame_preview_for(cls);
                HeroVisualGear::from_equipped(&eq)
            }
            _ => HeroVisualGear::from_equipped(&self.combat.hero.equipped),
        }
    }

    fn compute_camera(&self, time_sec: f32) -> (Vec3, Vec3, Vec3) {
        match self.menu.screen {
            // Palco 3D central no Codex (Classes 3D e Bosses 3D girando sobre o pedestal!)
            AppScreen::Codex if self.menu.codex_tab <= 1 => {
                let p = self.sim.player.position;
                let is_boss = self.menu.codex_tab == 1;
                let angle = self.sim.player.facing_yaw + 0.28 + self.menu.preview_yaw_offset;
                let dist = if is_boss { 9.2 } else { 6.25 };
                let center = p + Vec3::new(0.0, if is_boss { 2.05 } else { 1.40 }, 0.0);
                let cam_pos = center + Vec3::new(angle.sin() * dist, if is_boss { 1.05 } else { 0.52 }, angle.cos() * dist);
                let forward = (center - cam_pos).normalize();
                let right = forward.cross(Vec3::Y).normalize();
                let shifted_target = center + right * 0.22 - Vec3::new(0.0, 0.06, 0.0);
                let final_fwd = (shifted_target - cam_pos).normalize();
                (cam_pos, shifted_target, final_fwd)
            }
            // Palco 3D central entre Lista à esquerda e Dossiê RPG à direita — herói nasce DE FRENTE (3/4 heróico) com giro 360° no mouse!
            AppScreen::HeroSelect | AppScreen::HeroCreate => {
                let p = self.sim.player.position;
                let is_create = self.menu.screen == AppScreen::HeroCreate;
                let face_zoom = is_create && self.menu.preview_face_zoom;
                let angle = self.sim.player.facing_yaw
                    + if face_zoom { 0.22 } else { 0.30 }
                    + self.menu.preview_yaw_offset;
                let dist = if face_zoom { 2.85 } else { 6.25 };
                let hero_center = p + Vec3::new(0.0, if face_zoom { 2.30 } else { 1.40 }, 0.0);
                let cam_pos = hero_center + Vec3::new(angle.sin() * dist, if face_zoom { 0.20 } else { 0.52 }, angle.cos() * dist);
                let forward = (hero_center - cam_pos).normalize();
                let right = forward.cross(Vec3::Y).normalize();
                // Enquadramento cirúrgico no vão central entre o painel esquerdo e o Dossiê direito!
                let center_shift = if face_zoom {
                    0.15
                } else if is_create {
                    0.34
                } else {
                    0.16
                };
                let shifted_target = hero_center - right * center_shift - Vec3::new(0.0, 0.05, 0.0);
                let final_fwd = (shifted_target - cam_pos).normalize();
                (cam_pos, shifted_target, final_fwd)
            }
            AppScreen::Inventory => {
                // Enquadra o Herói 3D VIVO no centro entre a Coluna de Equipamento (esq) e a Mochila (dir), olhando DE FRENTE!
                let p = self.sim.player.position;
                let angle = self.sim.player.facing_yaw + 0.24 + self.menu.preview_yaw_offset;
                let dist = 6.25;
                let hero_center = p + Vec3::new(0.0, 1.42, 0.0);
                let cam_pos = hero_center + Vec3::new(angle.sin() * dist, 0.52, angle.cos() * dist);
                let forward = (hero_center - cam_pos).normalize();
                let right = forward.cross(Vec3::Y).normalize();
                // Deslocamento sutil para centralizar exatamente no vão entre lw (356) e rw (432)
                let shifted_target = hero_center + right * 0.24 - Vec3::new(0.0, 0.06, 0.0);
                let final_fwd = (shifted_target - cam_pos).normalize();
                (cam_pos, shifted_target, final_fwd)
            }
            // Órbita cinematográfica ao vivo sobre o Monolito Void & Ember e o mundo voxel!
            AppScreen::Intro
            | AppScreen::MainMenu
            | AppScreen::Codex
            | AppScreen::Credits
            | AppScreen::WorldSelect
            | AppScreen::WorldCreate
            | AppScreen::LoadingWorld
            | AppScreen::JoinCoop
            | AppScreen::Settings(ReturnTarget::MainMenu) => {
                let orbit_center = if self.menu.screen == AppScreen::LoadingWorld {
                    self.sim.player.position + Vec3::new(0.0, 3.0, 0.0)
                } else {
                    Vec3::new(10.0, 16.5, 10.0)
                };
                let speed = if self.menu.screen == AppScreen::Intro { 0.11 } else { 0.14 };
                let angle = time_sec * speed + 0.6;
                let radius = if self.menu.screen == AppScreen::LoadingWorld {
                    14.0 - self.menu.loading_progress * 4.5
                } else if self.menu.screen == AppScreen::Intro {
                    26.0
                } else {
                    22.0
                };
                let cam_pos = orbit_center
                    + Vec3::new(
                        angle.sin() * radius,
                        if self.menu.screen == AppScreen::Intro { 11.5 } else { 9.0 } + (time_sec * 0.25).sin() * 2.0,
                        angle.cos() * radius,
                    );
                let forward = (orbit_center - cam_pos).normalize();
                (cam_pos, orbit_center, forward)
            }
            // Câmera 3ª pessoa de gameplay (ou Drone Livre Cinematográfico [F3] pra gravar Shorts!)
            AppScreen::Playing
            | AppScreen::Paused
            | AppScreen::SkillTree
            | AppScreen::WorldMap
            | AppScreen::Settings(ReturnTarget::Paused) => {
                if self.cinema_mode {
                    let forward = Vec3::new(
                        self.drone_yaw.sin() * self.drone_pitch.cos(),
                        -self.drone_pitch.sin(),
                        self.drone_yaw.cos() * self.drone_pitch.cos(),
                    )
                    .normalize();
                    return (self.drone_pos, self.drone_pos + forward * 10.0, forward);
                }
                let right = Vec3::new(-self.cam_yaw.cos(), 0.0, self.cam_yaw.sin());
                // Cadência orgânica super sutil de caminhada na câmera + recuo cinematográfico ao planar!
                let walk_bob_cam = if self.sim.player.on_ground && self.sim.player.run_blend > 0.2 {
                    (self.sim.player.walk_cycle * 2.0).sin().abs() * 0.045 * self.sim.player.run_blend
                } else {
                    0.0
                };
                let shoulder_target = self.cam_smooth_anchor
                    + right * 0.62
                    + Vec3::new(0.0, 0.22 + walk_bob_cam, 0.0);
                let dir_back = Vec3::new(
                    -self.cam_yaw.sin() * self.cam_pitch.cos(),
                    self.cam_pitch.sin(),
                    -self.cam_yaw.cos() * self.cam_pitch.cos(),
                )
                .normalize();

                let cam_pos = shoulder_target + dir_back * self.cam_collided_dist;
                let forward = (shoulder_target - cam_pos).normalize();
                (cam_pos, shoulder_target, forward)
            }
        }
    }

    fn raycast_aim(&self, cam_pos: Vec3, cam_forward: Vec3) -> Option<VoxelHit> {
        let min_dist = (self.sim.player.eye_position() - cam_pos).dot(cam_forward) - 0.5;
        let start = cam_pos + cam_forward * min_dist.max(0.0);
        raycast_voxel(start, cam_forward, 14.5, |p| {
            let id = self.sim.get_block(p);
            if self.sim.registry.is_solid(id) { id } else { BLOCK_AIR }
        })
    }

    /// Convergência real do retículo central em 3ª pessoa (funciona perfeito em qualquer zoom!):
    /// Raycast parte À FRENTE do herói, prioriza inimigos/boss sob a mira e nunca erra por paralaxe!
    fn compute_combat_aim_point(&self, cam_pos: Vec3, cam_forward: Vec3) -> Vec3 {
        let fwd = cam_forward.normalize_or_zero();
        let min_t = ((self.sim.player.eye_position() - cam_pos).dot(fwd)).max(0.0) + 1.0;
        let start = cam_pos + fwd * min_t;
        let max_range = 90.0f32;

        // 1) Checa interseção raio-esfera com inimigos e World Boss sob o retículo central
        let mut best_t = max_range;
        let mut best_pt: Option<Vec3> = None;
        for e in &self.combat.enemies {
            if !e.active {
                continue;
            }
            let e_rad = if e.is_elite { 1.65 } else { 1.25 };
            let center = e.pos + Vec3::new(0.0, e_rad * 1.12, 0.0);
            let oc = center - start;
            let proj = oc.dot(fwd);
            if proj < 0.5 || proj > best_t {
                continue;
            }
            let closest = start + fwd * proj;
            let hit_r = e_rad + 0.55;
            if closest.distance_squared(center) <= hit_r * hit_r {
                best_t = proj;
                best_pt = Some(center);
            }
        }
        if self.combat.boss.active {
            let b = &self.combat.boss;
            let center = b.pos + Vec3::new(0.0, 3.6, 0.0);
            let oc = center - start;
            let proj = oc.dot(fwd);
            if proj >= 0.5 && proj <= best_t {
                let closest = start + fwd * proj;
                let hit_r = 4.2;
                if closest.distance_squared(center) <= hit_r * hit_r {
                    best_t = proj;
                    best_pt = Some(center);
                }
            }
        }

        // 2) Raycast de blocos partindo de `start` até `best_t` (usa `start`, NUNCA `cam_pos`!)
        if let Some(bh) = raycast_voxel(start, fwd, best_t, |p| {
            let id = self.sim.get_block(p);
            if self.sim.registry.is_solid(id) { id } else { BLOCK_AIR }
        }) {
            if bh.distance + 0.35 < best_t {
                return start + fwd * bh.distance;
            }
        }

        best_pt.unwrap_or_else(|| start + fwd * max_range)
    }

    fn update_and_render(&mut self, event_loop: &ActiveEventLoop) {
        let now = Instant::now();
        let raw_dt_ms = (now - self.last_frame).as_secs_f32() * 1000.0;
        let raw_dt = (raw_dt_ms * 0.001).clamp(0.0001, 0.05);
        self.last_frame = now;
        // Micro hit-stop tátil no impacto de golpes pesados!
        let dt = if self.hit_stop_timer > 0.0 {
            self.hit_stop_timer = (self.hit_stop_timer - raw_dt).max(0.0);
            raw_dt * 0.12
        } else {
            raw_dt
        };
        if self.basic_attack_cd > 0.0 {
            self.basic_attack_cd = (self.basic_attack_cd - raw_dt).max(0.0);
        }
        let time_sec = (now - self.start_time).as_secs_f32();

        let is_playing = self.menu.screen == AppScreen::Playing;

        // Bombeia pacotes TCP Co-op + interpolação suave de parceiros remotos!
        self.pump_coop(dt);

        // Auto-save silencioso a cada 20s durante o jogo (garante progresso de Herói e Mundo sempre seguro!)
        if is_playing && self.smoke_frames_limit.is_none() {
            self.autosave_accum += dt;
            if self.autosave_accum >= 20.0 {
                self.autosave_accum = 0.0;
                self.save_active_session();
            }
        }

        if self.smoke_frames_limit.is_some() && is_playing {
            self.cam_yaw += dt * 0.45;
            if self.frame_count == 30 {
                let p = self.sim.player.position;
                let torch_pos = glam::IVec3::new(p.x.floor() as i32 + 2, p.y.floor() as i32, p.z.floor() as i32);
                self.sim.set_block(torch_pos, BLOCK_EMBER_TORCH);
            }
        }

        // 1) Física do Herói OU voo cinematográfico suave do Drone [F3]
        if is_playing && self.cinema_mode {
            // Amortecimento buttery smooth de drone cinematográfico!
            let rot_lerp = 1.0 - (-8.5 * dt).exp();
            self.drone_yaw += (self.drone_target_yaw - self.drone_yaw) * rot_lerp;
            self.drone_pitch += (self.drone_target_pitch - self.drone_pitch) * rot_lerp;

            let fwd = Vec3::new(
                self.drone_yaw.sin() * self.drone_pitch.cos(),
                -self.drone_pitch.sin(),
                self.drone_yaw.cos() * self.drone_pitch.cos(),
            )
            .normalize();
            let right = fwd.cross(Vec3::Y).normalize_or_zero();
            let mut wish = Vec3::ZERO;
            if self.keys.contains(&KeyCode::KeyW) { wish += fwd; }
            if self.keys.contains(&KeyCode::KeyS) { wish -= fwd; }
            if self.keys.contains(&KeyCode::KeyD) { wish += right; }
            if self.keys.contains(&KeyCode::KeyA) { wish -= right; }
            if self.keys.contains(&KeyCode::Space) { wish += Vec3::Y; }
            if self.keys.contains(&KeyCode::ControlLeft) || self.keys.contains(&KeyCode::KeyQ) { wish -= Vec3::Y; }
            if wish.length_squared() > 0.001 {
                wish = wish.normalize();
            }
            let speed = if self.keys.contains(&KeyCode::ShiftLeft) || self.keys.contains(&KeyCode::ShiftRight) {
                34.0
            } else {
                14.5
            };
            let vel_lerp = 1.0 - (-5.2 * dt).exp();
            self.drone_vel += (wish * speed - self.drone_vel) * vel_lerp;
            self.drone_pos += self.drone_vel * dt;
            self.jump_just_pressed = false;
            self.dash_just_pressed = false;
        } else if is_playing {
            let mut forward_in = 0.0f32;
            let mut right_in = 0.0f32;
            if self.keys.contains(&KeyCode::KeyW) || self.smoke_frames_limit.is_some() {
                forward_in += 1.0;
            }
            if self.keys.contains(&KeyCode::KeyS) {
                forward_in -= 1.0;
            }
            if self.keys.contains(&KeyCode::KeyD) {
                right_in += 1.0;
            }
            if self.keys.contains(&KeyCode::KeyA) {
                right_in -= 1.0;
            }

            let gp = self.gamepad.poll(self.settings.gamepad_enabled);
            if gp.connected {
                if gp.look_x.abs() > 0.0 || gp.look_y.abs() > 0.0 {
                    let look_spd = 2.4 * (self.mouse_sens / 0.0026);
                    self.cam_yaw -= gp.look_x * look_spd * dt;
                    self.cam_pitch = (self.cam_pitch - gp.look_y * look_spd * 0.75 * dt).clamp(-0.65, 1.25);
                }
                if gp.hotbar_prev {
                    self.selected_slot = (self.selected_slot + 8) % 9;
                }
                if gp.hotbar_next {
                    self.selected_slot = (self.selected_slot + 1) % 9;
                }
                if gp.potion_just_pressed {
                    if self.combat.use_potion(self.sim.player.position, &mut self.particles) {
                        self.audio.send(AudioCmd::UiClick);
                    }
                }
                if gp.attack_just_pressed && self.basic_attack_cd <= 0.01 {
                    let swift = if self.combat.hero.equipped.has_effect(world_sim::profile::ItemEffect::Swiftwind) { 0.86 } else { 1.0 };
                    let base_cd = match self.active_hero_class {
                        HeroClass::Warrior => if self.sim.player.combo_step == 2 { 0.62 } else { 0.48 },
                        HeroClass::Rogue => 0.42,
                        HeroClass::Mage => 0.46,
                        HeroClass::Summoner => 0.44,
                    } * swift;
                    self.basic_attack_cd = base_cd;
                    self.basic_attack_cd_max = base_cd;
                    self.sim.player.face_towards(self.cam_yaw);
                    self.sim.player.trigger_swing();
                    let origin = self.sim.player.position + Vec3::new(0.0, 1.35, 0.0);
                    let fwd = Vec3::new(self.cam_yaw.sin(), 0.0, self.cam_yaw.cos()).normalize_or_zero();
                    match self.active_hero_class {
                        HeroClass::Warrior => {
                            let arc_col = if self.sim.player.combo_step == 2 { [1.0, 0.72, 0.24] } else { [0.96, 0.44, 0.30] };
                            let tilt = match self.sim.player.combo_step {
                                0 => 0.32,
                                1 => -0.32,
                                _ => 0.0,
                            };
                            self.combat.spawn_slash_arc(
                                self.sim.player.position + Vec3::new(0.0, 1.15, 0.0),
                                self.cam_yaw,
                                if self.sim.player.combo_step == 2 { 2.8 } else { 2.25 },
                                arc_col,
                                tilt,
                                self.sim.player.combo_step == 2,
                            );
                            let _ = self.combat.damage_enemies_in_sphere(origin + fwd * 1.9, 2.3, self.combat.hero.weapon_power(), 7.0, &mut self.particles, self.sim.player.position);
                            self.audio.send(AudioCmd::Swing);
                        }
                        HeroClass::Rogue => {
                            self.projectiles.spawn_arrow(origin, fwd);
                            self.broadcast_projectile(1, origin, fwd);
                            self.audio.send(AudioCmd::BowRelease);
                        }
                        HeroClass::Mage => {
                            self.projectiles.spawn_arcane_bolt(origin, fwd);
                            self.broadcast_projectile(0, origin, fwd);
                            self.audio.send(AudioCmd::MagicCast);
                        }
                        HeroClass::Summoner => {
                            self.projectiles.spawn_void_wisps(origin, fwd);
                            self.broadcast_projectile(2, origin, fwd);
                            self.audio.send(AudioCmd::MagicCast);
                        }
                    }
                }
                if gp.rmb_just_pressed && self.active_hero_class == HeroClass::Warrior {
                    self.combat.hero.is_guarding = true;
                    self.combat.hero.parry_window = 0.28;
                } else if gp.rmb_just_released {
                    self.combat.hero.is_guarding = false;
                }
                if gp.pause_just_pressed {
                    self.save_active_session();
                    self.set_cursor_lock(false);
                    self.keys.clear();
                    self.menu.screen = AppScreen::Paused;
                } else if gp.map_just_pressed {
                    self.set_cursor_lock(false);
                    self.keys.clear();
                    self.menu.screen = AppScreen::WorldMap;
                }
            }

            let input = PlayerInput {
                forward: (forward_in + gp.move_y).clamp(-1.0, 1.0),
                right: (right_in + gp.move_x).clamp(-1.0, 1.0),
                jump_pressed: self.jump_just_pressed || gp.jump_just_pressed,
                jump_held: self.keys.contains(&KeyCode::Space) || gp.jump_held,
                dash_pressed: self.dash_just_pressed || gp.dash_just_pressed,
                camera_yaw: self.cam_yaw,
                look_pitch: self.cam_pitch,
            };
            self.jump_just_pressed = false;
            self.dash_just_pressed = false;

            let grav = self.sim.config.gravity_scale;
            let updraft = sample_thermal_updraft(self.sim.player.position, &self.sim.config);
            let updraft_strength = updraft.map_or(0.0, |(_, _, s)| s);
            let chunks_ref = &self.sim.chunks;
            let reg_ref = &self.sim.registry;
            self.sim.player.step_with_env(
                input,
                dt,
                grav,
                updraft_strength,
                |p| {
                    let (coord, lx, ly, lz) = ChunkCoord::from_world_pos(p.x, p.y, p.z);
                    let id = chunks_ref.get(&coord).map_or(BLOCK_AIR, |c| c.get(lx, ly, lz));
                    reg_ref.is_solid(id)
                },
                |p| {
                    let (coord, lx, ly, lz) = ChunkCoord::from_world_pos(p.x, p.y, p.z);
                    let id = chunks_ref.get(&coord).map_or(BLOCK_AIR, |c| c.get(lx, ly, lz));
                    id == BLOCK_WATER
                },
            );
            let spd_mult = self.combat.hero.speed_multiplier();
            if spd_mult > 1.001 && matches!(self.sim.player.mode, MovementMode::Grounded | MovementMode::Gliding) {
                let extra = (spd_mult - 1.0) * 0.85;
                let step_x = self.sim.player.velocity.x * extra * dt;
                let step_z = self.sim.player.velocity.z * extra * dt;
                let next_p = self.sim.player.position + Vec3::new(step_x, 0.0, step_z);
                if !self.sim.is_solid(glam::IVec3::new(next_p.x.floor() as i32, (next_p.y + 0.5).floor() as i32, next_p.z.floor() as i32)) {
                    self.sim.player.position.x = next_p.x;
                    self.sim.player.position.z = next_p.z;
                }
            }
            self.sim
                .player
                .update_head_look(self.cam_yaw, self.cam_pitch, dt);

            if self.sim.player.just_landed {
                self.particles.spawn_footstep_dust(self.sim.player.position, 7);
                let surf = surface_kind_for(self.sim.get_block(glam::IVec3::new(
                    self.sim.player.position.x.floor() as i32,
                    (self.sim.player.position.y - 0.15).floor() as i32,
                    self.sim.player.position.z.floor() as i32,
                )));
                self.audio.send(AudioCmd::Footstep(surf));
            }
            if self.sim.player.just_splashed_in {
                self.particles.spawn_water_splash(self.sim.player.position, 14);
                self.audio.send(AudioCmd::Splash);
            }
            if self.sim.player.just_wall_jumped {
                self.particles
                    .spawn_wall_jump_dust(self.sim.player.position, self.sim.player.wall_normal);
                self.audio.send(AudioCmd::WallJump);
            }
            if self.sim.player.just_dashed {
                self.particles
                    .spawn_dash_burst(self.sim.player.position, self.sim.player.dash_dir);
                self.audio.send(AudioCmd::Dash);
            }
            if self.sim.player.on_ground && self.sim.player.run_blend > 0.35 {
                self.step_dust_accum += dt;
                if self.step_dust_accum >= 0.24 {
                    self.step_dust_accum = 0.0;
                    self.step_foot_toggle = !self.step_foot_toggle;
                    if self.sim.player.in_water {
                        self.particles.spawn_water_splash(self.sim.player.position, 3);
                        self.particles.spawn_water_ripple(self.sim.player.position);
                        self.audio.send(AudioCmd::Footstep(SurfaceKind::Water));
                    } else {
                        let foot_blk = self.sim.get_block(glam::IVec3::new(
                            self.sim.player.position.x.floor() as i32,
                            (self.sim.player.position.y - 0.15).floor() as i32,
                            self.sim.player.position.z.floor() as i32,
                        ));
                        self.particles.spawn_footstep_dust(self.sim.player.position, 2);
                        // Pegadas temporárias reais na areia e na neve!
                        if foot_blk == BLOCK_SAND || foot_blk == BLOCK_SNOW {
                            self.particles.spawn_footprint(
                                self.sim.player.position,
                                self.sim.player.facing_yaw,
                                self.step_foot_toggle,
                                foot_blk == BLOCK_SNOW,
                            );
                        }
                        let surf = surface_kind_for(foot_blk);
                        self.audio.send(AudioCmd::Footstep(surf));
                    }
                }
            }
            // Rastros de vento nas pontas das asas do Glider!
            if self.sim.player.glider_open > 0.65 {
                self.wind_trail_accum += dt;
                if self.wind_trail_accum >= 0.045 {
                    self.wind_trail_accum = 0.0;
                    let yaw = self.sim.player.facing_yaw;
                    let right = Vec3::new(-yaw.cos(), 0.0, yaw.sin());
                    let base = self.sim.player.position + Vec3::new(0.0, 2.05, 0.0);
                    self.particles
                        .spawn_wingtip_wind(base + right * 1.55, self.sim.player.velocity);
                    self.particles
                        .spawn_wingtip_wind(base - right * 1.55, self.sim.player.velocity);
                }
            }
            // Espirais visíveis de vento nas Correntes Térmicas próximas!
            if let Some((col_center, top_y, _)) = updraft {
                self.updraft_vis_accum += dt;
                if self.updraft_vis_accum >= 0.06 {
                    self.updraft_vis_accum = 0.0;
                    self.particles.spawn_updraft_ribbon(col_center, top_y, time_sec);
                }
            }
        } else if matches!(
            self.menu.screen,
            AppScreen::MainMenu | AppScreen::HeroSelect | AppScreen::HeroCreate | AppScreen::WorldSelect | AppScreen::WorldCreate
        ) {
            // Mantém gravidade + animação de ataque (TEST ATTACK na criação de personagem!) vivas no menu
            let chunks_ref = &self.sim.chunks;
            let reg_ref = &self.sim.registry;
            self.sim.player.step(PlayerInput::default(), dt, 1.0, |p| {
                let (coord, lx, ly, lz) = ChunkCoord::from_world_pos(p.x, p.y, p.z);
                let id = chunks_ref.get(&coord).map_or(BLOCK_AIR, |c| c.get(lx, ly, lz));
                reg_ref.is_solid(id)
            });
        }

        // Fagulhas de tocha/cristal quando segurando bloco emissivo!
        self.spark_accum += dt;
        if self.spark_accum >= 0.14 {
            self.spark_accum = 0.0;
            if let Some(ItemKind::Block(bid)) = self.combat.hero.inventory.get(self.selected_slot).map(|s| s.kind) {
                let held = self.sim.registry.get(bid);
                if held.is_emissive && self.sim.player.glider_open < 0.3 {
                    let col = [
                        held.color[0] as f32 / 255.0,
                        held.color[1] as f32 / 255.0,
                        held.color[2] as f32 / 255.0,
                    ];
                    self.particles
                        .spawn_ember_spark(self.sim.player.held_item_world_pos(), col);
                }
            }
        }
        // Clima dinâmico suave (0=Clear, 1=Rain/Snow, 2=Mist) + partículas atmosféricas por bioma + Fauna viva!
        let target_rain = if self.weather_mode == 1 { 1.0 } else { 0.0 };
        let target_mist = if self.weather_mode == 2 { 1.0 } else { 0.0 };
        let w_lerp = 1.0 - (-1.4 * dt).exp();
        self.weather_rain += (target_rain - self.weather_rain) * w_lerp;
        self.weather_mist += (target_mist - self.weather_mist) * w_lerp;

        let sun_angle = self.day_time * std::f32::consts::TAU;
        let day_factor = ((sun_angle.sin() + 0.25) / 1.25).clamp(0.10, 1.0);
        let now_night = day_factor < 0.24;
        self.combat.is_night = now_night;
        if is_playing && self.smoke_frames_limit.is_none() {
            if now_night && !self.was_night {
                self.nights_count = self.nights_count.saturating_add(1);
                self.combat.spawn_floater(
                    self.sim.player.position + Vec3::new(0.0, 2.7, 0.0),
                    "NIGHT FALLS - 2X XP & RARE DROPS! BASE SHELTER [H]".to_string(),
                    [0.98, 0.42, 0.34, 1.0],
                    1.38,
                );
                self.audio.send(AudioCmd::BossRoar);
                // A cada 3 noites, uma Lua de Sangue desperta com recompensa garantida de Gear Épico!
                if self.nights_count % 3 == 0 && self.events.active.is_none() {
                    self.spawn_world_event();
                }
            } else if !now_night && self.was_night {
                self.combat.spawn_floater(
                    self.sim.player.position + Vec3::new(0.0, 2.6, 0.0),
                    "DAWN BREAKS - NIGHT SURVIVED!".to_string(),
                    [1.0, 0.88, 0.42, 1.0],
                    1.32,
                );
            }
        }
        self.was_night = now_night;
        let cur_biome = self.sim.current_biome();
        // Interpolação suave da atmosfera de cada bioma (Pântano místico, Outono âmbar, Sakura rosada, Vulcão cinza-brasa!)
        let target_atmo: [f32; 4] = match cur_biome {
            Biome::VerdantForest => [0.36, 0.78, 1.00, 0.00],
            Biome::AutumnForest => [0.84, 0.68, 0.46, 0.05],
            Biome::SakuraValley => [0.84, 0.72, 0.90, 0.04],
            Biome::MushroomGrove => [0.30, 0.76, 0.78, 0.14],
            Biome::HauntedBog => [0.30, 0.56, 0.48, 0.24],
            Biome::TropicalJungle => [0.32, 0.80, 0.76, 0.08],
            Biome::SunlitDesert => [0.94, 0.78, 0.52, 0.06],
            Biome::CrystalBadlands => [0.92, 0.60, 0.44, 0.08],
            Biome::AlpinePeaks => [0.56, 0.82, 0.98, 0.06],
            Biome::FrozenGlacier => [0.46, 0.78, 1.00, 0.12],
            Biome::VolcanicCaldera => [0.58, 0.34, 0.26, 0.26],
            Biome::VoidCorruption => [0.38, 0.26, 0.62, 0.22],
        };
        let a_lerp = 1.0 - (-1.4 * dt).exp();
        for c in 0..4 {
            self.biome_atmo[c] += (target_atmo[c] - self.biome_atmo[c]) * a_lerp;
        }
        if is_playing {
            self.world_map.reveal_around(self.sim.player.position, 4);
            self.world_map.update_local_minimap(self.sim.player.position, &self.sim.config);
            if cur_biome != self.last_biome {
                self.last_biome = cur_biome;
                self.biome_banner_timer = 3.4;
            }
            self.biome_banner_timer = (self.biome_banner_timer - raw_dt).max(0.0);
        }
        let weather_anchor = if self.cinema_mode { self.drone_pos } else { self.sim.player.position };
        self.weather_accum += dt;
        if self.weather_accum >= 0.055 {
            self.weather_accum = 0.0;
            self.particles
                .spawn_biome_atmosphere(weather_anchor, cur_biome, day_factor);
        }
        if self.weather_rain > 0.15 {
            self.rain_accum += dt;
            if self.rain_accum >= 0.032 {
                self.rain_accum = 0.0;
                if matches!(cur_biome, Biome::AlpinePeaks | Biome::FrozenGlacier) {
                    self.particles.spawn_snow_storm(weather_anchor, 3);
                } else {
                    self.particles.spawn_rain_drops(weather_anchor, 6);
                }
            }
        }
        {
            let chunks_f = &self.sim.chunks;
            let p_speed = self.sim.player.velocity.length();
            let holding_emissive = matches!(
                self.combat.hero.inventory.get(self.selected_slot).map(|s| s.kind),
                Some(ItemKind::Block(bid)) if self.sim.registry.get(bid).is_emissive
            );
            let attract_fireflies = day_factor < 0.65 || holding_emissive;
            self.fauna.update(
                dt,
                self.sim.player.position,
                p_speed,
                attract_fireflies,
                &self.sim.config,
                |p| {
                    let (coord, lx, ly, lz) = ChunkCoord::from_world_pos(p.x, p.y, p.z);
                    chunks_f.get(&coord).map_or(BLOCK_AIR, |c| c.get(lx, ly, lz))
                },
            );
        }

        // Atualiza ambiente sonoro procedural (brisa, vento do glider, corrente térmica, subaquático, chuva, noite)
        let speed_norm = (self.sim.player.velocity.length() / 20.0).clamp(0.0, 1.0);
        let alt_wind = ((self.sim.player.position.y - 24.0) / 45.0).clamp(0.0, 0.45);
        let wind_level = 0.12 + alt_wind + speed_norm * 0.35 + self.sim.player.glider_open * 0.72;
        self.audio.send(AudioCmd::Ambience {
            wind: wind_level,
            updraft: if self.sim.player.in_updraft { 1.0 } else { 0.0 },
            underwater: self.underwater_factor,
            night: (1.0 - day_factor).clamp(0.0, 1.0),
            rain: if matches!(cur_biome, Biome::AlpinePeaks | Biome::FrozenGlacier) { 0.0 } else { self.weather_rain },
            muted: self.audio.muted,
        });

        {
            let chunks_p = &self.sim.chunks;
            let reg_p = &self.sim.registry;
            self.particles.update(dt, |p| {
                let (coord, lx, ly, lz) = ChunkCoord::from_world_pos(p.x, p.y, p.z);
                let id = chunks_p.get(&coord).map_or(BLOCK_AIR, |c| c.get(lx, ly, lz));
                reg_p.is_solid(id)
            });
            let proj_hit = self.projectiles.update(
                dt,
                &mut self.particles,
                |p| {
                    let (coord, lx, ly, lz) = ChunkCoord::from_world_pos(p.x, p.y, p.z);
                    chunks_p.get(&coord).map_or(BLOCK_AIR, |c| c.get(lx, ly, lz))
                },
                |id| reg_p.is_solid(id),
            );
            if proj_hit {
                self.audio.send(AudioCmd::ProjectileHit);
            }
            if is_playing && self.smoke_frames_limit.is_none() {
                let (p_hits, p_kill, p_lvl) = self.projectiles.check_enemy_hits(
                    &mut self.combat,
                    &mut self.particles,
                    self.sim.player.position,
                );
                if p_hits > 0 {
                    self.audio.send(AudioCmd::ProjectileHit);
                    self.hit_stop_timer = if p_kill { 0.045 } else { 0.022 };
                }
                if p_lvl {
                    self.audio.send(AudioCmd::LevelUp);
                }
                self.combat.hero.guard_pos = self.sim.player.position;
                self.combat.hero.guard_yaw = self.cam_yaw;
                // Carregamento contínuo do Arco (RMB segurado pelo Arqueiro!)
                let holding_weapon = matches!(
                    self.combat.hero.inventory.get(self.selected_slot).map(|s| s.kind),
                    Some(ItemKind::ClassWeapon(_))
                );
                if self.rmb_held && holding_weapon && self.active_hero_class == HeroClass::Rogue {
                    self.combat.hero.bow_charge = (self.combat.hero.bow_charge + dt * 1.18).min(1.0);
                    self.sim.player.face_towards(self.cam_yaw);
                } else if !self.rmb_held {
                    self.combat.hero.is_guarding = false;
                }
                let cev = self.combat.update(
                    dt,
                    self.sim.player.position,
                    self.sim.player.mode == MovementMode::Dashing,
                    &self.sim.config,
                    &mut self.particles,
                );
                if cev.parried {
                    self.hit_stop_timer = 0.065;
                    self.cam_kick = 0.9;
                    self.audio.send(AudioCmd::MagicCast);
                }
                if cev.crit_landed {
                    self.audio.send(AudioCmd::CritHit);
                }
                if cev.player_hurt {
                    self.cam_kick = 1.1;
                    self.audio.send(AudioCmd::PlayerHurt);
                }
                if cev.player_died {
                    self.sim.player.position = self.combat.hero.respawn_pos;
                    self.sim.player.velocity = Vec3::ZERO;
                    self.combat.spawn_floater(
                        self.sim.player.position + Vec3::new(0.0, 2.2, 0.0),
                        "RESPAWNED AT CAMPFIRE".to_string(),
                        [1.0, 0.82, 0.36, 1.0],
                        1.2,
                    );
                }
                if cev.leveled_up {
                    self.audio.send(AudioCmd::LevelUp);
                } else if cev.rare_loot_picked {
                    self.audio.send(AudioCmd::LegendaryLoot);
                } else if cev.loot_picked {
                    self.audio.send(AudioCmd::UiClick);
                }
                if !self.coop.is_client() {
                    self.combat.event_xp_bonus = self.events.is_blood_moon();
                    let new_kills = self.combat.recent_kills;
                    self.combat.recent_kills = 0;
                    if let Some((completed_kind, ev_pos)) = self.events.update(dt, new_kills) {
                        let p = self.sim.player.position;
                        let _ = self.combat.award_xp(250, p, &mut self.particles);
                        self.combat.hero.gold += 85;
                        self.combat.hero.add_inv_item(ItemKind::Material(MAT_ESSENCE), 3);
                        self.combat.hero.add_inv_item(ItemKind::BossRelic, 1);
                        self.particles.spawn_magic_impact(ev_pos + Vec3::new(0.0, 1.5, 0.0), completed_kind.beam_rgb(), 36);
                        self.particles.spawn_magic_impact(p + Vec3::new(0.0, 1.5, 0.0), [1.0, 0.86, 0.34], 24);
                        self.combat.spawn_floater(
                            p + Vec3::new(0.0, 2.8, 0.0),
                            format!("{} CLEARED! +250XP +85G +1 RELIC", completed_kind.title()),
                            [1.0, 0.86, 0.34, 1.0],
                            1.45,
                        );
                        self.coop.push_chat("EVENT", format!("{} CLEARED! EPIC REWARD!", completed_kind.title()), true);
                        self.audio.send(AudioCmd::UiClick);
                        self.save_active_session();
                    }
                    if self.events.active.is_none()
                        && self.events.cooldown <= 0.0
                        && self.smoke_frames_limit.is_none()
                    {
                        self.spawn_world_event();
                    }
                    // Desperta Capitães Mini-Boss (Torres) + Controlador de Mega-Dungeons Multi-Sala (4 Câmaras, Portões Selados & Boss na Câmara 4!)
                    self.poi_scan_accum += dt;
                    if self.poi_scan_accum >= 0.45 && self.smoke_frames_limit.is_none() {
                        self.poi_scan_accum = 0.0;
                        let ppos = self.sim.player.position;
                        let p_ivec = glam::IVec3::new(
                            ppos.x.floor() as i32,
                            ppos.y.floor() as i32,
                            ppos.z.floor() as i32,
                        );
                        // 1) Verifica se o jogador está dentro (ou descendo a escadaria) de uma Mega-Dungeon!
                        let near_dungs = nearby_dungeons(ppos, 64.0, &self.sim.config);
                        let found_dung = near_dungs
                            .iter()
                            .copied()
                            .find(|d| d.contains_block(p_ivec) || ppos.distance(d.surface_pos) < 16.0);
                        if let Some(d) = found_dung {
                            let is_new = self.active_dungeon.map(|ad| ad.layout.id != d.id).unwrap_or(true);
                            if is_new {
                                let already = self.cleared_dungeons.contains(&d.id);
                                self.active_dungeon = Some(ActiveDungeonState {
                                    layout: d,
                                    rooms_triggered: [already; 3],
                                    rooms_cleared: [already; 3],
                                    boss_awakened: already,
                                });
                                if d.contains_block(p_ivec) {
                                    self.combat.spawn_floater(
                                        ppos + Vec3::new(0.0, 2.5, 0.0),
                                        format!("{} (LV.{})", d.title(), d.zone_level),
                                        [1.0, 0.82, 0.34, 1.0],
                                        1.40,
                                    );
                                }
                            }
                            self.combat.dungeon_floor_y = if d.contains_block(p_ivec) {
                                Some(d.floor_y as f32 + 1.0)
                            } else {
                                None
                            };
                        } else {
                            self.active_dungeon = None;
                            self.combat.dungeon_floor_y = None;
                        }

                        // 2) Progressão de Salas Seladas -> Portões Rúnicos -> Câmara Colossal do Boss (NUNCA desperta na superfície!)
                        if let Some(mut ad) = self.active_dungeon {
                            let d = ad.layout;
                            let (guard_k, elite_k, guard_c) = match d.biome {
                                Biome::SunlitDesert | Biome::CrystalBadlands => (EnemyKind::MummyScorpion, EnemyKind::MummyScorpion, [0.90, 0.74, 0.36]),
                                Biome::SakuraValley => (EnemyKind::CorruptedSamurai, EnemyKind::CorruptedSamurai, [0.92, 0.28, 0.42]),
                                Biome::HauntedBog | Biome::TropicalJungle => (EnemyKind::BogWraith, EnemyKind::SkeletonMage, [0.32, 0.94, 0.62]),
                                Biome::VolcanicCaldera | Biome::VoidCorruption => (EnemyKind::MagmaElemental, EnemyKind::SkeletonMage, [1.0, 0.44, 0.14]),
                                Biome::AlpinePeaks | Biome::FrozenGlacier => (EnemyKind::FrostYeti, EnemyKind::FrostYeti, [0.76, 0.92, 1.0]),
                                _ => (EnemyKind::Skeleton, EnemyKind::SkeletonMage, [0.72, 0.42, 0.98]),
                            };
                            for r in 0..3usize {
                                let rc = d.room_centers[r];
                                if !ad.rooms_triggered[r]
                                    && !ad.rooms_cleared[r]
                                    && ppos.distance(rc) < 9.5
                                    && (ppos.y - d.floor_y as f32).abs() < 6.5
                                {
                                    ad.rooms_triggered[r] = true;
                                    match r {
                                        0 => {
                                            for ox in [-3.5f32, 3.5f32] {
                                                self.combat.spawn_event_enemy(guard_k, rc + Vec3::new(ox, 0.2, -2.5), d.zone_level, false, guard_c);
                                            }
                                        }
                                        1 => {
                                            self.combat.spawn_event_enemy(elite_k, rc + Vec3::new(0.0, 0.2, -3.5), d.zone_level + 1, true, guard_c);
                                            for ox in [-4.0f32, 4.0f32] {
                                                self.combat.spawn_event_enemy(guard_k, rc + Vec3::new(ox, 0.2, -1.5), d.zone_level, false, guard_c);
                                            }
                                        }
                                        _ => {
                                            for ox in [-3.6f32, 3.6f32] {
                                                self.combat.spawn_event_enemy(elite_k, rc + Vec3::new(ox, 0.2, -3.0), d.zone_level + 1, true, guard_c);
                                            }
                                        }
                                    }
                                    self.combat.spawn_floater(
                                        rc + Vec3::new(0.0, 3.0, 0.0),
                                        format!("CHAMBER {}/3 - DEFEAT GUARDIANS!", r + 1),
                                        [1.0, 0.78, 0.28, 1.0],
                                        1.35,
                                    );
                                    self.audio.send(AudioCmd::MagicCast);
                                } else if ad.rooms_triggered[r] && !ad.rooms_cleared[r] {
                                    if !self.combat.has_active_enemy_near(rc, 16.5) {
                                        ad.rooms_cleared[r] = true;
                                        let gate_blocks = d.gate_blocks(r);
                                        let batch: Vec<(glam::IVec3, BlockId)> = gate_blocks
                                            .iter()
                                            .map(|&bp| (bp, BLOCK_AIR))
                                            .collect();
                                        self.sim.set_blocks_batch(&batch);
                                        for &bp in &gate_blocks {
                                            self.sync_block_edit(bp, BLOCK_AIR);
                                        }
                                        let gpos = Vec3::new(d.cx as f32 + 0.5, d.floor_y as f32 + 3.0, d.gate_zs[r] as f32 + 0.5);
                                        self.particles.spawn_magic_impact(gpos, [1.0, 0.84, 0.30], 34);
                                        self.combat.spawn_floater(
                                            gpos + Vec3::new(0.0, 1.4, 0.0),
                                            if r == 2 {
                                                "BOSS SEAL SHATTERED! ENTER SANCTUM!".to_string()
                                            } else {
                                                format!("CHAMBER {} CLEARED! RUNE GATE OPEN!", r + 1)
                                            },
                                            [0.36, 0.96, 0.62, 1.0],
                                            1.45,
                                        );
                                        // Recompensa da Câmara (Ouro + Equipamento Rare/Epic nas Câmaras 2 e 3!)
                                        self.combat.spawn_drop(rc + Vec3::new(0.0, 0.4, 0.0), LootKind::Gold(28 + r as u32 * 22), LootRarity::Rare);
                                        if r >= 1 {
                                            let seed = self.rng_seed_counter;
                                            self.rng_seed_counter = self.rng_seed_counter.wrapping_add(0x9E37_79B9);
                                            let slot = [
                                                world_sim::profile::GearSlot::Weapon,
                                                world_sim::profile::GearSlot::Chest,
                                                world_sim::profile::GearSlot::Helm,
                                                world_sim::profile::GearSlot::Accessory,
                                            ][(seed as usize) % 4];
                                            let rar = if r == 2 {
                                                world_sim::profile::GearRarity::Epic
                                            } else {
                                                world_sim::profile::GearRarity::Rare
                                            };
                                            let gitem = world_sim::profile::GearItem::generate_drop(slot, rar, d.zone_level + 1, self.active_hero_class, seed);
                                            self.combat.spawn_drop(
                                                rc + Vec3::new(1.2, 0.5, 0.0),
                                                LootKind::Gear(gitem),
                                                if r == 2 { LootRarity::Epic } else { LootRarity::Rare },
                                            );
                                        }
                                        self.audio.send(AudioCmd::RuneGateBreak);
                                    }
                                }
                            }

                            // Câmara 4 — Boss só desperta DENTRO do Santuário Colossal do Boss!
                            if !ad.boss_awakened
                                && !self.combat.boss.active
                                && ppos.distance(d.boss_pos) < 19.5
                                && (ppos.y - d.floor_y as f32).abs() < 11.0
                            {
                                ad.boss_awakened = true;
                                let bkind = match d.biome {
                                    Biome::MushroomGrove | Biome::TropicalJungle => BossKind::SporeSovereign,
                                    Biome::AlpinePeaks | Biome::FrozenGlacier => BossKind::FrostTitan,
                                    Biome::SunlitDesert | Biome::CrystalBadlands => BossKind::SandPharaoh,
                                    Biome::VolcanicCaldera => BossKind::MagmaWyrm,
                                    Biome::HauntedBog => BossKind::BogLich,
                                    _ => BossKind::ObsidianGuardian,
                                };
                                if self.combat.summon_resident_boss(bkind, d.boss_pos, d.zone_level, &mut self.particles) {
                                    self.coop.push_chat("DUNGEON", format!("{} — BOSS AWAKENED! (LV.{})", d.title(), d.zone_level), true);
                                    self.audio.send(AudioCmd::BossRoar);
                                }
                            } else if ad.boss_awakened
                                && !self.combat.boss.active
                                && !self.cleared_dungeons.contains(&d.id)
                            {
                                self.cleared_dungeons.insert(d.id);
                                self.triggered_pois.insert(d.id);
                                self.combat.spawn_floater(
                                    ppos + Vec3::new(0.0, 2.8, 0.0),
                                    "DUNGEON CONQUERED! RUNE SEALS LIFTED!".to_string(),
                                    [1.0, 0.88, 0.30, 1.0],
                                    1.55,
                                );
                            }
                            self.active_dungeon = Some(ad);
                        }

                        // 3) Capitães Mini-Boss nas Torres de Vigia de superfície
                        let pois = nearby_poi_encounters(ppos, 46.0, &self.sim.config);
                        for poi in pois {
                            if self.triggered_pois.contains(&poi.id) {
                                continue;
                            }
                            let dist = poi.pos.distance(ppos);
                            if poi.kind == PoiEncounterKind::WatchtowerCaptain && dist < 28.0 {
                                self.triggered_pois.insert(poi.id);
                                let (cap_k, grd_k, cap_c) = match poi.biome {
                                    Biome::SunlitDesert | Biome::CrystalBadlands => (EnemyKind::MummyScorpion, EnemyKind::Skeleton, [0.92, 0.76, 0.38]),
                                    Biome::HauntedBog | Biome::TropicalJungle => (EnemyKind::BogWraith, EnemyKind::GoblinArcher, [0.34, 0.94, 0.58]),
                                    Biome::VolcanicCaldera => (EnemyKind::MagmaElemental, EnemyKind::SkeletonMage, [1.0, 0.44, 0.16]),
                                    Biome::AlpinePeaks | Biome::FrozenGlacier => (EnemyKind::FrostYeti, EnemyKind::GoblinArcher, [0.78, 0.94, 1.0]),
                                    Biome::SakuraValley => (EnemyKind::CorruptedSamurai, EnemyKind::GoblinArcher, [0.94, 0.28, 0.42]),
                                    _ => (EnemyKind::Goblin, EnemyKind::GoblinArcher, [0.32, 0.86, 0.36]),
                                };
                                self.combat.spawn_event_enemy(cap_k, poi.pos, poi.zone_level, true, cap_c);
                                self.combat.spawn_event_enemy(grd_k, poi.pos + Vec3::new(3.2, 0.2, 2.2), poi.zone_level, false, cap_c);
                                self.combat.spawn_event_enemy(grd_k, poi.pos + Vec3::new(-3.2, 0.2, 2.2), poi.zone_level, false, cap_c);
                                self.combat.spawn_floater(
                                    poi.pos + Vec3::new(0.0, 2.8, 0.0),
                                    format!("TOWER CAPTAIN (LV.{})!", poi.zone_level),
                                    [1.0, 0.80, 0.28, 1.0],
                                    1.35,
                                );
                            }
                        }
                    }
                }
            }
        }

        // Amortecimento da câmera + recuo suave ao planar de Glider (sensação épica de altitude e velocidade!)
        let desired_anchor = self.sim.player.eye_position();
        let xz_lerp = 1.0 - (-22.0 * dt).exp();
        let y_lerp = 1.0 - (-12.5 * dt).exp();
        self.cam_smooth_anchor.x += (desired_anchor.x - self.cam_smooth_anchor.x) * xz_lerp;
        self.cam_smooth_anchor.z += (desired_anchor.z - self.cam_smooth_anchor.z) * xz_lerp;
        self.cam_smooth_anchor.y += (desired_anchor.y - self.cam_smooth_anchor.y) * y_lerp;

        let target_cam_dist = self.cam_dist
            + self.sim.player.glider_open * 1.65
            + if self.sim.player.mode == MovementMode::Dashing { 0.85 } else { 0.0 };
        self.cam_dynamic_dist += (target_cam_dist - self.cam_dynamic_dist) * (1.0 - (-6.5 * dt).exp());

        // Colisão inteligente da câmera: ignora folhas/bambu/lanternas + amortecimento suave (zero tranco nas árvores!)
        {
            let right = Vec3::new(-self.cam_yaw.cos(), 0.0, self.cam_yaw.sin());
            let shoulder_target = self.cam_smooth_anchor + right * 0.62 + Vec3::new(0.0, 0.22, 0.0);
            let dir_back = Vec3::new(
                -self.cam_yaw.sin() * self.cam_pitch.cos(),
                self.cam_pitch.sin(),
                -self.cam_yaw.cos() * self.cam_pitch.cos(),
            )
            .normalize();
            let mut desired_col_dist = self.cam_dynamic_dist;
            if let Some(hit) = raycast_voxel(shoulder_target, dir_back, self.cam_dynamic_dist, |p| {
                let id = self.sim.get_block(p);
                let is_foliage = matches!(
                    id,
                    BLOCK_LEAVES
                        | BLOCK_AUTUMN_LEAVES
                        | BLOCK_BLOSSOM_LEAVES
                        | BLOCK_BAMBOO
                        | BLOCK_PAPER_LANTERN
                        | BLOCK_BOG_LANTERN
                );
                if !is_foliage && self.sim.registry.is_solid(id) {
                    id
                } else {
                    BLOCK_AIR
                }
            }) {
                desired_col_dist = (hit.distance - 0.38).clamp(1.35, self.cam_dynamic_dist);
            }
            // Aproxima rápido se encostar numa parede real, e volta suave sem coice!
            let rate = if desired_col_dist < self.cam_collided_dist { 22.0 } else { 5.8 };
            self.cam_collided_dist +=
                (desired_col_dist - self.cam_collided_dist) * (1.0 - (-rate * dt).exp());
        }

        // Ciclo dia/noite dinâmico contínuo (desacelera suavemente no golden-hour!) + salto via tecla [T]
        if self.menu.screen == AppScreen::Playing && self.settings.auto_day_cycle {
            let golden = (1.0 - ((self.target_day_time - 0.45).abs() * 5.0).min(1.0)).max(0.0);
            let cycle_speed = (1.0 / 600.0) * (1.0 - golden * 0.45);
            self.target_day_time = (self.target_day_time + dt * cycle_speed).rem_euclid(1.0);
        }
        let mut diff_t = self.target_day_time - self.day_time;
        if diff_t < -0.5 {
            diff_t += 1.0;
        } else if diff_t > 0.5 {
            diff_t -= 1.0;
        }
        self.day_time = (self.day_time + diff_t * (1.0 - (-3.2 * dt).exp())).rem_euclid(1.0);

        // 2) Streaming de chunks (guiado pela Distância de Visão configurável em Settings!)
        let is_potato = self
            .renderer
            .as_ref()
            .is_some_and(|r| r.preset == GraphicsPreset::Potato);
        let radius = self.settings.view_distance.clamp(3, 12);
        let pc_y = (self.sim.player.position.y.floor() as i32).div_euclid(32);
        let min_cy = if self.sim.player.position.y < 6.0 || self.active_dungeon.is_some() {
            (pc_y - 2).max(-2)
        } else if is_potato && self.sim.player.position.y > 10.0 {
            0
        } else {
            (pc_y - 1).max(-2)
        };
        let max_cy = if is_potato {
            (pc_y + 2).max(2)
        } else {
            (pc_y + 3).max(3)
        };
        let pv = self.sim.player.velocity;
        let is_moving_fast = (pv.x * pv.x + pv.z * pv.z) > 25.0
            || self.sim.player.mode == MovementMode::Gliding;
        let is_loading = self.menu.screen == AppScreen::LoadingWorld;
        let stream_budget = if self.frame_count < 12 || is_loading {
            10
        } else if is_moving_fast || radius > 6 {
            2
        } else {
            1
        };
        let cam_fwd_xz = (self.cam_yaw.sin(), self.cam_yaw.cos());
        self.sim
            .stream_around_player_oriented(radius, min_cy, max_cy, stream_budget, cam_fwd_xz);

        // 3) Workers de Binary Greedy Meshing
        let mut dirty_sorted: Vec<ChunkCoord> = self.sim.dirty_mesh_queue.iter().copied().collect();
        let ppos = self.sim.player.position;
        dirty_sorted.sort_unstable_by(|a, b| {
            let da = WorldSim::world_to_chunk_dist_sq(ppos, *a);
            let db = WorldSim::world_to_chunk_dist_sq(ppos, *b);
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        });

        let dispatch_limit = if self.frame_count < 15 || is_loading { 6 } else { 2 };
        let mut dispatched = 0usize;
        for coord in dirty_sorted {
            if dispatched >= dispatch_limit {
                break;
            }
            if self.in_flight_meshes.contains(&coord) {
                continue;
            }
            self.sim.dirty_mesh_queue.remove(&coord);
            if let Some(snap) = self.sim.build_padded_snapshot(coord) {
                if self.mesh_tx.try_send(MeshJob { snap }).is_ok() {
                    self.in_flight_meshes.insert(coord);
                    dispatched += 1;
                } else {
                    self.sim.dirty_mesh_queue.insert(coord);
                    break;
                }
            } else if let Some(r) = &mut self.renderer {
                r.chunk_meshes.remove(&coord);
            }
        }

        // 4) Upload GPU
        if let Some(renderer) = &mut self.renderer {
            let mut uploaded = 0usize;
            while uploaded < 8 {
                match self.mesh_rx.try_recv() {
                    Ok(res) => {
                        self.in_flight_meshes.remove(&res.coord);
                        self.mesh_samples_us.push(res.elapsed_us);
                        if self.sim.chunks.contains_key(&res.coord) {
                            renderer.upload_chunk_mesh(res.coord, &res.mesh);
                        }
                        uploaded += 1;
                    }
                    Err(_) => break,
                }
            }
            let sim_chunks = &self.sim.chunks;
            renderer.retain_chunks(|c| sim_chunks.contains_key(&c));
        }

        // 5) Câmera (com interpolação cinematográfica suave entre telas de Menu!) + Entidades + HUD ou Menu UI
        let (raw_cam_pos, raw_target, raw_cam_forward) = self.compute_camera(time_sec);
        let (cam_pos, target, cam_forward) = if !is_playing {
            if !self.menu_cam_inited {
                self.menu_cam_pos = raw_cam_pos;
                self.menu_cam_target = raw_target;
                self.menu_cam_inited = true;
            } else {
                let k = 1.0 - (-6.2 * dt).exp();
                self.menu_cam_pos += (raw_cam_pos - self.menu_cam_pos) * k;
                self.menu_cam_target += (raw_target - self.menu_cam_target) * k;
            }
            let fwd = (self.menu_cam_target - self.menu_cam_pos).normalize_or_zero();
            (self.menu_cam_pos, self.menu_cam_target, fwd)
        } else {
            self.menu_cam_inited = false;
            (raw_cam_pos, raw_target, raw_cam_forward)
        };
        let hit = if is_playing {
            self.raycast_aim(cam_pos, cam_forward)
        } else {
            None
        };
        let held_item = self.combat.hero.inventory.get(self.selected_slot);
        let held_block_id = match held_item.map(|s| s.kind) {
            Some(ItemKind::Block(bid)) => bid,
            _ => BLOCK_STONE,
        };
        let held_block = self.sim.registry.get(held_block_id);
        let hero_class = self.displayed_hero_class();
        let hero_appearance = self.displayed_hero_appearance();
        let hero_gear = self.displayed_hero_gear();
        let codex_boss_mode = self.menu.screen == AppScreen::Codex && self.menu.codex_tab == 1;
        let codex_class_mode = self.menu.screen == AppScreen::Codex && self.menu.codex_tab == 0;
        let held_tool = if matches!(self.menu.screen, AppScreen::HeroCreate | AppScreen::HeroSelect | AppScreen::Inventory) || codex_class_mode {
            HeldTool::ClassWeapon(hero_gear.weapon_style)
        } else {
            match held_item.map(|s| s.kind) {
                Some(ItemKind::ClassWeapon(t)) => HeldTool::ClassWeapon(t),
                Some(ItemKind::Pickaxe(t)) => HeldTool::Pickaxe(t),
                Some(ItemKind::Block(_)) => HeldTool::Block,
                Some(ItemKind::Potion) => HeldTool::Potion,
                _ => HeldTool::None,
            }
        };

        let (mut ent_verts, mut ent_indices) = if codex_boss_mode {
            let mut v = Vec::with_capacity(1400);
            let mut idx = Vec::with_capacity(2200);
            let bkind = BossKind::from_u8(self.menu.codex_entry as u8);
            append_boss_showcase_mesh(
                &mut v,
                &mut idx,
                bkind,
                self.sim.player.position,
                self.sim.player.facing_yaw,
                time_sec,
            );
            (v, idx)
        } else {
            build_player_with_gear_mesh(
                &self.sim.player,
                hero_class,
                hero_appearance,
                hero_gear,
                held_tool,
                held_block,
                if is_playing && self.hud_visible {
                    hit.map(|h| h.block_pos)
                } else {
                    None
                },
                time_sec,
            )
        };
        // Pedestal Rúnico 3D sob os pés do herói/boss nas telas HeroSelect, HeroCreate, Codex 3D e Inventário [I]!
        if matches!(self.menu.screen, AppScreen::HeroSelect | AppScreen::HeroCreate | AppScreen::Inventory) || codex_class_mode || codex_boss_mode {
            let ped_accent = if codex_boss_mode {
                let c = BossKind::from_u8(self.menu.codex_entry as u8).bar_color(false);
                [c[0], c[1], c[2]]
            } else {
                hero_class.accent_rgb()
            };
            append_runic_pedestal(
                &mut ent_verts,
                &mut ent_indices,
                self.sim.player.position,
                ped_accent,
                time_sec,
            );
        }
        self.particles.append_to_mesh(&mut ent_verts, &mut ent_indices);
        self.projectiles
            .append_to_mesh(&mut ent_verts, &mut ent_indices, time_sec);
        self.combat
            .append_to_mesh(&mut ent_verts, &mut ent_indices, time_sec);
        self.events
            .append_to_mesh(&mut ent_verts, &mut ent_indices, time_sec);
        // Parceiros Co-op remotos com rig micro-voxel articulado completo!
        self.coop
            .append_peers_to_mesh(&mut ent_verts, &mut ent_indices, held_block, time_sec);
        self.fauna
            .append_to_mesh(&mut ent_verts, &mut ent_indices, day_factor, time_sec);
        // Pás giratórias de Moinho, Cristais levitando nas Ilhas Flutuantes e Fumaça das Fogueiras!
        self.smoke_accum += dt;
        let emit_smoke = if self.smoke_accum >= 0.16 {
            self.smoke_accum = 0.0;
            true
        } else {
            false
        };
        update_and_append_landmarks_fx(
            &mut ent_verts,
            &mut ent_indices,
            &mut self.particles,
            &self.opened_chests,
            cam_pos,
            &self.sim.config,
            time_sec,
            emit_smoke,
        );
        // Nuvens 3D em blocos voxel flutuando no céu (dá pra atravessar de Glider ou filmar de Drone!)
        append_voxel_clouds(
            &mut ent_verts,
            &mut ent_indices,
            cam_pos,
            day_factor,
            self.weather_rain,
            time_sec,
        );

        // Slot 0: Bloco emissivo na mão (ex.: Tocha!) OU Lanterna automática do cinto no entardecer/noite!
        let (held_light_pos, held_light_color) = if matches!(held_tool, HeldTool::Block) && held_block.is_emissive {
            let lp = self.sim.player.held_item_world_pos();
            let [er, eg, eb] = held_block.emission;
            (
                [lp.x, lp.y, lp.z, 14.0],
                [er as f32 / 15.0, eg as f32 / 15.0, eb as f32 / 15.0, 1.50],
            )
        } else if day_factor < 0.78 {
            let lantern_p = self.sim.player.position + Vec3::new(0.0, 1.05, 0.0);
            let night_boost = ((0.85 - day_factor) * 1.45).clamp(0.25, 1.25);
            ([lantern_p.x, lantern_p.y, lantern_p.z, 12.5], [1.0, 0.76, 0.36, night_boost])
        } else {
            ([0.0; 4], [0.0; 4])
        };
        // Slots 1..3: Os 3 projéteis mágicos/flechas mais próximos iluminando paredes, árvores e água ao voar!
        let (dyn_lights_pos, dyn_lights_col) = self.projectiles.collect_dynamic_lights(cam_pos);

        let (rw, rh, cur_preset) = match &self.renderer {
            Some(r) => {
                let (w, h) = r.size();
                (w, h, r.preset)
            }
            None => return,
        };

        let landmarks_near = nearby_animated_landmarks(self.sim.player.position, 150.0, &self.sim.config);
        let near_chest = landmarks_near.iter().any(|l| {
            l.kind == AnimatedLandmarkKind::TreasureChest
                && !self.opened_chests.contains(&chest_key(l.pos))
                && l.pos.distance(self.sim.player.position) < 4.2
        });
        let near_npc = landmarks_near
            .iter()
            .find(|l| l.kind == AnimatedLandmarkKind::VillageNpc && l.pos.distance(self.sim.player.position) < 4.5);
        let near_fox = !self.combat.pet.active && self.fauna.find_nearby_fox(self.sim.player.position, 4.5).is_some();
        let near_monolith = !self.combat.boss.active
            && self.combat.hero.boss_relics > 0
            && Vec3::new(12.5, self.sim.player.position.y, 12.5).distance(self.sim.player.position) < 5.5;
        let near_caravan = self.events.active.as_ref().is_some_and(|ev| {
            ev.kind == WorldEventKind::WanderingCaravan
                && ev.trades_left > 0
                && ev.pos.distance(self.sim.player.position) < 5.5
        });
        let biome_boss_prompt = if !self.combat.boss.active && self.combat.hero.boss_relics > 0 {
            match cur_biome {
                Biome::MushroomGrove => Some("[F] SUMMON SPORE SOVEREIGN (1 RELIC)"),
                Biome::AlpinePeaks | Biome::FrozenGlacier => Some("[F] SUMMON FROST TITAN (1 RELIC)"),
                Biome::SunlitDesert | Biome::CrystalBadlands => Some("[F] SUMMON SAND PHARAOH (1 RELIC)"),
                Biome::VolcanicCaldera => Some("[F] SUMMON CALDERA MAGMA LORD (1 RELIC)"),
                Biome::HauntedBog | Biome::TropicalJungle => Some("[F] SUMMON HAUNTED BOG LICH (1 RELIC)"),
                _ => None,
            }
        } else {
            None
        };
        let near_obelisk = landmarks_near
            .iter()
            .any(|l| l.kind == AnimatedLandmarkKind::WindObelisk && l.pos.distance(self.sim.player.position) < 6.0);
        let near_campfire = landmarks_near
            .iter()
            .any(|l| l.kind == AnimatedLandmarkKind::Campfire && l.pos.distance(self.sim.player.position) < 4.8);
        let camp_prompt = self.combat.nearby_camp_prompt(self.sim.player.position);
        let interact_prompt: Option<&str> = if let Some(ref cp) = camp_prompt {
            Some(cp.as_str())
        } else if near_caravan {
            if self.combat.hero.gold >= 35 {
                Some("[F] WANDERING MERCHANT - 2 AETHER + 1 RUNIC GOLD (35G)")
            } else {
                Some("[F] WANDERING MERCHANT - FREE POTION & BLESSING")
            }
        } else if near_chest {
            Some("[F] OPEN TREASURE CHEST")
        } else if near_obelisk {
            Some("[F] WIND OBELISK - REVEAL MAP & LAUNCH SKYWARD")
        } else if let Some(npc) = near_npc {
            if npc.seed_phase >= 1.5 {
                if self.combat.quest.active {
                    Some("[F] GUILD SCOUT - CYCLE NEW HUNT/TREASURE QUEST")
                } else {
                    Some("[F] TALK TO GUILD SCOUT (ACCEPT QUEST!)")
                }
            } else if npc.seed_phase < 0.5 {
                Some("[F] TALK TO BLACKSMITH (OPEN FORGE)")
            } else {
                Some("[F] ALCHEMIST - BUY POTION (10 GOLD)")
            }
        } else if near_fox {
            Some("[F] TAME FOX COMPANION")
        } else if near_monolith {
            Some("[F] SUMMON OBSIDIAN GUARDIAN (1 RELIC)")
        } else if near_campfire {
            if self.combat.is_night {
                Some("[F] SLEEP UNTIL DAWN & REST (+RESTED BUFF)")
            } else {
                Some("[F] REST AT CAMPFIRE - HEAL & SET RESPAWN")
            }
        } else {
            biome_boss_prompt
        };

        let clicked = self.ui_left_clicked;
        self.ui_left_clicked = false;
        let right_clicked = self.ui_right_clicked;
        self.ui_right_clicked = false;
        let mdx = self.mouse_dx;
        let mdy = self.mouse_dy;
        self.mouse_dx = 0.0;
        self.mouse_dy = 0.0;

        // Pré-calcula projeção para projetar barras de HP e números de dano 3D->2D no HUD!
        let far_plane = ((radius * 32 + 140) as f32).max(260.0);
        let aspect = self.renderer.as_ref().map_or(16.0 / 9.0, |r| r.aspect());
        let proj = Mat4::perspective_rh(self.current_fov_deg.to_radians(), aspect, 0.15, far_plane);
        let view = Mat4::look_at_rh(cam_pos, target, Vec3::Y);
        let hud_view_proj = proj * view;

        let peer_hud = self.coop.peer_hud_list();
        let peer_map = self.coop.peer_map_list();
        let coop_badge_str = self.coop.hud_badge();
        let chat_snapshot: Vec<(String, String, f32, bool)> = self
            .coop
            .chat
            .iter()
            .map(|c| (c.sender.clone(), c.text.clone(), c.age, c.is_system))
            .collect();

        let event_status = self.events.hud_status(self.sim.player.position);
        let event_pin = self.events.active_map_pin();

        let (hud_verts, hud_indices, pending_action) = if is_playing {
            if self.hud_visible && !self.cinema_mode {
                let inspect_dir = (target - cam_pos).normalize_or_zero();
                let inspected_target = self
                    .combat
                    .inspect_ray(cam_pos, inspect_dir, 34.0)
                    .or_else(|| {
                        self.fauna
                            .inspect_ray(cam_pos, inspect_dir, 26.0)
                            .map(|(n, m, _, c)| (n.to_string(), m.to_string(), None, c))
                    });
                let attack_cd_ratio = if self.basic_attack_cd_max > 0.01 {
                    (self.basic_attack_cd / self.basic_attack_cd_max).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let p_ivec = glam::IVec3::new(
                    self.sim.player.position.x.floor() as i32,
                    self.sim.player.position.y.floor() as i32,
                    self.sim.player.position.z.floor() as i32,
                );
                let dungeon_banner = self.active_dungeon.and_then(|ad| {
                    if !ad.layout.contains_block(p_ivec) {
                        return None;
                    }
                    let cleared = self.cleared_dungeons.contains(&ad.layout.id);
                    let rooms_done = ad.rooms_cleared.iter().filter(|&&c| c).count();
                    let sub = if cleared {
                        "CONQUERED - ANCIENT SEALS LIFTED".to_string()
                    } else if ad.boss_awakened {
                        "CHAMBER 4/4 - DEFEAT THE BOSS!".to_string()
                    } else if rooms_done >= 3 {
                        "BOSS SEAL OPEN - ENTER CHAMBER 4".to_string()
                    } else {
                        format!("CHAMBER {}/4 - DEFEAT GUARDIANS TO UNSEAL", rooms_done + 1)
                    };
                    Some((format!("{} (LV.{})", ad.layout.title(), ad.layout.zone_level), sub))
                });
                let hctx = HudContext {
                    width: rw,
                    height: rh,
                    view_proj: hud_view_proj,
                    player_pos: self.sim.player.position,
                    cam_yaw: self.cam_yaw,
                    hero_class,
                    selected_slot: self.selected_slot,
                    dash_ratio: self.sim.player.dash_ready_ratio(),
                    stamina: self.sim.player.stamina,
                    stamina_exhausted: self.sim.player.stamina_exhausted,
                    mode: self.sim.player.mode,
                    aiming_at_block: hit.is_some(),
                    combat: &self.combat,
                    world_map: &self.world_map,
                    landmarks: &landmarks_near,
                    interact_prompt,
                    biome_banner_name: cur_biome.name(),
                    biome_banner_timer: self.biome_banner_timer,
                    zone_danger_level: danger_level_at(
                        self.sim.player.position.x,
                        self.sim.player.position.z,
                        &self.sim.config,
                    ),
                    event_status,
                    event_pin,
                    fps_badge: if self.settings.show_fps { Some(self.fps_display) } else { None },
                    peers: &peer_hud,
                    coop_badge: coop_badge_str.as_deref(),
                    chat_lines: &chat_snapshot,
                    chat_open: self.chat_open,
                    chat_draft: &self.chat_draft,
                    inspected_target,
                    attack_cd_ratio,
                    dungeon_banner,
                };
                let (v, i) = build_hud_mesh(&hctx);
                (v, i, UiAction::None)
            } else {
                (Vec::new(), Vec::new(), UiAction::None)
            }
        } else {
            if matches!(self.menu.screen, AppScreen::Settings(_)) {
                let _ = self.gamepad.poll(self.settings.gamepad_enabled);
            }
            // Rotação automática super suave no palco 3D do herói/boss quando o usuário não está arrastando (e após 2s olhando de frente!)
            if matches!(self.menu.screen, AppScreen::HeroSelect | AppScreen::HeroCreate | AppScreen::Inventory)
                || (self.menu.screen == AppScreen::Codex && self.menu.codex_tab <= 1)
            {
                let face_zoom = self.menu.screen == AppScreen::HeroCreate && self.menu.preview_face_zoom;
                if !self.menu.preview_dragging && !face_zoom {
                    self.menu.preview_idle_timer += dt;
                    if self.menu.preview_idle_timer >= 2.0 {
                        self.menu.preview_yaw_offset += dt * 0.14;
                    }
                }
            } else {
                self.menu.preview_dragging = false;
            }
            let poi_boss_pins: Vec<(Vec3, &'static str, bool)> = if self.menu.screen == AppScreen::WorldMap {
                nearby_poi_encounters(self.sim.player.position, 1100.0, &self.sim.config)
                    .into_iter()
                    .filter(|p| p.kind == PoiEncounterKind::GrandBossCitadel)
                    .map(|p| (p.pos, p.title(), self.triggered_pois.contains(&p.id)))
                    .collect()
            } else {
                Vec::new()
            };
            let ui_inp = UiInput {
                width: rw,
                height: rh,
                mouse_x: self.mouse_x,
                mouse_y: self.mouse_y,
                mouse_clicked: clicked,
                mouse_right_clicked: right_clicked,
                mouse_down: self.ui_left_down,
                mouse_dx: mdx,
                mouse_dy: mdy,
                time_sec,
                preset: cur_preset,
                settings: &self.settings,
                gamepad_connected: self.gamepad.connected,
                day_time: self.day_time,
                active_biome: cur_biome.name(),
                active_hero_class: hero_class,
                hero_stats: &self.combat.hero,
                world_map: &self.world_map,
                player_pos: self.sim.player.position,
                cam_yaw: self.cam_yaw,
                boss_pos: if self.combat.boss.active { Some(self.combat.boss.pos) } else { None },
                event_pin,
                poi_boss_pins: &poi_boss_pins,
                peers: &peer_map,
                coop_badge: coop_badge_str.as_deref(),
            };
            build_menu_ui(&mut self.menu, &self.profiles, &ui_inp)
        };

        // 6) Render com FOV dinâmico (Dash/Glider/Updraft/Subaquático) + Filtro Subaquático + Micro-kick de mineração
        let cam_block = self.sim.get_block(glam::IVec3::new(
            cam_pos.x.floor() as i32,
            cam_pos.y.floor() as i32,
            cam_pos.z.floor() as i32,
        ));
        let uw_target = if cam_block == BLOCK_WATER { 1.0 } else { 0.0 };
        self.underwater_factor += (uw_target - self.underwater_factor) * (1.0 - (-10.0 * dt).exp());

        let base_fov = self.settings.fov_deg.clamp(55.0, 95.0);
        let target_fov = if uw_target > 0.5 {
            (base_fov - 7.0).max(50.0)
        } else if self.combat.hero.bow_charge > 0.15 {
            (base_fov - 9.0 * self.combat.hero.bow_charge).max(48.0)
        } else if self.sim.player.in_updraft {
            (base_fov + 12.0).min(105.0)
        } else if self.sim.player.mode == MovementMode::Dashing {
            (base_fov + 10.0).min(102.0)
        } else if self.sim.player.mode == MovementMode::Gliding {
            (base_fov + 8.0).min(100.0)
        } else {
            base_fov + self.sim.player.run_blend * 2.2
        };
        self.current_fov_deg += (target_fov - self.current_fov_deg) * (1.0 - (-7.5 * dt).exp());
        self.cam_kick *= (-18.0 * dt).exp();

        let kick_offset = if self.cam_kick > 0.002 {
            Vec3::new(
                (time_sec * 47.0).sin() * self.cam_kick * 0.05,
                self.cam_kick * 0.06,
                (time_sec * 53.0).cos() * self.cam_kick * 0.05,
            )
        } else {
            Vec3::ZERO
        };

        let Some(renderer) = &mut self.renderer else {
            return;
        };
        let far_plane = ((radius * 32 + 140) as f32).max(260.0);
        let proj = Mat4::perspective_rh(self.current_fov_deg.to_radians(), renderer.aspect(), 0.15, far_plane);
        let view = Mat4::look_at_rh(cam_pos + kick_offset, target + kick_offset * 0.5, Vec3::Y);
        let view_proj = proj * view;

        let render_t0 = Instant::now();
        match renderer.render(
            view_proj,
            cam_pos,
            self.sim.player.position,
            self.day_time,
            time_sec,
            self.underwater_factor,
            self.weather_rain,
            self.weather_mist,
            radius,
            self.settings.shadows_enabled,
            self.settings.bloom_level,
            held_light_pos,
            held_light_color,
            dyn_lights_pos,
            dyn_lights_col,
            self.biome_atmo,
            &ent_verts,
            &ent_indices,
            &hud_verts,
            &hud_indices,
        ) {
            Ok(stats) => {
                self.last_drawn_chunks = stats.drawn_chunks;
                self.last_drawn_tris = stats.drawn_triangles;
            }
            Err(wgpu::SurfaceError::Lost) => {
                if let Some(w) = &self.window {
                    let s = w.inner_size();
                    renderer.resize(s.width, s.height);
                }
            }
            Err(wgpu::SurfaceError::OutOfMemory) => {
                eprintln!("[FATAL] GPU OutOfMemory!");
                event_loop.exit();
                return;
            }
            Err(_) => {}
        }
        let frame_ms = render_t0.elapsed().as_secs_f32() * 1000.0;
        self.frame_times_ms.push(raw_dt_ms);
        self.frame_count += 1;
        self.hud_frames += 1;

        if pending_action != UiAction::None {
            self.handle_ui_action(pending_action, event_loop);
        }

        // Atualiza progresso da Tela de Loading Cinematográfica e entra no jogo assim que os chunks iniciais estiverem prontos!
        if self.menu.screen == AppScreen::LoadingWorld {
            self.menu.loading_timer += raw_dt;
            let ready = self.renderer.as_ref().map_or(0, |r| r.chunk_meshes.len());
            self.menu.loading_chunks_ready = ready;
            let chunk_ratio = (ready as f32 / self.menu.loading_chunks_target.max(1) as f32).clamp(0.0, 1.0);
            let time_ratio = (self.menu.loading_timer / 0.85).clamp(0.0, 1.0);
            let target_prog = chunk_ratio.min(time_ratio).max(time_ratio * 0.65);
            self.menu.loading_progress += (target_prog - self.menu.loading_progress) * (1.0 - (-8.0 * raw_dt).exp());
            if (ready >= self.menu.loading_chunks_target && self.menu.loading_timer >= 0.70)
                || self.menu.loading_timer >= 2.1
            {
                self.menu.loading_progress = 1.0;
                self.menu.screen = AppScreen::Playing;
                self.set_cursor_lock(true);
                self.audio.send(AudioCmd::MagicCast);
            }
        }

        // Atualiza título com telemetria limpa
        let hud_elapsed = (now - self.last_hud_update).as_secs_f32();
        if hud_elapsed >= 0.4 {
            self.fps_display = self.hud_frames as f32 / hud_elapsed;
            self.hud_frames = 0;
            self.last_hud_update = now;
            if let (Some(w), Some(r)) = (&self.window, &self.renderer) {
                let ram_mb = mem_stats::process_ram_mb();
                let screen_tag = match self.menu.screen {
                    AppScreen::Playing => {
                        if self.cinema_mode {
                            "CINEMA DRONE [F3]"
                        } else {
                            self.sim.current_biome().name()
                        }
                    }
                    AppScreen::Paused => "PAUSED",
                    AppScreen::Inventory => "INVENTORY",
                    AppScreen::SkillTree => "TALENT CONSTELLATION",
                    AppScreen::WorldMap => "WORLD MAP",
                    AppScreen::Intro => "TITLE INTRO",
                    AppScreen::MainMenu => "MAIN MENU",
                    AppScreen::Codex => "CODEX",
                    AppScreen::Credits => "CREDITS",
                    AppScreen::HeroSelect => "SELECT HERO",
                    AppScreen::HeroCreate => "CREATE HERO",
                    AppScreen::WorldSelect => "SELECT WORLD",
                    AppScreen::WorldCreate => "CREATE WORLD",
                    AppScreen::LoadingWorld => "LOADING REALM",
                    AppScreen::JoinCoop => "JOIN CO-OP",
                    AppScreen::Settings(_) => "SETTINGS",
                };
                w.set_title(&format!(
                    "Voxel ARPG Core | {:.0} FPS ({:.1}ms) | {} | RAM: {:.1} MB | {} | {}",
                    self.fps_display,
                    frame_ms,
                    r.preset.name(),
                    ram_mb,
                    hero_class.name(),
                    screen_tag,
                ));
            }
        }

        if let Some(limit) = self.smoke_frames_limit {
            if self.frame_count >= limit {
                self.print_benchmark_report();
                event_loop.exit();
            }
        }
    }

    fn print_benchmark_report(&self) {
        let ram_mb = mem_stats::process_ram_mb();
        let sim_mb = self.sim.chunk_memory_bytes() as f32 / (1024.0 * 1024.0);
        let gpu_mb = self
            .renderer
            .as_ref()
            .map_or(0.0, |r| r.total_gpu_mesh_bytes() as f32 / (1024.0 * 1024.0));
        let (gpu_name, backend, preset) = self.renderer.as_ref().map_or(
            ("unknown".to_string(), "unknown".to_string(), "unknown"),
            |r| (r.adapter_name.clone(), r.backend_name.clone(), r.preset.name()),
        );

        let steady = if self.frame_times_ms.len() > 20 {
            &self.frame_times_ms[15..]
        } else {
            &self.frame_times_ms[..]
        };
        let avg_ms = if steady.is_empty() {
            0.0
        } else {
            steady.iter().sum::<f32>() / steady.len() as f32
        };
        let avg_fps = if avg_ms > 0.0 { 1000.0 / avg_ms } else { 0.0 };
        let avg_mesh_us = if self.mesh_samples_us.is_empty() {
            0
        } else {
            self.mesh_samples_us.iter().sum::<u64>() / self.mesh_samples_us.len() as u64
        };

        println!("=== Voxel ARPG Core MENU/GAME — EMPIRICAL BENCHMARK ===");
        println!("Mode                : {:?}", self.menu.screen);
        println!("GPU Adapter         : {} ({})", gpu_name, backend);
        println!("Graphics Preset     : {}", preset);
        println!("Frames Rendered     : {}", self.frame_count);
        println!("Steady Avg FPS      : {:.1} FPS ({:.2} ms/frame)", avg_fps, avg_ms);
        println!("Chunks Loaded       : {} ({} with GPU mesh)", self.sim.chunks.len(), self.renderer.as_ref().map_or(0, |r| r.chunk_meshes.len()));
        println!("Drawn Last Frame    : {} chunks | {} triangles", self.last_drawn_chunks, self.last_drawn_tris);
        println!("Binary Greedy Mesh  : avg {} us/chunk ({} chunks meshed)", avg_mesh_us, self.mesh_samples_us.len());
        println!("Chunk RAM (CPU)     : {:.2} MB", sim_mb);
        println!("Mesh Buffers (GPU)  : {:.2} MB", gpu_mb);
        println!("Process Working Set : {:.2} MB RAM", ram_mb);
        println!("=======================================================");
    }

    fn handle_text_input(&mut self, logical_key: &Key) -> bool {
        let is_addr = self.menu.focus == TextFieldFocus::CoopAddr;
        let max_len = if is_addr { 32 } else { 18 };
        let target_buf = match self.menu.focus {
            TextFieldFocus::HeroName => &mut self.menu.draft_hero_name,
            TextFieldFocus::WorldName => &mut self.menu.draft_world_name,
            TextFieldFocus::WorldSeed => &mut self.menu.draft_world_seed,
            TextFieldFocus::CoopAddr => &mut self.menu.draft_coop_addr,
            TextFieldFocus::None => return false,
        };

        match logical_key {
            Key::Named(NamedKey::Backspace) => {
                target_buf.pop();
                true
            }
            Key::Named(NamedKey::Space) => {
                if !is_addr && target_buf.len() < max_len && !target_buf.is_empty() {
                    target_buf.push(' ');
                }
                true
            }
            Key::Character(s) => {
                for ch in s.chars() {
                    let ok = if is_addr {
                        ch.is_ascii_alphanumeric() || matches!(ch, '.' | ':' | '-')
                    } else {
                        ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' || ch == ' '
                    };
                    if target_buf.len() < max_len && ok {
                        target_buf.push(ch.to_ascii_uppercase());
                    }
                }
                true
            }
            _ => false,
        }
    }
}

impl ApplicationHandler for VoxelCoreApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title("Voxel ARPG Core")
            .with_inner_size(LogicalSize::new(1280.0, 720.0));
        let window = Arc::new(
            event_loop
                .create_window(attrs)
                .expect("Failed to create window"),
        );
        let mut renderer = VoxelRenderer::new(window.clone());
        if let Some(p) = self.force_preset {
            renderer.preset = p;
        }
        if renderer.preset == GraphicsPreset::Potato && self.force_preset.is_none() {
            self.settings.view_distance = self.settings.view_distance.min(3);
            let _ = window.request_inner_size(LogicalSize::new(960.0, 540.0));
        }
        println!(
            "[VoxelArpgCore] GPU: {} ({}) | Preset: {} | Screen: {:?}",
            renderer.adapter_name,
            renderer.backend_name,
            renderer.preset.name(),
            self.menu.screen
        );
        self.window = Some(window);
        self.renderer = Some(renderer);
        event_loop.set_control_flow(ControlFlow::Poll);
    }

    fn device_event(&mut self, _event_loop: &ActiveEventLoop, _id: DeviceId, event: DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta: (dx, dy) } = event {
            if self.menu.screen == AppScreen::Playing && self.cursor_locked {
                if self.cinema_mode {
                    self.drone_target_yaw -= dx as f32 * self.mouse_sens * 0.85;
                    self.drone_target_pitch =
                        (self.drone_target_pitch + dy as f32 * self.mouse_sens * 0.85).clamp(-1.45, 1.45);
                } else {
                    self.cam_yaw -= dx as f32 * self.mouse_sens;
                    self.cam_pitch = (self.cam_pitch + dy as f32 * self.mouse_sens).clamp(-1.15, 1.35);
                }
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                self.save_active_session();
                self.settings.save(SAVES_DIR);
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                if let Some(r) = &mut self.renderer {
                    r.resize(size.width, size.height);
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let nx = position.x as f32;
                let ny = position.y as f32;
                self.mouse_dx += nx - self.mouse_x;
                self.mouse_dy += ny - self.mouse_y;
                self.mouse_x = nx;
                self.mouse_y = ny;
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let scroll = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 * 0.05,
                };
                if self.menu.screen == AppScreen::Playing {
                    self.cam_dist = (self.cam_dist - scroll * 0.85).clamp(4.6, 19.5);
                } else if self.menu.screen == AppScreen::WorldMap {
                    if scroll > 0.0 {
                        self.world_map.zoom_by(1.22);
                    } else if scroll < 0.0 {
                        self.world_map.zoom_by(1.0 / 1.22);
                    }
                } else if matches!(self.menu.screen, AppScreen::HeroSelect | AppScreen::HeroCreate) {
                    self.menu.preview_yaw_offset += scroll * 0.32;
                }
            }
            WindowEvent::MouseInput { state: ElementState::Released, button: MouseButton::Left, .. } => {
                self.ui_left_down = false;
            }
            WindowEvent::MouseInput { state: ElementState::Released, button: MouseButton::Right, .. } => {
                self.rmb_held = false;
                self.combat.hero.is_guarding = false;
                // Soltar RMB de Arqueiro dispara o Tiro Carregado perfurante!
                if self.menu.screen == AppScreen::Playing && self.active_hero_class == HeroClass::Rogue && self.combat.hero.bow_charge > 0.05 {
                    let chg = self.combat.hero.bow_charge;
                    self.combat.hero.bow_charge = 0.0;
                    if chg >= 0.28 {
                        let time_sec = self.start_time.elapsed().as_secs_f32();
                        let (cam_pos, _, cam_forward) = self.compute_camera(time_sec);
                        let ppos = self.sim.player.position;
                        let origin = self.sim.player.held_item_world_pos() + Vec3::new(0.0, 0.25, 0.0);
                        let aim_pt = self.compute_combat_aim_point(cam_pos, cam_forward);
                        let dir = (aim_pt - origin).normalize_or_zero();
                        let dir = if dir.length_squared() > 0.01 { dir } else { cam_forward.normalize_or_zero() };
                        self.sim.player.face_towards(self.cam_yaw);
                        self.sim.player.trigger_swing();
                        self.projectiles.spawn_arrow(origin, dir);
                        self.broadcast_projectile(1, origin, dir);
                        let mult = 1.35 + chg * 1.45;
                        let dmg = self.combat.hero.weapon_power() * mult;
                        let (h, k, _) = self.combat.damage_enemies_in_sphere(
                            origin + dir * 7.5,
                            3.2,
                            dmg,
                            11.5,
                            &mut self.particles,
                            ppos,
                        );
                        // Recuo acrobático sutil pra trás!
                        let back = Vec3::new(-self.cam_yaw.sin(), 0.0, -self.cam_yaw.cos());
                        self.sim.player.velocity.x += back.x * (3.2 * chg);
                        self.sim.player.velocity.z += back.z * (3.2 * chg);
                        if chg >= 0.85 {
                            self.combat.spawn_floater(origin + Vec3::new(0.0, 1.1, 0.0), "CHARGED PIERCER!".to_string(), [1.0, 0.86, 0.30, 1.0], 1.25);
                            self.particles.spawn_magic_impact(origin + dir * 1.6, [0.34, 1.0, 0.78], 18);
                        }
                        if h > 0 {
                            self.hit_stop_timer = if k { 0.05 } else { 0.03 };
                        }
                        self.cam_kick = 0.75 * chg;
                        self.audio.send(AudioCmd::BowRelease);
                    }
                }
            }
            WindowEvent::MouseInput { state: ElementState::Pressed, button, .. } => {
                if self.menu.screen != AppScreen::Playing {
                    if button == MouseButton::Left {
                        self.ui_left_clicked = true;
                        self.ui_left_down = true;
                    } else if button == MouseButton::Right {
                        self.ui_right_clicked = true;
                    }
                    return;
                }
                if !self.cursor_locked {
                    self.set_cursor_lock(true);
                    return;
                }
                let time_sec = self.start_time.elapsed().as_secs_f32();
                let (cam_pos, _, cam_forward) = self.compute_camera(time_sec);
                let hit = self.raycast_aim(cam_pos, cam_forward);
                self.sim.player.face_towards(self.cam_yaw);
                let held_kind = self.combat.hero.inventory.get(self.selected_slot).map(|s| s.kind);
                match button {
                    MouseButton::Left => {
                        match held_kind {
                            Some(ItemKind::Pickaxe(ptier)) => {
                                // PICARETA EQUIPADA: só minera/cava blocos (e coleta direto pro inventário 4x9!)
                                self.sim.player.trigger_swing();
                                self.sim.player.pickaxe_tier = ptier + 2;
                                self.audio.send(AudioCmd::Swing);
                                if let Some(h) = hit {
                                    let player_dist = (Vec3::new(
                                        h.block_pos.x as f32 + 0.5,
                                        h.block_pos.y as f32 + 0.5,
                                        h.block_pos.z as f32 + 0.5,
                                    ) - self.sim.player.eye_position())
                                    .length();
                                    if player_dist <= 6.5 {
                                        // Proteção de Pedra Ancestral Selada em Mega-Dungeons não concluídas!
                                        let rune_sealed = self.active_dungeon.is_some_and(|ad| {
                                            !self.cleared_dungeons.contains(&ad.layout.id)
                                                && ad.layout.contains_block(h.block_pos)
                                        });
                                        if rune_sealed {
                                            self.combat.spawn_floater(
                                                Vec3::new(
                                                    h.block_pos.x as f32 + 0.5,
                                                    h.block_pos.y as f32 + 1.2,
                                                    h.block_pos.z as f32 + 0.5,
                                                ),
                                                "RUNE-SEALED: DEFEAT ROOM GUARDIANS".to_string(),
                                                [1.0, 0.36, 0.34, 1.0],
                                                1.10,
                                            );
                                        } else {
                                        let info = self.sim.registry.get(h.block_id).clone();
                                        if self.sim.try_break_block(h.block_pos) {
                                            self.sync_block_edit(h.block_pos, BLOCK_AIR);
                                            self.cam_kick = 0.9;
                                            self.audio.send(AudioCmd::BlockBreak);
                                            let col = [
                                                info.color[0] as f32 / 255.0,
                                                info.color[1] as f32 / 255.0,
                                                info.color[2] as f32 / 255.0,
                                            ];
                                            let bpos = Vec3::new(
                                                h.block_pos.x as f32 + 0.5,
                                                h.block_pos.y as f32 + 0.5,
                                                h.block_pos.z as f32 + 0.5,
                                            );
                                            self.particles
                                                .spawn_block_break(h.block_pos, col, info.is_emissive);
                                            self.particles.spawn_leaf_burst(bpos, h.block_id, 12);

                                            // Árvores caindo inteiras em LOTE (1 único recálculo de luz -> ZERO lagadinha na raiz!)
                                            if h.block_id == BLOCK_WOOD || h.block_id == BLOCK_BAMBOO {
                                                let mut felled = 1u32;
                                                let mut batch_edits: Vec<(glam::IVec3, BlockId)> = Vec::with_capacity(96);
                                                let mut fx_count = 0usize;
                                                for dy in 1..=36 {
                                                    let mut found_trunk = false;
                                                    for dx in -2..=2 {
                                                        for dz in -2..=2 {
                                                            let tp = h.block_pos + glam::IVec3::new(dx, dy, dz);
                                                            let tb = self.sim.get_block(tp);
                                                            if tb == BLOCK_WOOD || tb == BLOCK_BAMBOO {
                                                                batch_edits.push((tp, BLOCK_AIR));
                                                                felled += 1;
                                                                found_trunk = true;
                                                                if fx_count < 18 {
                                                                    self.particles.spawn_block_break(tp, col, false);
                                                                    fx_count += 1;
                                                                }
                                                            } else if dy >= 4
                                                                && matches!(tb, BLOCK_LEAVES | BLOCK_BLOSSOM_LEAVES | BLOCK_AUTUMN_LEAVES)
                                                            {
                                                                batch_edits.push((tp, BLOCK_AIR));
                                                                if fx_count < 24 {
                                                                    self.particles.spawn_leaf_burst(
                                                                        Vec3::new(tp.x as f32 + 0.5, tp.y as f32 + 0.5, tp.z as f32 + 0.5),
                                                                        tb,
                                                                        4,
                                                                    );
                                                                    fx_count += 1;
                                                                }
                                                            }
                                                        }
                                                    }
                                                    if !found_trunk && dy > 2 {
                                                        break;
                                                    }
                                                }
                                                if !batch_edits.is_empty() {
                                                    self.sim.set_blocks_batch(&batch_edits);
                                                    for &(tp, _) in &batch_edits {
                                                        self.sync_block_edit(tp, BLOCK_AIR);
                                                    }
                                                }
                                                self.combat.spawn_drop(bpos, LootKind::Resource(ResourceKind::Wood, felled.min(40)), LootRarity::Common);
                                            } else {
                                                let res_drop = match h.block_id {
                                                    BLOCK_STONE | BLOCK_MOSSY_STONE | BLOCK_DEEP_SLATE => Some((ResourceKind::Stone, 1, LootRarity::Common)),
                                                    BLOCK_COPPER_ORE => Some((ResourceKind::Copper, 2, LootRarity::Common)),
                                                    BLOCK_IRON_ORE => Some((ResourceKind::Iron, 2, LootRarity::Rare)),
                                                    BLOCK_AETHER_CRYSTAL => Some((ResourceKind::Aether, 2, LootRarity::Epic)),
                                                    BLOCK_RUNIC_GOLD => Some((ResourceKind::RunicGold, 2, LootRarity::Legendary)),
                                                    _ => None,
                                                };
                                                if let Some((rk, qty, rar)) = res_drop {
                                                    self.combat.spawn_drop(bpos, LootKind::Resource(rk, qty), rar);
                                                } else if matches!(h.block_id, BLOCK_EMBER_TORCH | BLOCK_VOID_OBSIDIAN | BLOCK_SAND | BLOCK_GRASS | BLOCK_DIRT) {
                                                    let give_id = if h.block_id == BLOCK_DIRT { BLOCK_GRASS } else { h.block_id };
                                                    self.combat.hero.add_inv_item(ItemKind::Block(give_id), 1);
                                                }
                                            }
                                        }
                                        }
                                    }
                                }
                            }
                            Some(ItemKind::Potion) => {
                                if self.combat.use_potion(self.sim.player.position, &mut self.particles) {
                                    self.audio.send(AudioCmd::UiClick);
                                }
                            }
                            Some(ItemKind::Block(_)) => {
                                // Com bloco na mão, lembra que precisa da Picareta [2] para minerar!
                                if hit.is_some() {
                                    self.combat.spawn_floater(
                                        self.sim.player.position + Vec3::new(0.0, 2.2, 0.0),
                                        "EQUIP PICKAXE [2] TO MINE".to_string(),
                                        [0.96, 0.80, 0.44, 1.0],
                                        1.05,
                                    );
                                }
                            }
                            _ => {
                                // ARMA DA CLASSE (ou mão vazia): cadência tática real + mira convergente em qualquer zoom!
                                if self.basic_attack_cd > 0.01 {
                                    return;
                                }
                                let swift = if self.combat.hero.equipped.has_effect(world_sim::profile::ItemEffect::Swiftwind) { 0.86 } else { 1.0 };
                                let next_cd = match self.active_hero_class {
                                    HeroClass::Warrior => if self.sim.player.combo_step == 2 { 0.62 } else { 0.48 },
                                    HeroClass::Rogue => 0.42,
                                    HeroClass::Mage => 0.46,
                                    HeroClass::Summoner => 0.44,
                                } * swift;
                                self.basic_attack_cd = next_cd;
                                self.basic_attack_cd_max = next_cd;
                                self.sim.player.trigger_swing();
                                let aim_point = self.compute_combat_aim_point(cam_pos, cam_forward);
                                let spawn_pos = self.sim.player.held_item_world_pos() + Vec3::new(0.0, 0.25, 0.0);
                                let fire_dir = (aim_point - spawn_pos).normalize_or_zero();
                                let fire_dir = if fire_dir.length_squared() > 0.01 { fire_dir } else { cam_forward };

                                match self.active_hero_class {
                                    HeroClass::Mage => {
                                        self.projectiles.spawn_arcane_bolt(spawn_pos, fire_dir);
                                        self.broadcast_projectile(0, spawn_pos, fire_dir);
                                        self.audio.send(AudioCmd::MagicCast);
                                        self.cam_kick = 0.35;
                                    }
                                    HeroClass::Rogue => {
                                        self.projectiles.spawn_arrow(spawn_pos, fire_dir);
                                        self.broadcast_projectile(1, spawn_pos, fire_dir);
                                        self.audio.send(AudioCmd::BowRelease);
                                        self.cam_kick = 0.28;
                                    }
                                    HeroClass::Summoner => {
                                        self.projectiles.spawn_void_wisps(spawn_pos, fire_dir);
                                        self.broadcast_projectile(2, spawn_pos, fire_dir);
                                        self.audio.send(AudioCmd::MagicCast);
                                        self.cam_kick = 0.30;
                                    }
                                    HeroClass::Warrior => {
                                        self.audio.send(AudioCmd::Swing);
                                        let fwd = Vec3::new(self.cam_yaw.sin(), 0.0, self.cam_yaw.cos()).normalize_or_zero();
                                        let strike_center = self.sim.player.position + fwd * 2.8 + Vec3::new(0.0, 1.5, 0.0);
                                        let is_finisher = self.sim.player.combo_step == 2;
                                        let arc_col = if is_finisher { [1.0, 0.78, 0.24] } else { [0.98, 0.46, 0.30] };
                                        let tilt = match self.sim.player.combo_step {
                                            0 => 0.34,
                                            1 => -0.34,
                                            _ => 0.0,
                                        };
                                        self.combat.spawn_slash_arc(
                                            self.sim.player.position + Vec3::new(0.0, 1.68, 0.0),
                                            self.cam_yaw,
                                            if is_finisher { 4.2 } else { 3.35 },
                                            arc_col,
                                            tilt,
                                            is_finisher,
                                        );
                                        let dmg = self.combat.hero.weapon_power() * if is_finisher { 1.55 } else { 1.0 };
                                        let (hits, killed, _) = self.combat.damage_enemies_in_sphere(
                                            strike_center,
                                            3.35,
                                            dmg,
                                            if is_finisher { 11.5 } else { 7.0 },
                                            &mut self.particles,
                                            self.sim.player.position,
                                        );
                                        if hits > 0 {
                                            self.hit_stop_timer = if killed || is_finisher { 0.052 } else { 0.028 };
                                            self.audio.send(AudioCmd::ProjectileHit);
                                        }
                                        let anti_air_wave = !self.sim.player.on_ground
                                            || self.cam_pitch < -0.18
                                            || (self.combat.boss.active && self.combat.boss.is_flying);
                                        if is_finisher || anti_air_wave {
                                            self.projectiles.spawn_ember_slash(spawn_pos, fire_dir);
                                            self.broadcast_projectile(3, spawn_pos, fire_dir);
                                            self.cam_kick = if is_finisher { 1.25 } else { 0.48 };
                                        } else {
                                            self.cam_kick = 0.28;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    MouseButton::Right => {
                        self.rmb_held = true;
                        if let Some(ItemKind::Block(block)) = held_kind {
                            if let Some(h) = hit {
                                if self.sim.try_place_block(h.place_pos, block) {
                                    self.combat.hero.inventory.consume_from_slot(self.selected_slot, 1);
                                    self.combat.hero.sync_counts_from_inventory();
                                    self.sync_block_edit(h.place_pos, block);
                                    self.cam_kick = 0.45;
                                    self.audio.send(AudioCmd::BlockPlace);
                                }
                            }
                        } else if matches!(held_kind, Some(ItemKind::Potion)) {
                            if self.combat.use_potion(self.sim.player.position, &mut self.particles) {
                                self.audio.send(AudioCmd::UiClick);
                            }
                        } else if matches!(held_kind, Some(ItemKind::ClassWeapon(_))) {
                            // MECÂNICA TÁTICA RMB EXCLUSIVA DE CADA CLASSE!
                            match self.active_hero_class {
                                HeroClass::Warrior => {
                                    // Escudo Aegis + janela de 0.28s de Perfect Parry!
                                    self.combat.hero.is_guarding = true;
                                    self.combat.hero.parry_window = 0.28;
                                    self.audio.send(AudioCmd::Swing);
                                }
                                HeroClass::Rogue => {
                                    // Começa a carregar o Tiro Perfurante do Arco!
                                    self.combat.hero.bow_charge = 0.05;
                                }
                                HeroClass::Mage => {
                                    // Arcane Blink: teleporte curto para frente + congela inimigos para combo SHATTER!
                                    if self.combat.hero.rmb_cd <= 0.01 && self.combat.hero.mana >= 14.0 {
                                        self.combat.hero.mana -= 14.0;
                                        self.combat.hero.rmb_cd = 3.2;
                                        self.combat.hero.rmb_max_cd = 3.2;
                                        let p0 = self.sim.player.position;
                                        self.particles.spawn_magic_impact(p0 + Vec3::new(0.0, 1.2, 0.0), [0.36, 0.88, 1.0], 20);
                                        self.combat.freeze_enemies_in_sphere(p0 + Vec3::new(0.0, 1.0, 0.0), 5.5, 4.0);
                                        let fwd = Vec3::new(self.cam_yaw.sin(), 0.0, self.cam_yaw.cos()).normalize_or_zero();
                                        let mut dest = p0;
                                        for step in 1..=8 {
                                            let cand = p0 + fwd * (step as f32);
                                            let b_feet = self.sim.get_block(glam::IVec3::new(cand.x.floor() as i32, cand.y.floor() as i32, cand.z.floor() as i32));
                                            let b_head = self.sim.get_block(glam::IVec3::new(cand.x.floor() as i32, (cand.y + 1.2).floor() as i32, cand.z.floor() as i32));
                                            if self.sim.registry.is_solid(b_feet) || self.sim.registry.is_solid(b_head) {
                                                break;
                                            }
                                            dest = cand;
                                        }
                                        self.sim.player.position = dest + Vec3::new(0.0, 0.15, 0.0);
                                        self.combat.freeze_enemies_in_sphere(dest + Vec3::new(0.0, 1.0, 0.0), 6.0, 4.0);
                                        self.particles.spawn_magic_impact(dest + Vec3::new(0.0, 1.2, 0.0), [0.76, 0.44, 1.0], 24);
                                        self.combat.spawn_floater(dest + Vec3::new(0.0, 2.3, 0.0), "ARCANE BLINK! (FROST MARK)".to_string(), [0.42, 0.94, 1.0, 1.0], 1.2);
                                        self.audio.send(AudioCmd::MagicCast);
                                    }
                                }
                                HeroClass::Summoner => {
                                    // Command Surge: lança os 3 Lacaios 3D em carga explosiva + cura +14 HP!
                                    if self.combat.hero.rmb_cd <= 0.01 && self.combat.hero.mana >= 16.0 {
                                        self.combat.hero.mana -= 16.0;
                                        self.combat.hero.rmb_cd = 3.8;
                                        self.combat.hero.rmb_max_cd = 3.8;
                                        let p = self.sim.player.position;
                                        let fwd = Vec3::new(self.cam_yaw.sin(), 0.0, self.cam_yaw.cos()).normalize_or_zero();
                                        let focus = p + fwd * 6.5 + Vec3::new(0.0, 1.0, 0.0);
                                        for (mi, mn) in self.combat.minions.iter_mut().enumerate() {
                                            let ang = (mi as f32) * (std::f32::consts::TAU / 3.0);
                                            mn.pos = focus + Vec3::new(ang.cos() * 1.4, 0.4, ang.sin() * 1.4);
                                            mn.strike_flash = 0.35;
                                            mn.attack_cd = 0.1;
                                        }
                                        let _ = self.combat.damage_enemies_in_sphere(
                                            focus,
                                            5.5,
                                            self.combat.hero.weapon_power() * 1.45,
                                            8.0,
                                            &mut self.particles,
                                            p,
                                        );
                                        self.combat.hero.hp = (self.combat.hero.hp + 14.0).min(self.combat.hero.max_hp);
                                        self.particles.spawn_magic_impact(focus, [0.78, 0.38, 1.0], 26);
                                        self.combat.spawn_floater(p + Vec3::new(0.0, 2.3, 0.0), "MINION SURGE! +14 HP".to_string(), [0.80, 0.46, 1.0, 1.0], 1.25);
                                        self.audio.send(AudioCmd::MagicCast);
                                    }
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                // Chat rápido in-game [ENTER]!
                if event.state == ElementState::Pressed
                    && self.menu.screen == AppScreen::Playing
                    && self.chat_open
                {
                    match &event.logical_key {
                        Key::Named(NamedKey::Enter) => {
                            let msg = self.chat_draft.trim().to_string();
                            self.chat_draft.clear();
                            self.chat_open = false;
                            if !msg.is_empty() {
                                let sender = self.active_hero_name();
                                if self.coop.is_host() {
                                    self.coop.push_chat(sender.clone(), msg.clone(), false);
                                    self.coop.host_broadcast(
                                        ServerMessage::BroadcastChat { sender, text: msg },
                                        None,
                                    );
                                } else if self.coop.is_client() {
                                    self.coop.client_send(ClientMessage::Chat(msg));
                                } else {
                                    self.coop.push_chat(sender, msg, false);
                                }
                            }
                            return;
                        }
                        Key::Named(NamedKey::Escape) => {
                            self.chat_draft.clear();
                            self.chat_open = false;
                            return;
                        }
                        Key::Named(NamedKey::Backspace) => {
                            self.chat_draft.pop();
                            return;
                        }
                        Key::Named(NamedKey::Space) => {
                            if self.chat_draft.len() < 48 {
                                self.chat_draft.push(' ');
                            }
                            return;
                        }
                        Key::Character(s) => {
                            for ch in s.chars() {
                                if self.chat_draft.len() < 48 && ch.is_ascii_graphic() {
                                    self.chat_draft.push(ch.to_ascii_uppercase());
                                }
                            }
                            return;
                        }
                        _ => return,
                    }
                }

                // Em telas de criação / Join Co-op com campo focado, prioriza digitação de texto!
                if event.state == ElementState::Pressed && self.menu.focus != TextFieldFocus::None {
                    if matches!(event.logical_key, Key::Named(NamedKey::Enter)) {
                        let act = match self.menu.screen {
                            AppScreen::HeroCreate => UiAction::ConfirmCreateHero,
                            AppScreen::WorldCreate => UiAction::ConfirmCreateWorld,
                            AppScreen::JoinCoop => UiAction::ConfirmJoinCoop,
                            _ => UiAction::None,
                        };
                        self.handle_ui_action(act, event_loop);
                        return;
                    }
                    if matches!(event.logical_key, Key::Named(NamedKey::Escape)) {
                        self.menu.focus = TextFieldFocus::None;
                        return;
                    }
                    if self.handle_text_input(&event.logical_key) {
                        return;
                    }
                }

                let PhysicalKey::Code(code) = event.physical_key else {
                    return;
                };
                if event.state == ElementState::Pressed && !event.repeat {
                    if self.menu.screen == AppScreen::Intro {
                        self.handle_ui_action(UiAction::EnterMainMenu, event_loop);
                        return;
                    }
                    if self.menu.screen != AppScreen::Playing {
                        if code == KeyCode::Escape && self.menu.confirm_modal != ConfirmModal::None {
                            self.menu.confirm_modal = ConfirmModal::None;
                            return;
                        }
                        if code == KeyCode::Escape
                            || (self.menu.screen == AppScreen::Inventory && matches!(code, KeyCode::KeyI | KeyCode::Tab))
                            || (self.menu.screen == AppScreen::SkillTree && code == KeyCode::KeyK)
                            || (self.menu.screen == AppScreen::WorldMap && code == KeyCode::KeyM)
                        {
                            let act = match self.menu.screen {
                                AppScreen::Paused | AppScreen::Inventory | AppScreen::SkillTree | AppScreen::WorldMap => UiAction::ResumeGame,
                                AppScreen::Settings(ret) => UiAction::CloseSettings(ret),
                                AppScreen::HeroCreate => UiAction::OpenHeroSelect,
                                AppScreen::WorldCreate => UiAction::OpenWorldSelect,
                                AppScreen::WorldSelect => UiAction::OpenHeroSelect,
                                AppScreen::HeroSelect | AppScreen::JoinCoop | AppScreen::Codex | AppScreen::Credits => UiAction::BackToMainMenu,
                                AppScreen::MainMenu | AppScreen::Intro | AppScreen::LoadingWorld | AppScreen::Playing => UiAction::None,
                            };
                            self.handle_ui_action(act, event_loop);
                        } else if self.menu.screen == AppScreen::Inventory && code == KeyCode::KeyK {
                            self.menu.screen = AppScreen::SkillTree;
                        } else if self.menu.screen == AppScreen::SkillTree && matches!(code, KeyCode::KeyI | KeyCode::Tab) {
                            self.menu.preview_yaw_offset = 0.0;
                            self.menu.preview_idle_timer = 0.0;
                            self.menu.screen = AppScreen::Inventory;
                        }
                        return;
                    }

                    if code == KeyCode::Enter {
                        self.chat_open = true;
                        self.chat_draft.clear();
                        self.keys.clear();
                        return;
                    }

                    self.keys.insert(code);
                    match code {
                        KeyCode::Space => self.jump_just_pressed = true,
                        KeyCode::ShiftLeft | KeyCode::ShiftRight => self.dash_just_pressed = true,
                        KeyCode::Escape => {
                            self.save_active_session();
                            self.set_cursor_lock(false);
                            self.keys.clear();
                            self.menu.screen = AppScreen::Paused;
                        }
                        KeyCode::KeyI | KeyCode::Tab => {
                            self.set_cursor_lock(false);
                            self.keys.clear();
                            self.menu.preview_yaw_offset = 0.0;
                            self.menu.preview_idle_timer = 0.0;
                            self.menu.preview_dragging = false;
                            self.menu.screen = AppScreen::Inventory;
                        }
                        KeyCode::KeyK => {
                            self.set_cursor_lock(false);
                            self.keys.clear();
                            self.menu.screen = AppScreen::SkillTree;
                        }
                        KeyCode::KeyH => {
                            // Teleporte Hearthstone de retorno à sua Base!
                            if self.combat.recall_cd <= 0.0 {
                                let dest = self.combat.hero.respawn_pos + Vec3::new(0.0, 0.4, 0.0);
                                self.sim.player.position = dest;
                                self.sim.player.velocity = Vec3::ZERO;
                                self.combat.recall_cd = 10.0;
                                self.particles.spawn_magic_impact(dest + Vec3::new(0.0, 1.2, 0.0), [1.0, 0.84, 0.34], 32);
                                self.combat.spawn_floater(
                                    dest + Vec3::new(0.0, 2.4, 0.0),
                                    "RETURNED TO BASE SANCTUARY!".to_string(),
                                    [1.0, 0.86, 0.36, 1.0],
                                    1.32,
                                );
                                self.audio.send(AudioCmd::MagicCast);
                            } else {
                                self.combat.spawn_floater(
                                    self.sim.player.position + Vec3::new(0.0, 2.2, 0.0),
                                    format!("HEARTH RECALL READY IN {:.0}S", self.combat.recall_cd),
                                    [0.92, 0.72, 0.38, 1.0],
                                    1.05,
                                );
                            }
                        }
                        KeyCode::KeyG => self.set_cursor_lock(!self.cursor_locked),
                        KeyCode::KeyM => {
                            self.set_cursor_lock(false);
                            self.keys.clear();
                            self.world_map.center_on(self.sim.player.position);
                            self.menu.screen = AppScreen::WorldMap;
                        }
                        KeyCode::F4 => {
                            self.audio.toggle_mute();
                            self.settings.audio_muted = self.audio.muted;
                            self.settings.save(SAVES_DIR);
                        }
                        KeyCode::F1 => self.hud_visible = !self.hud_visible,
                        KeyCode::F2 => {
                            self.handle_ui_action(UiAction::CyclePreset, event_loop);
                        }
                        KeyCode::F3 => {
                            if !self.cinema_mode {
                                let t = self.start_time.elapsed().as_secs_f32();
                                let (cp, _, fwd) = self.compute_camera(t);
                                self.drone_pos = cp;
                                self.drone_vel = Vec3::ZERO;
                                let yaw = fwd.x.atan2(fwd.z);
                                let pitch = (-fwd.y).asin().clamp(-1.35, 1.35);
                                self.drone_yaw = yaw;
                                self.drone_pitch = pitch;
                                self.drone_target_yaw = yaw;
                                self.drone_target_pitch = pitch;
                                self.cinema_mode = true;
                            } else {
                                self.cinema_mode = false;
                            }
                        }
                        KeyCode::KeyV => {
                            self.weather_mode = (self.weather_mode + 1) % 3;
                        }
                        KeyCode::KeyN => {
                            if !self.coop.is_client() {
                                self.spawn_world_event();
                            }
                        }
                        KeyCode::KeyR => {
                            if self.combat.use_potion(self.sim.player.position, &mut self.particles) {
                                self.audio.send(AudioCmd::UiClick);
                            }
                        }
                        KeyCode::KeyF => {
                            // 0) NPCs Residentes da Base (Guide Aldric, Blacksmith Borin, Alchemist Lyra!)
                            if self.combat.interact_base_npc(self.sim.player.position, &mut self.particles).is_some() {
                                self.audio.send(AudioCmd::MagicCast);
                                self.save_active_session();
                                return;
                            }
                            // 1) Coleta de Equipamento ARPG no chão estilo Diablo ([F] + som épico + Toast comparativo!)
                            if let Some(rar) = self.combat.pickup_nearest_gear_drop(self.sim.player.position, &mut self.particles) {
                                if matches!(rar, world_sim::profile::GearRarity::Rare | world_sim::profile::GearRarity::Epic | world_sim::profile::GearRarity::Legendary) {
                                    self.audio.send(AudioCmd::LegendaryLoot);
                                } else {
                                    self.audio.send(AudioCmd::UiClick);
                                }
                                self.save_active_session();
                                return;
                            }
                            // 2) Baú de Acampamento recém-destravado ao derrotar o bando!
                            if self.combat.try_open_camp_chest(self.sim.player.position, &mut self.particles) {
                                self.audio.send(AudioCmd::LegendaryLoot);
                                self.save_active_session();
                                return;
                            }
                            // Mercador Viajante (Evento Dinâmico Wandering Caravan)!
                            let caravan_hit = self.events.active.as_ref().and_then(|ev| {
                                if ev.kind == WorldEventKind::WanderingCaravan
                                    && ev.trades_left > 0
                                    && ev.pos.distance(self.sim.player.position) < 5.5
                                {
                                    Some(ev.pos)
                                } else {
                                    None
                                }
                            });
                            if let Some(mpos) = caravan_hit {
                                if let Some(ev) = &mut self.events.active {
                                    ev.trades_left = ev.trades_left.saturating_sub(1);
                                }
                                if self.combat.hero.gold >= 35 {
                                    self.combat.hero.gold -= 35;
                                    self.combat.hero.add_inv_item(ItemKind::Material(MAT_AETHER), 2);
                                    self.combat.hero.add_inv_item(ItemKind::Material(MAT_RUNIC_GOLD), 1);
                                    self.combat.spawn_floater(
                                        mpos + Vec3::new(0.0, 2.4, 0.0),
                                        "TRADED! +2 AETHER +1 RUNIC GOLD (-35G)".to_string(),
                                        [0.34, 0.96, 0.76, 1.0],
                                        1.25,
                                    );
                                } else {
                                    self.combat.hero.hp = self.combat.hero.max_hp;
                                    self.combat.hero.add_inv_item(ItemKind::Potion, 1);
                                    self.combat.spawn_floater(
                                        mpos + Vec3::new(0.0, 2.4, 0.0),
                                        "CARAVAN GIFT! +1 POTION & FULL HP".to_string(),
                                        [0.34, 0.96, 0.76, 1.0],
                                        1.25,
                                    );
                                }
                                self.particles.spawn_magic_impact(mpos + Vec3::new(0.0, 1.4, 0.0), [0.34, 0.94, 0.72], 22);
                                self.audio.send(AudioCmd::UiClick);
                                self.save_active_session();
                            } else {
                            let lms = nearby_animated_landmarks(self.sim.player.position, 10.0, &self.sim.config);
                            if let Some(ch) = lms.iter().find(|l| {
                                l.kind == AnimatedLandmarkKind::TreasureChest
                                    && !self.opened_chests.contains(&chest_key(l.pos))
                                    && l.pos.distance(self.sim.player.position) < 4.2
                            }) {
                                let ck = chest_key(ch.pos);
                                self.opened_chests.insert(ck);
                                if self.coop.is_client() {
                                    self.coop.client_send(ClientMessage::OpenChest {
                                        key: ck,
                                        pos: [ch.pos.x, ch.pos.y, ch.pos.z],
                                    });
                                } else {
                                    self.combat.open_treasure_chest(ch.pos, &mut self.particles);
                                    self.combat.advance_quest_progress(1, 1, self.sim.player.position, &mut self.particles);
                                    if self.coop.is_host() {
                                        self.coop.update_host_snapshot_state(
                                            self.day_time,
                                            self.weather_mode,
                                            self.combat.hero.weapon_tier,
                                            None,
                                            Some(ck),
                                        );
                                        self.coop.host_broadcast(
                                            ServerMessage::BroadcastChestOpened {
                                                key: ck,
                                                pos: [ch.pos.x, ch.pos.y, ch.pos.z],
                                            },
                                            None,
                                        );
                                        self.coop.host_broadcast(
                                            ServerMessage::ShareReward {
                                                xp: 35,
                                                gold: 25,
                                                essence: 2,
                                                potion: true,
                                                pos: [ch.pos.x, ch.pos.y, ch.pos.z],
                                                reason: "TREASURE CHEST!".to_string(),
                                            },
                                            None,
                                        );
                                    }
                                }
                                self.audio.send(AudioCmd::UiClick);
                                self.save_active_session();
                            } else if let Some(npc) = lms.iter().find(|l| {
                                l.kind == AnimatedLandmarkKind::VillageNpc && l.pos.distance(self.sim.player.position) < 5.0
                            }) {
                                if npc.seed_phase >= 1.5 {
                                    // Guild Scout: oferece/cicla Missões de Caça & Tesouro!
                                    self.combat.accept_next_quest(npc.pos, &mut self.particles);
                                    self.audio.send(AudioCmd::MagicCast);
                                } else if npc.seed_phase < 0.5 {
                                    // Ferreiro abre a Forja!
                                    self.set_cursor_lock(false);
                                    self.keys.clear();
                                    self.menu.screen = AppScreen::Inventory;
                                } else if self.combat.hero.gold >= 10 {
                                    self.combat.hero.gold -= 10;
                                    self.combat.hero.add_inv_item(ItemKind::Potion, 1);
                                    self.combat.spawn_floater(npc.pos + Vec3::new(0.0, 2.3, 0.0), "BOUGHT POTION! -10G".to_string(), [0.34, 0.96, 0.56, 1.0], 1.1);
                                } else {
                                    self.combat.hero.hp = self.combat.hero.max_hp;
                                    self.combat.spawn_floater(npc.pos + Vec3::new(0.0, 2.3, 0.0), "ALCHEMIST BLESSING! FULL HP".to_string(), [0.34, 0.96, 0.56, 1.0], 1.1);
                                }
                                self.audio.send(AudioCmd::UiClick);
                            } else if !self.combat.pet.active && self.fauna.find_nearby_fox(self.sim.player.position, 4.5).is_some() {
                                if let Some(fpos) = self.fauna.find_nearby_fox(self.sim.player.position, 4.5) {
                                    self.combat.tame_fox_pet(fpos, &mut self.particles);
                                    self.audio.send(AudioCmd::UiClick);
                                    self.save_active_session();
                                }
                            } else if !self.combat.boss.active
                                && self.combat.hero.boss_relics > 0
                                && Vec3::new(12.5, self.sim.player.position.y, 12.5).distance(self.sim.player.position) < 5.5
                            {
                                let altar = Vec3::new(12.5, self.sim.player.position.y, 12.5);
                                if self.coop.is_client() {
                                    self.combat.hero.boss_relics -= 1;
                                    self.coop.client_send(ClientMessage::SummonBoss {
                                        kind: BossKind::ObsidianGuardian.to_u8(),
                                        altar: [altar.x, altar.y, altar.z],
                                    });
                                    self.cam_kick = 1.4;
                                    self.audio.send(AudioCmd::MagicCast);
                                } else if self.combat.summon_boss(BossKind::ObsidianGuardian, altar, &mut self.particles) {
                                    self.cam_kick = 1.4;
                                    self.audio.send(AudioCmd::MagicCast);
                                }
                            } else if let Some(ob) = lms.iter().find(|l| l.kind == AnimatedLandmarkKind::WindObelisk && l.pos.distance(self.sim.player.position) < 6.0) {
                                // Obelisco de Vento (SEM Fast Travel!): revela enorme área no Mapa [M], salva Respawn e lança pro céu!
                                self.world_map.reveal_around(ob.pos, 22);
                                self.combat.hero.respawn_pos = ob.pos + Vec3::new(0.0, 1.0, 2.5);
                                self.combat.hero.hp = self.combat.hero.max_hp;
                                self.sim.player.stamina = 1.0;
                                self.sim.player.stamina_exhausted = false;
                                self.sim.player.velocity.y = 24.0;
                                self.sim.player.on_ground = false;
                                self.sim.player.mode = MovementMode::Gliding;
                                self.particles.spawn_magic_impact(ob.pos + Vec3::new(0.0, 1.5, 0.0), [0.36, 0.94, 1.0], 32);
                                self.combat.spawn_floater(
                                    self.sim.player.position + Vec3::new(0.0, 2.5, 0.0),
                                    "WIND OBELISK! MAP REVEALED + SKY LAUNCH!".to_string(),
                                    [0.42, 0.96, 1.0, 1.0],
                                    1.35,
                                );
                                self.audio.send(AudioCmd::MagicCast);
                                self.save_active_session();
                            } else if let Some(cf) = lms.iter().find(|l| l.kind == AnimatedLandmarkKind::Campfire && l.pos.distance(self.sim.player.position) < 4.8) {
                                self.combat.rest_at_campfire(cf.pos, &mut self.particles);
                                if self.combat.is_night || self.day_time > 0.56 || self.day_time < 0.08 {
                                    self.day_time = 0.16;
                                    self.target_day_time = 0.16;
                                    self.combat.spawn_floater(
                                        self.sim.player.position + Vec3::new(0.0, 2.6, 0.0),
                                        "SLEPT UNTIL DAWN! +RESTED".to_string(),
                                        [1.0, 0.88, 0.42, 1.0],
                                        1.35,
                                    );
                                    self.audio.send(AudioCmd::LevelUp);
                                } else {
                                    self.audio.send(AudioCmd::UiClick);
                                }
                                self.save_active_session();
                            } else if self.combat.hero.respawn_pos.distance(self.sim.player.position) < 6.5 {
                                let hearth = self.combat.hero.respawn_pos;
                                self.combat.rest_at_campfire(hearth, &mut self.particles);
                                if self.combat.is_night || self.day_time > 0.56 || self.day_time < 0.08 {
                                    self.day_time = 0.16;
                                    self.target_day_time = 0.16;
                                    self.combat.spawn_floater(
                                        self.sim.player.position + Vec3::new(0.0, 2.6, 0.0),
                                        "SLEPT AT BASE UNTIL DAWN! +RESTED".to_string(),
                                        [1.0, 0.88, 0.42, 1.0],
                                        1.35,
                                    );
                                    self.audio.send(AudioCmd::LevelUp);
                                } else {
                                    self.audio.send(AudioCmd::UiClick);
                                }
                                self.save_active_session();
                            } else if !self.combat.boss.active && self.combat.hero.boss_relics > 0 {
                                // Invoca os 5 World Bosses de Bioma (total 6 com o Obsidian Guardian no Monolith!)
                                let bkind = match self.sim.current_biome() {
                                    Biome::MushroomGrove => Some(BossKind::SporeSovereign),
                                    Biome::AlpinePeaks | Biome::FrozenGlacier => Some(BossKind::FrostTitan),
                                    Biome::SunlitDesert | Biome::CrystalBadlands => Some(BossKind::SandPharaoh),
                                    Biome::VolcanicCaldera => Some(BossKind::MagmaWyrm),
                                    Biome::HauntedBog | Biome::TropicalJungle => Some(BossKind::BogLich),
                                    _ => None,
                                };
                                if let Some(kind) = bkind {
                                    let altar = self.sim.player.position;
                                    if self.coop.is_client() {
                                        self.combat.hero.boss_relics -= 1;
                                        self.coop.client_send(ClientMessage::SummonBoss {
                                            kind: kind.to_u8(),
                                            altar: [altar.x, altar.y, altar.z],
                                        });
                                        self.cam_kick = 1.4;
                                        self.audio.send(AudioCmd::MagicCast);
                                    } else if self.combat.summon_boss(kind, altar, &mut self.particles) {
                                        self.cam_kick = 1.4;
                                        self.audio.send(AudioCmd::MagicCast);
                                    }
                                }
                            }
                            }
                        }
                        KeyCode::KeyQ => {
                            // Skill Ativa Q da classe + Subclasse! (22 Mana)
                            if self.combat.hero.skill_q_cd <= 0.01 && self.combat.hero.mana >= 22.0 {
                                self.combat.hero.mana -= 22.0;
                                self.combat.hero.skill_q_cd = self.combat.hero.skill_q_max;
                                self.sim.player.trigger_swing();
                                let ppos = self.sim.player.position;
                                let origin = ppos + Vec3::new(0.0, 1.35, 0.0);
                                let fwd = Vec3::new(self.cam_yaw.sin(), 0.0, self.cam_yaw.cos()).normalize_or_zero();
                                let right = Vec3::new(-self.cam_yaw.cos(), 0.0, self.cam_yaw.sin());
                                let sub = self.combat.hero.subclass;
                                match self.active_hero_class {
                                    HeroClass::Warrior => {
                                        let rad = if sub == HeroSubclass::Berserker { 6.0 } else { 4.4 };
                                        let mult = if sub == HeroSubclass::Berserker { 2.25 } else { 1.85 };
                                        self.combat.spawn_slash_arc(
                                            ppos + Vec3::new(0.0, 1.15, 0.0),
                                            self.cam_yaw,
                                            rad * 0.85,
                                            if sub == HeroSubclass::Berserker { [1.0, 0.30, 0.24] } else { [1.0, 0.72, 0.26] },
                                            0.0,
                                            true,
                                        );
                                        let (h, k, _) = self.combat.damage_enemies_in_sphere(
                                            origin,
                                            rad,
                                            self.combat.hero.weapon_power() * mult,
                                            11.0,
                                            &mut self.particles,
                                            ppos,
                                        );
                                        if sub == HeroSubclass::Berserker && h > 0 {
                                            let leech = (14.0 * h as f32).min(38.0);
                                            self.combat.hero.hp = (self.combat.hero.hp + leech).min(self.combat.hero.max_hp);
                                            self.combat.spawn_floater(origin + Vec3::new(0.0, 1.2, 0.0), format!("+{:.0} LEECH", leech), [1.0, 0.36, 0.36, 1.0], 1.15);
                                        }
                                        for a in 0..4 {
                                            let ang = self.cam_yaw + (a as f32) * std::f32::consts::FRAC_PI_2;
                                            let d = Vec3::new(ang.sin(), 0.0, ang.cos());
                                            self.projectiles.spawn_ember_slash(origin, d);
                                            self.broadcast_projectile(3, origin, d);
                                        }
                                        self.particles.spawn_magic_impact(origin, [1.0, 0.58, 0.22], 22);
                                        self.audio.send(AudioCmd::Swing);
                                        if h > 0 { self.hit_stop_timer = if k { 0.05 } else { 0.035 }; }
                                    }
                                    HeroClass::Rogue => {
                                        if sub == HeroSubclass::Windstrider {
                                            // Windstrider: Leque amplo de 5 flechas!
                                            for off in [-0.30f32, -0.15, 0.0, 0.15, 0.30] {
                                                let d = (fwd + right * off + Vec3::new(0.0, 0.04, 0.0)).normalize();
                                                self.projectiles.spawn_arrow(origin, d);
                                                self.broadcast_projectile(1, origin, d);
                                            }
                                        } else if sub == HeroSubclass::RangerSniper {
                                            // Ranger Sniper: Disparo perfurante de altíssimo dano!
                                            self.projectiles.spawn_arrow(origin, fwd);
                                            self.broadcast_projectile(1, origin, fwd);
                                            let _ = self.combat.damage_enemies_in_sphere(
                                                origin + fwd * 8.0,
                                                3.6,
                                                self.combat.hero.weapon_power() * 2.6,
                                                12.0,
                                                &mut self.particles,
                                                ppos,
                                            );
                                            self.particles.spawn_magic_impact(origin + fwd * 2.0, [0.32, 1.0, 0.78], 16);
                                        } else {
                                            for off in [-0.18f32, 0.0, 0.18] {
                                                let d = (fwd + right * off + Vec3::new(0.0, 0.04, 0.0)).normalize();
                                                self.projectiles.spawn_arrow(origin, d);
                                                self.broadcast_projectile(1, origin, d);
                                            }
                                        }
                                        self.audio.send(AudioCmd::BowRelease);
                                    }
                                    HeroClass::Mage => {
                                        if sub == HeroSubclass::Cryomancer {
                                            // Cryomancer: Frost Nova congela e desacelera todos os inimigos ao redor!
                                            self.combat.freeze_enemies_in_sphere(origin, 7.8, 4.5);
                                            let _ = self.combat.damage_enemies_in_sphere(
                                                origin,
                                                7.2,
                                                self.combat.hero.weapon_power() * 1.75,
                                                6.0,
                                                &mut self.particles,
                                                ppos,
                                            );
                                            self.combat.spawn_floater(origin + Vec3::new(0.0, 1.3, 0.0), "FROST NOVA!".to_string(), [0.46, 0.92, 1.0, 1.0], 1.3);
                                            self.particles.spawn_magic_impact(origin, [0.48, 0.94, 1.0], 30);
                                        }
                                        let count = if sub == HeroSubclass::Pyromancer { 8 } else { 6 };
                                        for k in 0..count {
                                            let ang = self.cam_yaw + (k as f32) * (std::f32::consts::TAU / count as f32);
                                            let d = Vec3::new(ang.sin(), 0.02, ang.cos());
                                            self.projectiles.spawn_arcane_bolt(origin, d);
                                            self.broadcast_projectile(0, origin, d);
                                        }
                                        let pcol = if sub == HeroSubclass::Pyromancer { [1.0, 0.45, 0.16] } else { [0.32, 0.90, 1.0] };
                                        self.particles.spawn_magic_impact(origin, pcol, 22);
                                        self.audio.send(AudioCmd::MagicCast);
                                    }
                                    HeroClass::Summoner => {
                                        let offsets: &[f32] = if sub == HeroSubclass::NecroVoid {
                                            &[-0.32, -0.16, 0.0, 0.16, 0.32]
                                        } else {
                                            &[-0.22, 0.0, 0.22]
                                        };
                                        for &off in offsets {
                                            let d = (fwd + right * off).normalize();
                                            self.projectiles.spawn_void_wisps(origin, d);
                                            self.broadcast_projectile(2, origin, d);
                                        }
                                        self.audio.send(AudioCmd::MagicCast);
                                    }
                                }
                                self.cam_kick = 0.85;
                            }
                        }
                        KeyCode::KeyE => {
                            // Skill Ativa E da classe + Subclasse (com curas em área para Co-op no Paladin & Spirit Healer!)
                            if self.combat.hero.skill_e_cd <= 0.01 && self.combat.hero.mana >= 32.0 {
                                self.combat.hero.mana -= 32.0;
                                self.combat.hero.skill_e_cd = self.combat.hero.skill_e_max;
                                self.sim.player.trigger_swing();
                                let ppos = self.sim.player.position;
                                let origin = ppos + Vec3::new(0.0, 1.35, 0.0);
                                let fwd = Vec3::new(self.cam_yaw.sin(), 0.0, self.cam_yaw.cos()).normalize_or_zero();
                                let sub = self.combat.hero.subclass;
                                match self.active_hero_class {
                                    HeroClass::Warrior => {
                                        // Sky-Grapple Lunge contra Bosses Gigantes/Voadores dentro de 28m, ou Leap Slam normal!
                                        let lunge_vec = if self.combat.boss.active && self.combat.boss.pos.distance(ppos) <= 28.0 {
                                            let btarget = self.combat.boss.pos + Vec3::new(0.0, 2.8, 0.0);
                                            let to_b = (btarget - origin).normalize_or_zero();
                                            self.sim.player.velocity = to_b * 19.5 + Vec3::new(0.0, 5.5, 0.0);
                                            self.projectiles.spawn_ember_slash(origin, to_b);
                                            self.broadcast_projectile(3, origin, to_b);
                                            self.combat.spawn_floater(origin + Vec3::new(0.0, 1.5, 0.0), "SKY GRAPPLE!".to_string(), [1.0, 0.82, 0.28, 1.0], 1.22);
                                            to_b * 3.5
                                        } else {
                                            self.sim.player.velocity += fwd * 11.0 + Vec3::new(0.0, 7.5, 0.0);
                                            fwd * 2.5
                                        };
                                        self.combat.spawn_slash_arc(
                                            origin + lunge_vec * 0.85,
                                            self.cam_yaw,
                                            4.8,
                                            [1.0, 0.82, 0.28],
                                            0.0,
                                            true,
                                        );
                                        let _ = self.combat.damage_enemies_in_sphere(
                                            origin + lunge_vec,
                                            5.8,
                                            self.combat.hero.weapon_power() * 2.25,
                                            13.0,
                                            &mut self.particles,
                                            ppos,
                                        );
                                        if sub == HeroSubclass::Paladin {
                                            // Paladin: Aegis Heal cura você + parceiro Co-op!
                                            let heal = 35.0;
                                            self.combat.hero.hp = (self.combat.hero.hp + heal).min(self.combat.hero.max_hp);
                                            self.combat.spawn_floater(origin + Vec3::new(0.0, 1.3, 0.0), "PALADIN AEGIS +35 HP!".to_string(), [1.0, 0.90, 0.42, 1.0], 1.25);
                                            self.particles.spawn_magic_impact(origin, [1.0, 0.88, 0.40], 26);
                                            if self.coop.is_host() {
                                                self.coop.host_broadcast(ServerMessage::BroadcastHeal { sender: self.active_hero_name(), origin: [ppos.x, ppos.y, ppos.z], amount: heal }, None);
                                            } else if self.coop.is_client() {
                                                self.coop.client_send(ClientMessage::CoopHealPulse { origin: [ppos.x, ppos.y, ppos.z], amount: heal });
                                            }
                                        } else {
                                            self.particles.spawn_magic_impact(origin + fwd * 2.0, [1.0, 0.65, 0.24], 26);
                                        }
                                        self.audio.send(AudioCmd::Dash);
                                    }
                                    HeroClass::Rogue => {
                                        let lift = if sub == HeroSubclass::Windstrider { 11.5 } else { 6.2 };
                                        self.sim.player.velocity += -fwd * 12.0 + Vec3::new(0.0, lift, 0.0);
                                        for up in [-0.04f32, 0.02, 0.08] {
                                            let d = (fwd + Vec3::new(0.0, up, 0.0)).normalize();
                                            self.projectiles.spawn_arrow(origin, d);
                                            self.broadcast_projectile(1, origin, d);
                                        }
                                        self.audio.send(AudioCmd::BowRelease);
                                    }
                                    HeroClass::Mage => {
                                        let blast = origin + fwd * 9.0;
                                        let rad = if sub == HeroSubclass::Pyromancer { 7.0 } else { 5.5 };
                                        let mult = if sub == HeroSubclass::Pyromancer { 2.75 } else { 2.35 };
                                        let _ = self.combat.damage_enemies_in_sphere(
                                            blast,
                                            rad,
                                            self.combat.hero.weapon_power() * mult,
                                            9.5,
                                            &mut self.particles,
                                            ppos,
                                        );
                                        if sub == HeroSubclass::Cryomancer {
                                            self.combat.freeze_enemies_in_sphere(blast, 6.5, 4.5);
                                        }
                                        let pcol = if sub == HeroSubclass::Pyromancer { [1.0, 0.42, 0.14] } else { [0.30, 0.90, 1.0] };
                                        self.particles.spawn_magic_impact(blast, pcol, 30);
                                        self.projectiles.spawn_arcane_bolt(origin, fwd);
                                        self.broadcast_projectile(0, origin, fwd);
                                        self.audio.send(AudioCmd::MagicCast);
                                    }
                                    HeroClass::Summoner => {
                                        let rad = if sub == HeroSubclass::NecroVoid { 7.0 } else { 5.6 };
                                        let mult = if sub == HeroSubclass::NecroVoid { 2.45 } else { 1.9 };
                                        let _ = self.combat.damage_enemies_in_sphere(
                                            origin,
                                            rad,
                                            self.combat.hero.weapon_power() * mult,
                                            9.5,
                                            &mut self.particles,
                                            ppos,
                                        );
                                        let heal = if sub == HeroSubclass::SpiritHealer { 48.0 } else { 25.0 };
                                        self.combat.hero.hp = (self.combat.hero.hp + heal).min(self.combat.hero.max_hp);
                                        self.combat.spawn_floater(origin + Vec3::new(0.0, 1.1, 0.0), format!("+{:.0} HP", heal), [0.36, 0.96, 0.56, 1.0], 1.2);
                                        if sub == HeroSubclass::SpiritHealer {
                                            if self.coop.is_host() {
                                                self.coop.host_broadcast(ServerMessage::BroadcastHeal { sender: self.active_hero_name(), origin: [ppos.x, ppos.y, ppos.z], amount: heal }, None);
                                            } else if self.coop.is_client() {
                                                self.coop.client_send(ClientMessage::CoopHealPulse { origin: [ppos.x, ppos.y, ppos.z], amount: heal });
                                            }
                                        }
                                        self.particles.spawn_magic_impact(origin, [0.78, 0.40, 1.0], 26);
                                        self.audio.send(AudioCmd::MagicCast);
                                    }
                                }
                                self.cam_kick = 1.05;
                            }
                        }
                        KeyCode::KeyT => {
                            self.target_day_time = if self.target_day_time < 0.30 {
                                0.44 // Golden Hour aconchegante
                            } else if self.target_day_time < 0.62 {
                                0.78 // Noite estrelada com vaga-lumes
                            } else {
                                0.20 // Manhã clara pastel
                            };
                        }
                        KeyCode::Digit1 => self.selected_slot = 0,
                        KeyCode::Digit2 => self.selected_slot = 1,
                        KeyCode::Digit3 => self.selected_slot = 2,
                        KeyCode::Digit4 => self.selected_slot = 3,
                        KeyCode::Digit5 => self.selected_slot = 4,
                        KeyCode::Digit6 => self.selected_slot = 5,
                        KeyCode::Digit7 => self.selected_slot = 6,
                        KeyCode::Digit8 => self.selected_slot = 7,
                        KeyCode::Digit9 => self.selected_slot = 8,
                        _ => {}
                    }
                } else if event.state == ElementState::Released {
                    self.keys.remove(&code);
                }
            }
            WindowEvent::RedrawRequested => {
                self.update_and_render(event_loop);
                if let Some(w) = &self.window {
                    w.request_redraw();
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }
}

fn surface_kind_for(block_id: BlockId) -> SurfaceKind {
    match block_id {
        BLOCK_GRASS
        | BLOCK_AUTUMN_GRASS
        | BLOCK_MUSHROOM_GRASS
        | BLOCK_LEAVES
        | BLOCK_AUTUMN_LEAVES
        | BLOCK_BLOSSOM_LEAVES
        | BLOCK_ROOF_THATCH => SurfaceKind::Grass,
        BLOCK_WOOD | BLOCK_MUSHROOM_STEM | BLOCK_BAMBOO | BLOCK_TORII_RED => SurfaceKind::Wood,
        BLOCK_SNOW => SurfaceKind::Snow,
        BLOCK_SAND | BLOCK_DIRT => SurfaceKind::Sand,
        BLOCK_WATER => SurfaceKind::Water,
        _ => SurfaceKind::Stone,
    }
}

fn main() {
    let mut smoke_frames: Option<u32> = None;
    let mut smoke_in_menu = false;
    let mut force_preset: Option<GraphicsPreset> = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--smoke-frames" => {
                if let Some(v) = args.next() {
                    smoke_frames = v.parse::<u32>().ok();
                }
            }
            "--smoke-menu" => {
                smoke_in_menu = true;
                if let Some(v) = args.next() {
                    smoke_frames = v.parse::<u32>().ok();
                }
            }
            "--preset" => {
                if let Some(v) = args.next() {
                    match v.to_lowercase().as_str() {
                        "potato" => force_preset = Some(GraphicsPreset::Potato),
                        "low" => force_preset = Some(GraphicsPreset::Low),
                        "high" => force_preset = Some(GraphicsPreset::High),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    let event_loop = EventLoop::new().expect("Failed to create winit event loop");
    let mut app = VoxelCoreApp::new(smoke_frames, smoke_in_menu, force_preset);
    event_loop.run_app(&mut app).expect("Event loop error");
}
