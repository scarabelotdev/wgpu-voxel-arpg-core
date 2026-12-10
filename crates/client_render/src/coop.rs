//! Motor Co-op Host-Client TCP Direto (2-4 jogadores) — Voxel ARPG Core (Sprint B):
//! - Zero servidor pago: roda em LAN, Radmin VPN, Tailscale, ZeroTier ou Port Forward (porta padrão 7777).
//! - 100% assíncrono via `std::net` + `crossbeam_channel` (zero bloqueio na thread principal / zero queda de FPS na HD 630!).
//! - Interpolação suave de posição, rotação, corrida, voo de Glider e golpes dos parceiros remotos.
//! - Renderiza cada parceiro com o rig micro-voxel articulado completo (`build_player_and_gizmos_mesh`).

use crossbeam_channel::{unbounded, Receiver, Sender};
use glam::Vec3;
use net_proto::{read_packet, write_packet, ClientMessage, PeerMotion, ServerMessage, VoxelEdit};
use std::collections::HashMap;
use std::net::{SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use voxel_mesh::micro_voxel::{build_player_and_gizmos_mesh, HeldTool};
use voxel_mesh::vertex::EntityVertex;
use world_sim::blocks::{BlockId, BlockInfo};
use world_sim::physics::{MovementMode, PlayerState};
use world_sim::profile::{HeroAppearance, HeroClass};
use world_sim::world_gen::WorldConfig;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoopRole {
    Offline,
    Host { port: u16 },
    Client { addr: String },
}

pub struct RemotePeer {
    pub name: String,
    pub class: HeroClass,
    pub appearance: HeroAppearance,
    pub weapon_tier: u8,
    pub hp: f32,
    pub max_hp: f32,
    pub state: PlayerState,
    pub target_pos: Vec3,
    pub target_yaw: f32,
    pub target_glider: f32,
    pub target_run_blend: f32,
    pub target_bank: f32,
}

impl RemotePeer {
    pub fn new(
        name: String,
        class: HeroClass,
        appearance: HeroAppearance,
        weapon_tier: u8,
    ) -> Self {
        let spawn = Vec3::new(0.5, 22.0, 0.5);
        Self {
            name,
            class,
            appearance,
            weapon_tier,
            hp: 100.0,
            max_hp: 100.0,
            state: PlayerState::new(spawn),
            target_pos: spawn,
            target_yaw: 0.0,
            target_glider: 0.0,
            target_run_blend: 0.0,
            target_bank: 0.0,
        }
    }

    pub fn apply_motion(&mut self, m: PeerMotion) {
        let new_pos = Vec3::new(m.pos[0], m.pos[1], m.pos[2]);
        if self.state.position.distance_squared(new_pos) > 400.0 {
            // Teleporte / primeira atualização: cola direto
            self.state.position = new_pos;
        }
        self.target_pos = new_pos;
        self.target_yaw = m.facing_yaw;
        self.target_glider = m.glider_open;
        self.target_run_blend = m.run_blend;
        self.target_bank = m.bank_angle;
        self.state.head_yaw_offset = m.head_yaw;
        self.state.walk_cycle = m.walk_cycle;
        self.state.mode = mode_from_u8(m.mode);
        self.state.on_ground = self.state.mode == MovementMode::Grounded;
        self.state.in_water = self.state.mode == MovementMode::Swimming;
        self.state.swing_timer = m.swing_timer;
        self.state.combo_step = m.combo_step;
        self.weapon_tier = m.weapon_tier;
        self.hp = m.hp;
        self.max_hp = m.max_hp.max(1.0);
    }

    pub fn interpolate(&mut self, dt: f32) {
        let k = 1.0 - (-16.0 * dt).exp();
        self.state.position = self.state.position.lerp(self.target_pos, k);
        let mut dyaw = self.target_yaw - self.state.facing_yaw;
        while dyaw > std::f32::consts::PI {
            dyaw -= std::f32::consts::TAU;
        }
        while dyaw < -std::f32::consts::PI {
            dyaw += std::f32::consts::TAU;
        }
        self.state.facing_yaw += dyaw * k;
        self.state.glider_open += (self.target_glider - self.state.glider_open) * k;
        self.state.run_blend += (self.target_run_blend - self.state.run_blend) * k;
        self.state.bank_angle += (self.target_bank - self.state.bank_angle) * k;
        if self.state.swing_timer > 0.0 {
            self.state.swing_timer = (self.state.swing_timer - dt).max(0.0);
        }
    }
}

pub fn mode_to_u8(m: MovementMode) -> u8 {
    match m {
        MovementMode::Grounded => 0,
        MovementMode::Airborne => 1,
        MovementMode::Swimming => 2,
        MovementMode::Climbing => 3,
        MovementMode::Gliding => 4,
        MovementMode::Dashing => 5,
    }
}

pub fn mode_from_u8(v: u8) -> MovementMode {
    match v {
        0 => MovementMode::Grounded,
        2 => MovementMode::Swimming,
        3 => MovementMode::Climbing,
        4 => MovementMode::Gliding,
        5 => MovementMode::Dashing,
        _ => MovementMode::Airborne,
    }
}

pub fn build_local_motion(p: &PlayerState, weapon_tier: u8, hp: f32, max_hp: f32) -> PeerMotion {
    PeerMotion {
        pos: [p.position.x, p.position.y, p.position.z],
        facing_yaw: p.facing_yaw,
        head_yaw: p.head_yaw_offset,
        walk_cycle: p.walk_cycle,
        run_blend: p.run_blend,
        bank_angle: p.bank_angle,
        glider_open: p.glider_open,
        mode: mode_to_u8(p.mode),
        swing_timer: p.swing_timer,
        combo_step: p.combo_step,
        weapon_tier,
        hp,
        max_hp,
    }
}

/// Snapshot atualizado pelo Host para enviar instantaneamente a novos jogadores que entrarem!
#[derive(Clone)]
pub struct HostJoinSnapshot {
    pub world_name: String,
    pub world_config: WorldConfig,
    pub day_time: f32,
    pub weather_mode: u8,
    pub block_edits: Vec<(i32, i32, i32, BlockId)>,
    pub opened_chests: Vec<(i32, i32, i32)>,
    pub host_name: String,
    pub host_class: HeroClass,
    pub host_appearance: HeroAppearance,
    pub host_weapon_tier: u8,
}

struct ConnectedClient {
    id: u32,
    tx: Sender<ServerMessage>,
    name: String,
    class: HeroClass,
    appearance: HeroAppearance,
    weapon_tier: u8,
}

struct HostShared {
    snapshot: HostJoinSnapshot,
    clients: Vec<ConnectedClient>,
    next_id: u32,
}

/// Eventos recebidos pela thread principal do jogo (tanto no modo Host quanto no modo Client).
pub enum CoopEvent {
    // Eventos que o Host recebe de um Client
    HostClientJoined {
        id: u32,
        name: String,
        class: HeroClass,
        appearance: HeroAppearance,
        weapon_tier: u8,
    },
    HostClientLeft {
        id: u32,
        name: String,
    },
    HostClientMsg {
        from_id: u32,
        from_name: String,
        msg: ClientMessage,
    },
    // Eventos que o Client recebe do Host
    ClientServerMsg(ServerMessage),
    ClientDisconnected(String),
}

pub struct ChatLine {
    pub sender: String,
    pub text: String,
    pub age: f32,
    pub is_system: bool,
}

pub struct CoopManager {
    pub role: CoopRole,
    pub local_player_id: u32,
    pub peers: HashMap<u32, RemotePeer>,
    pub chat: Vec<ChatLine>,
    pub status_banner: String,

    stop_flag: Arc<AtomicBool>,
    event_rx: Option<Receiver<CoopEvent>>,
    // Handles de Host
    host_shared: Option<Arc<Mutex<HostShared>>>,
    // Handles de Client
    client_tx: Option<Sender<ClientMessage>>,
}

impl CoopManager {
    pub fn new() -> Self {
        Self {
            role: CoopRole::Offline,
            local_player_id: 0,
            peers: HashMap::new(),
            chat: Vec::new(),
            status_banner: String::new(),
            stop_flag: Arc::new(AtomicBool::new(false)),
            event_rx: None,
            host_shared: None,
            client_tx: None,
        }
    }

    pub fn is_online(&self) -> bool {
        self.role != CoopRole::Offline
    }

    pub fn is_host(&self) -> bool {
        matches!(self.role, CoopRole::Host { .. })
    }

    pub fn is_client(&self) -> bool {
        matches!(self.role, CoopRole::Client { .. })
    }

    pub fn player_count(&self) -> usize {
        1 + self.peers.len()
    }

    pub fn push_chat(&mut self, sender: impl Into<String>, text: impl Into<String>, is_system: bool) {
        self.chat.push(ChatLine {
            sender: sender.into(),
            text: text.into(),
            age: 0.0,
            is_system,
        });
        while self.chat.len() > 7 {
            self.chat.remove(0);
        }
    }

    pub fn tick(&mut self, dt: f32) {
        for peer in self.peers.values_mut() {
            peer.interpolate(dt);
        }
        for line in &mut self.chat {
            line.age += dt;
        }
    }

    pub fn stop(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
        self.role = CoopRole::Offline;
        self.local_player_id = 0;
        self.peers.clear();
        self.event_rx = None;
        self.host_shared = None;
        self.client_tx = None;
        self.status_banner.clear();
    }

    /// Inicia o servidor TCP embutido no jogo (porta padrão 7777 ou 0 para porta efêmera em testes).
    pub fn start_host(&mut self, port: u16, snapshot: HostJoinSnapshot) -> Result<u16, String> {
        self.stop();
        let bind_addr = format!("0.0.0.0:{port}");
        let listener = TcpListener::bind(&bind_addr)
            .map_err(|e| format!("PORT {port} IN USE: {e}"))?;
        let actual_port = listener
            .local_addr()
            .map(|a| a.port())
            .unwrap_or(port);
        let _ = listener.set_nonblocking(true);

        let stop = Arc::new(AtomicBool::new(false));
        let (ev_tx, ev_rx) = unbounded::<CoopEvent>();
        let shared = Arc::new(Mutex::new(HostShared {
            snapshot,
            clients: Vec::new(),
            next_id: 2, // Host é sempre ID 1!
        }));

        let stop_accept = stop.clone();
        let shared_accept = shared.clone();
        let ev_accept = ev_tx.clone();

        std::thread::spawn(move || {
            while !stop_accept.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _peer_addr)) => {
                        let _ = stream.set_nodelay(true);
                        let _ = stream.set_nonblocking(false);
                        let _ = stream.set_read_timeout(Some(Duration::from_millis(250)));
                        let stop_c = stop_accept.clone();
                        let shared_c = shared_accept.clone();
                        let ev_c = ev_accept.clone();
                        std::thread::spawn(move || {
                            handle_host_client_connection(stream, stop_c, shared_c, ev_c);
                        });
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(25));
                    }
                    Err(_) => {
                        std::thread::sleep(Duration::from_millis(50));
                    }
                }
            }
        });

        self.stop_flag = stop;
        self.event_rx = Some(ev_rx);
        self.host_shared = Some(shared);
        self.role = CoopRole::Host { port: actual_port };
        self.local_player_id = 1;
        self.status_banner = format!("CO-OP HOST :{actual_port}");
        self.push_chat(
            "CO-OP",
            format!("HOSTING ON PORT {actual_port}! SHARE YOUR LAN/VPN IP"),
            true,
        );
        Ok(actual_port)
    }

    /// Conecta a um Host Co-op via IP:Porta (ex: `26.x.x.x:7777` no Radmin VPN ou `127.0.0.1:7777`).
    pub fn connect_client(
        &mut self,
        raw_addr: &str,
        name: String,
        class: HeroClass,
        appearance: HeroAppearance,
        weapon_tier: u8,
    ) -> Result<(), String> {
        self.stop();
        let clean = raw_addr.trim();
        let full_addr = if clean.contains(':') {
            clean.to_string()
        } else {
            format!("{clean}:{}", net_proto::DEFAULT_COOP_PORT)
        };
        let sock_addr: SocketAddr = full_addr
            .to_socket_addrs()
            .map_err(|_| format!("INVALID ADDRESS: {full_addr}"))?
            .next()
            .ok_or_else(|| format!("CANNOT RESOLVE: {full_addr}"))?;

        let mut stream = TcpStream::connect_timeout(&sock_addr, Duration::from_secs(4))
            .map_err(|e| format!("CONNECTION FAILED: {e}"))?;
        let _ = stream.set_nodelay(true);
        let _ = stream.set_read_timeout(Some(Duration::from_millis(200)));

        // Envia pacote Join imediatamente!
        write_packet(
            &mut stream,
            &ClientMessage::Join {
                name,
                class,
                appearance,
                weapon_tier,
            },
        )
        .map_err(|e| format!("HANDSHAKE FAILED: {e}"))?;

        let mut write_stream = stream
            .try_clone()
            .map_err(|e| format!("STREAM CLONE FAILED: {e}"))?;
        let stop = Arc::new(AtomicBool::new(false));
        let (ev_tx, ev_rx) = unbounded::<CoopEvent>();
        let (out_tx, out_rx) = unbounded::<ClientMessage>();

        // Thread de escrita
        let stop_w = stop.clone();
        std::thread::spawn(move || {
            while !stop_w.load(Ordering::Relaxed) {
                match out_rx.recv_timeout(Duration::from_millis(120)) {
                    Ok(msg) => {
                        if write_packet(&mut write_stream, &msg).is_err() {
                            break;
                        }
                    }
                    Err(crossbeam_channel::RecvTimeoutError::Timeout) => {}
                    Err(crossbeam_channel::RecvTimeoutError::Disconnected) => break,
                }
            }
        });

        // Thread de leitura
        let stop_r = stop.clone();
        std::thread::spawn(move || {
            while !stop_r.load(Ordering::Relaxed) {
                match read_packet::<ServerMessage, _>(&mut stream) {
                    Ok(msg) => {
                        if ev_tx.send(CoopEvent::ClientServerMsg(msg)).is_err() {
                            break;
                        }
                    }
                    Err(ref e)
                        if matches!(
                            e.kind(),
                            std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                        ) => {}
                    Err(e) => {
                        if !stop_r.load(Ordering::Relaxed) {
                            let _ = ev_tx.send(CoopEvent::ClientDisconnected(e.to_string()));
                        }
                        break;
                    }
                }
            }
        });

        self.stop_flag = stop;
        self.event_rx = Some(ev_rx);
        self.client_tx = Some(out_tx);
        self.role = CoopRole::Client {
            addr: full_addr.clone(),
        };
        self.status_banner = format!("CO-OP CLIENT {full_addr}");
        self.push_chat("CO-OP", format!("CONNECTED TO {full_addr}!"), true);
        Ok(())
    }

    pub fn poll_events(&self) -> Vec<CoopEvent> {
        let mut out = Vec::new();
        if let Some(rx) = &self.event_rx {
            while let Ok(ev) = rx.try_recv() {
                out.push(ev);
            }
        }
        out
    }

    /// Atualiza estado de mundo que o Host entrega a futuros clientes no Join.
    pub fn update_host_snapshot_state(
        &self,
        day_time: f32,
        weather_mode: u8,
        weapon_tier: u8,
        new_edit: Option<VoxelEdit>,
        new_chest: Option<(i32, i32, i32)>,
    ) {
        if let Some(sh) = &self.host_shared {
            if let Ok(mut g) = sh.lock() {
                g.snapshot.day_time = day_time;
                g.snapshot.weather_mode = weather_mode;
                g.snapshot.host_weapon_tier = weapon_tier;
                if let Some(ed) = new_edit {
                    if let Some(existing) = g
                        .snapshot
                        .block_edits
                        .iter_mut()
                        .find(|e| e.0 == ed.wx && e.1 == ed.wy && e.2 == ed.wz)
                    {
                        existing.3 = ed.block_id;
                    } else {
                        g.snapshot.block_edits.push((ed.wx, ed.wy, ed.wz, ed.block_id));
                    }
                }
                if let Some(ck) = new_chest {
                    if !g.snapshot.opened_chests.contains(&ck) {
                        g.snapshot.opened_chests.push(ck);
                    }
                }
            }
        }
    }

    /// Host: envia mensagem para todos os clients conectados (ou exceto um ID).
    pub fn host_broadcast(&self, msg: ServerMessage, except_id: Option<u32>) {
        if let Some(sh) = &self.host_shared {
            if let Ok(g) = sh.lock() {
                for c in &g.clients {
                    if except_id != Some(c.id) {
                        let _ = c.tx.send(msg.clone());
                    }
                }
            }
        }
    }

    /// Client: envia mensagem para o Host.
    pub fn client_send(&self, msg: ClientMessage) {
        if let Some(tx) = &self.client_tx {
            let _ = tx.send(msg);
        }
    }

    pub fn peer_hud_list(&self) -> Vec<(String, Vec3, f32, f32)> {
        self.peers
            .values()
            .map(|p| (p.name.clone(), p.state.position, p.hp, p.max_hp))
            .collect()
    }

    pub fn peer_map_list(&self) -> Vec<(String, Vec3)> {
        self.peers
            .values()
            .map(|p| (p.name.clone(), p.state.position))
            .collect()
    }

    pub fn hud_badge(&self) -> Option<String> {
        match &self.role {
            CoopRole::Offline => None,
            CoopRole::Host { port } => Some(format!("CO-OP HOST :{port} | {}P", self.player_count())),
            CoopRole::Client { .. } => Some(format!("CO-OP LIVE | {}P", self.player_count())),
        }
    }

    /// Renderiza todos os parceiros remotos usando o rig micro-voxel articulado completo!
    pub fn append_peers_to_mesh(
        &self,
        verts: &mut Vec<EntityVertex>,
        indices: &mut Vec<u32>,
        dummy_block: &BlockInfo,
        time_sec: f32,
    ) {
        for peer in self.peers.values() {
            let (pv, pi) = build_player_and_gizmos_mesh(
                &peer.state,
                peer.class,
                peer.appearance,
                HeldTool::ClassWeapon(peer.weapon_tier),
                dummy_block,
                None,
                time_sec,
            );
            let base = verts.len() as u32;
            verts.extend_from_slice(&pv);
            indices.extend(pi.into_iter().map(|idx| base + idx));
        }
    }
}

