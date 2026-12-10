//! Áudio Procedural 100% em Rust via `cpal` (ZERO arquivos .wav/.ogg externos!).
//! Sintetiza em tempo real (lock-free):
//! - Passos distintos por material (Grama, Pedra, Madeira, Neve, Areia, Água)
//! - Vento dinâmico contínuo (brisa suave, vento forte no Glider, zumbido subaquático, shimmer em Updrafts)
//! - SFX táteis (quebrar/colocar bloco, dash, espada, wall-jump, splash na água, clique de UI)
//! - Trilha ambiente minimalista procedural (notas esparsas de piano/harpa em escala pentatônica quente!)

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use crossbeam_channel::{bounded, Receiver, Sender};
use std::f32::consts::TAU;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceKind {
    Grass,
    Stone,
    Wood,
    Snow,
    Sand,
    Water,
}

#[derive(Debug, Clone, Copy)]
pub enum AudioCmd {
    Footstep(SurfaceKind),
    BlockBreak,
    BlockPlace,
    Dash,
    Swing,
    MagicCast,
    BowRelease,
    ProjectileHit,
    Splash,
    WallJump,
    UiClick,
    PlayerHurt,
    CritHit,
    LevelUp,
    LegendaryLoot,
    RuneGateBreak,
    BossRoar,
    SetVolumes {
        master: f32,
        music: f32,
        sfx: f32,
    },
    Ambience {
        wind: f32,
        updraft: f32,
        underwater: f32,
        night: f32,
        rain: f32,
        muted: bool,
    },
}

pub struct AudioEngine {
    tx: Option<Sender<AudioCmd>>,
    _stream: Option<cpal::Stream>,
    pub muted: bool,
}

impl AudioEngine {
    pub fn new(start_muted: bool) -> Self {
        if start_muted {
            return Self {
                tx: None,
                _stream: None,
                muted: true,
            };
        }
        let Some((tx, stream)) = start_cpal_stream() else {
            return Self {
                tx: None,
                _stream: None,
                muted: true,
            };
        };
        Self {
            tx: Some(tx),
            _stream: Some(stream),
            muted: false,
        }
    }

    #[inline]
    pub fn send(&self, cmd: AudioCmd) {
        if let Some(tx) = &self.tx {
            let _ = tx.try_send(cmd);
        }
    }

    pub fn toggle_mute(&mut self) {
        self.muted = !self.muted;
    }
}

#[derive(Clone, Copy)]
enum VoiceKind {
    Tone {
        freq: f32,
        freq_end: f32,
        overtone: f32,
    },
    NoiseBurst {
        lp_alpha: f32,
        hp_mix: f32,
        ring_freq: f32,
    },
}

#[derive(Clone, Copy)]
struct Voice {
    active: bool,
    kind: VoiceKind,
    age: f32,
    dur: f32,
    attack: f32,
    gain: f32,
    pan: f32, // -1..1
    phase: f32,
    lp_state: f32,
}

impl Default for Voice {
    fn default() -> Self {
        Self {
            active: false,
            kind: VoiceKind::Tone {
                freq: 440.0,
                freq_end: 440.0,
                overtone: 0.0,
            },
            age: 0.0,
            dur: 0.1,
            attack: 0.005,
            gain: 0.0,
            pan: 0.0,
            phase: 0.0,
            lp_state: 0.0,
        }
    }
}

struct SynthState {
    sr: f32,
    rx: Receiver<AudioCmd>,
    voices: [Voice; 20],
    cursor: usize,
    rng: u32,

    // Ambience targets & smoothed values
    wind_target: f32,
    wind_smooth: f32,
    updraft_target: f32,
    updraft_smooth: f32,
    underwater_target: f32,
    underwater_smooth: f32,
    night_factor: f32,
    rain_target: f32,
    rain_smooth: f32,
    muted: bool,
    master_vol: f32,
    music_vol: f32,
    sfx_vol: f32,

    // Pink-ish noise filter states for wind & breeze
    pink_b0: f32,
    pink_b1: f32,
    pink_b2: f32,
    wind_lp: f32,
    rain_lp: f32,
    updraft_phase: f32,

    // Procedural cozy piano/harp sequencer
    music_timer: f32,
    phrase_remaining: u8,
    last_note_idx: usize,
}

