use glam::{IVec3, Vec3};

// Escala Cube World / Veloren (~0.62m por voxel: herói tem ~2.7 voxels de altura, degrau de 1 bloco fica na canela!)
pub const PLAYER_HALF_WIDTH: f32 = 0.45;
pub const PLAYER_HEIGHT: f32 = 2.68;

const COYOTE_TIME: f32 = 0.13;
const JUMP_BUFFER_TIME: f32 = 0.12;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MovementMode {
    Grounded,
    Airborne,
    Climbing,
    Gliding,
    Dashing,
    Swimming,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct PlayerInput {
    pub forward: f32,
    pub right: f32,
    pub jump_pressed: bool,
    pub jump_held: bool,
    pub dash_pressed: bool,
    pub camera_yaw: f32,
    pub look_pitch: f32, // > 0 olhando para baixo (mergulho Elytra), < 0 olhando para cima (subida!)
}

#[derive(Debug, Clone)]
pub struct PlayerState {
    pub position: Vec3,
    pub velocity: Vec3,
    pub facing_yaw: f32,
    pub head_yaw_offset: f32,
    pub head_pitch: f32,
    pub run_blend: f32,
    pub bank_angle: f32,
    pub land_squash: f32,
    pub step_visual_offset: f32,
    pub mode: MovementMode,
    pub on_ground: bool,
    pub in_water: bool,
    pub in_updraft: bool,
    pub just_landed: bool,
    pub just_dashed: bool,
    pub just_splashed_in: bool,
    pub just_wall_jumped: bool,
    pub wall_normal: Vec3,
    pub stamina: f32,
    pub stamina_exhausted: bool,
    pub coyote_timer: f32,
    pub jump_buffer_timer: f32,
    pub dash_timer: f32,
    pub dash_cooldown: f32,
    pub dash_dir: Vec3,
    pub swing_timer: f32,
    pub combo_step: u8,
    pub combo_reset_timer: f32,
    pub walk_cycle: f32,
    pub glider_open: f32,
    pub glide_momentum: f32, // 0..1 momento cinético do mergulho Elytra (mergulhe p/ acelerar e puxe p/ subir!)
    pub pickaxe_tier: u8,
    pub wings_tier: u8, // 0=Glider, 1=Leaf Wings, 2=Sky Feather, 3=Aether Wings, 4=Phoenix Void
}

impl PlayerState {
    pub fn new(spawn: Vec3) -> Self {
        Self {
            position: spawn,
            velocity: Vec3::ZERO,
            facing_yaw: 0.0,
            head_yaw_offset: 0.0,
            head_pitch: 0.0,
            run_blend: 0.0,
            bank_angle: 0.0,
            land_squash: 0.0,
            step_visual_offset: 0.0,
            mode: MovementMode::Airborne,
            on_ground: false,
            in_water: false,
            in_updraft: false,
            just_landed: false,
            just_dashed: false,
            just_splashed_in: false,
            just_wall_jumped: false,
            wall_normal: Vec3::Z,
            stamina: 1.0,
            stamina_exhausted: false,
            coyote_timer: 0.0,
            jump_buffer_timer: 0.0,
            dash_timer: 0.0,
            dash_cooldown: 0.0,
            dash_dir: Vec3::Z,
            swing_timer: 0.0,
            combo_step: 0,
            combo_reset_timer: 0.0,
            walk_cycle: 0.0,
            glider_open: 0.0,
            glide_momentum: 0.0,
            pickaxe_tier: 2,
            wings_tier: 0,
        }
    }

    pub fn trigger_swing(&mut self) {
        if self.combo_reset_timer > 0.0 {
            self.combo_step = (self.combo_step + 1) % 3;
        } else {
            self.combo_step = 0;
        }
        self.swing_timer = if self.combo_step == 2 { 0.30 } else { 0.24 };
        self.combo_reset_timer = 1.65;
    }

    pub fn update_head_look(&mut self, cam_yaw: f32, cam_pitch: f32, dt: f32) {
        let target_yaw = wrap_angle(cam_yaw - self.facing_yaw).clamp(-0.95, 0.95);
        let target_pitch = if self.mode == MovementMode::Climbing {
            -0.48
        } else if self.mode == MovementMode::Swimming {
            -0.25
        } else {
            (-cam_pitch * 0.55).clamp(-0.45, 0.42)
        };
        let a = 1.0 - (-12.0 * dt).exp();
        self.head_yaw_offset += (target_yaw - self.head_yaw_offset) * a;
        self.head_pitch += (target_pitch - self.head_pitch) * a;
    }

    pub fn face_towards(&mut self, yaw: f32) {
        self.facing_yaw = yaw;
    }

    pub fn eye_position(&self) -> Vec3 {
        self.position + Vec3::new(0.0, 2.42 + self.step_visual_offset, 0.0)
    }

    /// Posição aproximada da mão esquerda no mundo (para a luz dinâmica de Tocha/Cristal estilo Terraria).
    pub fn held_item_world_pos(&self) -> Vec3 {
        let right = Vec3::new(-self.facing_yaw.cos(), 0.0, self.facing_yaw.sin());
        let forward = Vec3::new(self.facing_yaw.sin(), 0.0, self.facing_yaw.cos());
        self.position + Vec3::new(0.0, 1.84 + self.step_visual_offset, 0.0) - right * 0.62 + forward * 0.52
    }

    pub fn dash_ready_ratio(&self) -> f32 {
        (1.0 - (self.dash_cooldown / 0.65)).clamp(0.0, 1.0)
    }

    pub fn step<F>(&mut self, input: PlayerInput, dt: f32, gravity_scale: f32, is_solid: F)
    where
        F: FnMut(IVec3) -> bool,
    {
        self.step_with_env(input, dt, gravity_scale, 0.0, is_solid, |_| false);
    }

    pub fn step_with_env<FS, FW>(
        &mut self,
        input: PlayerInput,
        dt: f32,
        gravity_scale: f32,
        updraft_strength: f32,
        mut is_solid: FS,
        mut is_water: FW,
    ) where
        FS: FnMut(IVec3) -> bool,
        FW: FnMut(IVec3) -> bool,
    {
        let dt = dt.clamp(0.0001, 0.05);
        let was_on_ground = self.on_ground;
        let was_in_water = self.in_water;
        let was_climbing = self.mode == MovementMode::Climbing;
        let prev_vy = self.velocity.y;
        self.just_landed = false;
        self.just_dashed = false;
        self.just_splashed_in = false;
        self.just_wall_jumped = false;
        self.in_updraft = false;

        self.dash_cooldown = (self.dash_cooldown - dt).max(0.0);
        self.swing_timer = (self.swing_timer - dt).max(0.0);
        self.combo_reset_timer = (self.combo_reset_timer - dt).max(0.0);
        self.land_squash = (self.land_squash - dt * 5.0).max(0.0);
        // Suaviza o degrau visual do auto-step de 1 bloco como manteiga!
        self.step_visual_offset *= (-16.0 * dt).exp();
        if self.step_visual_offset.abs() < 0.002 {
            self.step_visual_offset = 0.0;
        }

        // Checa imersão real na água (pés e cintura)
        let fx = self.position.x.floor() as i32;
        let fz = self.position.z.floor() as i32;
        let feet_water = is_water(IVec3::new(fx, (self.position.y + 0.15).floor() as i32, fz));
        let waist_water = is_water(IVec3::new(fx, (self.position.y + 0.85).floor() as i32, fz));
        self.in_water = feet_water || waist_water;
        if !was_in_water && self.in_water && prev_vy < -3.0 {
            self.just_splashed_in = true;
        }

        if self.on_ground {
            self.coyote_timer = COYOTE_TIME;
        } else {
            self.coyote_timer = (self.coyote_timer - dt).max(0.0);
        }

        if input.jump_pressed {
            self.jump_buffer_timer = JUMP_BUFFER_TIME;
        } else {
            self.jump_buffer_timer = (self.jump_buffer_timer - dt).max(0.0);
        }

        let forward_dir = Vec3::new(input.camera_yaw.sin(), 0.0, input.camera_yaw.cos());
        let right_dir = Vec3::new(-input.camera_yaw.cos(), 0.0, input.camera_yaw.sin());
        let wish_dir = (forward_dir * input.forward + right_dir * input.right).normalize_or_zero();

        // Rotação suave do herói pelo menor arco angular (com inclinação estilosa nas curvas e no Glider!)
        let mut target_bank = 0.0f32;
        if wish_dir.length_squared() > 0.01 {
            let target_yaw = wish_dir.x.atan2(wish_dir.z);
            let diff = wrap_angle(target_yaw - self.facing_yaw);
            let turn_speed = if self.mode == MovementMode::Gliding {
                4.8
            } else if waist_water {
                8.5
            } else {
                13.5
            };
            let alpha = 1.0 - (-turn_speed * dt).exp();
            self.facing_yaw = wrap_angle(self.facing_yaw + diff * alpha);
            let bank_mul = if self.mode == MovementMode::Gliding { 1.15 } else { 0.58 };
            let bank_lim = if self.mode == MovementMode::Gliding { 0.56 } else { 0.34 };
            target_bank = (diff * bank_mul).clamp(-bank_lim, bank_lim);
        }
        let bank_alpha = 1.0 - (-9.0 * dt).exp();
        self.bank_angle += (target_bank - self.bank_angle) * bank_alpha;

        // Dash com i-frames (no chão, na água e como Impulso Aéreo Elytra quando voando!)
        if input.dash_pressed && self.dash_cooldown <= 0.0 {
            let was_gliding = self.mode == MovementMode::Gliding;
            self.dash_dir = if wish_dir.length_squared() > 0.01 {
                wish_dir
            } else {
                forward_dir
            };
            self.facing_yaw = self.dash_dir.x.atan2(self.dash_dir.z);
            self.dash_timer = 0.16;
            self.dash_cooldown = 0.65;
            self.just_dashed = true;
            if was_gliding && self.wings_tier > 0 {
                // Impulso aéreo no meio do voo (somente com Asas Tier 1+ — Glider inicial apenas plana descendo!)
                self.glide_momentum = 1.0;
                self.velocity.y = self.velocity.y.max(4.0 + self.wings_tier as f32 * 1.1);
            }
            self.mode = MovementMode::Dashing;
        }

        let move_speed = 9.0;
        if self.dash_timer > 0.0 {
            self.dash_timer = (self.dash_timer - dt).max(0.0);
            let dash_spd = if waist_water { 16.0 } else { 21.5 };
            self.velocity.x = self.dash_dir.x * dash_spd;
            self.velocity.z = self.dash_dir.z * dash_spd;
            self.velocity.y = self.velocity.y.max(0.0);
            self.mode = MovementMode::Dashing;
        } else if waist_water {
            // === NATAÇÃO 3D REAL (flutuação suave + subir com Espaço + sair na margem) ===
            let swim_speed = 6.8;
            let target_vx = wish_dir.x * swim_speed;
            let target_vz = wish_dir.z * swim_speed;
            let swim_lerp = 1.0 - (-7.0 * dt).exp();
            self.velocity.x += (target_vx - self.velocity.x) * swim_lerp;
            self.velocity.z += (target_vz - self.velocity.z) * swim_lerp;

            let surface_above = !is_water(IVec3::new(fx, (self.position.y + 1.35).floor() as i32, fz));
            if input.jump_held {
                if surface_above && wish_dir.length_squared() > 0.01 {
                    // Impulso pra sair da água e subir na margem!
                    let probe = self.position + wish_dir * (PLAYER_HALF_WIDTH + 0.35);
                    let shore = is_solid(IVec3::new(
                        probe.x.floor() as i32,
                        (self.position.y + 0.6).floor() as i32,
                        probe.z.floor() as i32,
                    ));
                    self.velocity.y = if shore { 9.2 } else { 5.4 };
                } else {
                    self.velocity.y += (5.4 - self.velocity.y) * (1.0 - (-8.0 * dt).exp());
                }
            } else {
                // Flutuação serena perto da superfície
                let target_vy = if surface_above { -0.45 } else { -1.65 };
                self.velocity.y += (target_vy - self.velocity.y) * (1.0 - (-5.0 * dt).exp());
            }

            self.mode = MovementMode::Swimming;
            self.on_ground = false;
            self.stamina = (self.stamina + 0.28 * dt).min(1.0);
            if self.stamina > 0.30 {
                self.stamina_exhausted = false;
            }
        } else {
            let horiz_speed = if self.mode == MovementMode::Gliding {
                move_speed * 1.56
            } else if feet_water {
                move_speed * 0.84
            } else {
                move_speed
            };

            if self.mode == MovementMode::Gliding {
                // Glider / Asas 3D Elytra (5 Tiers!) — mergulhar olhando p/ baixo carrega velocidade; puxar p/ cima converte em subida!
                let nose_dir = Vec3::new(self.facing_yaw.sin(), 0.0, self.facing_yaw.cos());
                let steer_dir = if wish_dir.length_squared() > 0.01 {
                    (nose_dir * 0.45 + wish_dir * 0.55).normalize_or_zero()
                } else {
                    nose_dir
                };
                let max_mom = if self.wings_tier == 0 { 0.0 } else { 1.0 };
                if self.wings_tier > 0 && input.look_pitch > 0.14 {
                    let dive = ((input.look_pitch - 0.14) / 0.72).clamp(0.0, 1.0);
                    self.glide_momentum = (self.glide_momentum + dive * 0.95 * dt).min(max_mom);
                } else if self.wings_tier > 0 && input.look_pitch < -0.12 && self.glide_momentum > 0.08 {
                    let pull = ((-input.look_pitch - 0.12) / 0.72).clamp(0.0, 1.0);
                    self.glide_momentum = (self.glide_momentum - pull * 0.78 * dt).max(0.0);
                } else {
                    self.glide_momentum = (self.glide_momentum - 0.18 * dt).max(0.0);
                }

                let tier_speed_mul = match self.wings_tier {
                    0 => 1.48, // Glider inicial de pano: apenas plana suavemente descendo (~13.3m/s)
                    1 => 2.35, // Asas T1 (Boss/Forja): cruzeiro e ganho de altitude reais!
                    2 => 2.95,
                    3 => 3.55,
                    _ => 4.25,
                };
                let dive_boost = 1.0 + self.glide_momentum * if self.wings_tier == 0 { 0.0 } else { 0.65 };
                let glide_spd = if wish_dir.length_squared() > 0.01 {
                    move_speed * tier_speed_mul * dive_boost
                } else {
                    move_speed * (tier_speed_mul * 0.76) * dive_boost
                };
                let glide_lerp = 1.0 - (-4.8 * dt).exp();
                self.velocity.x += (steer_dir.x * glide_spd - self.velocity.x) * glide_lerp;
                self.velocity.z += (steer_dir.z * glide_spd - self.velocity.z) * glide_lerp;
            } else {
                // Caminhada/corrida com aceleração e desaceleração orgânicas (peso real nos passos, zero parada robótica!)
                let target_vx = wish_dir.x * horiz_speed;
                let target_vz = wish_dir.z * horiz_speed;
                let accel = if !self.on_ground {
                    9.5
                } else if wish_dir.length_squared() > 0.01 {
                    18.5
                } else {
                    15.0
                };
                let move_lerp = 1.0 - (-accel * dt).exp();
                self.velocity.x += (target_vx - self.velocity.x) * move_lerp;
                self.velocity.z += (target_vz - self.velocity.z) * move_lerp;
            }

            // Detecta parede à frente para Escalada + Mantle + Wall-Jump!
            let (wall_mid, wall_top, detected_normal) = if wish_dir.length_squared() > 0.01 {
                let probe = self.position + wish_dir * (PLAYER_HALF_WIDTH + 0.28);
                let px = probe.x.floor() as i32;
                let pz = probe.z.floor() as i32;
                let low = is_solid(IVec3::new(px, (self.position.y + 0.65).floor() as i32, pz));
                let mid = is_solid(IVec3::new(px, (self.position.y + 1.65).floor() as i32, pz));
                let top = is_solid(IVec3::new(px, (self.position.y + 2.75).floor() as i32, pz));
                (low || mid, top, -wish_dir)
            } else {
                (false, false, self.wall_normal)
            };

            if was_climbing && wall_mid && input.jump_pressed && self.stamina >= 0.14 && !self.stamina_exhausted {
                // === WALL-JUMP impulsionado da parede (estilo Zelda / Mario)! ===
                self.wall_normal = detected_normal;
                self.velocity.y = 11.8;
                self.velocity.x = detected_normal.x * 9.2;
                self.velocity.z = detected_normal.z * 9.2;
                self.facing_yaw = detected_normal.x.atan2(detected_normal.z);
                self.stamina = (self.stamina - 0.16).max(0.0);
                if self.stamina <= 0.01 {
                    self.stamina_exhausted = true;
                }
                self.mode = MovementMode::Airborne;
                self.on_ground = false;
                self.coyote_timer = 0.0;
                self.jump_buffer_timer = 0.0;
                self.just_wall_jumped = true;
            } else if wall_mid && input.jump_held && !self.stamina_exhausted && self.stamina > 0.02 {
                self.wall_normal = detected_normal;
                if !wall_top {
                    // Chegou no topo: impulso suave de mantle pra subir no bloco!
                    self.velocity.y = 9.2;
                    self.velocity.x = wish_dir.x * 6.4;
                    self.velocity.z = wish_dir.z * 6.4;
                } else {
                    self.velocity.y = 7.6;
                    self.stamina = (self.stamina - 0.21 * dt).max(0.0);
                    if self.stamina <= 0.005 {
                        self.stamina_exhausted = true;
                    }
                }
                self.mode = MovementMode::Climbing;
                self.on_ground = false;
                self.coyote_timer = 0.0;
            } else if self.jump_buffer_timer > 0.0 && self.coyote_timer > 0.0 {
                // Pulo terreno e cadenciado (sem sair voando alto no Lv.1!)
                self.velocity.y = 11.2;
                self.on_ground = false;
                self.coyote_timer = 0.0;
                self.jump_buffer_timer = 0.0;
                self.mode = MovementMode::Airborne;
            } else {
                let can_glide = !self.on_ground && input.jump_held && (!self.stamina_exhausted || updraft_strength > 0.08);
                let wing_climb_ok = self.wings_tier > 0 && can_glide && self.stamina > 0.08;
                let gliding = can_glide && (self.velocity.y < -0.35 || updraft_strength > 0.08 || wing_climb_ok);
                if gliding {
                    if updraft_strength > 0.08 {
                        // === CORRENTE TÉRMICA (Updraft / Obelisco): eleva o planador e recarrega stamina! ===
                        let target_vy = (8.2 + self.wings_tier as f32 * 1.4) * updraft_strength.clamp(0.25, 1.45);
                        let vy_alpha = 1.0 - (-5.5 * dt).exp();
                        self.velocity.y += (target_vy - self.velocity.y) * vy_alpha;
                        self.stamina = (self.stamina + 0.48 * dt).min(1.0);
                        self.stamina_exhausted = false;
                        self.in_updraft = true;
                    } else if wing_climb_ok && self.stamina > 0.14 && input.look_pitch <= 0.18 {
                        // === BATER ASAS (Terraria Wings + Elytra Swoop): só com Asas Tier 1+! ===
                        let swoop_bonus = if input.look_pitch < -0.12 {
                            self.glide_momentum * 6.5
                        } else {
                            0.0
                        };
                        let climb_vy = match self.wings_tier {
                            1 => 6.2,
                            2 => 8.8,
                            3 => 11.4,
                            _ => 13.8,
                        } + swoop_bonus;
                        let drain = match self.wings_tier {
                            1 => 0.34,
                            2 => 0.25,
                            3 => 0.18,
                            _ => 0.12,
                        };
                        let vy_alpha = 1.0 - (-6.8 * dt).exp();
                        self.velocity.y += (climb_vy - self.velocity.y) * vy_alpha;
                        self.stamina = (self.stamina - drain * dt).max(0.0);
                    } else {
                        // Glider Tier 0 apenas plana descendo suavemente; Asas T1+ têm mergulho & puxada Elytra!
                        let base_sink = match self.wings_tier {
                            0 => -2.25,
                            1 => -1.45,
                            2 => -1.15,
                            3 => -0.88,
                            _ => -0.62,
                        };
                        let pitch_vy = if self.wings_tier == 0 {
                            base_sink
                        } else if input.look_pitch > 0.14 {
                            let dive = ((input.look_pitch - 0.14) / 0.72).clamp(0.0, 1.0);
                            base_sink - dive * 8.5
                        } else if input.look_pitch < -0.12 && self.glide_momentum > 0.12 {
                            let pull = ((-input.look_pitch - 0.12) / 0.72).clamp(0.0, 1.0);
                            let lift = pull * self.glide_momentum * 11.5;
                            base_sink + lift
                        } else {
                            base_sink
                        };
                        let target_vy = pitch_vy * gravity_scale;
                        let vy_alpha = 1.0 - (-8.5 * dt).exp();
                        self.velocity.y += (target_vy - self.velocity.y) * vy_alpha;
                        let drain = if self.wings_tier >= 3 { 0.014 } else { 0.032 };
                        self.stamina = (self.stamina - drain * dt).max(0.0);
                        if self.stamina <= 0.005 {
                            self.stamina_exhausted = true;
                        }
                    }
                    self.mode = MovementMode::Gliding;
                } else {
                    self.velocity.y = (self.velocity.y - 28.0 * gravity_scale * dt).max(-42.0);
                    self.mode = if self.on_ground {
                        MovementMode::Grounded
                    } else {
                        MovementMode::Airborne
                    };
                }
            }
        }

        // Recupera stamina rapidamente no chão e zera momento de voo
        if self.on_ground {
            self.glide_momentum = 0.0;
            self.stamina = (self.stamina + 0.58 * dt).min(1.0);
            if self.stamina > 0.28 {
                self.stamina_exhausted = false;
            }
        }

        // Animação elástica da abertura das asas do Glider (0..1)
        let glider_target = if self.mode == MovementMode::Gliding { 1.0 } else { 0.0 };
        self.glider_open += (glider_target - self.glider_open) * (1.0 - (-12.0 * dt).exp());

        // Sweep AABB separado por eixo com auto-step suave de 1 bloco
        let mut pos = self.position;
        let prev_pos_y = pos.y;

        // X
        let next_x = Vec3::new(pos.x + self.velocity.x * dt, pos.y, pos.z);
        if !collides_aabb(next_x, &mut is_solid) {
            pos.x = next_x.x;
        } else if self.on_ground || self.mode == MovementMode::Climbing || self.mode == MovementMode::Swimming {
            let step_up = Vec3::new(next_x.x, pos.y + 1.04, pos.z);
            if !collides_aabb(step_up, &mut is_solid) {
                pos = step_up;
            } else {
                self.velocity.x = 0.0;
            }
        } else {
            self.velocity.x = 0.0;
        }

        // Z
        let next_z = Vec3::new(pos.x, pos.y, pos.z + self.velocity.z * dt);
        if !collides_aabb(next_z, &mut is_solid) {
            pos.z = next_z.z;
        } else if self.on_ground || self.mode == MovementMode::Climbing || self.mode == MovementMode::Swimming {
            let step_up = Vec3::new(pos.x, pos.y + 1.04, next_z.z);
            if !collides_aabb(step_up, &mut is_solid) {
                pos = step_up;
            } else {
                self.velocity.z = 0.0;
            }
        } else {
            self.velocity.z = 0.0;
        }

        // Se subiu um degrau de 1 bloco via auto-step, guarda offset negativo que suaviza até 0!
        if pos.y > prev_pos_y + 0.45 && self.on_ground {
            self.step_visual_offset = (self.step_visual_offset - (pos.y - prev_pos_y)).clamp(-1.05, 0.0);
        }

        // Y
        let next_y = Vec3::new(pos.x, pos.y + self.velocity.y * dt, pos.z);
        if !collides_aabb(next_y, &mut is_solid) {
            pos.y = next_y.y;
            self.on_ground = false;
        } else {
            if self.velocity.y < 0.0 {
                pos.y = (next_y.y + 0.0001).floor() + 1.0;
                self.on_ground = true;
                if !was_on_ground && !self.in_water && prev_vy < -6.0 {
                    self.land_squash = ((-prev_vy - 6.0) / 22.0).clamp(0.15, 0.9);
                    self.just_landed = true;
                }
                if self.mode != MovementMode::Dashing && self.mode != MovementMode::Swimming {
                    self.mode = MovementMode::Grounded;
                }
            } else {
                pos.y = (next_y.y + PLAYER_HEIGHT - 0.001).floor() - PLAYER_HEIGHT - 0.001;
            }
            self.velocity.y = 0.0;
        }

        self.position = pos;

        let horiz_vel = Vec3::new(self.velocity.x, 0.0, self.velocity.z).length();
        let target_run = if self.on_ground {
            (horiz_vel / 9.0).clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.run_blend += (target_run - self.run_blend) * (1.0 - (-12.0 * dt).exp());
        if self.on_ground && horiz_vel > 0.2 {
            self.walk_cycle += dt * horiz_vel * 1.45;
        } else if self.mode == MovementMode::Climbing {
            self.walk_cycle += dt * 11.5;
        } else if self.mode == MovementMode::Swimming {
            self.walk_cycle += dt * (4.2 + horiz_vel * 0.95);
        }
    }
}

#[inline]
fn wrap_angle(mut a: f32) -> f32 {
    while a > std::f32::consts::PI {
        a -= std::f32::consts::TAU;
    }
    while a < -std::f32::consts::PI {
        a += std::f32::consts::TAU;
    }
    a
}

pub fn collides_aabb<F>(foot_pos: Vec3, is_solid: &mut F) -> bool
where
    F: FnMut(IVec3) -> bool,
{
    let min_x = (foot_pos.x - PLAYER_HALF_WIDTH).floor() as i32;
    let max_x = (foot_pos.x + PLAYER_HALF_WIDTH).floor() as i32;
    let min_y = (foot_pos.y + 0.0001).floor() as i32;
    let max_y = (foot_pos.y + PLAYER_HEIGHT - 0.001).floor() as i32;
    let min_z = (foot_pos.z - PLAYER_HALF_WIDTH).floor() as i32;
    let max_z = (foot_pos.z + PLAYER_HALF_WIDTH).floor() as i32;

    for y in min_y..=max_y {
        for z in min_z..=max_z {
            for x in min_x..=max_x {
                if is_solid(IVec3::new(x, y, z)) {
                    return true;
                }
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Mat4;

    #[test]
    fn standing_on_ground_has_zero_vertical_jitter() {
        let mut p = PlayerState::new(Vec3::new(0.5, 13.0, 0.5));
        p.on_ground = true;
        for frame in 0..60 {
            p.step(PlayerInput::default(), 1.0 / 60.0, 1.0, |v| v.y <= 12);
            assert!(p.on_ground, "Lost ground contact on frame {}", frame);
            assert!(
                (p.position.y - 13.0).abs() < 1e-4,
                "Vertical jitter detected on frame {}: y={}",
                frame,
                p.position.y
            );
        }
    }

    #[test]
    fn strafe_right_moves_to_positive_screen_x_in_look_at_rh() {
        let mut p = PlayerState::new(Vec3::new(0.5, 13.0, 0.5));
        p.on_ground = true;
        let yaw = 0.35f32;
        let start = p.position;
        let input = PlayerInput {
            right: 1.0, // tecla D
            camera_yaw: yaw,
            ..Default::default()
        };
        p.step(input, 1.0 / 60.0, 1.0, |v| v.y <= 12);

        let forward = Vec3::new(yaw.sin(), 0.0, yaw.cos());
        let cam_pos = start - forward * 6.0 + Vec3::Y * 2.0;
        let view = Mat4::look_at_rh(cam_pos, start + Vec3::Y * 1.5, Vec3::Y);
        let start_v = view.transform_point3(start);
        let end_v = view.transform_point3(p.position);
        assert!(
            end_v.x > start_v.x + 0.01,
            "Pressing D must move to screen RIGHT (+view.x), start_x={} end_x={}",
            start_v.x,
            end_v.x
        );
    }

    #[test]
    fn thermal_updraft_lifts_gliding_player_and_recharges_stamina() {
        let mut p = PlayerState::new(Vec3::new(0.5, 25.0, 0.5));
        p.on_ground = false;
        p.stamina = 0.4;
        p.velocity.y = -2.0;
        let input = PlayerInput {
            jump_held: true,
            ..Default::default()
        };
        for _ in 0..30 {
            p.step_with_env(input, 1.0 / 60.0, 1.0, 1.0, |v| v.y <= 0, |_| false);
        }
        assert_eq!(p.mode, MovementMode::Gliding);
        assert!(p.in_updraft);
        assert!(p.velocity.y > 4.0, "Updraft should lift player upward, vy={}", p.velocity.y);
        assert!(p.stamina > 0.55, "Updraft should recharge stamina, stamina={}", p.stamina);
    }

    #[test]
    fn swimming_buoyancy_and_splash_detection_work() {
        let mut p = PlayerState::new(Vec3::new(0.5, 6.0, 0.5));
        p.velocity.y = -8.0;
        p.step_with_env(
            PlayerInput { jump_held: true, ..Default::default() },
            1.0 / 60.0,
            1.0,
            0.0,
            |v| v.y <= 0,
            |v| v.y <= 7,
        );
        assert!(p.in_water);
        assert!(p.just_splashed_in);
        assert_eq!(p.mode, MovementMode::Swimming);
    }

    #[test]
    fn wings_tier_enables_upward_flight_and_faster_cruise() {
        let mut p = PlayerState::new(Vec3::new(0.5, 25.0, 0.5));
        p.on_ground = false;
        p.wings_tier = 3; // Aether Crystal Wings
        p.stamina = 1.0;
        p.velocity.y = -1.0;
        let input = PlayerInput {
            forward: 1.0,
            jump_held: true,
            ..Default::default()
        };
        for _ in 0..30 {
            p.step_with_env(input, 1.0 / 60.0, 1.0, 0.0, |v| v.y <= 0, |_| false);
        }
        assert_eq!(p.mode, MovementMode::Gliding);
        assert!(p.velocity.y > 6.0, "Tier 3 Wings should climb strongly, vy={}", p.velocity.y);
        assert!(p.velocity.z.abs() > 20.0, "Tier 3 Wings should cruise rapidly across continents, vz={}", p.velocity.z);
    }

    #[test]
    fn elytra_dive_builds_momentum_and_pullup_converts_to_speed_and_lift() {
        let mut p = PlayerState::new(Vec3::new(0.5, 60.0, 0.5));
        p.on_ground = false;
        p.wings_tier = 2; // Sky Feather Wings
        p.stamina = 0.12; // Sem stamina de flap -> testa pura física Elytra de mergulho e subida!
        p.velocity.y = -1.5;
        let dive = PlayerInput {
            forward: 1.0,
            jump_held: true,
            look_pitch: 0.72,
            ..Default::default()
        };
        for _ in 0..40 {
            p.step_with_env(dive, 1.0 / 60.0, 1.0, 0.0, |v| v.y <= 0, |_| false);
        }
        assert!(p.glide_momentum > 0.35, "Diving must build Elytra momentum, m={}", p.glide_momentum);
        let dive_spd = Vec3::new(p.velocity.x, 0.0, p.velocity.z).length();
        assert!(dive_spd > 24.0, "Diving must accelerate cruise speed, spd={}", dive_spd);

        let pull_up = PlayerInput {
            forward: 1.0,
            jump_held: true,
            look_pitch: -0.65,
            ..Default::default()
        };
        for _ in 0..15 {
            p.step_with_env(pull_up, 1.0 / 60.0, 1.0, 0.0, |v| v.y <= 0, |_| false);
        }
        assert!(p.velocity.y > 0.5, "Pulling up with Elytra momentum must convert into upward lift, vy={}", p.velocity.y);
    }
}
