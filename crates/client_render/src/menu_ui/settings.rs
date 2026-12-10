use super::theme::*;
use super::{MenuState, ReturnTarget, UiAction, UiInput};
use crate::font::draw_text;
use crate::hud::HudBuilder;
use crate::renderer::GraphicsPreset;

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_settings_screen(
    hud: &mut HudBuilder,
    inp: &UiInput,
    inp_bg: &UiInput,
    state: &mut MenuState,
    ret: ReturnTarget,
    w: f32,
    h: f32,
    scale: f32,
    slide_x: f32,
    action: &mut UiAction,
) {
            // === SETTINGS STEAM EM 2 COLUNAS: Sidebar de Categorias + Sliders Arrastáveis + Toggles Pill + Impacto FPS/RAM ao Hover ===
            hud.rect_px(0.0, 0.0, w, h, [0.05, 0.038, 0.028, 0.72]);
            let (bar_y, bar_h) = draw_bottom_bar_bg(hud, w, h, scale);

            let pw = (880.0 * scale).min(w - 40.0).round();
            let ph = (bar_y - 44.0 * scale).clamp(430.0 * scale, 588.0 * scale).round();
            let px0 = ((w - pw) * 0.5 + slide_x).floor();
            let py0 = ((bar_y - ph) * 0.5).floor().max(18.0 * scale);
            draw_cozy_panel(hud, px0, py0, pw, ph, scale, GOLD);

            let hdr_h = (56.0 * scale).round();
            hud.rounded_btn_px(px0 + 8.0, py0 + 8.0, pw - 16.0, hdr_h - 6.0, 10.0 * scale, HEADER_BAND, [1.0, 0.90, 0.65, 0.10]);
            draw_text(hud, px0 + 24.0 * scale, py0 + 13.0 * scale, (2.2 * scale).round().max(1.75), "Settings", GOLD);
            draw_text(hud, px0 + 24.0 * scale, py0 + 37.0 * scale, (1.04 * scale).max(0.94), "Changes apply instantly and save automatically", MUTED);
            draw_divider(hud, px0 + 20.0 * scale, py0 + hdr_h + 4.0, pw - 40.0 * scale, scale);

            // Sidebar Esquerda (Categorias + Reset Defaults)
            let side_w = (210.0 * scale).round();
            let sx0 = px0 + 18.0 * scale;
            let sy0 = py0 + hdr_h + 16.0 * scale;
            let body_h = ph - hdr_h - 32.0 * scale;
            hud.rounded_btn_px(sx0, sy0, side_w, body_h, 10.0 * scale, [0.08, 0.062, 0.050, 0.84], [BRONZE[0], BRONZE[1], BRONZE[2], 0.45]);

            let cat_items: [(&str, &str); 3] = [
                ("Display & Graphics", "Preset, FOV, Shadows"),
                ("Audio & World", "Mix, Music, Day Cycle"),
                ("Controls & Gamepad", "Sensitivity & Keybinds"),
            ];
            let c_h = (54.0 * scale).round();
            for (ci, (cname, csub)) in cat_items.iter().enumerate() {
                let cy = sy0 + 12.0 * scale + ci as f32 * (c_h + 8.0 * scale);
                let sel = state.settings_tab == ci as u8;
                let hover = hit_rect(inp_bg, sx0 + 10.0 * scale, cy, side_w - 20.0 * scale, c_h);
                hud.rounded_btn_px(
                    sx0 + 10.0 * scale,
                    cy,
                    side_w - 20.0 * scale,
                    c_h,
                    8.0 * scale,
                    if sel { BTN_PRIMARY } else if hover { BTN_HOVER } else { PANEL_INNER },
                    if sel { GOLD } else if hover { GOLD_SOFT } else { [BRONZE[0], BRONZE[1], BRONZE[2], 0.35] },
                );
                if sel {
                    hud.rect_px(sx0 + 13.0 * scale, cy + 9.0 * scale, (3.5 * scale).round(), c_h - 18.0 * scale, GOLD);
                }
                draw_text(hud, sx0 + 22.0 * scale, cy + 10.0 * scale, (1.24 * scale).round().max(1.04), cname, if sel { GOLD } else { CREAM });
                draw_text(hud, sx0 + 22.0 * scale, cy + 31.0 * scale, (0.94 * scale).max(0.88), csub, if sel { CREAM } else { MUTED });
                if hover && inp_bg.mouse_clicked {
                    state.settings_tab = ci as u8;
                }
            }

            if draw_button_styled(
                hud,
                inp_bg,
                sx0 + 10.0 * scale,
                sy0 + body_h - (44.0 * scale).round(),
                side_w - 20.0 * scale,
                (34.0 * scale).round(),
                "Reset Defaults",
                (1.16 * scale).max(1.0),
                false,
                true,
            ) {
                *action = UiAction::ResetSettingsDefaults;
            }

            // Coluna Direita: Controles Interativos + Card de Descrição/Impacto no rodapé!
            let rx = sx0 + side_w + 16.0 * scale;
            let rw = pw - side_w - 52.0 * scale;
            let info_h = (62.0 * scale).round();
            let info_y = sy0 + body_h - info_h;
            let row_h = (40.0 * scale).round();
            let rgap = (8.0 * scale).round();
            let mut ry = sy0;
            let mut hover_desc: (&str, &str, [f32; 4]) = (
                "Hover any option for details",
                "All graphics, audio & input preferences are stored locally in your profile.",
                GOLD_SOFT,
            );

            match state.settings_tab {
                0 => {
                    // === DISPLAY & GRAPHICS ===
                    let preset_idx = match inp.preset {
                        GraphicsPreset::Potato => 0,
                        GraphicsPreset::Low => 1,
                        GraphicsPreset::High => 2,
                    };
                    let (p_pick, p_hov) = draw_segmented_row(hud, inp_bg, rx, ry, rw, row_h, "Quality Preset", &["Potato", "Low", "High"], preset_idx, scale);
                    if let Some(pi) = p_pick {
                        let next_p = match pi {
                            0 => GraphicsPreset::Potato,
                            2 => GraphicsPreset::High,
                            _ => GraphicsPreset::Low,
                        };
                        *action = UiAction::SetPreset(next_p);
                    }
                    if p_hov {
                        hover_desc = ("Quality Preset", "Low targets 60 FPS & <300 MB RAM on integrated GPUs; High unlocks full shadows & far foliage.", CYAN);
                    }
                    ry += row_h + rgap;

                    let vd = inp.settings.view_distance;
                    let vd_ratio = ((vd - 3) as f32 / 9.0).clamp(0.0, 1.0);
                    let (vd_drag, vd_hov) = draw_drag_slider(hud, inp_bg, &mut state.active_slider_id, 1, rx, ry, rw, row_h, "View Distance", &format!("{} ch ({}m)", vd, vd * 32), vd_ratio, CYAN, scale);
                    if let Some(r) = vd_drag {
                        let next_vd = (3.0 + r * 9.0).round() as i32;
                        if next_vd != vd {
                            *action = UiAction::SetViewDist(next_vd);
                        }
                    }
                    if vd_hov {
                        hover_desc = ("View Distance (RAM & FPS Impact)", "Controls loaded chunk radius. 4-6 chunks keeps RAM ultra-low on 8 GB PCs.", if vd >= 8 { CRIMSON } else { CYAN });
                    }
                    ry += row_h + rgap;

                    let fov = inp.settings.fov_deg;
                    let fov_ratio = ((fov - 55.0) / 40.0).clamp(0.0, 1.0);
                    let (f_drag, f_hov) = draw_drag_slider(hud, inp_bg, &mut state.active_slider_id, 2, rx, ry, rw, row_h, "Field of View (FOV)", &format!("{:.0} deg", fov), fov_ratio, GOLD, scale);
                    if let Some(r) = f_drag {
                        let next_fov = (55.0 + r * 40.0).round();
                        if (next_fov - fov).abs() >= 1.0 {
                            *action = UiAction::SetFov(next_fov);
                        }
                    }
                    if f_hov {
                        hover_desc = ("Field of View", "Wider FOV feels faster when flying Wings; 68-78 deg is ideal for third-person combat.", GOLD);
                    }
                    ry += row_h + rgap;

                    let (bl_pick, bl_hov) = draw_segmented_row(hud, inp_bg, rx, ry, rw, row_h, "HDR Bloom Glow", &["Off", "Subtle", "Rich"], inp.settings.bloom_level.min(2) as usize, scale);
                    if let Some(bi) = bl_pick {
                        *action = UiAction::SetBloom(bi as u8);
                    }
                    if bl_hov {
                        hover_desc = ("HDR Bloom Glow", "Adds warm soft halo to torches, spells, runes & loot beams at very low GPU cost.", GOLD);
                    }
                    ry += row_h + rgap;

                    let (fs_tog, fs_hov) = draw_toggle_switch(hud, inp_bg, rx, ry, rw, row_h, "Fullscreen Display", inp.settings.fullscreen, scale);
                    if fs_tog { *action = UiAction::ToggleFullscreen; }
                    if fs_hov { hover_desc = ("Fullscreen Display", "Toggles borderless fullscreen mode (shortcut: F11).", EMERALD); }
                    ry += row_h + rgap;

                    let (sh_tog, sh_hov) = draw_toggle_switch(hud, inp_bg, rx, ry, rw, row_h, "Dynamic 3D Shadows", inp.settings.shadows_enabled, scale);
                    if sh_tog { *action = UiAction::ToggleShadows; }
                    if sh_hov { hover_desc = ("Dynamic 3D Shadows", "Real directional sun shadows for terrain, trees, hero & bosses (~10-15 FPS GPU cost).", CYAN); }
                    ry += row_h + rgap;

                    let (fps_tog, fps_hov) = draw_toggle_switch(hud, inp_bg, rx, ry, rw, row_h, "Show HUD FPS Counter", inp.settings.show_fps, scale);
                    if fps_tog { *action = UiAction::ToggleShowFps; }
                    if fps_hov { hover_desc = ("HUD FPS Counter", "Displays a minimal framerate badge in the top-left corner while playing.", EMERALD); }
                }
                1 => {
                    // === AUDIO & WORLD ===
                    let (au_tog, au_hov) = draw_toggle_switch(hud, inp_bg, rx, ry, rw, row_h, "Master Audio Enabled", !inp.settings.audio_muted, scale);
                    if au_tog { *action = UiAction::ToggleAudio; }
                    if au_hov { hover_desc = ("Master Audio", "Mute or unmute all procedural music, ambience & combat SFX (shortcut: F4).", GOLD); }
                    ry += row_h + rgap;

                    let (m_drag, m_hov) = draw_drag_slider(hud, inp_bg, &mut state.active_slider_id, 3, rx, ry, rw, row_h, "Master Volume", &format!("{:.0}%", inp.settings.master_volume * 100.0), inp.settings.master_volume, GOLD, scale);
                    if let Some(r) = m_drag { *action = UiAction::SetMasterVol(r); }
                    if m_hov { hover_desc = ("Master Volume", "Global output level scaling both music and combat sound effects.", GOLD); }
                    ry += row_h + rgap;

                    let (mu_drag, mu_hov) = draw_drag_slider(hud, inp_bg, &mut state.active_slider_id, 4, rx, ry, rw, row_h, "Music & Ambience", &format!("{:.0}%", inp.settings.music_volume * 100.0), inp.settings.music_volume, CYAN, scale);
                    if let Some(r) = mu_drag { *action = UiAction::SetMusicVol(r); }
                    if mu_hov { hover_desc = ("Music & Ambience", "Dynamic biome soundscapes, birdsong, rain and cozy guitar themes.", CYAN); }
                    ry += row_h + rgap;

                    let (sx_drag, sx_hov) = draw_drag_slider(hud, inp_bg, &mut state.active_slider_id, 5, rx, ry, rw, row_h, "Combat & World SFX", &format!("{:.0}%", inp.settings.sfx_volume * 100.0), inp.settings.sfx_volume, EMERALD, scale);
                    if let Some(r) = sx_drag { *action = UiAction::SetSfxVol(r); }
                    if sx_hov { hover_desc = ("Combat & World SFX", "Sword clangs, bow release, spell impacts, mining and loot chimes.", EMERALD); }
                    ry += row_h + rgap;

                    let (cy_tog, cy_hov) = draw_toggle_switch(hud, inp_bg, rx, ry, rw, row_h, "Automatic Day / Night Cycle", inp.settings.auto_day_cycle, scale);
                    if cy_tog { *action = UiAction::ToggleAutoCycle; }
                    if cy_hov { hover_desc = ("Day / Night Cycle", "Time progresses naturally from bright exploration days into high-reward Nightfall.", GOLD); }
                    ry += row_h + rgap;

                    let t_idx = if inp.day_time < 0.32 { 0 } else if inp.day_time < 0.62 { 1 } else { 2 };
                    let (t_pick, t_hov) = draw_segmented_row(hud, inp_bg, rx, ry, rw, row_h, "Time of Day Preview", &["Morning", "Golden", "Night"], t_idx, scale);
                    if let Some(ti) = t_pick {
                        *action = UiAction::SetTimePreset(ti as u8);
                    }
                    if t_hov { hover_desc = ("Time of Day Preview", "Jump lighting immediately to Morning, Golden Hour or Starlit Night.", CYAN); }
                }
                _ => {
                    // === CONTROLS & GAMEPAD (Slider + Switch + Keycaps Visuais!) ===
                    let sens_val = inp.settings.mouse_sens * 1000.0;
                    let sens_ratio = ((sens_val - 0.8) / (8.0 - 0.8)).clamp(0.0, 1.0);
                    let (s_drag, s_hov) = draw_drag_slider(hud, inp_bg, &mut state.active_slider_id, 6, rx, ry, rw, row_h, "Camera Sensitivity", &format!("{:.1}", sens_val), sens_ratio, EMERALD, scale);
                    if let Some(r) = s_drag {
                        *action = UiAction::SetSens((0.8 + r * 7.2) / 1000.0);
                    }
                    if s_hov { hover_desc = ("Camera Sensitivity", "Adjusts mouse look and controller right-stick camera rotation speed.", EMERALD); }
                    ry += row_h + rgap;

                    let (gp_tog, gp_hov) = draw_toggle_switch(hud, inp_bg, rx, ry, rw, row_h, "XInput Gamepad Support", inp.settings.gamepad_enabled, scale);
                    if gp_tog { *action = UiAction::ToggleGamepad; }
                    if gp_hov {
                        let st = if inp.gamepad_connected { "Controller detected and ready!" } else { "No XInput controller plugged in right now." };
                        hover_desc = ("XInput Gamepad", st, if inp.gamepad_connected { EMERALD } else { MUTED });
                    }
                    ry += row_h + 12.0 * scale;

                    // Tabela visual em 2 colunas com Keycaps reais!
                    let half = ((rw - 12.0 * scale) * 0.5).floor();
                    let tbl_h = (info_y - ry - 10.0 * scale).max(160.0 * scale);
                    hud.rounded_btn_px(rx, ry, half, tbl_h, 9.0 * scale, PANEL_INNER, [GOLD[0], GOLD[1], GOLD[2], 0.36]);
                    draw_text(hud, rx + 12.0 * scale, ry + 10.0 * scale, (1.16 * scale).max(1.0), "Keyboard & Mouse", GOLD);
                    let kb_binds = [
                        ("WASD", "Move / Strafe"),
                        ("Space", "Jump & Glide / Wings"),
                        ("Shift", "Dodge Dash"),
                        ("LMB / RMB", "Attack / Class Special"),
                        ("Q / E / R", "Skills & Health Potion"),
                        ("I / K / M", "Bag / Talents / Map"),
                        ("F / H", "Interact / Hearthstone"),
                    ];
                    let kr_h = ((tbl_h - 38.0 * scale) / kb_binds.len() as f32).clamp(22.0 * scale, 30.0 * scale);
                    for (ki, (k, lbl)) in kb_binds.iter().enumerate() {
                        let ky = ry + 32.0 * scale + ki as f32 * kr_h;
                        let kw = draw_keycap(hud, rx + 10.0 * scale, ky, kr_h - 4.0, k, GOLD, scale);
                        draw_text(hud, rx + 18.0 * scale + kw, ky + 4.0 * scale, (0.98 * scale).max(0.90), lbl, CREAM);
                    }

                    let gx = rx + half + 12.0 * scale;
                    hud.rounded_btn_px(gx, ry, half, tbl_h, 9.0 * scale, PANEL_INNER, [CYAN[0], CYAN[1], CYAN[2], 0.36]);
                    let gp_hdr = if inp.gamepad_connected { "Gamepad (Connected)" } else { "Gamepad Layout" };
                    draw_text(hud, gx + 12.0 * scale, ry + 10.0 * scale, (1.16 * scale).max(1.0), gp_hdr, if inp.gamepad_connected { EMERALD } else { CYAN });
                    let gp_binds = [
                        ("LS / RS", "Move & Camera"),
                        ("A", "Jump & Fly Wings"),
                        ("B", "Dodge Dash"),
                        ("RT / LT", "Attack / Class RMB"),
                        ("LB / RB", "Skill Q / Skill E"),
                        ("X / Y", "Interact / Potion"),
                        ("Start", "Pause Menu"),
                    ];
                    for (gi, (k, lbl)) in gp_binds.iter().enumerate() {
                        let gy = ry + 32.0 * scale + gi as f32 * kr_h;
                        let kw = draw_keycap(hud, gx + 10.0 * scale, gy, kr_h - 4.0, k, CYAN, scale);
                        draw_text(hud, gx + 18.0 * scale + kw, gy + 4.0 * scale, (0.98 * scale).max(0.90), lbl, CREAM);
                    }
                }
            }

            // Card inferior de Descrição & Impacto FPS/RAM ao passar o mouse!
            hud.rounded_btn_px(rx, info_y, rw, info_h, 9.0 * scale, HEADER_BAND, [hover_desc.2[0], hover_desc.2[1], hover_desc.2[2], 0.55]);
            hud.rect_px(rx + 4.0, info_y + 8.0 * scale, (3.5 * scale).round(), info_h - 16.0 * scale, hover_desc.2);
            draw_text(hud, rx + 16.0 * scale, info_y + 10.0 * scale, (1.16 * scale).max(1.0), hover_desc.0, hover_desc.2);
            draw_text(hud, rx + 16.0 * scale, info_y + 33.0 * scale, (1.0 * scale).max(0.92), hover_desc.1, CREAM);

            // Barra Inferior AAA
            let btn_h = (42.0 * scale).round();
            let by_bar = bar_y + (bar_h - btn_h) * 0.5;
            let cta_w = (224.0 * scale).round();
            if draw_button(hud, inp_bg, w - cta_w - 24.0 * scale, by_bar, cta_w, btn_h, "Save & Back [Esc]", (1.46 * scale).round().max(1.18), true) {
                *action = UiAction::CloseSettings(ret);
            }
}