impl SynthState {
    fn new(sr: f32, rx: Receiver<AudioCmd>) -> Self {
        Self {
            sr: sr.max(8000.0),
            rx,
            voices: [Voice::default(); 20],
            cursor: 0,
            rng: 0xC027_5EED,
            wind_target: 0.12,
            wind_smooth: 0.0,
            updraft_target: 0.0,
            updraft_smooth: 0.0,
            underwater_target: 0.0,
            underwater_smooth: 0.0,
            night_factor: 0.0,
            rain_target: 0.0,
            rain_smooth: 0.0,
            muted: false,
            master_vol: 0.85,
            music_vol: 0.70,
            sfx_vol: 0.90,
            pink_b0: 0.0,
            pink_b1: 0.0,
            pink_b2: 0.0,
            wind_lp: 0.0,
            rain_lp: 0.0,
            updraft_phase: 0.0,
            music_timer: 2.8,
            phrase_remaining: 3,
            last_note_idx: 2,
        }
    }

    #[inline]
    fn rand_signed(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    #[inline]
    fn rand01(&mut self) -> f32 {
        self.rand_signed() * 0.5 + 0.5
    }

    fn spawn(&mut self, v: Voice) {
        self.voices[self.cursor] = v;
        self.cursor = (self.cursor + 1) % self.voices.len();
    }

    fn handle_cmd(&mut self, cmd: AudioCmd) {
        let jitter = 0.92 + self.rand01() * 0.16;
        let pan = self.rand_signed() * 0.18;
        match cmd {
            AudioCmd::SetVolumes { master, music, sfx } => {
                self.master_vol = master.clamp(0.0, 1.0);
                self.music_vol = music.clamp(0.0, 1.0);
                self.sfx_vol = sfx.clamp(0.0, 1.0);
            }
            AudioCmd::Ambience {
                wind,
                updraft,
                underwater,
                night,
                rain,
                muted,
            } => {
                self.wind_target = wind.clamp(0.0, 1.4);
                self.updraft_target = updraft.clamp(0.0, 1.0);
                self.underwater_target = underwater.clamp(0.0, 1.0);
                self.night_factor = night.clamp(0.0, 1.0);
                self.rain_target = rain.clamp(0.0, 1.0);
                self.muted = muted;
            }
            AudioCmd::Footstep(surf) => match surf {
                SurfaceKind::Grass => {
                    self.spawn(Voice {
                        active: true,
                        kind: VoiceKind::NoiseBurst {
                            lp_alpha: 0.16,
                            hp_mix: 0.25,
                            ring_freq: 0.0,
                        },
                        dur: 0.085,
                        attack: 0.008,
                        gain: 0.11,
                        pan,
                        ..Default::default()
                    });
                }
                SurfaceKind::Stone => {
                    self.spawn(Voice {
                        active: true,
                        kind: VoiceKind::Tone {
                            freq: 195.0 * jitter,
                            freq_end: 95.0 * jitter,
                            overtone: 0.25,
                        },
                        dur: 0.065,
                        attack: 0.002,
                        gain: 0.12,
                        pan,
                        ..Default::default()
                    });
                }
                SurfaceKind::Wood => {
                    self.spawn(Voice {
                        active: true,
                        kind: VoiceKind::Tone {
                            freq: 260.0 * jitter,
                            freq_end: 145.0 * jitter,
                            overtone: 0.35,
                        },
                        dur: 0.075,
                        attack: 0.003,
                        gain: 0.12,
                        pan,
                        ..Default::default()
                    });
                }
                SurfaceKind::Snow => {
                    self.spawn(Voice {
                        active: true,
                        kind: VoiceKind::NoiseBurst {
                            lp_alpha: 0.34,
                            hp_mix: 0.55,
                            ring_freq: 0.0,
                        },
                        dur: 0.10,
                        attack: 0.010,
                        gain: 0.12,
                        pan,
                        ..Default::default()
                    });
                }
                SurfaceKind::Sand => {
                    self.spawn(Voice {
                        active: true,
                        kind: VoiceKind::NoiseBurst {
                            lp_alpha: 0.22,
                            hp_mix: 0.35,
                            ring_freq: 0.0,
                        },
                        dur: 0.095,
                        attack: 0.012,
                        gain: 0.10,
                        pan,
                        ..Default::default()
                    });
                }
                SurfaceKind::Water => {
                    self.spawn(Voice {
                        active: true,
                        kind: VoiceKind::NoiseBurst {
                            lp_alpha: 0.28,
                            hp_mix: 0.40,
                            ring_freq: 420.0 * jitter,
                        },
                        dur: 0.14,
                        attack: 0.008,
                        gain: 0.14,
                        pan,
                        ..Default::default()
                    });
                }
            },
            AudioCmd::BlockBreak => {
                // Pop percussivo + crocância quente
                self.spawn(Voice {
                    active: true,
                    kind: VoiceKind::Tone {
                        freq: 220.0 * jitter,
                        freq_end: 78.0,
                        overtone: 0.22,
                    },
                    dur: 0.12,
                    attack: 0.002,
                    gain: 0.22,
                    pan,
                    ..Default::default()
                });
                self.spawn(Voice {
                    active: true,
                    kind: VoiceKind::NoiseBurst {
                        lp_alpha: 0.26,
                        hp_mix: 0.30,
                        ring_freq: 0.0,
                    },
                    dur: 0.11,
                    attack: 0.003,
                    gain: 0.16,
                    pan,
                    ..Default::default()
                });
            }
            AudioCmd::BlockPlace => {
                self.spawn(Voice {
                    active: true,
                    kind: VoiceKind::Tone {
                        freq: 330.0 * jitter,
                        freq_end: 210.0 * jitter,
                        overtone: 0.30,
                    },
                    dur: 0.085,
                    attack: 0.002,
                    gain: 0.18,
                    pan,
                    ..Default::default()
                });
            }
            AudioCmd::Dash => {
                self.spawn(Voice {
                    active: true,
                    kind: VoiceKind::NoiseBurst {
                        lp_alpha: 0.24,
                        hp_mix: 0.35,
                        ring_freq: 0.0,
                    },
                    dur: 0.22,
                    attack: 0.012,
                    gain: 0.20,
                    pan: 0.0,
                    ..Default::default()
                });
                self.spawn(Voice {
                    active: true,
                    kind: VoiceKind::Tone {
                        freq: 523.25 * jitter,
                        freq_end: 783.99,
                        overtone: 0.25,
                    },
                    dur: 0.20,
                    attack: 0.010,
                    gain: 0.09,
                    pan: 0.0,
                    ..Default::default()
                });
            }
            AudioCmd::Swing => {
                self.spawn(Voice {
                    active: true,
                    kind: VoiceKind::NoiseBurst {
                        lp_alpha: 0.30,
                        hp_mix: 0.48,
                        ring_freq: 0.0,
                    },
                    dur: 0.15,
                    attack: 0.015,
                    gain: 0.15,
                    pan,
                    ..Default::default()
                });
            }
            AudioCmd::MagicCast => {
                self.spawn(Voice {
                    active: true,
                    kind: VoiceKind::Tone {
                        freq: 540.0 * jitter,
                        freq_end: 980.0 * jitter,
                        overtone: 0.32,
                    },
                    dur: 0.24,
                    attack: 0.008,
                    gain: 0.15,
                    pan,
                    ..Default::default()
                });
                self.spawn(Voice {
                    active: true,
                    kind: VoiceKind::NoiseBurst {
                        lp_alpha: 0.36,
                        hp_mix: 0.55,
                        ring_freq: 620.0 * jitter,
                    },
                    dur: 0.18,
                    attack: 0.012,
                    gain: 0.10,
                    pan,
                    ..Default::default()
                });
            }
            AudioCmd::BowRelease => {
                self.spawn(Voice {
                    active: true,
                    kind: VoiceKind::Tone {
                        freq: 290.0 * jitter,
                        freq_end: 145.0 * jitter,
                        overtone: 0.40,
                    },
                    dur: 0.15,
                    attack: 0.002,
                    gain: 0.19,
                    pan,
                    ..Default::default()
                });
                self.spawn(Voice {
                    active: true,
                    kind: VoiceKind::NoiseBurst {
                        lp_alpha: 0.42,
                        hp_mix: 0.65,
                        ring_freq: 0.0,
                    },
                    dur: 0.12,
                    attack: 0.004,
                    gain: 0.12,
                    pan,
                    ..Default::default()
                });
            }
            AudioCmd::ProjectileHit => {
                self.spawn(Voice {
                    active: true,
                    kind: VoiceKind::Tone {
                        freq: 420.0 * jitter,
                        freq_end: 160.0,
                        overtone: 0.25,
                    },
                    dur: 0.14,
                    attack: 0.003,
                    gain: 0.16,
                    pan,
                    ..Default::default()
                });
            }
            AudioCmd::Splash => {
                self.spawn(Voice {
                    active: true,
                    kind: VoiceKind::NoiseBurst {
                        lp_alpha: 0.25,
                        hp_mix: 0.25,
                        ring_freq: 320.0 * jitter,
                    },
                    dur: 0.38,
                    attack: 0.015,
                    gain: 0.24,
                    pan: 0.0,
                    ..Default::default()
                });
                self.spawn(Voice {
                    active: true,
                    kind: VoiceKind::Tone {
                        freq: 190.0,
                        freq_end: 520.0,
                        overtone: 0.15,
                    },
                    dur: 0.16,
                    attack: 0.008,
                    gain: 0.11,
                    pan: 0.0,
                    ..Default::default()
                });
            }
            AudioCmd::WallJump => {
                self.spawn(Voice {
                    active: true,
                    kind: VoiceKind::Tone {
                        freq: 170.0 * jitter,
                        freq_end: 390.0 * jitter,
                        overtone: 0.20,
                    },
                    dur: 0.13,
                    attack: 0.004,
                    gain: 0.16,
                    pan: 0.0,
                    ..Default::default()
                });
            }
            AudioCmd::UiClick => {
                self.spawn(Voice {
                    active: true,
                    kind: VoiceKind::Tone {
                        freq: 587.33,
                        freq_end: 659.25,
                        overtone: 0.18,
                    },
                    dur: 0.075,
                    attack: 0.003,
                    gain: 0.10,
                    pan: 0.0,
                    ..Default::default()
                });
            }
            AudioCmd::PlayerHurt => {
                self.spawn(Voice {
                    active: true,
                    kind: VoiceKind::Tone {
                        freq: 155.0 * jitter,
                        freq_end: 58.0,
                        overtone: 0.42,
                    },
                    dur: 0.20,
                    attack: 0.003,
                    gain: 0.28,
                    pan: 0.0,
                    ..Default::default()
                });
                self.spawn(Voice {
                    active: true,
                    kind: VoiceKind::NoiseBurst {
                        lp_alpha: 0.22,
                        hp_mix: 0.20,
                        ring_freq: 110.0,
                    },
                    dur: 0.14,
                    attack: 0.002,
                    gain: 0.18,
                    pan,
                    ..Default::default()
                });
            }
            AudioCmd::CritHit => {
                self.spawn(Voice {
                    active: true,
                    kind: VoiceKind::Tone {
                        freq: 740.0 * jitter,
                        freq_end: 1318.5,
                        overtone: 0.48,
                    },
                    dur: 0.18,
                    attack: 0.002,
                    gain: 0.22,
                    pan,
                    ..Default::default()
                });
                self.spawn(Voice {
                    active: true,
                    kind: VoiceKind::Tone {
                        freq: 220.0,
                        freq_end: 95.0,
                        overtone: 0.30,
                    },
                    dur: 0.12,
                    attack: 0.002,
                    gain: 0.20,
                    pan: -pan,
                    ..Default::default()
                });
            }
            AudioCmd::LevelUp => {
                for &(f0, f1, dur, g, p) in &[
                    (587.33, 587.33, 0.32, 0.18, -0.22),
                    (739.99, 739.99, 0.42, 0.18, 0.22),
                    (880.00, 1174.66, 0.62, 0.22, 0.0),
                ] {
                    self.spawn(Voice {
                        active: true,
                        kind: VoiceKind::Tone {
                            freq: f0,
                            freq_end: f1,
                            overtone: 0.35,
                        },
                        dur,
                        attack: 0.015,
                        gain: g,
                        pan: p,
                        ..Default::default()
                    });
                }
            }
            AudioCmd::LegendaryLoot => {
                for &(f0, f1, dur, p) in &[
                    (659.25, 987.77, 0.48, -0.18),
                    (987.77, 1318.51, 0.56, 0.18),
                    (1318.51, 1567.98, 0.44, 0.0),
                ] {
                    self.spawn(Voice {
                        active: true,
                        kind: VoiceKind::Tone {
                            freq: f0,
                            freq_end: f1,
                            overtone: 0.42,
                        },
                        dur,
                        attack: 0.008,
                        gain: 0.19,
                        pan: p,
                        ..Default::default()
                    });
                }
            }
            AudioCmd::RuneGateBreak => {
                self.spawn(Voice {
                    active: true,
                    kind: VoiceKind::NoiseBurst {
                        lp_alpha: 0.28,
                        hp_mix: 0.35,
                        ring_freq: 140.0,
                    },
                    dur: 0.46,
                    attack: 0.006,
                    gain: 0.28,
                    pan: 0.0,
                    ..Default::default()
                });
                self.spawn(Voice {
                    active: true,
                    kind: VoiceKind::Tone {
                        freq: 330.0,
                        freq_end: 880.0,
                        overtone: 0.45,
                    },
                    dur: 0.52,
                    attack: 0.012,
                    gain: 0.22,
                    pan: 0.0,
                    ..Default::default()
                });
            }
            AudioCmd::BossRoar => {
                self.spawn(Voice {
                    active: true,
                    kind: VoiceKind::Tone {
                        freq: 98.0,
                        freq_end: 46.0,
                        overtone: 0.65,
                    },
                    dur: 0.72,
                    attack: 0.025,
                    gain: 0.32,
                    pan: 0.0,
                    ..Default::default()
                });
                self.spawn(Voice {
                    active: true,
                    kind: VoiceKind::NoiseBurst {
                        lp_alpha: 0.14,
                        hp_mix: 0.15,
                        ring_freq: 76.0,
                    },
                    dur: 0.65,
                    attack: 0.030,
                    gain: 0.24,
                    pan: 0.0,
                    ..Default::default()
                });
            }
        }
    }

    fn trigger_ambient_note(&mut self) {
        // Escala pentatônica maior quente (C major / A minor) estilo Minecraft / A Short Hike!
        const DAY_SCALE: [f32; 9] = [
            261.63, // C4
            293.66, // D4
            329.63, // E4
            392.00, // G4
            440.00, // A4
            523.25, // C5
            587.33, // D5
            659.25, // E5
            783.99, // G5
        ];
        const NIGHT_SCALE: [f32; 9] = [
            220.00, // A3
            261.63, // C4
            329.63, // E4
            349.23, // F4
            392.00, // G4
            440.00, // A4
            493.88, // B4
            523.25, // C5
            659.25, // E5
        ];

        let step = ((self.rand01() * 4.0) as i32) - 2;
        let idx = ((self.last_note_idx as i32 + step).clamp(0, 8)) as usize;
        self.last_note_idx = idx;
        let freq = if self.night_factor > 0.55 {
            NIGHT_SCALE[idx]
        } else {
            DAY_SCALE[idx]
        };
        let pan = self.rand_signed() * 0.45;

        // Nota principal suave de piano/harpa com cauda longa e respirada
        let note_dur = 2.8 + self.rand01() * 1.4;
        self.spawn(Voice {
            active: true,
            kind: VoiceKind::Tone {
                freq,
                freq_end: freq,
                overtone: 0.24,
            },
            dur: note_dur,
            attack: 0.024,
            gain: 0.062,
            pan,
            ..Default::default()
        });
        // Ocasionalmente adiciona uma quinta/oitava etérea bem baixinha
        if self.rand01() > 0.62 {
            self.spawn(Voice {
                active: true,
                kind: VoiceKind::Tone {
                    freq: freq * 0.5,
                    freq_end: freq * 0.5,
                    overtone: 0.12,
                },
                dur: 3.4,
                attack: 0.045,
                gain: 0.038,
                pan: -pan * 0.7,
                ..Default::default()
            });
        }
    }

    fn next_stereo(&mut self) -> (f32, f32) {
        let dt = 1.0 / self.sr;

        // Suaviza parâmetros de ambiente
        let s_alpha = (dt * 4.0).min(1.0);
        self.wind_smooth += (self.wind_target - self.wind_smooth) * s_alpha;
        self.updraft_smooth += (self.updraft_target - self.updraft_smooth) * s_alpha;
        self.underwater_smooth += (self.underwater_target - self.underwater_smooth) * s_alpha;
        self.rain_smooth += (self.rain_target - self.rain_smooth) * s_alpha;

        // Sequenciador de piano/harpa minimalista com pausas longas pra respirar!
        if !self.muted {
            self.music_timer -= dt;
            if self.music_timer <= 0.0 {
                self.trigger_ambient_note();
                if self.phrase_remaining > 1 {
                    self.phrase_remaining -= 1;
                    self.music_timer = 0.65 + self.rand01() * 1.05;
                } else {
                    self.phrase_remaining = 2 + (self.rand01() * 3.0) as u8;
                    self.music_timer = 5.5 + self.rand01() * 5.5;
                }
            }
        }

        if self.muted {
            return (0.0, 0.0);
        }

        // 1) Leito contínuo de brisa / vento do glider / abafamento subaquático
        let white = self.rand_signed();
        self.pink_b0 = 0.997 * self.pink_b0 + white * 0.029;
        self.pink_b1 = 0.985 * self.pink_b1 + white * 0.032;
        self.pink_b2 = 0.950 * self.pink_b2 + white * 0.048;
        let pink = self.pink_b0 + self.pink_b1 + self.pink_b2 + white * 0.018;

        let cutoff = if self.underwater_smooth > 0.3 {
            0.015
        } else {
            (0.02 + self.wind_smooth * 0.11).clamp(0.018, 0.22)
        };
        self.wind_lp += (pink - self.wind_lp) * cutoff;
        let wind_gain = (0.025 + self.wind_smooth * 0.14) * (1.0 - self.underwater_smooth * 0.45);
        let mut l = self.wind_lp * wind_gain;
        let mut r = self.wind_lp * wind_gain;

        // Som suave de chuva caindo nas folhas e na água!
        if self.rain_smooth > 0.02 {
            self.rain_lp += (white - self.rain_lp) * 0.34;
            let rain_band = (self.rain_lp - self.wind_lp * 0.4) * self.rain_smooth * 0.095 * (1.0 - self.underwater_smooth * 0.7);
            l += rain_band;
            r += rain_band * 0.96;
        }

        // Shimmer etéreo suave ao planar numa Corrente Térmica!
        if self.updraft_smooth > 0.02 {
            self.updraft_phase = (self.updraft_phase + TAU * 392.0 * dt) % TAU;
            let shimmer = (self.updraft_phase.sin() * 0.6 + (self.updraft_phase * 1.5).sin() * 0.4)
                * self.updraft_smooth
                * 0.045;
            l += shimmer;
            r += shimmer * 0.92;
        }

        // 2) Mix das vozes ativas (SFX + notas de piano/harpa)
        for i in 0..self.voices.len() {
            let v = &mut self.voices[i];
            if !v.active {
                continue;
            }
            v.age += dt;
            if v.age >= v.dur {
                v.active = false;
                continue;
            }
            let t = v.age / v.dur;
            let env = if v.age < v.attack {
                v.age / v.attack.max(0.0005)
            } else {
                let rem = (1.0 - (v.age - v.attack) / (v.dur - v.attack).max(0.001)).max(0.0);
                rem * rem
            };

            let sample = match v.kind {
                VoiceKind::Tone {
                    freq,
                    freq_end,
                    overtone,
                } => {
                    let f = freq + (freq_end - freq) * t;
                    v.phase = (v.phase + TAU * f * dt) % TAU;
                    let s1 = v.phase.sin();
                    let s2 = (v.phase * 2.0).sin() * overtone * (1.0 - t * 0.6);
                    (s1 + s2) * env * v.gain
                }
                VoiceKind::NoiseBurst {
                    lp_alpha,
                    hp_mix,
                    ring_freq,
                } => {
                    // Ruído rápido inline (zero borrow conflict)
                    let mut x = self.rng;
                    x ^= x << 13;
                    x ^= x >> 17;
                    x ^= x << 5;
                    self.rng = x;
                    let w = (x as f32 / u32::MAX as f32) * 2.0 - 1.0;
                    v.lp_state += (w - v.lp_state) * lp_alpha;
                    let mut n = v.lp_state * (1.0 - hp_mix) + (w - v.lp_state) * hp_mix;
                    if ring_freq > 1.0 {
                        v.phase = (v.phase + TAU * ring_freq * dt) % TAU;
                        n *= 0.65 + 0.35 * v.phase.sin();
                    }
                    n * env * v.gain
                }
            };

            let pl = ((1.0 - v.pan) * 0.5).sqrt();
            let pr = ((1.0 + v.pan) * 0.5).sqrt();
            l += sample * pl;
            r += sample * pr;
        }

        // Soft limiter natural escalado pelo Master Volume (nunca estoura nem dá clipping!)
        let vol = self.master_vol * (0.35 + 0.65 * self.sfx_vol.max(self.music_vol));
        ((l * 1.15).tanh() * 0.82 * vol, (r * 1.15).tanh() * 0.82 * vol)
    }
}

fn start_cpal_stream() -> Option<(Sender<AudioCmd>, cpal::Stream)> {
    let host = cpal::default_host();
    let device = host.default_output_device()?;
    let config = device.default_output_config().ok()?;
    let sample_rate = config.sample_rate().0 as f32;
    let channels = config.channels() as usize;
    let (tx, rx) = bounded::<AudioCmd>(64);
    let mut synth = SynthState::new(sample_rate, rx);

    let err_fn = |err| {
        eprintln!("[Audio] Stream warning: {}", err);
    };

    let stream = match config.sample_format() {
        cpal::SampleFormat::F32 => device
            .build_output_stream(
                &config.into(),
                move |data: &mut [f32], _| {
                    while let Ok(cmd) = synth.rx.try_recv() {
                        synth.handle_cmd(cmd);
                    }
                    for frame in data.chunks_mut(channels.max(1)) {
                        let (l, r) = synth.next_stereo();
                        if channels == 1 {
                            frame[0] = (l + r) * 0.5;
                        } else {
                            frame[0] = l;
                            frame[1] = r;
                            for ch in frame.iter_mut().skip(2) {
                                *ch = 0.0;
                            }
                        }
                    }
                },
                err_fn,
                None,
            )
            .ok()?,
        cpal::SampleFormat::I16 => device
            .build_output_stream(
                &config.into(),
                move |data: &mut [i16], _| {
                    while let Ok(cmd) = synth.rx.try_recv() {
                        synth.handle_cmd(cmd);
                    }
                    for frame in data.chunks_mut(channels.max(1)) {
                        let (l, r) = synth.next_stereo();
                        let li = (l.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
                        let ri = (r.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
                        if channels == 1 {
                            frame[0] = ((li as i32 + ri as i32) / 2) as i16;
                        } else {
                            frame[0] = li;
                            frame[1] = ri;
                            for ch in frame.iter_mut().skip(2) {
                                *ch = 0;
                            }
                        }
                    }
                },
                err_fn,
                None,
            )
            .ok()?,
        cpal::SampleFormat::U16 => device
            .build_output_stream(
                &config.into(),
                move |data: &mut [u16], _| {
                    while let Ok(cmd) = synth.rx.try_recv() {
                        synth.handle_cmd(cmd);
                    }
                    for frame in data.chunks_mut(channels.max(1)) {
                        let (l, r) = synth.next_stereo();
                        let lu = ((l.clamp(-1.0, 1.0) * 0.5 + 0.5) * u16::MAX as f32) as u16;
                        let ru = ((r.clamp(-1.0, 1.0) * 0.5 + 0.5) * u16::MAX as f32) as u16;
                        if channels == 1 {
                            frame[0] = ((lu as u32 + ru as u32) / 2) as u16;
                        } else {
                            frame[0] = lu;
                            frame[1] = ru;
                            for ch in frame.iter_mut().skip(2) {
                                *ch = u16::MAX / 2;
                            }
                        }
                    }
                },
                err_fn,
                None,
            )
            .ok()?,
        _ => return None,
    };

    stream.play().ok()?;
    Some((tx, stream))
}
