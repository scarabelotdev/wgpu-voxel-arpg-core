//! Driver XInput Nativo do Windows (ZERO crates externos!) — Suporte a Controle Xbox / DualSense / 8BitDo no Voxel ARPG Core!
//! Carrega dinamicamente `xinput1_4.dll` (fallback `xinput1_3.dll` / `xinput9_1_0.dll`) via Win32 API.

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, Default)]
pub struct GamepadSnapshot {
    pub connected: bool,
    pub move_x: f32, // Left Stick X (-1..1)
    pub move_y: f32, // Left Stick Y (-1..1, + = frente)
    pub look_x: f32, // Right Stick X (-1..1)
    pub look_y: f32, // Right Stick Y (-1..1)
    pub jump_held: bool,
    pub jump_just_pressed: bool,
    pub dash_just_pressed: bool,
    pub interact_just_pressed: bool,
    pub potion_just_pressed: bool,
    pub attack_just_pressed: bool,
    pub rmb_held: bool,
    pub rmb_just_pressed: bool,
    pub rmb_just_released: bool,
    pub skill_q_just_pressed: bool,
    pub skill_e_just_pressed: bool,
    pub hotbar_prev: bool,
    pub hotbar_next: bool,
    pub pause_just_pressed: bool,
    pub map_just_pressed: bool,
}

#[cfg(target_os = "windows")]
mod imp {
    use super::GamepadSnapshot;
    use std::ffi::c_void;

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct XInputGamepad {
        buttons: u16,
        left_trigger: u8,
        right_trigger: u8,
        thumb_lx: i16,
        thumb_ly: i16,
        thumb_rx: i16,
        thumb_ry: i16,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct XInputState {
        packet_number: u32,
        gamepad: XInputGamepad,
    }

    type XInputGetStateFn = unsafe extern "system" fn(u32, *mut XInputState) -> u32;

    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryA(name: *const u8) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, proc_name: *const u8) -> *mut c_void;
    }

    fn apply_deadzone(v: i16, dz: f32) -> f32 {
        let f = (v as f32 / 32767.0).clamp(-1.0, 1.0);
        if f.abs() < dz {
            0.0
        } else {
            ((f.abs() - dz) / (1.0 - dz)) * f.signum()
        }
    }

    pub struct GamepadManager {
        get_state: Option<XInputGetStateFn>,
        prev_buttons: u16,
        prev_rt: bool,
        prev_lt: bool,
        pub connected: bool,
    }

    impl GamepadManager {
        pub fn new() -> Self {
            let mut get_state: Option<XInputGetStateFn> = None;
            for dll in [
                b"xinput1_4.dll\0".as_slice(),
                b"xinput1_3.dll\0".as_slice(),
                b"xinput9_1_0.dll\0".as_slice(),
            ] {
                unsafe {
                    let h = LoadLibraryA(dll.as_ptr());
                    if !h.is_null() {
                        let proc = GetProcAddress(h, b"XInputGetState\0".as_ptr());
                        if !proc.is_null() {
                            get_state = Some(std::mem::transmute::<*mut c_void, XInputGetStateFn>(proc));
                            break;
                        }
                    }
                }
            }
            Self {
                get_state,
                prev_buttons: 0,
                prev_rt: false,
                prev_lt: false,
                connected: false,
            }
        }

        pub fn poll(&mut self, enabled: bool) -> GamepadSnapshot {
            if !enabled {
                self.connected = false;
                return GamepadSnapshot::default();
            }
            let Some(f) = self.get_state else {
                self.connected = false;
                return GamepadSnapshot::default();
            };
            let mut st = XInputState::default();
            let err = unsafe { f(0, &mut st) };
            if err != 0 {
                self.connected = false;
                self.prev_buttons = 0;
                self.prev_rt = false;
                self.prev_lt = false;
                return GamepadSnapshot::default();
            }
            self.connected = true;
            let gp = st.gamepad;
            let b = gp.buttons;
            let pressed = |mask: u16| (b & mask) != 0;
            let just = |mask: u16| (b & mask) != 0 && (self.prev_buttons & mask) == 0;

            let rt = gp.right_trigger > 85;
            let lt = gp.left_trigger > 85;
            let snap = GamepadSnapshot {
                connected: true,
                move_x: apply_deadzone(gp.thumb_lx, 0.20),
                move_y: apply_deadzone(gp.thumb_ly, 0.20),
                look_x: apply_deadzone(gp.thumb_rx, 0.20),
                look_y: apply_deadzone(gp.thumb_ry, 0.20),
                jump_held: pressed(0x1000),            // A
                jump_just_pressed: just(0x1000),       // A
                dash_just_pressed: just(0x2000),       // B
                interact_just_pressed: just(0x4000),   // X
                potion_just_pressed: just(0x8000),     // Y
                attack_just_pressed: rt && !self.prev_rt, // RT
                rmb_held: lt,                          // LT
                rmb_just_pressed: lt && !self.prev_lt,
                rmb_just_released: !lt && self.prev_lt,
                skill_q_just_pressed: just(0x0100),    // LB
                skill_e_just_pressed: just(0x0200),    // RB
                hotbar_prev: just(0x0004),             // D-Pad Left
                hotbar_next: just(0x0008),             // D-Pad Right
                pause_just_pressed: just(0x0010),      // Start
                map_just_pressed: just(0x0020),        // Back / Select
            };
            self.prev_buttons = b;
            self.prev_rt = rt;
            self.prev_lt = lt;
            snap
        }
    }
}

#[cfg(not(target_os = "windows"))]
mod imp {
    use super::GamepadSnapshot;
    pub struct GamepadManager {
        pub connected: bool,
    }
    impl GamepadManager {
        pub fn new() -> Self {
            Self { connected: false }
        }
        pub fn poll(&mut self, _enabled: bool) -> GamepadSnapshot {
            GamepadSnapshot::default()
        }
    }
}

pub use imp::GamepadManager;