fn handle_host_client_connection(
    mut stream: TcpStream,
    stop: Arc<AtomicBool>,
    shared: Arc<Mutex<HostShared>>,
    ev_tx: Sender<CoopEvent>,
) {
    // 1) Aguarda pacote Join (até 4s)
    let join_msg = {
        let mut got = None;
        for _ in 0..16 {
            if stop.load(Ordering::Relaxed) {
                return;
            }
            match read_packet::<ClientMessage, _>(&mut stream) {
                Ok(m) => {
                    got = Some(m);
                    break;
                }
                Err(ref e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) => {}
                Err(_) => return,
            }
        }
        got
    };

    let Some(ClientMessage::Join {
        name,
        class,
        appearance,
        weapon_tier,
    }) = join_msg
    else {
        return;
    };

    let Ok(mut write_stream) = stream.try_clone() else {
        return;
    };
    let (out_tx, out_rx) = unbounded::<ServerMessage>();

    // 2) Registra cliente e envia Welcome + lista de peers atuais (incluindo o Host ID 1!)
    let client_id = {
        let Ok(mut g) = shared.lock() else {
            return;
        };
        if g.clients.len() >= 3 {
            // Máximo 4 jogadores (1 Host + 3 Clients)
            return;
        }
        let id = g.next_id;
        g.next_id += 1;

        let welcome = ServerMessage::Welcome {
            player_id: id,
            world_name: g.snapshot.world_name.clone(),
            world_config: g.snapshot.world_config.clone(),
            day_time: g.snapshot.day_time,
            weather_mode: g.snapshot.weather_mode,
            initial_edits: g.snapshot.block_edits.clone(),
            opened_chests: g.snapshot.opened_chests.clone(),
        };
        let _ = out_tx.send(welcome);

        // Informa ao novo client quem é o Host (ID 1)
        let _ = out_tx.send(ServerMessage::PeerJoined {
            id: 1,
            name: g.snapshot.host_name.clone(),
            class: g.snapshot.host_class,
            appearance: g.snapshot.host_appearance,
            weapon_tier: g.snapshot.host_weapon_tier,
        });

        // Informa os outros clients já conectados e anuncia o novo client para eles!
        let join_announce = ServerMessage::PeerJoined {
            id,
            name: name.clone(),
            class,
            appearance,
            weapon_tier,
        };
        for existing in &g.clients {
            let _ = out_tx.send(ServerMessage::PeerJoined {
                id: existing.id,
                name: existing.name.clone(),
                class: existing.class,
                appearance: existing.appearance,
                weapon_tier: existing.weapon_tier,
            });
            let _ = existing.tx.send(join_announce.clone());
        }

        g.clients.push(ConnectedClient {
            id,
            tx: out_tx.clone(),
            name: name.clone(),
            class,
            appearance,
            weapon_tier,
        });
        id
    };

    let _ = ev_tx.send(CoopEvent::HostClientJoined {
        id: client_id,
        name: name.clone(),
        class,
        appearance,
        weapon_tier,
    });

    // Thread de escrita deste cliente
    let stop_w = stop.clone();
    std::thread::spawn(move || {
        while !stop_w.load(Ordering::Relaxed) {
            match out_rx.recv_timeout(Duration::from_millis(120)) {
                Ok(msg) => {
                    if write_packet(&mut write_stream, &msg).is_err() {
                        break;
                    }
                }
                Err(crossbeam_channel::RecvTimeoutError::Timeout) => {}
                Err(crossbeam_channel::RecvTimeoutError::Disconnected) => break,
            }
        }
    });

    // Loop de leitura deste cliente
    while !stop.load(Ordering::Relaxed) {
        match read_packet::<ClientMessage, _>(&mut stream) {
            Ok(msg) => {
                if ev_tx
                    .send(CoopEvent::HostClientMsg {
                        from_id: client_id,
                        from_name: name.clone(),
                        msg,
                    })
                    .is_err()
                {
                    break;
                }
            }
            Err(ref e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) => {}
            Err(_) => break,
        }
    }

    // 3) Desconexão limpa
    if let Ok(mut g) = shared.lock() {
        g.clients.retain(|c| c.id != client_id);
        for c in &g.clients {
            let _ = c.tx.send(ServerMessage::PeerLeft { id: client_id });
        }
    }
    let _ = ev_tx.send(CoopEvent::HostClientLeft {
        id: client_id,
        name,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn localhost_tcp_host_client_coop_sync_roundtrip() {
        let mut host = CoopManager::new();
        let snap = HostJoinSnapshot {
            world_name: "COOP REALM".to_string(),
            world_config: WorldConfig {
                seed: 7777,
                hardmode: false,
                ..Default::default()
            },
            day_time: 0.35,
            weather_mode: 1,
            block_edits: vec![(4, 18, -2, 12)],
            opened_chests: vec![(10, 14, 10)],
            host_name: "HOST".to_string(),
            host_class: HeroClass::Mage,
            host_appearance: HeroAppearance::default(),
            host_weapon_tier: 2,
        };
        let port = host.start_host(0, snap).expect("host bind must succeed");
        assert!(port > 0);

        let mut client = CoopManager::new();
        client
            .connect_client(
                &format!("127.0.0.1:{port}"),
                "GUEST".to_string(),
                HeroClass::Warrior,
                HeroAppearance::default(),
                1,
            )
            .expect("client TCP connect must succeed");

        // 1) Aguarda handshake Welcome + PeerJoined (até 1.5s)
        let mut client_got_welcome = false;
        let mut client_saw_host = false;
        let mut host_saw_client = false;
        for _ in 0..50 {
            for ev in host.poll_events() {
                if let CoopEvent::HostClientJoined { name, .. } = ev {
                    assert_eq!(name, "GUEST");
                    host_saw_client = true;
                }
            }
            for ev in client.poll_events() {
                if let CoopEvent::ClientServerMsg(msg) = ev {
                    match msg {
                        ServerMessage::Welcome {
                            world_config,
                            initial_edits,
                            opened_chests,
                            ..
                        } => {
                            assert_eq!(world_config.seed, 7777);
                            assert_eq!(initial_edits, vec![(4, 18, -2, 12)]);
                            assert_eq!(opened_chests, vec![(10, 14, 10)]);
                            client_got_welcome = true;
                        }
                        ServerMessage::PeerJoined { id, name, .. } => {
                            assert_eq!(id, 1);
                            assert_eq!(name, "HOST");
                            client_saw_host = true;
                        }
                        _ => {}
                    }
                }
            }
            if client_got_welcome && client_saw_host && host_saw_client {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(client_got_welcome, "client must receive Welcome with initial edits");
        assert!(client_saw_host, "client must see Host PeerJoined");
        assert!(host_saw_client, "host must receive HostClientJoined");

        // 2) Client envia VoxelEdit e Chat -> Host recebe e faz broadcast de volta!
        let edit = VoxelEdit {
            wx: 15,
            wy: 22,
            wz: -9,
            block_id: 5,
        };
        client.client_send(ClientMessage::RequestVoxelEdit(edit));
        client.client_send(ClientMessage::Chat("BORA MATAR O BOSS!".to_string()));

        let mut host_got_edit = false;
        let mut client_got_chat = false;
        for _ in 0..50 {
            for ev in host.poll_events() {
                if let CoopEvent::HostClientMsg { from_name, msg, .. } = ev {
                    match msg {
                        ClientMessage::RequestVoxelEdit(ed) => {
                            assert_eq!(ed, edit);
                            host_got_edit = true;
                            host.host_broadcast(ServerMessage::BroadcastVoxelEdit(ed), None);
                        }
                        ClientMessage::Chat(txt) => {
                            host.host_broadcast(
                                ServerMessage::BroadcastChat {
                                    sender: from_name,
                                    text: txt,
                                },
                                None,
                            );
                        }
                        _ => {}
                    }
                }
            }
            for ev in client.poll_events() {
                if let CoopEvent::ClientServerMsg(ServerMessage::BroadcastChat { sender, text }) = ev {
                    assert_eq!(sender, "GUEST");
                    assert_eq!(text, "BORA MATAR O BOSS!");
                    client_got_chat = true;
                }
            }
            if host_got_edit && client_got_chat {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(host_got_edit, "host must receive client VoxelEdit");
        assert!(client_got_chat, "client must receive broadcasted chat");

        client.stop();
        host.stop();
    }
}
