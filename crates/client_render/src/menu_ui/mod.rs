//! UI Warm Fantasy Craft na GPU — Voxel ARPG Core:
//! Modularizado em `menu_ui/{mod,theme,overlays,codex,settings,inventory}.rs`.

mod codex;
mod inventory;
mod overlays;
mod settings;
mod theme;

use overlays::{draw_hero_showcase_overlay, draw_world_atlas_overlay};
use theme::*;

use crate::combat::HeroCombatStats;
use crate::font::{draw_text, draw_text_centered};
use crate::hud::{HudBuilder, HudVertex};
use crate::renderer::GraphicsPreset;
use crate::ui_assets::IconId;
use crate::world_map::{WorldMapState, MAP_GRID};
use glam::Vec3;
use std::collections::HashMap;
use world_sim::profile::{
    parse_seed_str, EquippedGear, HeroAppearance, HeroClass,
    HeroRace, HeroSubclass, ProfileStore, UserSettings, WorldSaveSummary,
    AURA_STYLE_NAMES, BACK_STYLE_NAMES, BODY_SCALE_NAMES, EYE_PALETTE, FACE_ACC_NAMES,
    HAIR_PALETTE, HAIR_STYLE_NAMES, HERO_TITLES, OUTFIT_SWATCHES, SKIN_PALETTE,
};
use world_sim::world_gen::{
    nearby_poi_encounters, sample_seed_atlas_hd, HdAtlasCell, PoiEncounterKind, WorldConfig,
    WorldSize, BIOME_COUNT,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReturnTarget {
    MainMenu,
    Paused,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppScreen {
    Intro,
    MainMenu,
    Codex,
    Credits,
    HeroSelect,
    HeroCreate,
    WorldSelect,
    WorldCreate,
    LoadingWorld,
    JoinCoop,
    Settings(ReturnTarget),
    Inventory,
    SkillTree,
    WorldMap,
    Playing,
    Paused,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfirmModal {
    None,
    QuitGame,
    DeleteHero(usize),
    DeleteWorld(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextFieldFocus {
    None,
    HeroName,
    WorldName,
    WorldSeed,
    CoopAddr,
}

pub struct MenuState {
    pub screen: AppScreen,
    pub last_screen: AppScreen,
    pub screen_enter_time: f32,
    pub confirm_modal: ConfirmModal,
    pub codex_tab: u8,
    pub codex_entry: usize,
    pub settings_tab: u8,
    pub active_slider_id: u8,
    pub selected_hero_idx: usize,
    pub selected_world_idx: usize,
    pub hero_page: usize,
    pub world_page: usize,
    pub draft_hero_name: String,
    pub draft_hero_title_idx: usize,
    pub draft_hero_class: HeroClass,
    pub draft_hero_appearance: HeroAppearance,
    pub editing_hero_idx: Option<usize>,
    pub preview_endgame_gear: bool,
    pub preview_face_zoom: bool,
    pub hero_create_step: u8, // 0=Race, 1=Class & Tree, 2=Appearance, 3=Identity & Oath
    pub draft_world_name: String,
    pub draft_world_seed: String,
    pub draft_world_hardmode: bool,
    pub draft_world_difficulty: u8, // 0=Peaceful, 1=Normal, 2=Hardmode
    pub draft_world_event_freq: u8, // 0=Low, 1=Normal, 2=Chaos
    pub draft_world_size: WorldSize,
    pub world_summaries: HashMap<u64, WorldSaveSummary>,
    pub loading_timer: f32,
    pub loading_progress: f32,
    pub loading_chunks_ready: usize,
    pub loading_chunks_target: usize,
    pub loading_tip_idx: usize,
    pub loading_is_coop_host: bool,
    pub draft_coop_addr: String,
    pub coop_status_msg: String,
    pub inventory_tab: u8, // 0 = Unified Backpack (Gear + Items), 1 = Categorized Crafting
    pub craft_category: u8, // 0 = Base & Stations, 1 = Weapons, 2 = Armor & Wings, 3 = Utility
    pub hero_create_tab: u8, // 0 = Look & Colors, 1 = Gear, Body & Aura
    pub picked_inv_slot: Option<usize>,
    pub preview_yaw_offset: f32,
    pub preview_dragging: bool,
    pub preview_idle_timer: f32,
    pub focus: TextFieldFocus,
    atlas_cache_key: Option<(u64, bool, WorldSize)>,
    pub(super) atlas_cells: Vec<HdAtlasCell>,
    pub(super) atlas_step_blocks: i32,
    pub(super) atlas_pcts: [f32; BIOME_COUNT],
    pub(super) atlas_citadel_count: usize,
    pub(super) atlas_poi_pins: Vec<(f32, f32, bool)>, // (world_x, world_z, is_boss_citadel)
}

impl Default for MenuState {
    fn default() -> Self {
        Self {
            screen: AppScreen::Intro,
            last_screen: AppScreen::Intro,
            screen_enter_time: 0.0,
            confirm_modal: ConfirmModal::None,
            codex_tab: 0,
            codex_entry: 0,
            settings_tab: 0,
            active_slider_id: 0,
            selected_hero_idx: 0,
            selected_world_idx: 0,
            hero_page: 0,
            world_page: 0,
            draft_hero_name: String::new(),
            draft_hero_title_idx: 0,
            draft_hero_class: HeroClass::Warrior,
            draft_hero_appearance: HeroAppearance::default(),
            editing_hero_idx: None,
            preview_endgame_gear: false,
            preview_face_zoom: false,
            hero_create_step: 0,
            draft_world_name: "NEW REALM".to_string(),
            draft_world_seed: "VoxelCore".to_string(),
            draft_world_hardmode: false,
            draft_world_difficulty: 1,
            draft_world_event_freq: 1,
            draft_world_size: WorldSize::Medium,
            world_summaries: HashMap::new(),
            loading_timer: 0.0,
            loading_progress: 0.0,
            loading_chunks_ready: 0,
            loading_chunks_target: 24,
            loading_tip_idx: 0,
            loading_is_coop_host: false,
            draft_coop_addr: "127.0.0.1:7777".to_string(),
            coop_status_msg: String::new(),
            inventory_tab: 0,
            craft_category: 0,
            hero_create_tab: 0,
            picked_inv_slot: None,
            preview_yaw_offset: 0.0,
            preview_dragging: false,
            preview_idle_timer: 0.0,
            focus: TextFieldFocus::None,
            atlas_cache_key: None,
            atlas_cells: Vec::new(),
            atlas_step_blocks: 136,
            atlas_pcts: [0.0; BIOME_COUNT],
            atlas_citadel_count: 0,
            atlas_poi_pins: Vec::new(),
        }
    }
}

pub(super) const ATLAS_HD_GRID: usize = 64;

impl MenuState {
    pub(super) fn ensure_atlas(&mut self, seed: u64, hardmode: bool, size: WorldSize) {
        if self.atlas_cache_key != Some((seed, hardmode, size)) {
            let (cells, pcts, step_blocks) = sample_seed_atlas_hd(seed, hardmode, size, ATLAS_HD_GRID);
            let cfg = WorldConfig {
                seed,
                hardmode,
                size,
                ..Default::default()
            };
            let scan_r = (size.continent_radius() * 0.96).min(3800.0);
            let pois = nearby_poi_encounters(Vec3::ZERO, scan_r, &cfg);
            let mut citadels = 0usize;
            let mut pins: Vec<(f32, f32, bool, f32)> = Vec::new();
            for p in &pois {
                if p.kind == PoiEncounterKind::GrandBossCitadel {
                    citadels += 1;
                    let d2 = p.pos.x * p.pos.x + p.pos.z * p.pos.z;
                    pins.push((p.pos.x, p.pos.z, true, d2));
                } else if p.kind == PoiEncounterKind::WatchtowerCaptain {
                    let d2 = p.pos.x * p.pos.x + p.pos.z * p.pos.z;
                    pins.push((p.pos.x, p.pos.z, false, d2));
                }
            }
            // Seleciona os pinos mais relevantes e bem espaçados para o globo cartográfico (até 8 cidadelas + 4 santuários)
            pins.sort_by(|a, b| a.3.partial_cmp(&b.3).unwrap_or(std::cmp::Ordering::Equal));
            let mut chosen: Vec<(f32, f32, bool)> = Vec::new();
            let min_sep = (size.continent_radius() * 0.24).powi(2);
            let mut boss_n = 0usize;
            let mut sky_n = 0usize;
            for (px, pz, is_boss, _) in pins {
                if is_boss && boss_n >= 8 {
                    continue;
                }
                if !is_boss && sky_n >= 4 {
                    continue;
                }
                if chosen.iter().any(|&(cx, cz, _)| (cx - px).powi(2) + (cz - pz).powi(2) < min_sep) {
                    continue;
                }
                chosen.push((px, pz, is_boss));
                if is_boss {
                    boss_n += 1;
                } else {
                    sky_n += 1;
                }
            }
            self.atlas_cells = cells;
            self.atlas_step_blocks = step_blocks;
            self.atlas_pcts = pcts;
            self.atlas_citadel_count = citadels;
            self.atlas_poi_pins = chosen;
            self.atlas_cache_key = Some((seed, hardmode, size));
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UiAction {
    None,
    EnterMainMenu,
    ContinueLastSession,
    OpenCodex,
    OpenCredits,
    SetMenuAtmosphere(u8), // 0=Dawn, 1=Sunset, 2=Night, 3=Rain
    OpenHeroSelect,
    OpenHeroCreate,
    EditHero(usize),
    ConfirmCreateHero,
    DeleteHero(usize),
    SelectHero(usize),
    RandomizeHeroLook,
    PreviewAttack,
    ToggleEndgamePreview,
    ToggleFaceZoom,
    OpenWorldSelect,
    OpenWorldCreate,
    RandomizeSeed,
    ConfirmCreateWorld,
    DeleteWorld(usize),
    SelectWorld(usize),
    EnterWorld,
    HostCoopWorld,
    OpenJoinCoop,
    ConfirmJoinCoop,
    OpenSettings(ReturnTarget),
    CloseSettings(ReturnTarget),
    CyclePreset,
    SetPreset(GraphicsPreset),
    SetViewDist(i32),
    SetFov(f32),
    ToggleFullscreen,
    ToggleShadows,
    SetBloom(u8),
    ToggleShowFps,
    ToggleAudio,
    SetMasterVol(f32),
    SetMusicVol(f32),
    SetSfxVol(f32),
    ToggleAutoCycle,
    SetSens(f32),
    ToggleGamepad,
    ResetSettingsDefaults,
    SetTimePreset(u8), // 0=Morning, 1=Golden, 2=Night
    ResumeGame,
    ClickInventorySlot(usize),
    RightClickInventorySlot(usize),
    EquipGear(usize),
    SalvageGear(usize),
    CraftPotion,
    CraftTorches,
    BuildBaseHearth,
    BuildBaseForge,
    BuildBaseArcaneTable,
    ForgeWeapon,
    ForgePickaxe,
    ForgeArmor,
    ForgeWings,
    CraftBossRelic,
    UnlockSkillNode(u8),
    RespecSkillTree,
    OpenInventory,
    OpenSkillTree,
    MapZoomOut,
    MapZoomIn,
    MapPan(f32, f32),
    MapCenterPlayer,
    BackToMainMenu,
    QuitGame,
}

pub struct UiInput<'a> {
    pub width: u32,
    pub height: u32,
    pub mouse_x: f32,
    pub mouse_y: f32,
    pub mouse_clicked: bool,
    pub mouse_right_clicked: bool,
    pub mouse_down: bool,
    pub mouse_dx: f32,
    pub mouse_dy: f32,
    pub time_sec: f32,
    pub preset: GraphicsPreset,
    pub settings: &'a UserSettings,
    pub gamepad_connected: bool,
    pub day_time: f32,
    pub active_biome: &'a str,
    pub active_hero_class: HeroClass,
    pub hero_stats: &'a HeroCombatStats,
    pub world_map: &'a WorldMapState,
    pub player_pos: Vec3,
    pub cam_yaw: f32,
    pub boss_pos: Option<Vec3>,
    pub event_pin: Option<(Vec3, &'static str, [f32; 4])>,
    pub poi_boss_pins: &'a [(Vec3, &'static str, bool)],
    pub peers: &'a [(String, Vec3)],
    pub coop_badge: Option<&'a str>,
}

pub fn build_menu_ui(
    state: &mut MenuState,
    profiles: &ProfileStore,
    inp: &UiInput,
) -> (Vec<HudVertex>, Vec<u32>, UiAction) {
    let mut hud = HudBuilder::new(inp.width, inp.height);
    let w = inp.width.max(1) as f32;
    let h = inp.height.max(1) as f32;
    let scale = (h / 720.0).clamp(0.74, 1.25);
    let mut action = UiAction::None;

    // Detecta troca de tela para animar suavemente a entrada dos painéis (0.24s ease-out!)
    if state.screen != state.last_screen {
        state.last_screen = state.screen;
        state.screen_enter_time = inp.time_sec;
    }
    let raw_t = ((inp.time_sec - state.screen_enter_time) / 0.24).clamp(0.0, 1.0);
    let ease = 1.0 - (1.0 - raw_t).powi(3);
    let slide_x = (1.0 - ease) * -28.0 * scale;

    // Quando o mouse é solto, libera qualquer slider em arrasto contínuo
    if !inp.mouse_down {
        state.active_slider_id = 0;
    }

    // Quando há um modal de confirmação aberto, bloqueia cliques nos elementos de trás!
    let modal_open = state.confirm_modal != ConfirmModal::None;
    let bg_inp = UiInput {
        mouse_clicked: inp.mouse_clicked && !modal_open,
        mouse_right_clicked: inp.mouse_right_clicked && !modal_open,
        mouse_down: inp.mouse_down && !modal_open,
        ..*inp
    };
    let inp_bg = &bg_inp;

    match state.screen {
        AppScreen::Intro => {
            // Tela de Título Cinematográfica estilo Zelda / Elden Ring sobre o mundo 3D orbitando ao vivo!
            hud.rect_grad_px(0.0, 0.0, w, h * 0.28, [0.02, 0.025, 0.05, 0.72], [0.02, 0.025, 0.05, 0.0]);
            hud.rect_grad_px(0.0, h * 0.66, w, h * 0.34, [0.02, 0.025, 0.05, 0.0], [0.02, 0.025, 0.05, 0.82]);

            let cx = w * 0.5;
            let logo_w = (540.0 * scale).min(w * 0.68).round();
            let logo_h = (logo_w * (280.0 / 640.0)).round();
            let float_y = (inp.time_sec * 1.45).sin() * 5.0 * scale;
            let ly = (h * 0.25 + float_y).round();

            draw_text_centered(
                &mut hud,
                cx,
                ly - 26.0 * scale,
                (1.45 * scale).round().max(1.1),
                "SCARABELOT BROS PRESENTS",
                [0.96, 0.82, 0.48, 0.90 * ease],
            );
            hud.logo_px((cx - logo_w * 0.5).floor(), ly, logo_w, logo_h, [1.0, 1.0, 1.0, ease]);
            draw_divider(&mut hud, cx - 180.0 * scale, ly + logo_h + 14.0 * scale, 360.0 * scale, scale);
            draw_text_centered(
                &mut hud,
                cx,
                ly + logo_h + 28.0 * scale,
                (1.45 * scale).round().max(1.1),
                "A COZY CUBE-WORLD VOXEL ARPG  -  SOLO & CO-OP",
                [0.88, 0.92, 0.98, 0.88 * ease],
            );

            // Botão/Prompt pulsante "PRESS ANY KEY OR CLICK TO ENTER"
            let pulse = 0.68 + 0.32 * (inp.time_sec * 2.8).sin().abs();
            let pw_p = (360.0 * scale).round();
            let ph_p = (46.0 * scale).round();
            let py_p = (h * 0.76).round();
            hud.glass_panel_px(
                (cx - pw_p * 0.5).floor(),
                py_p,
                pw_p,
                ph_p,
                12.0 * scale,
                [0.06, 0.07, 0.12, 0.74 * pulse],
                [0.98, 0.82, 0.44, 0.85 * pulse],
            );
            draw_text_centered(
                &mut hud,
                cx,
                py_p + 14.0 * scale,
                (1.7 * scale).round().max(1.3),
                "PRESS ANY KEY OR CLICK TO ENTER",
                [1.0, 0.92, 0.68, pulse],
            );
            draw_text_centered(
                &mut hud,
                cx,
                h - 30.0 * scale,
                (1.15 * scale).max(1.0),
                "Voxel ARPG Core v0.6  |  OPEN-SOURCE ENGINE",
                [0.78, 0.82, 0.90, 0.65],
            );
            if inp.mouse_clicked {
                action = UiAction::EnterMainMenu;
            }
        }

        AppScreen::MainMenu => {
            // Main Menu Hub AAA: scrim elegante à esquerda + Logo + CONTINUE 1-clique + CODEX + CREDITS + Clima 3D ao vivo!
            hud.rect_hgrad_px(
                0.0,
                0.0,
                w * 0.54,
                h,
                [0.02, 0.025, 0.05, 0.74],
                [0.02, 0.025, 0.05, 0.0],
            );

            let lx = (44.0 * scale + slide_x).round();
            let logo_w = (390.0 * scale).min(w * 0.42).round();
            let logo_h = (logo_w * (280.0 / 640.0)).round();
            let float_y = (inp.time_sec * 1.4).sin() * 3.0 * scale;
            let ly = (h * 0.08 + float_y).round();
            hud.logo_px(lx, ly, logo_w, logo_h, [1.0, 1.0, 1.0, ease]);

            // Resolve o último Herói & Mundo salvos para o botão CONTINUE em 1 clique!
            let last_hero = profiles
                .heroes
                .iter()
                .find(|h| h.id == inp.settings.last_hero_id)
                .or_else(|| profiles.heroes.first());
            let last_world = profiles
                .worlds
                .iter()
                .find(|ww| ww.id == inp.settings.last_world_id)
                .or_else(|| profiles.worlds.first());

            let bx = lx + 10.0 * scale;
            let bw = (314.0 * scale).round();
            let bh = (44.0 * scale).round();
            let mut by = ly + logo_h + 16.0 * scale;

            if let (Some(lh), Some(lw)) = (last_hero, last_world) {
                if draw_main_menu_btn(&mut hud, inp_bg, bx, by, bw, (50.0 * scale).round(), "CONTINUE ADVENTURE", Some(IconId::Sparkle), scale, true) {
                    action = UiAction::ContinueLastSession;
                }
                // Card elegante ao lado mostrando exatamente qual Herói + Mundo vai abrir!
                let eq = lh.progress.equipped.clone().unwrap_or_else(|| {
                    EquippedGear::starter_for(lh.class, lh.progress.weapon_tier, lh.progress.pickaxe_tier, lh.progress.armor_tier, lh.progress.wings_tier)
                });
                let cx_c = bx + bw + 14.0 * scale;
                let cw_c = (255.0 * scale).min(w - cx_c - 20.0 * scale);
                if cw_c > 180.0 * scale {
                    draw_cozy_panel_bg(&mut hud, cx_c, by, cw_c, (50.0 * scale).round(), scale, GOLD_SOFT, PANEL_GLASS);
                    draw_text(&mut hud, cx_c + 12.0 * scale, by + 8.0 * scale, (1.3 * scale).round().max(1.0), &format!("{}  (LV.{} {})", lh.name, lh.progress.level.max(1), lh.class.name()), GOLD);
                    draw_text(&mut hud, cx_c + 12.0 * scale, by + 27.0 * scale, (1.08 * scale).max(1.0), &format!("{}  |  {}  |  PWR {}", lw.name, lw.size.name(), eq.total_power()), CYAN);
                }
                by += (50.0 * scale).round() + 10.0 * scale;
            }

            if draw_main_menu_btn(&mut hud, inp_bg, bx, by, bw, bh, "PLAY ADVENTURE", Some(IconId::Sword), scale, false) {
                action = UiAction::OpenHeroSelect;
            }
            by += bh + 9.0 * scale;
            if draw_main_menu_btn(&mut hud, inp_bg, bx, by, bw, bh, "JOIN CO-OP", Some(IconId::CoopGlobe), scale, false) {
                action = UiAction::OpenJoinCoop;
            }
            by += bh + 9.0 * scale;
            if draw_main_menu_btn(&mut hud, inp_bg, bx, by, bw, bh, "CODEX & GUIDE", Some(IconId::Relic), scale, false) {
                action = UiAction::OpenCodex;
            }
            by += bh + 9.0 * scale;
            if draw_main_menu_btn(&mut hud, inp_bg, bx, by, bw, bh, "SETTINGS", Some(IconId::Gear), scale, false) {
                action = UiAction::OpenSettings(ReturnTarget::MainMenu);
            }
            by += bh + 9.0 * scale;
            let half_b = (bw - 8.0 * scale) * 0.5;
            if draw_button(&mut hud, inp_bg, bx, by, half_b, (38.0 * scale).round(), "CREDITS", (1.4 * scale).round().max(1.1), false) {
                action = UiAction::OpenCredits;
            }
            if draw_button_styled(&mut hud, inp_bg, bx + half_b + 8.0 * scale, by, half_b, (38.0 * scale).round(), "QUIT", (1.4 * scale).round().max(1.1), false, true) {
                state.confirm_modal = ConfirmModal::QuitGame;
            }

            // Seletor rápido de Clima / Horário do fundo 3D no canto superior direito!
            let atm_w = (288.0 * scale).round();
            let atm_h = (48.0 * scale).round();
            let atm_x = (w - atm_w - 22.0 * scale).floor();
            let atm_y = (20.0 * scale).round();
            draw_cozy_panel_bg(&mut hud, atm_x, atm_y, atm_w, atm_h, scale, GOLD_SOFT, PANEL_GLASS);
            draw_text(&mut hud, atm_x + 12.0 * scale, atm_y + 5.0 * scale, (0.98 * scale).max(1.0), "LIVE 3D BACKDROP", MUTED);
            let pbw = ((atm_w - 24.0 * scale - 15.0 * scale) / 4.0).floor();
            for (ai, albl) in ["DAWN", "SUNSET", "NIGHT", "RAIN"].iter().enumerate() {
                let px_a = atm_x + 12.0 * scale + ai as f32 * (pbw + 5.0 * scale);
                if draw_button(&mut hud, inp_bg, px_a, atm_y + 20.0 * scale, pbw, (22.0 * scale).round(), albl, (1.02 * scale).max(1.0), false) {
                    action = UiAction::SetMenuAtmosphere(ai as u8);
                }
            }

            let foot_px = (1.2 * scale).round().max(1.0);
            draw_text(
                &mut hud,
                bx + 4.0,
                h - 28.0 * scale,
                foot_px,
                "Voxel ARPG Core v0.6  |  WGPU VOXEL ARPG CORE  |  CO-OP :7777",
                [0.82, 0.85, 0.92, 0.72],
            );
        }

        AppScreen::Credits => {
            hud.rect_px(0.0, 0.0, w, h, [0.02, 0.025, 0.05, 0.68]);
            let pw = (640.0 * scale).min(w - 36.0);
            let ph = (510.0 * scale).min(h - 44.0);
            let px0 = ((w - pw) * 0.5 + slide_x).floor();
            let py0 = ((h - ph) * 0.5).floor();
            draw_cozy_panel(&mut hud, px0, py0, pw, ph, scale, GOLD);

            let hdr_h = (64.0 * scale).round();
            hud.rounded_btn_px(px0 + 8.0, py0 + 8.0, pw - 16.0, hdr_h - 6.0, 10.0 * scale, HEADER_BAND, [1.0, 1.0, 1.0, 0.07]);
            draw_text_centered(&mut hud, px0 + pw * 0.5, py0 + 16.0 * scale, (2.4 * scale).round().max(1.8), "CREDITS & CHANGELOG", GOLD);
            draw_text_centered(&mut hud, px0 + pw * 0.5, py0 + 44.0 * scale, (1.25 * scale).round().max(1.0), "Voxel ARPG Core v0.6.0  -  SCARABELOT BROS", CYAN);
            draw_divider(&mut hud, px0 + 24.0 * scale, py0 + hdr_h + 4.0, pw - 48.0 * scale, scale);

            let ix = px0 + 26.0 * scale;
            let iw = pw - 52.0 * scale;
            let mut cy = py0 + hdr_h + 20.0 * scale;

            hud.rounded_btn_px(ix, cy, iw, (92.0 * scale).round(), 10.0 * scale, PANEL_INNER, GOLD_SOFT);
            draw_text(&mut hud, ix + 14.0 * scale, cy + 12.0 * scale, (1.5 * scale).round().max(1.2), "CREATED BY SCARABELOT BROS", GOLD);
            draw_text(&mut hud, ix + 14.0 * scale, cy + 36.0 * scale, (1.25 * scale).round().max(1.0), "OPEN-SOURCE ENGINE  -  GAME DESIGN, ENGINEERING & VOXEL ART", CREAM);
            draw_text(&mut hud, ix + 14.0 * scale, cy + 58.0 * scale, (1.15 * scale).max(1.0), "ENGINE: RUST + WGPU 24 + BINARY GREEDY MESHING + DIRECT TCP CO-OP", MUTED);
            cy += (92.0 * scale).round() + 14.0 * scale;

            hud.rounded_btn_px(ix, cy, iw, (238.0 * scale).round(), 10.0 * scale, PANEL_INNER, CYAN);
            draw_text(&mut hud, ix + 14.0 * scale, cy + 12.0 * scale, (1.45 * scale).round().max(1.2), "WHAT'S NEW IN v0.6 (CYCLES 4-6)", CYAN);
            let notes = [
                "- CUBE WORLD MODERN VOXEL SHADING, TALL 9-16B TREES & CLEAN FOREST CAMERA",
                "- ARPG 6-SLOT PAPERDOLL GEAR, REAL LOOT DROPS, SALVAGE & 3D RUNIC PEDESTAL",
                "- UNIQUE CLASS RMB: PARRY/FURY, CHARGED BOW, ARCANE BLINK & 3D MINIONS",
                "- 12 GUARANTEED BIOMES, 3/8/16KM + INFINITE WORLDS & 5-TIER 3D WINGS",
                "- RESIDENT CITADEL BOSSES, WATCHTOWER CAPTAINS & 5 DYNAMIC WORLD EVENTS",
                "- NEW TITLE INTRO, 1-CLICK CONTINUE, CODEX, 3-TAB SETTINGS & GAMEPAD",
            ];
            let mut ny = cy + 38.0 * scale;
            for line in notes {
                draw_text(&mut hud, ix + 14.0 * scale, ny, (1.12 * scale).max(1.0), line, CREAM);
                ny += 30.0 * scale;
            }

            let by = py0 + ph - (44.0 * scale).round() - 16.0 * scale;
            if draw_button(&mut hud, inp_bg, ix, by, iw, (40.0 * scale).round(), "BACK TO MAIN MENU", (1.7 * scale).round().max(1.4), true) {
                action = UiAction::BackToMainMenu;
            }
        }

        AppScreen::Codex => {
            codex::draw_codex_screen(&mut hud, inp_bg, state, w, h, scale, &mut action);
        }

        AppScreen::HeroSelect => {
            // === HERO SELECT AAA (WoW / Diablo): Stepper fino no topo + Roster c/ "+ Create New Hero" + Palco 3D + Dossiê + Barra Inferior ===
            draw_top_stepper(&mut hud, w, 0, scale);
            let (bar_y, bar_h) = draw_bottom_bar_bg(&mut hud, w, h, scale);

            let pw = (406.0 * scale).round();
            let py0 = (60.0 * scale).round();
            let ph = (bar_y - py0 - 16.0 * scale).max(400.0 * scale);
            let px0 = (22.0 * scale).round();
            draw_cozy_panel(&mut hud, px0, py0, pw, ph, scale, GOLD);

            let ix = px0 + 18.0 * scale;
            let iw = pw - 36.0 * scale;
            let hdr_h = (56.0 * scale).round();
            hud.rounded_btn_px(px0 + 8.0, py0 + 8.0, pw - 16.0, hdr_h - 6.0, 10.0 * scale, HEADER_BAND, [1.0, 0.90, 0.65, 0.10]);
            draw_text(&mut hud, ix, py0 + 13.0 * scale, (2.2 * scale).round().max(1.75), "Select Hero", GOLD);
            draw_text(&mut hud, ix, py0 + 37.0 * scale, (1.06 * scale).max(0.95), "Choose an adventurer or forge a new legend", MUTED);
            draw_divider(&mut hud, ix, py0 + hdr_h + 4.0, iw, scale);

            let per_page = 4usize;
            let total_pages = (profiles.heroes.len().max(1) + per_page - 1) / per_page;
            if state.hero_page >= total_pages {
                state.hero_page = total_pages.saturating_sub(1);
            }
            let start = state.hero_page * per_page;
            let end = (start + per_page).min(profiles.heroes.len());

            let card_h = (74.0 * scale).round();
            let mut cy = py0 + hdr_h + 16.0 * scale;
            let txt_px = (1.50 * scale).round().max(1.25);
            let sub_px = (1.02 * scale).max(0.94);
            let emb = (40.0 * scale).round();

            for i in start..end {
                let hero = &profiles.heroes[i];
                let sel = i == state.selected_hero_idx;
                let action_zone = if sel { 92.0 * scale } else { 42.0 * scale };
                let hover = hit_rect(inp_bg, ix, cy, iw - action_zone, card_h);
                let ac = hero.class.accent_rgb();
                let accent = [ac[0], ac[1], ac[2], 1.0];

                hud.rounded_btn_px(
                    ix,
                    cy,
                    iw,
                    card_h,
                    10.0 * scale,
                    if sel { BTN_PRIMARY } else if hover { BTN_HOVER } else { PANEL_INNER },
                    if sel { GOLD } else if hover { accent } else { [BRONZE[0], BRONZE[1], BRONZE[2], 0.45] },
                );
                hud.rect_px(ix + 3.0, cy + 8.0 * scale, (4.0 * scale).round(), card_h - 16.0 * scale, accent);

                draw_class_emblem(&mut hud, ix + 13.0 * scale, cy + (card_h - emb) * 0.5, emb, hero.class);

                let tx = ix + 22.0 * scale + emb;
                draw_text(&mut hud, tx, cy + 9.0 * scale, txt_px, &truncate_upper(&hero.name, 16), if sel { GOLD } else { CREAM });

                let eq_tmp = hero.progress.equipped.clone().unwrap_or_else(|| {
                    EquippedGear::starter_for(
                        hero.class,
                        hero.progress.weapon_tier,
                        hero.progress.pickaxe_tier,
                        hero.progress.armor_tier,
                        hero.progress.wings_tier,
                    )
                });
                let sub_lbl = if hero.progress.subclass != HeroSubclass::None {
                    format!("{}/{}", hero.class.name(), hero.progress.subclass.name())
                } else {
                    hero.class.name().to_string()
                };
                let sub_txt = format!(
                    "Lv.{} {} {}",
                    hero.progress.level.max(1),
                    hero.appearance.race.name(),
                    sub_lbl,
                );
                draw_text(&mut hud, tx, cy + 31.0 * scale, sub_px, &sub_txt, if sel { CYAN } else { MUTED });

                let stat_txt = format!("PWR {}  |  {}G", eq_tmp.total_power(), hero.progress.gold);
                draw_text(&mut hud, tx, cy + 49.0 * scale, (0.98 * scale).max(0.90), &stat_txt, GOLD_SOFT);

                if hover && inp_bg.mouse_clicked {
                    action = UiAction::SelectHero(i);
                }

                // Ações contextuais discretas no canto direito do card (Edit no herói selecionado + X apagar)
                let dsz = (28.0 * scale).round();
                let dy = cy + (card_h - dsz) * 0.5;
                if profiles.heroes.len() > 1 {
                    let dx = ix + iw - dsz - 8.0 * scale;
                    if draw_button_styled(&mut hud, inp_bg, dx, dy, dsz, dsz, "X", (1.3 * scale).round().max(1.1), false, true) {
                        state.confirm_modal = ConfirmModal::DeleteHero(i);
                    }
                }
                if sel {
                    let ew = (48.0 * scale).round();
                    let ex = ix + iw - ew - (if profiles.heroes.len() > 1 { dsz + 14.0 * scale } else { 8.0 * scale });
                    if draw_button(&mut hud, inp_bg, ex, dy, ew, dsz, "Edit", (1.06 * scale).max(0.95), false) {
                        action = UiAction::EditHero(i);
                    }
                }
                cy += card_h + 8.0 * scale;
            }

            // Card integrado "+ Create New Hero" direto na lista (hierarquia limpa estilo WoW / Diablo!)
            let new_h = (52.0 * scale).round();
            if cy + new_h <= py0 + ph - (if total_pages > 1 { 46.0 * scale } else { 14.0 * scale }) {
                let nhov = hit_rect(inp_bg, ix, cy, iw, new_h);
                hud.rounded_btn_px(
                    ix,
                    cy,
                    iw,
                    new_h,
                    10.0 * scale,
                    if nhov { BTN_HOVER } else { [0.11, 0.088, 0.070, 0.80] },
                    if nhov { GOLD } else { GOLD_SOFT },
                );
                draw_text_centered(&mut hud, ix + iw * 0.5, cy + 16.0 * scale, (1.42 * scale).round().max(1.18), "+ Create New Hero", if nhov { GOLD } else { CREAM });
                if nhov && inp_bg.mouse_clicked {
                    action = UiAction::OpenHeroCreate;
                }
            }

            // Paginação limpa no rodapé da lista se > 4 heróis (+ botão compacto "+ New Hero" se lista cheia)
            let pg_y = py0 + ph - (36.0 * scale).round() - 10.0 * scale;
            if total_pages > 1 {
                let pw_b = (74.0 * scale).round();
                if draw_button(&mut hud, inp_bg, ix, pg_y, pw_b, (28.0 * scale).round(), "< Prev", (1.15 * scale).max(1.0), false) {
                    state.hero_page = state.hero_page.saturating_sub(1);
                }
                draw_text_centered(&mut hud, ix + iw * 0.5, pg_y + 7.0 * scale, (1.15 * scale).max(1.0), &format!("Page {} / {}", state.hero_page + 1, total_pages), MUTED);
                if draw_button(&mut hud, inp_bg, ix + iw - pw_b, pg_y, pw_b, (28.0 * scale).round(), "Next >", (1.15 * scale).max(1.0), false) {
                    state.hero_page = (state.hero_page + 1).min(total_pages - 1);
                }
            }

            // Dossiê RPG à direita + Palco 3D livre no centro
            if let Some(hero) = profiles.heroes.get(state.selected_hero_idx) {
                let eq_preview = hero.progress.equipped.clone().unwrap_or_else(|| {
                    EquippedGear::starter_for(
                        hero.class,
                        hero.progress.weapon_tier,
                        hero.progress.pickaxe_tier,
                        hero.progress.armor_tier,
                        hero.progress.wings_tier,
                    )
                });
                let title_str = if hero.title.trim().is_empty() { HERO_TITLES[0] } else { hero.title.as_str() };
                draw_hero_showcase_overlay(
                    &mut hud,
                    inp_bg,
                    state,
                    px0 + pw,
                    py0,
                    ph,
                    w,
                    h,
                    scale,
                    &hero.name,
                    title_str,
                    hero.progress.level.max(1),
                    hero.appearance.race,
                    hero.class,
                    Some(&eq_preview),
                    false,
                    false,
                    false,
                    &mut action,
                );
            }

            // Barra Inferior AAA: Back à esquerda | + New Hero / Edit Look discretos no centro | Next: Choose World > dourado grande à direita!
            let btn_h = (42.0 * scale).round();
            let by_bar = bar_y + (bar_h - btn_h) * 0.5;
            if draw_button(&mut hud, inp_bg, 22.0 * scale, by_bar, (148.0 * scale).round(), btn_h, "< Back", (1.42 * scale).round().max(1.15), false) {
                action = UiAction::BackToMainMenu;
            }
            if draw_button(&mut hud, inp_bg, 182.0 * scale, by_bar, (168.0 * scale).round(), btn_h, "+ Create New Hero", (1.28 * scale).round().max(1.05), false) {
                action = UiAction::OpenHeroCreate;
            }
            if state.selected_hero_idx < profiles.heroes.len() {
                if draw_button(&mut hud, inp_bg, 362.0 * scale, by_bar, (144.0 * scale).round(), btn_h, "Edit Look", (1.28 * scale).round().max(1.05), false) {
                    action = UiAction::EditHero(state.selected_hero_idx);
                }
            }
            let cta_w = (248.0 * scale).round();
            if draw_button(&mut hud, inp_bg, w - cta_w - 22.0 * scale, by_bar, cta_w, btn_h, "Next: Choose World >", (1.52 * scale).round().max(1.22), true) {
                action = UiAction::OpenWorldSelect;
            }
        }

        AppScreen::HeroCreate => {
            // === HERO FORGE EM 3 ABAS DIRETAS: 1. Race & Class | 2. Appearance | 3. Identity ===
            draw_top_stepper(&mut hud, w, 0, scale);
            let (bar_y, bar_h) = draw_bottom_bar_bg(&mut hud, w, h, scale);

            let pw = (456.0 * scale).round();
            let py0 = (60.0 * scale).round();
            let ph = (bar_y - py0 - 16.0 * scale).max(420.0 * scale);
            let px0 = (22.0 * scale).round();
            draw_cozy_panel(&mut hud, px0, py0, pw, ph, scale, GOLD);

            let is_editing = state.editing_hero_idx.is_some();
            let ix = px0 + 18.0 * scale;
            let iw = pw - 36.0 * scale;
            let hdr_h = (50.0 * scale).round();
            hud.rounded_btn_px(px0 + 8.0, py0 + 8.0, pw - 16.0, hdr_h - 6.0, 10.0 * scale, HEADER_BAND, [1.0, 0.90, 0.65, 0.10]);
            draw_text(
                &mut hud,
                ix,
                py0 + 15.0 * scale,
                (2.05 * scale).round().max(1.65),
                if is_editing { "Edit Hero" } else { "Hero Forge" },
                GOLD,
            );
            let rnd_w = (122.0 * scale).round();
            if draw_button(&mut hud, inp, ix + iw - rnd_w, py0 + 13.0 * scale, rnd_w, (28.0 * scale).round(), "Randomize", (1.18 * scale).max(1.0), false) {
                action = UiAction::RandomizeHeroLook;
            }
            draw_divider(&mut hud, ix, py0 + hdr_h + 4.0, iw, scale);

            // 3 Abas Diretas clicáveis (0=Race & Class, 1=Appearance, 2=Identity)
            if state.hero_create_step > 2 {
                state.hero_create_step = 2;
            }
            let tab_y = py0 + hdr_h + 12.0 * scale;
            let tab_h = (32.0 * scale).round();
            let tgap = (6.0 * scale).round();
            let tw3 = ((iw - tgap * 2.0) / 3.0).floor();
            for (ti, tlbl) in ["1. Race & Class", "2. Appearance", "3. Identity"].iter().enumerate() {
                if draw_button(&mut hud, inp, ix + ti as f32 * (tw3 + tgap), tab_y, tw3, tab_h, tlbl, (1.14 * scale).max(0.98), state.hero_create_step == ti as u8) {
                    state.hero_create_step = ti as u8;
                    state.focus = if ti == 2 { TextFieldFocus::HeroName } else { TextFieldFocus::None };
                }
            }

            let cur_title = HERO_TITLES[state.draft_hero_title_idx % HERO_TITLES.len()];
            let mut ry = tab_y + tab_h + 14.0 * scale;

            match state.hero_create_step {
                0 => {
                    // === ABA 1: RAÇA & CLASSE NA MESMA VISTA (transformação 3D instantânea ao clicar!) ===
                    draw_text(&mut hud, ix, ry, (1.18 * scale).max(1.0), "Ancestral Race", GOLD_SOFT);
                    ry += 18.0 * scale;
                    let cw2 = ((iw - 8.0 * scale) * 0.5).floor();
                    let rcard_h = (66.0 * scale).round();
                    for (idx, &race) in HeroRace::ALL.iter().enumerate() {
                        let rx = ix + (idx % 2) as f32 * (cw2 + 8.0 * scale);
                        let ryy = ry + (idx / 2) as f32 * (rcard_h + 7.0 * scale);
                        let sel = state.draft_hero_appearance.race == race;
                        let hover = hit_rect(inp, rx, ryy, cw2, rcard_h);
                        let acc = race.accent_rgba();
                        hud.rounded_btn_px(
                            rx,
                            ryy,
                            cw2,
                            rcard_h,
                            9.0 * scale,
                            if sel { BTN_PRIMARY } else if hover { BTN_HOVER } else { PANEL_INNER },
                            if sel { GOLD } else if hover { acc } else { [BRONZE[0], BRONZE[1], BRONZE[2], 0.45] },
                        );
                        hud.rect_px(rx + 3.0, ryy + 8.0 * scale, (3.5 * scale).round(), rcard_h - 16.0 * scale, acc);
                        draw_text(&mut hud, rx + 13.0 * scale, ryy + 8.0 * scale, (1.35 * scale).round().max(1.12), race.name(), if sel { GOLD } else { CREAM });
                        let trait_short = match race {
                            HeroRace::Human => "Balanced & +8% XP",
                            HeroRace::WoodElf => "Pointed Ears & +10% Spd",
                            HeroRace::ForgeDwarf => "Braided Beard & +12% HP",
                            HeroRace::Dragonborn => "Snout, Horns & +10% ATK",
                        };
                        draw_text(&mut hud, rx + 13.0 * scale, ryy + 29.0 * scale, (0.94 * scale).max(0.88), trait_short, if sel { acc } else { MUTED });
                        draw_text(&mut hud, rx + 13.0 * scale, ryy + 46.0 * scale, (0.90 * scale).max(0.86), race.origin(), MUTED);
                        if hover && inp.mouse_clicked {
                            state.draft_hero_appearance.race = race;
                        }
                    }
                    ry += (rcard_h + 7.0 * scale) * 2.0 + 12.0 * scale;

                    draw_text(
                        &mut hud,
                        ix,
                        ry,
                        (1.18 * scale).max(1.0),
                        if is_editing { "Combat Class (Locked in Edit Mode)" } else { "Combat Class" },
                        GOLD_SOFT,
                    );
                    ry += 18.0 * scale;
                    let ccard_h = (74.0 * scale).round();
                    let emb = (34.0 * scale).round();
                    for (idx, &cls) in HeroClass::ALL.iter().enumerate() {
                        let cx = ix + (idx % 2) as f32 * (cw2 + 8.0 * scale);
                        let cy = ry + (idx / 2) as f32 * (ccard_h + 7.0 * scale);
                        let sel = state.draft_hero_class == cls;
                        let hover = !is_editing && hit_rect(inp, cx, cy, cw2, ccard_h);
                        let ac = cls.accent_rgb();
                        let accent = [ac[0], ac[1], ac[2], 1.0];
                        hud.rounded_btn_px(
                            cx,
                            cy,
                            cw2,
                            ccard_h,
                            9.0 * scale,
                            if sel { BTN_PRIMARY } else if hover { BTN_HOVER } else { PANEL_INNER },
                            if sel { GOLD } else if hover { accent } else { [BRONZE[0], BRONZE[1], BRONZE[2], 0.45] },
                        );
                        draw_class_emblem(&mut hud, cx + 9.0 * scale, cy + (ccard_h - emb) * 0.5, emb, cls);
                        let role_l1 = match cls {
                            HeroClass::Warrior => "Heavy Plate & Parry",
                            HeroClass::Rogue => "Agile Bow & Dash",
                            HeroClass::Mage => "Arcane Shatter",
                            HeroClass::Summoner => "3D Spirit Army",
                        };
                        let role_l2 = match cls {
                            HeroClass::Warrior => "Frontline Bruiser",
                            HeroClass::Rogue => "Long-Range Crit",
                            HeroClass::Mage => "AoE Burst Control",
                            HeroClass::Summoner => "Minions & Support",
                        };
                        let tx = cx + 16.0 * scale + emb;
                        draw_text(&mut hud, tx, cy + 9.0 * scale, (1.42 * scale).round().max(1.18), cls.name(), if sel { GOLD } else if is_editing { MUTED } else { CREAM });
                        draw_text(&mut hud, tx, cy + 31.0 * scale, (0.94 * scale).max(0.88), role_l1, CYAN);
                        draw_text(&mut hud, tx, cy + 48.0 * scale, (0.90 * scale).max(0.86), role_l2, MUTED);
                        if hover && inp.mouse_clicked {
                            state.draft_hero_class = cls;
                            action = UiAction::PreviewAttack;
                        }
                    }
                    ry += (ccard_h + 7.0 * scale) * 2.0 + 10.0 * scale;

                    let rem = (py0 + ph - ry - 12.0 * scale).max(52.0 * scale);
                    hud.rounded_btn_px(ix, ry, iw, rem, 9.0 * scale, HEADER_BAND, GOLD_SOFT);
                    draw_text(&mut hud, ix + 12.0 * scale, ry + 10.0 * scale, (1.08 * scale).max(0.96), "Live 3D Preview: Switch races & classes to see real armor & horns!", GOLD);
                    if rem > 44.0 * scale {
                        draw_text(&mut hud, ix + 12.0 * scale, ry + 30.0 * scale, (0.96 * scale).max(0.90), "Inspect all 4 abilities [LMB/RMB/Q/E] & click Attack! on the right.", CREAM);
                    }
                }
                1 => {
                    // === ABA 2: APARÊNCIA COM SWATCHES + CHIPS CLICÁVEIS + TOGGLE DE ELMO (ZERO SETINHAS "< >"!) ===
                    let half_t = (iw - 8.0 * scale) * 0.5;
                    let th_b = (28.0 * scale).round();
                    if draw_button(&mut hud, inp, ix, ry, half_t, th_b, "Colors & Style", (1.14 * scale).max(0.98), state.hero_create_tab == 0) {
                        state.hero_create_tab = 0;
                    }
                    if draw_button(&mut hud, inp, ix + half_t + 8.0 * scale, ry, half_t, th_b, "Gear, Body & Aura", (1.14 * scale).max(0.98), state.hero_create_tab == 1) {
                        state.hero_create_tab = 1;
                    }
                    ry += th_b + 14.0 * scale;

                    let is_dragon = state.draft_hero_appearance.race == HeroRace::Dragonborn;
                    if state.hero_create_tab == 0 {
                        let skin_lbl = if is_dragon { "Scale Tone" } else { "Skin Tone" };
                        if let Some(s) = draw_swatch_row(&mut hud, inp, ix, ry, iw, skin_lbl, &SKIN_PALETTE, state.draft_hero_appearance.skin_idx as usize, false, scale) {
                            state.draft_hero_appearance.skin_idx = s as u8;
                        }
                        ry += 50.0 * scale;

                        let style_lbl = if is_dragon { "Horn Spread Style" } else { "Hair Style" };
                        let style_chips: [&str; 5] = if is_dragon {
                            ["Classic", "Wide", "Crown", "Swept", "Royal"]
                        } else {
                            ["Spiky", "Long", "Ponytail", "Short", "Crest"]
                        };
                        if let Some(hs) = draw_chip_group(&mut hud, inp, ix, ry, iw, style_lbl, &style_chips, state.draft_hero_appearance.hair_style as usize % HAIR_STYLE_NAMES.len(), scale) {
                            state.draft_hero_appearance.hair_style = hs as u8;
                        }
                        ry += 54.0 * scale;

                        if let Some(hc) = draw_swatch_row(&mut hud, inp, ix, ry, iw, "Hair & Brow Color", &HAIR_PALETTE, state.draft_hero_appearance.hair_color_idx as usize, false, scale) {
                            state.draft_hero_appearance.hair_color_idx = hc as u8;
                        }
                        ry += 50.0 * scale;

                        if let Some(ec) = draw_swatch_row(&mut hud, inp, ix, ry, iw, "Eye Color", &EYE_PALETTE, state.draft_hero_appearance.eye_color_idx as usize, false, scale) {
                            state.draft_hero_appearance.eye_color_idx = ec as u8;
                        }
                        ry += 50.0 * scale;

                        if let Some(oc) = draw_swatch_row(&mut hud, inp, ix, ry, iw, "Cloak & Tunic Tint", &OUTFIT_SWATCHES, state.draft_hero_appearance.outfit_idx as usize, true, scale) {
                            state.draft_hero_appearance.outfit_idx = oc as u8;
                        }
                    } else {
                        let (toggled, _) = draw_toggle_switch(&mut hud, inp, ix, ry, iw, (38.0 * scale).round(), "Show Class Headgear (Helm / Hat)", !state.draft_hero_appearance.hide_hat, scale);
                        if toggled {
                            state.draft_hero_appearance.hide_hat = !state.draft_hero_appearance.hide_hat;
                        }
                        ry += 50.0 * scale;

                        let face_chips = ["None", "Beard", "Goggles", "Scar", "Mask"];
                        if let Some(fa) = draw_chip_group(&mut hud, inp, ix, ry, iw, "Face Accessory", &face_chips, state.draft_hero_appearance.face_acc as usize % FACE_ACC_NAMES.len(), scale) {
                            state.draft_hero_appearance.face_acc = fa as u8;
                        }
                        ry += 56.0 * scale;

                        let back_chips = ["Pack+Cape", "Royal Cape", "Mini Wings", "Light"];
                        if let Some(bk) = draw_chip_group(&mut hud, inp, ix, ry, iw, "Back Gear", &back_chips, state.draft_hero_appearance.back_style as usize % BACK_STYLE_NAMES.len(), scale) {
                            state.draft_hero_appearance.back_style = bk as u8;
                        }
                        ry += 56.0 * scale;

                        let body_chips = ["Heroic", "Stout", "Tall"];
                        if let Some(bd) = draw_chip_group(&mut hud, inp, ix, ry, iw, "Body Build", &body_chips, state.draft_hero_appearance.body_scale as usize % BODY_SCALE_NAMES.len(), scale) {
                            state.draft_hero_appearance.body_scale = bd as u8;
                        }
                        ry += 56.0 * scale;

                        let aura_chips = ["None", "Ember", "Arcane", "Sakura", "Frost"];
                        if let Some(au) = draw_chip_group(&mut hud, inp, ix, ry, iw, "Cosmetic Aura", &aura_chips, state.draft_hero_appearance.aura_style as usize % AURA_STYLE_NAMES.len(), scale) {
                            state.draft_hero_appearance.aura_style = au as u8;
                        }
                    }
                }
                _ => {
                    // === ABA 3: IDENTIDADE, NOME, TÍTULO & CARTA DO AVENTUREIRO ===
                    let field_h = (38.0 * scale).round();
                    ry += 14.0 * scale;
                    if draw_text_field(
                        &mut hud,
                        inp,
                        ix,
                        ry,
                        iw,
                        field_h,
                        "Hero Name",
                        &state.draft_hero_name,
                        state.focus == TextFieldFocus::HeroName,
                        scale,
                    ) {
                        state.focus = TextFieldFocus::HeroName;
                    }
                    ry += field_h + 20.0 * scale;

                    draw_text(&mut hud, ix, ry, (1.16 * scale).max(1.0), "Adventurer Title", GOLD_SOFT);
                    ry += 18.0 * scale;
                    let sb = (38.0 * scale).round();
                    let title_h = (32.0 * scale).round();
                    if draw_button(&mut hud, inp, ix, ry, sb, title_h, "<", (1.4 * scale).round().max(1.15), false) {
                        let n = HERO_TITLES.len();
                        state.draft_hero_title_idx = (state.draft_hero_title_idx + n - 1) % n;
                    }
                    let t_mid_x = ix + sb + 8.0 * scale;
                    let t_mid_w = iw - sb * 2.0 - 16.0 * scale;
                    hud.rounded_btn_px(t_mid_x, ry, t_mid_w, title_h, 7.0 * scale, PANEL_INNER, CYAN);
                    draw_text_centered(&mut hud, t_mid_x + t_mid_w * 0.5, ry + 9.0 * scale, (1.22 * scale).round().max(1.0), cur_title, CYAN);
                    if draw_button(&mut hud, inp, ix + iw - sb, ry, sb, title_h, ">", (1.4 * scale).round().max(1.15), false) {
                        state.draft_hero_title_idx = (state.draft_hero_title_idx + 1) % HERO_TITLES.len();
                    }
                    ry += title_h + 20.0 * scale;

                    let charter_h = (py0 + ph - ry - 14.0 * scale).max(168.0 * scale);
                    let race = state.draft_hero_appearance.race;
                    let cls = state.draft_hero_class;
                    hud.rounded_btn_px(ix, ry, iw, charter_h, 10.0 * scale, PANEL_INNER, GOLD);
                    draw_text_centered(&mut hud, ix + iw * 0.5, ry + 13.0 * scale, (1.35 * scale).round().max(1.1), "Guild Adventurer Charter", GOLD);
                    draw_divider(&mut hud, ix + 16.0 * scale, ry + 34.0 * scale, iw - 32.0 * scale, scale);
                    let dname = if state.draft_hero_name.trim().is_empty() { "Unnamed Hero" } else { state.draft_hero_name.as_str() };
                    draw_text(&mut hud, ix + 16.0 * scale, ry + 46.0 * scale, (1.22 * scale).max(1.0), &format!("Hero: {}  << {} >>", dname, cur_title), CREAM);
                    draw_text(&mut hud, ix + 16.0 * scale, ry + 72.0 * scale, (1.14 * scale).max(0.96), &format!("Race: {} ({})", race.name(), race.origin()), race.accent_rgba());
                    draw_text(&mut hud, ix + 16.0 * scale, ry + 96.0 * scale, (1.14 * scale).max(0.96), &format!("Class: {}  -  {}", cls.name(), cls.subtitle()), CYAN);
                    draw_text(&mut hud, ix + 16.0 * scale, ry + 122.0 * scale, (1.04 * scale).max(0.94), "Starter Kit: Class Weapon, Pickaxe, 2 Potions & Glider", GOLD_SOFT);
                    if charter_h > 165.0 * scale {
                        draw_text(&mut hud, ix + 16.0 * scale, ry + 146.0 * scale, (1.02 * scale).max(0.92), "Travels freely across all Solo & Co-op worlds!", EMERALD);
                    }
                }
            }

            // Dossiê RPG + Skill Cards à direita + Palco 3D no centro
            let draft_name_clone = state.draft_hero_name.clone();
            let draft_race = state.draft_hero_appearance.race;
            let draft_cls = state.draft_hero_class;
            let prev_end = state.preview_endgame_gear;
            let prev_zoom = state.preview_face_zoom;
            draw_hero_showcase_overlay(
                &mut hud,
                inp,
                state,
                px0 + pw,
                py0,
                ph,
                w,
                h,
                scale,
                &draft_name_clone,
                cur_title,
                1,
                draft_race,
                draft_cls,
                None,
                true,
                prev_end,
                prev_zoom,
                &mut action,
            );

            // Barra Inferior AAA: Back à esquerda | Step Prev/Next + Forge Hero dourado grande à direita!
            let btn_h = (42.0 * scale).round();
            let by_bar = bar_y + (bar_h - btn_h) * 0.5;
            if draw_button(&mut hud, inp, 22.0 * scale, by_bar, (158.0 * scale).round(), btn_h, "< Back to Roster", (1.32 * scale).round().max(1.1), false) {
                action = UiAction::OpenHeroSelect;
            }
            let cta_w = (212.0 * scale).round();
            let forge_lbl = if is_editing { "Save Changes" } else { "Forge Hero!" };
            if draw_button(&mut hud, inp, w - cta_w - 22.0 * scale, by_bar, cta_w, btn_h, forge_lbl, (1.52 * scale).round().max(1.22), true) {
                action = UiAction::ConfirmCreateHero;
            }
            if state.hero_create_step < 2 {
                let nxt_w = (156.0 * scale).round();
                if draw_button(&mut hud, inp, w - cta_w - nxt_w - 34.0 * scale, by_bar, nxt_w, btn_h, "Next Tab >", (1.32 * scale).round().max(1.1), false) {
                    state.hero_create_step += 1;
                    state.focus = if state.hero_create_step == 2 { TextFieldFocus::HeroName } else { TextFieldFocus::None };
                }
            }
        }

        AppScreen::WorldSelect => {
            // === WORLD SELECT AAA: Stepper no topo + Lista de Reinos c/ "+ Forge New World" + Globo 64x64 + Barra Inferior ===
            draw_top_stepper(&mut hud, w, 1, scale);
            let (bar_y, bar_h) = draw_bottom_bar_bg(&mut hud, w, h, scale);

            let pw = (468.0 * scale).round();
            let py0 = (60.0 * scale).round();
            let ph = (bar_y - py0 - 16.0 * scale).max(400.0 * scale);
            let px0 = (24.0 * scale).round();
            draw_cozy_panel(&mut hud, px0, py0, pw, ph, scale, GOLD);

            let ix = px0 + 20.0 * scale;
            let iw = pw - 40.0 * scale;
            let hdr_h = (56.0 * scale).round();
            hud.rounded_btn_px(px0 + 8.0, py0 + 8.0, pw - 16.0, hdr_h - 6.0, 10.0 * scale, HEADER_BAND, [1.0, 0.90, 0.65, 0.10]);
            draw_text(&mut hud, ix, py0 + 12.0 * scale, (2.25 * scale).round().max(1.75), "Select World", GOLD);
            let active_hero_line = profiles
                .heroes
                .get(state.selected_hero_idx)
                .map(|hr| format!("Active Hero: {} ({})", hr.name, hr.class.name()))
                .unwrap_or_else(|| "Pick a realm to explore".to_string());
            draw_text(&mut hud, ix, py0 + 37.0 * scale, (1.12 * scale).max(0.96), &active_hero_line, CYAN);
            draw_divider(&mut hud, ix, py0 + hdr_h + 4.0, iw, scale);

            let per_page = 4usize;
            let total_pages = (profiles.worlds.len().max(1) + per_page - 1) / per_page;
            if state.world_page >= total_pages {
                state.world_page = total_pages.saturating_sub(1);
            }
            let start = state.world_page * per_page;
            let end = (start + per_page).min(profiles.worlds.len());

            let card_h = (74.0 * scale).round();
            let mut cy = py0 + hdr_h + 16.0 * scale;
            let txt_px = (1.58 * scale).round().max(1.3);
            let sub_px = (1.06 * scale).max(0.95);

            for i in start..end {
                let world = &profiles.worlds[i];
                let sel = i == state.selected_world_idx;
                let hover = hit_rect(inp_bg, ix, cy, iw - 44.0 * scale, card_h);
                let eff_diff = if world.hardmode { 2 } else { world.difficulty };
                let accent = match eff_diff {
                    0 => EMERALD,
                    2 => VIOLET,
                    _ => CYAN,
                };

                hud.rounded_btn_px(
                    ix,
                    cy,
                    iw,
                    card_h,
                    10.0 * scale,
                    if sel { BTN_PRIMARY } else if hover { BTN_HOVER } else { PANEL_INNER },
                    if sel { GOLD } else if hover { accent } else { [BRONZE[0], BRONZE[1], BRONZE[2], 0.45] },
                );
                hud.rect_px(ix + 3.0, cy + 8.0 * scale, (4.0 * scale).round(), card_h - 16.0 * scale, accent);

                let gsz = (38.0 * scale).round();
                let gx = ix + 14.0 * scale;
                let gy = cy + (card_h - gsz) * 0.5;
                hud.rounded_btn_px(gx, gy, gsz, gsz, 9.0, [0.08, 0.065, 0.052, 0.92], accent);
                let gpad = (gsz * 0.16).round();
                hud.icon_px(gx + gpad, gy + gpad, gsz - gpad * 2.0, gsz - gpad * 2.0, IconId::CoopGlobe, accent);

                let tx = gx + gsz + 12.0 * scale;
                draw_text(&mut hud, tx, cy + 9.0 * scale, txt_px, &world.name, if sel { GOLD } else { CREAM });
                let diff_lbl = match eff_diff {
                    0 => "Peaceful",
                    2 => "Hardmode",
                    _ => "Normal",
                };
                let sline = format!(
                    "{}  |  {}  |  Seed {}",
                    world.size.name(),
                    diff_lbl,
                    world.seed % 100_000_000,
                );
                draw_text(&mut hud, tx, cy + 31.0 * scale, sub_px, &sline, accent);

                let summary = state.world_summaries.get(&world.id).copied().unwrap_or_default();
                let telem = if summary.has_save {
                    format!("Explored {:.1}%  |  {} Chests", summary.explored_pct, summary.chests_opened)
                } else {
                    "Fresh unexplored continent".to_string()
                };
                draw_text(&mut hud, tx, cy + 50.0 * scale, (0.98 * scale).max(0.90), &telem, if summary.has_save { CREAM } else { MUTED });

                if hover && inp_bg.mouse_clicked {
                    action = UiAction::SelectWorld(i);
                }

                if profiles.worlds.len() > 1 {
                    let dsz = (28.0 * scale).round();
                    let dx = ix + iw - dsz - 8.0 * scale;
                    let dy = cy + (card_h - dsz) * 0.5;
                    if draw_button_styled(&mut hud, inp_bg, dx, dy, dsz, dsz, "X", (1.3 * scale).round().max(1.1), false, true) {
                        state.confirm_modal = ConfirmModal::DeleteWorld(i);
                    }
                }
                cy += card_h + 8.0 * scale;
            }

            let new_h = (52.0 * scale).round();
            if cy + new_h <= py0 + ph - (if total_pages > 1 { 46.0 * scale } else { 14.0 * scale }) {
                let nhov = hit_rect(inp_bg, ix, cy, iw, new_h);
                hud.rounded_btn_px(
                    ix,
                    cy,
                    iw,
                    new_h,
                    10.0 * scale,
                    if nhov { BTN_HOVER } else { [0.11, 0.088, 0.070, 0.80] },
                    if nhov { GOLD } else { GOLD_SOFT },
                );
                draw_text_centered(&mut hud, ix + iw * 0.5, cy + 16.0 * scale, (1.42 * scale).round().max(1.18), "+ Forge New World", if nhov { GOLD } else { CREAM });
                if nhov && inp_bg.mouse_clicked {
                    action = UiAction::OpenWorldCreate;
                }
            }

            if total_pages > 1 {
                let pg_y = py0 + ph - (36.0 * scale).round() - 10.0 * scale;
                let pw_b = (74.0 * scale).round();
                if draw_button(&mut hud, inp_bg, ix, pg_y, pw_b, (28.0 * scale).round(), "< Prev", (1.15 * scale).max(1.0), false) {
                    state.world_page = state.world_page.saturating_sub(1);
                }
                draw_text_centered(&mut hud, ix + iw * 0.5, pg_y + 7.0 * scale, (1.15 * scale).max(1.0), &format!("Page {} / {}", state.world_page + 1, total_pages), MUTED);
                if draw_button(&mut hud, inp_bg, ix + iw - pw_b, pg_y, pw_b, (28.0 * scale).round(), "Next >", (1.15 * scale).max(1.0), false) {
                    state.world_page = (state.world_page + 1).min(total_pages - 1);
                }
            }

            // Globo Cartográfico Circular HD 64x64 à direita
            if let Some(world) = profiles.worlds.get(state.selected_world_idx) {
                let eff_diff = if world.hardmode { 2 } else { world.difficulty };
                let sum = state.world_summaries.get(&world.id).copied().unwrap_or_default();
                draw_world_atlas_overlay(
                    &mut hud,
                    inp_bg,
                    state,
                    px0 + pw,
                    py0,
                    ph,
                    w,
                    h,
                    scale,
                    &world.name,
                    world.seed,
                    eff_diff,
                    1,
                    world.size,
                    Some(sum),
                );
            }

            // Barra Inferior AAA
            let btn_h = (42.0 * scale).round();
            let by_bar = bar_y + (bar_h - btn_h) * 0.5;
            if draw_button(&mut hud, inp_bg, 24.0 * scale, by_bar, (166.0 * scale).round(), btn_h, "< Back to Heroes", (1.32 * scale).round().max(1.1), false) {
                action = UiAction::OpenHeroSelect;
            }
            if draw_button(&mut hud, inp_bg, 202.0 * scale, by_bar, (168.0 * scale).round(), btn_h, "+ Forge New World", (1.28 * scale).round().max(1.05), false) {
                action = UiAction::OpenWorldCreate;
            }
            let solo_w = (196.0 * scale).round();
            let coop_w = (168.0 * scale).round();
            if draw_button(&mut hud, inp_bg, w - solo_w - 24.0 * scale, by_bar, solo_w, btn_h, "Enter Solo >", (1.52 * scale).round().max(1.22), true) {
                action = UiAction::EnterWorld;
            }
            if draw_button(&mut hud, inp_bg, w - solo_w - coop_w - 36.0 * scale, by_bar, coop_w, btn_h, "Host Co-op", (1.36 * scale).round().max(1.12), false) {
                action = UiAction::HostCoopWorld;
            }
        }

        AppScreen::WorldCreate => {
            // === FORGE NEW WORLD LIMPO (SEM Arquétipos, SEM Infinite, SEM seletor de Event Frequency!) ===
            draw_top_stepper(&mut hud, w, 1, scale);
            let (bar_y, bar_h) = draw_bottom_bar_bg(&mut hud, w, h, scale);

            // Garante que Infinite não fique selecionado caso algum rascunho antigo tenha salvo
            if state.draft_world_size == WorldSize::Infinite {
                state.draft_world_size = WorldSize::Medium;
            }
            state.draft_world_event_freq = 1;

            let pw = (476.0 * scale).round();
            let py0 = (60.0 * scale).round();
            let ph = (bar_y - py0 - 16.0 * scale).max(420.0 * scale);
            let px0 = (24.0 * scale).round();
            draw_cozy_panel(&mut hud, px0, py0, pw, ph, scale, GOLD);

            let ix = px0 + 22.0 * scale;
            let iw = pw - 44.0 * scale;
            let hdr_h = (56.0 * scale).round();
            hud.rounded_btn_px(px0 + 8.0, py0 + 8.0, pw - 16.0, hdr_h - 6.0, 10.0 * scale, HEADER_BAND, [1.0, 0.90, 0.65, 0.10]);
            draw_text(&mut hud, ix, py0 + 12.0 * scale, (2.2 * scale).round().max(1.75), "Forge New World", GOLD);
            draw_text(&mut hud, ix, py0 + 37.0 * scale, (1.06 * scale).max(0.95), "Every continent guarantees all 12 biomes & Citadels", CYAN);
            draw_divider(&mut hud, ix, py0 + hdr_h + 4.0, iw, scale);

            let field_h = (36.0 * scale).round();
            let mut ry = py0 + hdr_h + 28.0 * scale;

            if draw_text_field(
                &mut hud,
                inp,
                ix,
                ry,
                iw,
                field_h,
                "World Name",
                &state.draft_world_name,
                state.focus == TextFieldFocus::WorldName,
                scale,
            ) {
                state.focus = TextFieldFocus::WorldName;
            }
            ry += field_h + 28.0 * scale;

            let rnd_w = (112.0 * scale).round();
            if draw_text_field(
                &mut hud,
                inp,
                ix,
                ry,
                iw - rnd_w - 8.0 * scale,
                field_h,
                "World Seed (Text or Number)",
                &state.draft_world_seed,
                state.focus == TextFieldFocus::WorldSeed,
                scale,
            ) {
                state.focus = TextFieldFocus::WorldSeed;
            }
            if draw_button(&mut hud, inp, ix + iw - rnd_w, ry, rnd_w, field_h, "Random", (1.32 * scale).round().max(1.1), false) {
                action = UiAction::RandomizeSeed;
            }
            ry += field_h + 24.0 * scale;

            // === TAMANHO DO MUNDO (APENAS Small 3 km | Medium 8 km | Large 16 km — cards limpos!) ===
            draw_text(&mut hud, ix, ry, (1.22 * scale).max(1.0), "Continent Size", GOLD_SOFT);
            ry += 20.0 * scale;
            let t3_w = ((iw - 16.0 * scale) / 3.0).floor();
            let sz_h = (74.0 * scale).round();
            let sizes: [(WorldSize, &str, &str, &str); 3] = [
                (WorldSize::Small, "Small", "3.0 km", "Tight & fast"),
                (WorldSize::Medium, "Medium", "8.0 km", "Recommended"),
                (WorldSize::Large, "Large", "16.0 km", "Epic flight"),
            ];
            for (k, (sz, name, km, tag)) in sizes.iter().enumerate() {
                let sx = ix + k as f32 * (t3_w + 8.0 * scale);
                let active = state.draft_world_size == *sz;
                let hover = hit_rect(inp, sx, ry, t3_w, sz_h);
                hud.rounded_btn_px(
                    sx,
                    ry,
                    t3_w,
                    sz_h,
                    9.0 * scale,
                    if active { BTN_PRIMARY } else if hover { BTN_HOVER } else { PANEL_INNER },
                    if active { GOLD } else if hover { CYAN } else { [BRONZE[0], BRONZE[1], BRONZE[2], 0.45] },
                );
                draw_text_centered(&mut hud, sx + t3_w * 0.5, ry + 10.0 * scale, (1.42 * scale).round().max(1.18), name, if active { GOLD } else { CREAM });
                draw_text_centered(&mut hud, sx + t3_w * 0.5, ry + 32.0 * scale, (1.14 * scale).max(0.98), km, if active { CYAN } else { GOLD_SOFT });
                draw_text_centered(&mut hud, sx + t3_w * 0.5, ry + 51.0 * scale, (0.92 * scale).max(0.86), tag, MUTED);
                if hover && inp.mouse_clicked {
                    state.draft_world_size = *sz;
                }
            }
            ry += sz_h + 22.0 * scale;

            // === DIFICULDADE (Peaceful | Normal | Hardmode — cards limpos!) ===
            draw_text(&mut hud, ix, ry, (1.22 * scale).max(1.0), "World Difficulty", GOLD_SOFT);
            ry += 20.0 * scale;
            let diff_h = (74.0 * scale).round();
            let diffs: [(u8, &str, &str, [f32; 4]); 3] = [
                (0, "Peaceful", "Cozy & safe", EMERALD),
                (1, "Normal", "Classic ARPG", CYAN),
                (2, "Hardmode", "Deadlier loot", VIOLET),
            ];
            for (k, (dval, dname, dtag, dcol)) in diffs.iter().enumerate() {
                let dx = ix + k as f32 * (t3_w + 8.0 * scale);
                let active = state.draft_world_difficulty == *dval;
                let hover = hit_rect(inp, dx, ry, t3_w, diff_h);
                hud.rounded_btn_px(
                    dx,
                    ry,
                    t3_w,
                    diff_h,
                    9.0 * scale,
                    if active { BTN_PRIMARY } else if hover { BTN_HOVER } else { PANEL_INNER },
                    if active { *dcol } else if hover { GOLD_SOFT } else { [BRONZE[0], BRONZE[1], BRONZE[2], 0.45] },
                );
                hud.rect_px(dx + 12.0 * scale, ry + 4.0, t3_w - 24.0 * scale, 3.0, *dcol);
                draw_text_centered(&mut hud, dx + t3_w * 0.5, ry + 18.0 * scale, (1.38 * scale).round().max(1.15), dname, if active { GOLD } else { CREAM });
                draw_text_centered(&mut hud, dx + t3_w * 0.5, ry + 44.0 * scale, (0.98 * scale).max(0.90), dtag, if active { *dcol } else { MUTED });
                if hover && inp.mouse_clicked {
                    state.draft_world_difficulty = *dval;
                    state.draft_world_hardmode = *dval >= 2;
                }
            }
            ry += diff_h + 18.0 * scale;

            let (mode_hint, hint_col) = match state.draft_world_difficulty {
                0 => ("Peaceful: No open-world hostile mobs. Focus on building, gliding & exploring.", EMERALD),
                2 => ("Hardmode: Tougher enemies, denser Void Rifts & boosted Epic/Legendary drops.", VIOLET),
                _ => ("Normal: Balanced 12 biomes, dangerous nightfall, Base Sanctuary & Citadel Bosses.", CYAN),
            };
            let rem_h = (py0 + ph - ry - 14.0 * scale).max(46.0 * scale);
            hud.rounded_btn_px(ix, ry, iw, rem_h, 9.0 * scale, HEADER_BAND, [hint_col[0], hint_col[1], hint_col[2], 0.45]);
            draw_text(&mut hud, ix + 14.0 * scale, ry + (rem_h - 10.0 * scale) * 0.5, (1.02 * scale).max(0.92), mode_hint, CREAM);

            // Atlas vivo atualizado a cada letra digitada no campo de Seed ou mudança de Tamanho!
            let draft_seed_u64 = parse_seed_str(&state.draft_world_seed);
            let draft_name = state.draft_world_name.clone();
            let draft_diff = state.draft_world_difficulty;
            let draft_size = state.draft_world_size;
            draw_world_atlas_overlay(
                &mut hud,
                inp,
                state,
                px0 + pw,
                py0,
                ph,
                w,
                h,
                scale,
                &draft_name,
                draft_seed_u64,
                draft_diff,
                1,
                draft_size,
                None,
            );

            // Barra Inferior AAA
            let btn_h = (42.0 * scale).round();
            let by_bar = bar_y + (bar_h - btn_h) * 0.5;
            if draw_button(&mut hud, inp, 24.0 * scale, by_bar, (160.0 * scale).round(), btn_h, "< Back to Worlds", (1.32 * scale).round().max(1.1), false) {
                action = UiAction::OpenWorldSelect;
            }
            let cta_w = (224.0 * scale).round();
            if draw_button(&mut hud, inp, w - cta_w - 24.0 * scale, by_bar, cta_w, btn_h, "Create & Play >", (1.52 * scale).round().max(1.22), true) {
                action = UiAction::ConfirmCreateWorld;
            }
        }

        AppScreen::LoadingWorld => {
            // Tela de Loading Cinematográfica enquanto os chunks iniciais carregam & geram malha na GPU!
            hud.rect_px(0.0, 0.0, w, h, [0.03, 0.04, 0.07, 0.72]);
            let pw = (660.0 * scale).min(w - 48.0 * scale);
            let ph = (330.0 * scale).min(h - 60.0 * scale);
            let px0 = ((w - pw) * 0.5).floor();
            let py0 = ((h - ph) * 0.5).floor();
            draw_cozy_panel(&mut hud, px0, py0, pw, ph, scale, GOLD);

            let ix = px0 + 28.0 * scale;
            let iw = pw - 56.0 * scale;
            let world_opt = profiles.worlds.get(state.selected_world_idx);
            let hero_opt = profiles.heroes.get(state.selected_hero_idx);

            let banner_title = if state.loading_is_coop_host {
                "OPENING CO-OP REALM ON :7777"
            } else {
                "ENTERING REALM"
            };
            draw_text_centered(&mut hud, px0 + pw * 0.5, py0 + 22.0 * scale, (1.45 * scale).round().max(1.1), banner_title, CYAN);

            let wname = world_opt.map(|w| w.name.as_str()).unwrap_or("VoxelCore REALM");
            draw_text_centered(&mut hud, px0 + pw * 0.5, py0 + 48.0 * scale, (2.7 * scale).round().max(2.0), wname, GOLD);

            let wsub = world_opt
                .map(|w| {
                    let dl = match if w.hardmode { 2 } else { w.difficulty } {
                        0 => "PEACEFUL",
                        2 => "HARDMODE",
                        _ => "NORMAL",
                    };
                    format!("{}  |  {}  |  SEED {}", w.size.label_km(), dl, w.seed % 100_000_000)
                })
                .unwrap_or_else(|| "12 BIOMES  |  PROCEDURAL VOXEL WORLD".to_string());
            draw_text_centered(&mut hud, px0 + pw * 0.5, py0 + 84.0 * scale, (1.35 * scale).round().max(1.0), &wsub, CREAM);
            draw_divider(&mut hud, ix, py0 + 110.0 * scale, iw, scale);

            if let Some(h) = hero_opt {
                let title_str = if h.title.trim().is_empty() { HERO_TITLES[0] } else { h.title.as_str() };
                let hline = format!(
                    "ADVENTURER: {} [{}]  -  LV.{} {}",
                    h.name,
                    title_str,
                    h.progress.level.max(1),
                    h.class.name()
                );
                draw_text_centered(&mut hud, px0 + pw * 0.5, py0 + 124.0 * scale, (1.3 * scale).round().max(1.0), &hline, GOLD_SOFT);
            }

            // Barra de Progresso Viva (Chunks carregados + malha GPU)
            let bar_y = py0 + 158.0 * scale;
            let bar_h = (22.0 * scale).round();
            let pct = state.loading_progress.clamp(0.05, 1.0);
            hud.rounded_btn_px(ix, bar_y, iw, bar_h, 8.0 * scale, [0.05, 0.06, 0.10, 0.96], GOLD_SOFT);
            let fw = ((iw - 4.0) * pct).max(12.0);
            hud.rect_px(ix + 2.0, bar_y + 2.0, fw, bar_h - 4.0, CYAN);
            hud.rect_px(ix + 2.0, bar_y + 2.0, fw, 3.0, [1.0, 1.0, 1.0, 0.35]);
            let prog_txt = format!(
                "STREAMING VOXEL CHUNKS: {} / {}  ({:.0}%)",
                state.loading_chunks_ready.min(state.loading_chunks_target),
                state.loading_chunks_target,
                pct * 100.0
            );
            draw_text_centered(&mut hud, px0 + pw * 0.5, bar_y + bar_h + 10.0 * scale, (1.25 * scale).round().max(1.0), &prog_txt, CREAM);

            // Caixa de Dica Rotativa (Tip of the Journey)
            let tips = [
                "TIP: WARRIOR RMB RAISES THE AEGIS SHIELD - BLOCK WITHIN 0.28S FOR A PERFECT PARRY STUN + FURY CRIT!",
                "TIP: DOUBLE-TAP [SPACE] IN MID-AIR TO DEPLOY YOUR 3D WINGS & RIDE THERMAL WIND OBELISKS HIGH INTO THE SKY!",
                "TIP: PRESS [M] TO OPEN THE WORLD MAP - GOLDEN CROWN PINS SHOW EVERY RESIDENT CITADEL BOSS!",
                "TIP: OPEN INVENTORY [I] TO EQUIP REAL ARPG LOOT DROPS OR SALVAGE EXTRA GEAR INTO GOLD & ESSENCE!",
                "TIP: MAGES CAN FREEZE FOES WITH [E] FROST NOVA, THEN SHATTER THEM WITH FIREBALL [Q] FOR +55% DAMAGE!",
                "TIP: PLUG IN AN XBOX / XINPUT GAMEPAD AT ANY TIME - FULL PLUG-AND-PLAY SUPPORT IS BUILT IN!",
            ];
            let tip = tips[state.loading_tip_idx % tips.len()];
            let tip_y = py0 + ph - (74.0 * scale).round() - 18.0 * scale;
            let tip_h = (64.0 * scale).round();
            hud.rounded_btn_px(ix, tip_y, iw, tip_h, 9.0 * scale, PANEL_INNER, GOLD_SOFT);
            draw_text_centered(&mut hud, px0 + pw * 0.5, tip_y + 12.0 * scale, (1.15 * scale).max(1.0), "ADVENTURER FIELD GUIDE", GOLD);
            draw_text_centered(&mut hud, px0 + pw * 0.5, tip_y + 34.0 * scale, (1.02 * scale).max(1.0), tip, CREAM);
        }

        AppScreen::JoinCoop => {
            let pw = (500.0 * scale).round();
            let ph = (445.0 * scale).min(h - 52.0 * scale);
            let px0 = ((w - pw) * 0.5).floor();
            let py0 = ((h - ph) * 0.5).floor();
            draw_cozy_panel(&mut hud, px0, py0, pw, ph, scale, CYAN);

            let ix = px0 + 24.0 * scale;
            let iw = pw - 48.0 * scale;
            let hdr_h = (64.0 * scale).round();
            hud.rounded_btn_px(px0 + 8.0, py0 + 8.0, pw - 16.0, hdr_h - 6.0, 10.0 * scale, HEADER_BAND, [1.0, 1.0, 1.0, 0.07]);
            draw_text(&mut hud, ix, py0 + 16.0 * scale, (2.5 * scale).round().max(2.0), "JOIN CO-OP WORLD", CYAN);
            let hero_lbl = profiles
                .heroes
                .get(state.selected_hero_idx)
                .map(|h| format!("USING HERO: {} (LV.{} {})", h.name, h.progress.level.max(1), h.class.name()))
                .unwrap_or_else(|| "PICK A HERO IN PLAY ADVENTURE FIRST".to_string());
            draw_text(&mut hud, ix, py0 + 43.0 * scale, (1.3 * scale).round().max(1.0), &hero_lbl, GOLD);
            draw_divider(&mut hud, ix, py0 + hdr_h + 4.0, iw, scale);

            let field_h = (42.0 * scale).round();
            let ry = py0 + hdr_h + 36.0 * scale;
            if draw_text_field(
                &mut hud,
                inp,
                ix,
                ry,
                iw,
                field_h,
                "HOST IP:PORT (LAN / RADMIN VPN / TAILSCALE / ZEROTIER)",
                &state.draft_coop_addr,
                state.focus == TextFieldFocus::CoopAddr,
                scale,
            ) {
                state.focus = TextFieldFocus::CoopAddr;
            }

            let tip_y = ry + field_h + 22.0 * scale;
            draw_text(&mut hud, ix, tip_y, (1.3 * scale).round().max(1.0), "EX: 127.0.0.1:7777  OR  26.142.88.10:7777", MUTED);
            draw_text(&mut hud, ix, tip_y + 20.0 * scale, (1.25 * scale).round().max(1.0), "YOUR HERO INVENTORY & LEVEL TRAVEL WITH YOU!", EMERALD);
            draw_text(&mut hud, ix, tip_y + 40.0 * scale, (1.25 * scale).round().max(1.0), "SHARED BOSSES, SHARED LOOT & [ENTER] QUICK CHAT", CREAM);

            if !state.coop_status_msg.is_empty() {
                draw_text(&mut hud, ix, tip_y + 70.0 * scale, (1.35 * scale).round().max(1.0), &state.coop_status_msg, CRIMSON);
            }

            let btn_h = (44.0 * scale).round();
            let btn_px = (1.9 * scale).round().max(1.5);
            let bot_y = py0 + ph - btn_h - 20.0 * scale;
            let half_w = (iw - 12.0 * scale) * 0.5;
            if draw_button(&mut hud, inp, ix, bot_y, half_w, btn_h, "BACK", btn_px, false) {
                action = UiAction::BackToMainMenu;
            }
            if draw_button(&mut hud, inp, ix + half_w + 12.0 * scale, bot_y, half_w, btn_h, "CONNECT CO-OP", btn_px, true) {
                action = UiAction::ConfirmJoinCoop;
            }
        }

        AppScreen::Settings(ret) => {
            settings::draw_settings_screen(&mut hud, inp, inp_bg, state, ret, w, h, scale, slide_x, &mut action);
        }

        AppScreen::Paused => {
            hud.rect_px(0.0, 0.0, w, h, [0.04, 0.03, 0.06, 0.64]);
            let pw = (430.0 * scale).round();
            let ph = (410.0 * scale).round();
            let px0 = ((w - pw) * 0.5).floor();
            let py0 = ((h - ph) * 0.5).floor();
            draw_cozy_panel(&mut hud, px0, py0, pw, ph, scale, GOLD);

            let hdr_h = (92.0 * scale).round();
            hud.rounded_btn_px(px0 + 8.0, py0 + 8.0, pw - 16.0, hdr_h - 6.0, 10.0 * scale, HEADER_BAND, [1.0, 1.0, 1.0, 0.07]);
            let cx = px0 + pw * 0.5;
            draw_text_centered(&mut hud, cx, py0 + 20.0 * scale, (3.2 * scale).round().max(2.0), "PAUSED", GOLD);
            let sub = if let Some(cb) = inp.coop_badge {
                format!("{}  |  {}", cb, inp.active_biome.to_uppercase())
            } else {
                format!("{}  |  {}", inp.active_hero_class.name(), inp.active_biome.to_uppercase())
            };
            draw_text_centered(&mut hud, cx, py0 + 60.0 * scale, (1.5 * scale).round().max(1.0), &sub, CYAN);
            draw_divider(&mut hud, px0 + 26.0 * scale, py0 + hdr_h + 4.0, pw - 52.0 * scale, scale);

            let bw = pw - 68.0 * scale;
            let bh = (48.0 * scale).round();
            let bx = cx - bw * 0.5;
            let btn_px = (2.15 * scale).round().max(1.5);
            let mut by = py0 + hdr_h + 26.0 * scale;

            if draw_button(&mut hud, inp, bx, by, bw, bh, "RESUME ADVENTURE", btn_px, true) {
                action = UiAction::ResumeGame;
            }
            by += bh + 14.0 * scale;
            if draw_button(&mut hud, inp, bx, by, bw, bh, "SETTINGS", btn_px, false) {
                action = UiAction::OpenSettings(ReturnTarget::Paused);
            }
            by += bh + 14.0 * scale;
            if draw_button(&mut hud, inp, bx, by, bw, bh, "MAIN MENU", btn_px, false) {
                action = UiAction::BackToMainMenu;
            }

            let hint_px = (1.35 * scale).round().max(1.0);
            let audio_tag = if inp.settings.audio_muted { "MUTED" } else { "ON" };
            let hints = format!("[I] FORGE  [M] MAP  [T] TIME  [F4] AUDIO:{}", audio_tag);
            draw_text_centered(&mut hud, cx, py0 + ph - 46.0 * scale, hint_px, &hints, MUTED);
            let vd_hint = format!("VIEW DISTANCE: {} CHUNKS", inp.settings.view_distance);
            draw_text_centered(&mut hud, cx, py0 + ph - 26.0 * scale, hint_px, &vd_hint, if inp.settings.view_distance >= 8 { CRIMSON } else { GOLD_SOFT });
        }

        AppScreen::Inventory => {
            inventory::draw_inventory_screen(&mut hud, inp, state, w, h, scale, &mut action);
        }

        AppScreen::SkillTree => {
            inventory::draw_skill_tree_screen(&mut hud, inp, w, h, scale, &mut action);
        }

        AppScreen::WorldMap => {
            hud.rect_px(0.0, 0.0, w, h, [0.03, 0.025, 0.05, 0.74]);
            let pw = (700.0 * scale).min(w - 32.0);
            let ph = (660.0 * scale).min(h - 32.0);
            let px0 = ((w - pw) * 0.5).floor();
            let py0 = ((h - ph) * 0.5).floor();
            draw_cozy_panel(&mut hud, px0, py0, pw, ph, scale, GOLD);

            let hdr_h = (58.0 * scale).round();
            hud.rounded_btn_px(px0 + 8.0, py0 + 8.0, pw - 16.0, hdr_h - 6.0, 10.0 * scale, HEADER_BAND, [1.0, 1.0, 1.0, 0.07]);
            let atlas_hdr = format!("CONTINENTAL ATLAS - {}", inp.world_map.size.label_km());
            draw_text(&mut hud, px0 + 22.0 * scale, py0 + 13.0 * scale, (2.15 * scale).round().max(1.8), &atlas_hdr, GOLD);
            let exp_txt = format!(
                "EXPLORED: {:.1}%   |   YOU X:{:.0} Z:{:.0}   |   {}",
                inp.world_map.explored_percent(),
                inp.player_pos.x,
                inp.player_pos.z,
                inp.active_biome.to_uppercase()
            );
            draw_text(&mut hud, px0 + 22.0 * scale, py0 + 38.0 * scale, (1.18 * scale).round().max(1.0), &exp_txt, CYAN);

            // Controles do Mapa: [CENTER] + [-] [ZOOM] [+] no cabeçalho!
            let zb = (30.0 * scale).round();
            let z_y = py0 + 14.0 * scale;
            let z_right = px0 + pw - 20.0 * scale;
            if draw_button(&mut hud, inp, z_right - zb, z_y, zb, zb, "+", (1.75 * scale).round().max(1.4), false) {
                action = UiAction::MapZoomIn;
            }
            if draw_button(&mut hud, inp, z_right - zb * 2.0 - 46.0 * scale, z_y, zb, zb, "-", (1.75 * scale).round().max(1.4), false) {
                action = UiAction::MapZoomOut;
            }
            draw_text_centered(&mut hud, z_right - zb - 23.0 * scale, z_y + 9.0 * scale, (1.35 * scale).round().max(1.0), &format!("{:.1}X", inp.world_map.zoom_f), GOLD);
            let ctr_w = (76.0 * scale).round();
            if draw_button(&mut hud, inp, z_right - zb * 2.0 - 54.0 * scale - ctr_w, z_y, ctr_w, zb, "CENTER", (1.2 * scale).round().max(1.0), false) {
                action = UiAction::MapCenterPlayer;
            }

            draw_divider(&mut hud, px0 + 20.0 * scale, py0 + hdr_h + 4.0, pw - 40.0 * scale, scale);

            // Viewport interativo com Pan livre (arrastar com LMB) & Zoom suave (1.0x .. 5.0x)!
            let view_cells: usize = ((MAP_GRID as f32) / inp.world_map.zoom_f.clamp(1.0, 5.0))
                .round()
                .clamp(18.0, MAP_GRID as f32) as usize;
            let (pan_cx, pan_cz) = inp.world_map.world_to_cell(Vec3::new(inp.world_map.pan_x, 0.0, inp.world_map.pan_z));
            let half_v = (view_cells as i32) / 2;
            let start_x = if view_cells >= MAP_GRID {
                0
            } else {
                (pan_cx - half_v).clamp(0, (MAP_GRID - view_cells) as i32)
            };
            let start_z = if view_cells >= MAP_GRID {
                0
            } else {
                (pan_cz - half_v).clamp(0, (MAP_GRID - view_cells) as i32)
            };

            let map_avail = (pw - 76.0 * scale).min(ph - 196.0 * scale);
            let cell_px = (map_avail / view_cells as f32).max(3.0);
            let real_sz = cell_px * view_cells as f32;
            let mx0 = px0 + (pw - real_sz) * 0.5;
            let my0 = py0 + hdr_h + 22.0 * scale;

            // Pan ao arrastar com botão esquerdo dentro do mapa; RMB centraliza no herói!
            let map_hover = hit_rect(inp, mx0, my0, real_sz, real_sz);
            if map_hover && inp.mouse_down && (inp.mouse_dx.abs() > 0.1 || inp.mouse_dy.abs() > 0.1) {
                action = UiAction::MapPan(-inp.mouse_dx / cell_px, -inp.mouse_dy / cell_px);
            } else if map_hover && inp.mouse_right_clicked {
                action = UiAction::MapCenterPlayer;
            }

            hud.rect_px(mx0 - 4.0, my0 - 4.0, real_sz + 8.0, real_sz + 8.0, [0.05, 0.04, 0.08, 0.96]);
            for vz in 0..view_cells {
                for vx in 0..view_cells {
                    let gx = (start_x + vx as i32) as usize;
                    let gz = (start_z + vz as i32) as usize;
                    let idx = gz * MAP_GRID + gx;
                    let col = if inp.world_map.explored[idx] {
                        inp.world_map.cells[idx]
                    } else {
                        [0.09, 0.08, 0.13, 1.0]
                    };
                    hud.rect_px(mx0 + vx as f32 * cell_px, my0 + vz as f32 * cell_px, cell_px + 0.5, cell_px + 0.5, col);
                }
            }
            hud.border_px(mx0 - 3.0, my0 - 3.0, real_sz + 6.0, real_sz + 6.0, 2.0, GOLD_SOFT);

            // Etiquetas N / S / E / W nítidas nos 4 lados do mapa!
            let c_px = (1.5 * scale).round().max(1.0);
            draw_text_centered(&mut hud, mx0 + real_sz * 0.5, my0 - 16.0 * scale, c_px, "N", GOLD);
            draw_text_centered(&mut hud, mx0 + real_sz * 0.5, my0 + real_sz + 6.0 * scale, c_px, "S", CREAM);
            draw_text_centered(&mut hud, mx0 - 14.0 * scale, my0 + real_sz * 0.5 - 5.0, c_px, "W", CREAM);
            draw_text_centered(&mut hud, mx0 + real_sz + 14.0 * scale, my0 + real_sz * 0.5 - 5.0, c_px, "E", CREAM);

            // Pinos com ícones 16x16 de Landmarks, Boss, Co-op & Herói!
            let draw_icon_pin = |h_b: &mut HudBuilder, wp: Vec3, icon: IconId, tint: [f32; 4], sz: f32| -> Option<(f32, f32)> {
                let (gx, gz) = inp.world_map.world_to_cell(wp);
                if gx >= start_x && gx < start_x + view_cells as i32 && gz >= start_z && gz < start_z + view_cells as i32 {
                    let sx = mx0 + ((gx - start_x) as f32 + 0.5) * cell_px;
                    let sy = my0 + ((gz - start_z) as f32 + 0.5) * cell_px;
                    h_b.rounded_btn_px(sx - sz * 0.5 - 2.0, sy - sz * 0.5 - 2.0, sz + 4.0, sz + 4.0, 4.0, [0.06, 0.06, 0.10, 0.88], tint);
                    h_b.icon_px(sx - sz * 0.5, sy - sz * 0.5, sz, sz, icon, tint);
                    Some((sx, sy))
                } else {
                    None
                }
            };
            let pin_sz = (15.0 * scale).round();
            draw_icon_pin(&mut hud, Vec3::new(45.0, 0.0, 20.0), IconId::CompassStar, EMERALD, pin_sz);
            draw_icon_pin(&mut hud, Vec3::new(-16.0, 0.0, 14.0), IconId::Torch, [1.0, 0.68, 0.28, 1.0], pin_sz);
            draw_icon_pin(&mut hud, Vec3::new(12.0, 0.0, 12.0), IconId::Relic, VIOLET, pin_sz);
            // Pinos de Grandes Construções com Bosses Residentes no Atlas Continental (estilo Cube World!)
            for &(ppos, ptitle, cleared) in inp.poi_boss_pins {
                let pcol = if cleared { [0.34, 0.86, 0.54, 0.78] } else { [1.0, 0.42, 0.28, 1.0] };
                if let Some((px_b, py_b)) = draw_icon_pin(&mut hud, ppos, IconId::Crown, pcol, pin_sz) {
                    if inp.world_map.zoom_f >= 1.5 {
                        draw_text_centered(&mut hud, px_b, py_b - 14.0 * scale, (0.98 * scale).max(1.0), ptitle, pcol);
                    }
                }
            }
            if let Some(bp) = inp.boss_pos {
                if let Some((bx, by)) = draw_icon_pin(&mut hud, bp, IconId::Crown, CRIMSON, pin_sz + 3.0) {
                    draw_text_centered(&mut hud, bx, by - 16.0 * scale, (1.15 * scale).max(1.0), "BOSS", CRIMSON);
                }
            }
            if let Some((ep, etitle, ecol)) = inp.event_pin {
                if let Some((ex, ey)) = draw_icon_pin(&mut hud, ep, IconId::Sparkle, ecol, pin_sz + 3.0) {
                    draw_text_centered(&mut hud, ex, ey - 16.0 * scale, (1.12 * scale).max(1.0), etitle, ecol);
                }
            }
            for (pname, ppos) in inp.peers {
                if let Some((px_p, py_p)) = draw_icon_pin(&mut hud, *ppos, IconId::CoopGlobe, CYAN, pin_sz + 2.0) {
                    draw_text_centered(&mut hud, px_p, py_p - 16.0 * scale, (1.2 * scale).round().max(1.0), pname, CYAN);
                }
            }
            let (pgx, pgz) = inp.world_map.world_to_cell(inp.player_pos);
            if pgx >= start_x && pgx < start_x + view_cells as i32 && pgz >= start_z && pgz < start_z + view_cells as i32 {
                let px_s = mx0 + ((pgx - start_x) as f32 + 0.5) * cell_px;
                let py_s = my0 + ((pgz - start_z) as f32 + 0.5) * cell_px;
                let fx = inp.cam_yaw.sin();
                let fz = inp.cam_yaw.cos();
                hud.rect_px(px_s + fx * 9.0 - 3.0, py_s + fz * 9.0 - 3.0, 6.0, 6.0, CREAM);
                hud.rounded_btn_px(px_s - 5.0, py_s - 5.0, 10.0, 10.0, 4.0, GOLD, CREAM);
            }

            // Barra de Coordenadas ao vivo sob o cursor OU legenda!
            let leg_y = my0 + real_sz + 22.0 * scale;
            let leg_txt = if map_hover {
                let hover_gx = start_x as f32 + (inp.mouse_x - mx0) / cell_px;
                let hover_gz = start_z as f32 + (inp.mouse_y - my0) / cell_px;
                let half_g = (MAP_GRID as f32) * 0.5;
                let hwx = (hover_gx - half_g) * inp.world_map.step_blocks as f32;
                let hwz = (hover_gz - half_g) * inp.world_map.step_blocks as f32;
                let dist_m = ((hwx - inp.player_pos.x).powi(2) + (hwz - inp.player_pos.z).powi(2)).sqrt();
                format!("CURSOR  X: {:.0}  Z: {:.0}   |   DIST: {:.0}M   |   DRAG LMB: PAN  -  RMB: CENTER", hwx, hwz, dist_m)
            } else {
                "DRAG LMB: PAN  |  SCROLL: ZOOM  |  RMB: CENTER  |  CROWNS: CITADEL BOSSES  |  SPARK: EVENT".to_string()
            };
            draw_text_centered(&mut hud, px0 + pw * 0.5, leg_y, (1.18 * scale).round().max(1.0), &leg_txt, if map_hover { GOLD } else { MUTED });

            let close_y = py0 + ph - (40.0 * scale).round() - 14.0 * scale;
            if draw_button(&mut hud, inp, px0 + 24.0 * scale, close_y, pw - 48.0 * scale, (36.0 * scale).round(), "CLOSE MAP [M / ESC]", (1.75 * scale).round().max(1.5), true) {
                action = UiAction::ResumeGame;
            }
        }

        AppScreen::Playing => {}
    }

    // === MODAL DE CONFIRMAÇÃO SEGURO (QUIT / DELETE HERO / DELETE WORLD) ===
    if state.confirm_modal != ConfirmModal::None {
        hud.rect_px(0.0, 0.0, w, h, [0.02, 0.02, 0.04, 0.74]);
        let mw = (440.0 * scale).round();
        let mh = (210.0 * scale).round();
        let mx0 = ((w - mw) * 0.5).floor();
        let my0 = ((h - mh) * 0.5).floor();
        draw_cozy_panel(&mut hud, mx0, my0, mw, mh, scale, CRIMSON);
        let (title, body, confirm_lbl) = match state.confirm_modal {
            ConfirmModal::QuitGame => ("QUIT Voxel ARPG Core?", "PROGRESS IS SAVED AUTOMATICALLY. EXIT TO DESKTOP?", "YES, QUIT"),
            ConfirmModal::DeleteHero(i) => (
                "DELETE THIS HERO?",
                profiles.heroes.get(i).map(|hh| hh.name.as_str()).unwrap_or("SELECTED HERO"),
                "DELETE HERO",
            ),
            ConfirmModal::DeleteWorld(i) => (
                "DELETE THIS WORLD?",
                profiles.worlds.get(i).map(|ww| ww.name.as_str()).unwrap_or("SELECTED WORLD"),
                "DELETE WORLD",
            ),
            ConfirmModal::None => ("", "", ""),
        };
        draw_text_centered(&mut hud, mx0 + mw * 0.5, my0 + 28.0 * scale, (2.0 * scale).round().max(1.6), title, GOLD);
        draw_divider(&mut hud, mx0 + 24.0 * scale, my0 + 62.0 * scale, mw - 48.0 * scale, scale);
        draw_text_centered(&mut hud, mx0 + mw * 0.5, my0 + 88.0 * scale, (1.3 * scale).round().max(1.0), body, CREAM);
        let bw = (mw - 60.0 * scale) * 0.5;
        let bh = (42.0 * scale).round();
        let by = my0 + mh - bh - 22.0 * scale;
        if draw_button(&mut hud, inp, mx0 + 22.0 * scale, by, bw, bh, "CANCEL", (1.55 * scale).round().max(1.2), false) {
            state.confirm_modal = ConfirmModal::None;
        }
        if draw_button_styled(&mut hud, inp, mx0 + mw - bw - 22.0 * scale, by, bw, bh, confirm_lbl, (1.55 * scale).round().max(1.2), false, true) {
            match state.confirm_modal {
                ConfirmModal::QuitGame => action = UiAction::QuitGame,
                ConfirmModal::DeleteHero(i) => action = UiAction::DeleteHero(i),
                ConfirmModal::DeleteWorld(i) => action = UiAction::DeleteWorld(i),
                ConfirmModal::None => {}
            }
            state.confirm_modal = ConfirmModal::None;
        }
    }

    (hud.verts, hud.indices, action)
}
