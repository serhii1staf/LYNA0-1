use super::*;
use serde::Deserialize;
use serde_json::json;
use std::{
    sync::mpsc::{sync_channel, Receiver, SyncSender, TryRecvError},
    thread,
};
use tungstenite::{connect, stream::MaybeTlsStream, Message};
pub const SERVER: &str = "wss://laguna-rooms-lyna01.odi44972.workers.dev/api/sea";
pub const HERO: [&str; 7] = [
    "Губка Боб",
    "Патрик",
    "Сквидвард",
    "Мистер Крабс",
    "Сэнди",
    "Гэри",
    "Планктон",
];
#[derive(Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Player {
    pub deck: Option<[f32; 5]>,
    pub gate: usize,
    pub best: u32,
    pub owner: bool,
    pub slot: usize,
    pub id: String,
    pub name: String,
    pub a: usize,
    pub seat: i32,
    pub body: [f32; 9],
    pub ping: u32,
    pub score: u32,
    pub em: u8,
    pub et: f32,
    pub act: u8,
    pub wind: f32,
}
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Snapshot {
    name: String,
    ms: u32,
    nonce: String,
    fleet: [[f32; 4]; 3],
    t: String,
    id: String,
    players: Vec<Player>,
    boat: [f32; 4],
    echo: u64,
    position: usize,
    room: String,
    k: u8,
    o: [f32; 3],
    v: [f32; 3],
}
pub struct Peer {
    pub local: Option<[f32; 5]>,
    pub p: Player,
    pub pose: [f32; 9],
}
pub enum Cmd {
    Motion(Player, [f32; 4]),
    Seat(bool, usize),
    Summon(String),
    Fire(u8, [f32; 3], [f32; 3]),
    Close,
}
struct Link {
    tx: SyncSender<Cmd>,
    rx: Receiver<Snapshot>,
}
pub struct Session {
    pub steer: [f32; 3],
    goals: [Vec4; 3],
    pub fleet: [Vec4; 3],
    pub slot: usize,
    pub owner: bool,
    pub leaving: bool,
    pub name: String,
    pub room: String,
    pub status: String,
    pub queue: usize,
    pub code: String,
    pub score: u32,
    pub auto: bool,
    pub joined: bool,
    pub board: bool,
    pub editing: usize,
    pub ping: u32,
    pub seat: i32,
    pub others: Vec<Peer>,
    pub boat: Vec4,
    pub flash: f32,
    link: Option<Link>,
    last: Instant,
    refresh: Instant,
    saved: String,
}
impl Default for Session {
    fn default() -> Self {
        Self {
            name: String::new(),
            goals: harbor::FLEET,
            steer: [0.; 3],
            fleet: harbor::FLEET,
            slot: 0,
            owner: false,
            leaving: false,
            room: "LAGUNA".into(),
            queue: 0,
            code: String::new(),
            score: 0,
            auto: false,
            status: "Одиночная игра".into(),
            joined: false,
            board: false,
            editing: 0,
            ping: 0,
            seat: -1,
            others: vec![],
            boat: vec4(9., -11., 2.36, 0.),
            flash: 0.,
            link: None,
            last: Instant::now(),
            refresh: Instant::now(),
            saved: String::new(),
        }
    }
}
fn wrap(v: f32) -> f32 {
    (v + PI).rem_euclid(TAU) - PI
}
fn exchange(
    name: String,
    mut room: String,
    mut auto: bool,
    rx: Receiver<Cmd>,
    tx: SyncSender<Snapshot>,
) {
    let status = |msg: &str| {
        tx.try_send(Snapshot {
            t: msg.into(),
            ..Default::default()
        })
        .is_ok()
    };
    let mut current = Player {
        seat: -1,
        ..Default::default()
    };
    let mut boat = [9., -11., 2.36, 0.];
    let mut ride = false;
    let mut restore_slot = 0;
    let clock = Instant::now();
    let mut failures = 0;
    loop {
        if failures > 0 {
            if failures >= 6 {
                status("offline");
                return;
            }
            if !status("retry") {
                return;
            }
            thread::sleep(Duration::from_millis(420 * failures));
        }
        failures += 1;
        let Ok((mut socket, _)) = connect(if failures % 2 == 1 {
            SERVER
        } else {
            "wss://laguna-archipelago-ws.vercel.app/api/sea"
        }) else {
            continue;
        };
        let tcp = match socket.get_mut() {
            MaybeTlsStream::Plain(t) => t,
            MaybeTlsStream::NativeTls(t) => t.get_mut(),
            _ => return,
        };
        tcp.set_read_timeout(Some(Duration::from_millis(18))).ok();
        tcp.set_write_timeout(Some(Duration::from_secs(2))).ok();
        tcp.set_nodelay(true).ok();
        if socket
            .send(Message::text(
                json!({"t":"join","v":5,"name":name,"room":room,"auto":auto}).to_string(),
            ))
            .is_err()
        {
            continue;
        }
        let mut last = Instant::now() - Duration::from_secs(1);
        let mut seen = Instant::now();
        let mut restore = ride;
        let mut rtt = 0;
        loop {
            loop {
                match rx.try_recv() {
                    Ok(Cmd::Close) | Err(TryRecvError::Disconnected) => {
                        socket.close(None).ok();
                        return;
                    }
                    Ok(Cmd::Motion(p, b)) => {
                        current = p;
                        boat = b;
                    }
                    Ok(Cmd::Fire(k, o, v)) => {
                        let _ = socket.send(Message::text(
                            json!({"t":"fire","k":k,"o":o,"v":v}).to_string(),
                        ));
                    }
                    Ok(Cmd::Summon(id)) => {
                        let _ = socket
                            .send(Message::text(json!({"t":"summon","target":id}).to_string()));
                    }
                    Ok(Cmd::Seat(on, slot)) => {
                        restore = false;
                        let _ = socket.send(Message::text(
                            json!({"t":"seat","on":on,"slot":slot}).to_string(),
                        ));
                    }
                    Err(TryRecvError::Empty) => break,
                }
            }
            if seen.elapsed() > Duration::from_secs(7) {
                break;
            }
            if last.elapsed() >= Duration::from_millis(48) {
                let msg = json!({"t":"move","n":clock.elapsed().as_millis() as u64+1,"a":current.a,"em":current.em,"et":current.et,"act":current.act,"wind":current.wind,"deck":current.deck,"body":current.body,"boat":boat,"ping":rtt});
                if socket.send(Message::text(msg.to_string())).is_err() {
                    break;
                }
                last = Instant::now()
            }
            match socket.read() {
                Ok(Message::Text(raw)) => {
                    if raw.len() > 32768 {
                        break;
                    }
                    let Ok(mut world) = serde_json::from_str::<Snapshot>(&raw) else {
                        break;
                    };
                    seen = Instant::now();
                    failures = 0;
                    if world.t == "challenge" {
                        if let Some(signature) = owner::proof(&world.nonce) {
                            let _ = socket.send(Message::text(
                                json!({"t":"proof","signature":signature}).to_string(),
                            ));
                        }
                        continue;
                    }
                    if world.t == "full" {
                        status("full");
                        return;
                    }
                    if !world.room.is_empty() && matches!(world.t.as_str(), "world" | "queue") {
                        auto = false;
                        room.clone_from(&world.room)
                    }
                    if world.t == "world" {
                        if world.players.len() > 15 {
                            break;
                        }
                        if restore {
                            restore = false;
                            let _ = socket.send(Message::text(
                                json!({"t":"seat","on":true,"slot":restore_slot}).to_string(),
                            ));
                            continue;
                        }
                        if world.echo > 0 {
                            let ms = (clock.elapsed().as_millis() as u64 + 1)
                                .saturating_sub(world.echo)
                                .min(9999);
                            rtt = if rtt == 0 { ms } else { (rtt * 3 + ms) / 4 };
                        }
                        world.echo = rtt;
                        if let Some(p) = world.players.iter().find(|p| p.id == world.id) {
                            ride = p.seat >= 0;
                            restore_slot = p.slot
                        }
                    }
                    if let Err(std::sync::mpsc::TrySendError::Disconnected(_)) = tx.try_send(world)
                    {
                        return;
                    }
                }
                Ok(Message::Close(_)) => break,
                Err(tungstenite::Error::Io(e))
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) =>
                {
                    ()
                }
                Err(_) => break,
                _ => (),
            }
        }
    }
}
impl Session {
    pub fn active(&self) -> bool {
        self.link.is_some()
    }
    pub fn disconnect(&mut self) {
        if let Some(link) = self.link.take() {
            let _ = link.tx.try_send(Cmd::Close);
        }
        self.joined = false;
        self.owner = false;
        self.leaving = false;
        self.queue = 0;
        self.score = 0;
        self.code.clear();
        self.others.clear();
        self.ping = 0;
        self.seat = -1;
        self.status = "Одиночная игра".into();
    }
    pub fn start(&mut self) {
        self.disconnect();
        self.name = self.name.trim().to_string();
        if self.name.is_empty() {
            self.status = "Введите имя игрока".into();
            self.edit(1);
            return;
        }
        if !self.auto && self.room.len() < 3 {
            self.status = "Код от 3 до 14 знаков".into();
            self.edit(2);
            return;
        }
        self.status = "Соединение…".into();
        let (send, rx) = sync_channel(12);
        let (tx, recv) = sync_channel(6);
        self.link = Some(Link { tx: send, rx: recv });
        let (n, r) = (self.name.clone(), self.room.clone());
        let auto = self.auto;
        let r = if auto { "BAY01".to_string() } else { r };
        thread::spawn(move || exchange(n, r, auto, rx, tx));
    }
    pub fn edit(&mut self, i: usize) {
        self.editing = i;
        let t = if i == 1 {
            &mut self.name
        } else {
            &mut self.room
        };
        self.saved = std::mem::take(t)
    }
    pub fn finish(&mut self, keep: bool) {
        let t = if self.editing == 1 {
            &mut self.name
        } else {
            &mut self.room
        };
        if !keep || t.trim().is_empty() {
            *t = self.saved.clone()
        }
        self.editing = 0
    }
    pub fn character(&mut self, c: char) {
        if self.editing == 1
            && self.name.chars().count() < 16
            && (c.is_alphanumeric() || " _-".contains(c))
        {
            self.name.push(c)
        }
        if self.editing == 2 && self.room.len() < 14 && c.is_ascii_alphanumeric() {
            self.room.push(c.to_ascii_uppercase())
        }
    }
    pub fn fire(&self, k: u8, o: Vec3, v: Vec3) {
        if let Some(l) = &self.link {
            let _ = l.tx.try_send(Cmd::Fire(k, o.to_array(), v.to_array()));
        }
    }
    pub fn summon(&self, id: String) {
        if self.owner {
            if let Some(l) = &self.link {
                let _ = l.tx.try_send(Cmd::Summon(id));
            }
        }
    }
    pub fn seat_cmd(&self, on: bool) {
        self.seat_at(on, self.slot)
    }
    pub fn seat_at(&self, on: bool, slot: usize) {
        if let Some(l) = &self.link {
            let _ = l.tx.try_send(Cmd::Seat(on, slot));
        }
    }
    pub fn profile(&self) {
        let _ = std::fs::write("player.txt", format!("{}\n{}", self.name, self.room));
    }
    pub fn load(&mut self) {
        if let Ok(text) = std::fs::read_to_string("player.txt") {
            let mut it = text.lines();
            self.name = it
                .next()
                .unwrap_or("")
                .chars()
                .filter(|c| c.is_alphanumeric() || " _-".contains(*c))
                .take(16)
                .collect();
            if let Some(v) = it.next() {
                if (3..=14).contains(&v.len()) && v.chars().all(|c| c.is_ascii_alphanumeric()) {
                    self.room = v.to_ascii_uppercase()
                }
            }
        }
    }
}
pub fn seat_position(i: i32) -> Vec3 {
    vec3(
        if i == 1 || i == 3 { 0.709 } else { -0.709 },
        1.518,
        if i > 1 { 1.81 } else { 0.44 },
    )
}
impl Game {
    pub fn steering(&self, i: usize) -> f32 {
        if self.net.joined && (i != self.net.slot || self.net.seat != 0) {
            self.net.steer[i]
        } else if i == self.net.slot {
            self.rudder
        } else {
            0.
        }
    }
    pub fn multiplayer(&mut self, dt: f32) {
        self.net.flash = (self.net.flash - dt).max(0.);
        if !self.net.active() {
            return;
        }
        if self.net.last.elapsed().as_millis() > 29 {
            let origin = if self.play.planted && !self.riding && !self.swim {
                self.feet + Vec3::Y * (1.685 - 0.55 * self.duck)
            } else {
                self.eye
            };
            let player = Player {
                deck: self.deck_pose(),
                a: self.avatar,
                em: self.play.em,
                et: self.play.et,
                act: self.play.act,
                wind: self.play.wind,
                body: [
                    origin.x,
                    origin.y,
                    origin.z,
                    play::face(self),
                    self.pitch,
                    self.step,
                    self.stride,
                    self.duck,
                    if self.swim { 1. } else { 0. },
                ],
                ..Default::default()
            };
            if let Some(link) = &self.net.link {
                let _ = link.tx.try_send(Cmd::Motion(player, self.ship.to_array()));
            }
            self.net.last = Instant::now()
        }
        while let Some(w) = self.net.link.as_ref().and_then(|l| l.rx.try_recv().ok()) {
            let before = (self.net.joined, self.net.others.len(), self.net.seat);
            match w.t.as_str() {
                "queue" => {
                    self.net.owner = false;
                    if self.net.queue != w.position || self.net.joined {
                        self.net.joined = false;
                        self.net.queue = w.position;
                        self.net.code = w.room;
                        self.net.others.clear();
                        self.net.seat = -1;
                        self.net.status = format!("Очередь  ·  № {}", w.position);
                        self.menu_dirty = true
                    }
                }
                "finish" => {
                    self.toast(format!(
                        "Финиш   ·   {}     {:0.2} с",
                        w.name,
                        w.ms as f32 * 0.001
                    ));
                }
                "warp" => {
                    let to = Vec3::from_array(w.o);
                    self.riding = false;
                    self.net.seat = -1;
                    self.relocate(to + vec3(1.55, -1.55, 0.));
                    self.toast("Владелец позвал вас к себе".into());
                }
                "summoned" => {
                    self.toast("Игрок перемещён".into());
                }
                "fire" => {
                    if (1..=2).contains(&w.k) {
                        self.play
                            .spawn(w.k, Vec3::from_array(w.o), Vec3::from_array(w.v), false);
                    }
                }
                "world" => {
                    let Some(me) = w.players.iter().find(|p| p.id == w.id) else {
                        continue;
                    };
                    // A pre-teleport snapshot can arrive while the request to leave the boat is in flight.
                    if me.seat < 0 {
                        self.net.leaving = false;
                    }
                    let seat = if self.net.leaving { -1 } else { me.seat };
                    if self.auto && w.players.len() > 8 {
                        self.scale = self.scale.min(0.88);
                    }
                    if !self.net.joined {
                        self.net.code = w.room;
                        self.net.queue = 0;
                        self.toast(format!("В игре   ·   {}", self.net.code));
                    }
                    if self.net.score != me.score || self.helm.best != me.best {
                        self.menu_dirty = true
                    }
                    self.net.score = me.score;
                    self.net.ping = w.echo as u32;
                    let first = !self.net.joined;
                    if self.net.owner != me.owner {
                        self.menu_dirty = true
                    }
                    self.net.owner = me.owner;
                    let rider = if seat > 0 {
                        w.players
                            .iter()
                            .find(|p| p.slot == me.slot && p.seat == 0)
                            .unwrap_or(me)
                    } else {
                        me
                    };
                    let next = rider.gate.min(6);
                    if self.helm.gate != next {
                        if next == 1 {
                            self.helm.start = self.time
                        }
                        self.helm.gate = next;
                        self.fx = 10;
                        self.menu_dirty = true
                    }
                    self.helm.best = me.best;
                    if seat >= 0 {
                        self.deck = None;
                        self.helm.fly = false
                    }
                    if seat >= 0 && self.net.slot != me.slot.min(2) {
                        self.net.slot = me.slot.min(2);
                        self.trail.fill(Vec4::ZERO);
                    }
                    for (j, entry) in w.fleet.into_iter().enumerate() {
                        let mut b = Vec4::from_array(entry);
                        let prev = self.net.fleet[j];
                        b.z = prev.z + wrap(b.z - prev.z);
                        self.net.goals[j] = b;
                        if first || prev.xy().distance(b.xy()) > 6. {
                            self.net.fleet[j] = b
                        }
                        if j == self.net.slot {
                            self.net.boat = b;
                        }
                    }
                    if !self.net.joined || (seat >= 0 && self.net.seat != seat) {
                        self.ship = self.net.boat
                    }
                    self.net.joined = true;
                    self.net.seat = seat;
                    if seat >= 0 && !self.riding {
                        self.from = self.eye;
                        self.riding = true;
                        self.swim = false;
                        self.chase = true;
                        self.zoom = 1.;
                        self.transit = 0.86;
                        self.duck = 0.;
                        self.yaw = self.ship.z;
                        self.pitch = -0.226;
                        self.vel = Vec3::ZERO;
                    } else if seat < 0 && self.riding {
                        self.transit = 0.;
                        self.local_board()
                    }
                    self.net
                        .others
                        .retain(|q| w.players.iter().any(|p| p.id == q.p.id));
                    for p in w.players {
                        if p.id == w.id {
                            continue;
                        }
                        if let Some(q) = self.net.others.iter_mut().find(|q| q.p.id == p.id) {
                            q.p = p;
                        } else {
                            self.net.others.push(Peer {
                                local: p.deck,
                                pose: p.body,
                                p,
                            })
                        }
                    }
                    if self.net.flash <= 0. {
                        self.net.status =
                            format!("{}  ·  {} / 15", self.net.code, self.net.others.len() + 1)
                    }
                }
                "busy" => {
                    self.net.status = "Катер занят".into();
                    self.toast("Кресла заняты    ·    X  Встать на палубу".into());
                    self.net.flash = 3.;
                    self.menu_dirty = true
                }
                "full" | "offline" => {
                    self.net.disconnect();
                    self.net.status = if w.t == "full" {
                        "Сервер переполнен"
                    } else {
                        "Нет связи с сервером"
                    }
                    .into();
                    self.menu_dirty = true
                }
                "retry" => {
                    self.net.owner = false;
                    self.net.status = "Восстанавливаем связь…".into();
                    self.menu_dirty = true
                }
                _ => (),
            }
            if before != (self.net.joined, self.net.others.len(), self.net.seat) {
                self.menu_dirty = true
            }
        }
        if !self.net.joined {
            return;
        }
        let alpha = 1. - (-dt * 16.).exp();
        // Reconstruct the remote wheel from interpolated yaw, using the driver's turn rate.
        for j in 0..3 {
            let boat = self.ship_at(j);
            let yaw = wrap(self.net.goals[j].z - boat.z) * alpha;
            let rate = (0.21 + 0.98 * smooth(0.1, 6., boat.w.abs()))
                * if boat.w < -0.2 { -1. } else { 1. };
            let target = if j == self.net.slot && self.net.seat == 0 {
                self.rudder
            } else {
                (yaw / (dt.max(0.001) * rate)).clamp(-1., 1.)
            };
            self.net.steer[j] += (target - self.net.steer[j]) * (1. - (-dt * 13.).exp());
        }
        for j in 0..3 {
            if self.net.slot == j {
                continue;
            }
            let mut g = self.net.goals[j];
            let offset = forward(g.z) * g.w * (0.083 + self.net.ping as f32 * 0.0005).min(0.2);
            g.x += offset.x;
            g.y += offset.z;
            let b = self.net.fleet[j];
            g.z = b.z + wrap(g.z - b.z);
            self.net.fleet[j] = b.lerp(g, alpha);
        }
        if self.net.seat != 0 {
            let mut b = self.net.boat;
            b.z = self.ship.z + wrap(b.z - self.ship.z);
            // Compensate for interpolation and the trip via the relay.
            let lead = (0.083 + self.net.ping as f32 * 0.0005).min(0.2);
            let ahead = forward(b.z) * b.w * lead;
            b.x += ahead.x;
            b.y += ahead.z;
            let next = if self.ship.xy().distance(b.xy()) > 7. {
                b
            } else {
                self.ship.lerp(b, alpha)
            };
            if self.riding {
                if self.chase == self.helm.orbit {
                    self.yaw += next.z - self.ship.z
                }
            }
            self.ship = next;
            if self.riding && self.pause {
                self.eye = self.seat()
            }
        }
        self.carry();
        for q in &mut self.net.others {
            q.local = match (q.local, q.p.deck) {
                (Some(mut a), Some(b)) if a[0] == b[0] => {
                    for k in 1..=4 {
                        a[k] += alpha
                            * if k == 4 {
                                wrap(b[k] - a[k])
                            } else {
                                b[k] - a[k]
                            }
                    }
                    Some(a)
                }
                _ => q.p.deck,
            };
            if q.p.em > 0 {
                q.p.et += dt
            }
            let snap = (q.pose[0] - q.p.body[0]).abs() + (q.pose[2] - q.p.body[2]).abs() > 8.;
            for i in 0..9 {
                let mut d = q.p.body[i] - q.pose[i];
                if i == 3 || i == 5 {
                    d = wrap(d)
                }
                q.pose[i] += d * if snap { 1. } else { alpha };
            }
        }
        if self.net.refresh.elapsed().as_millis() > 695
            && (self.net.board || (self.pause && self.page >= 4))
        {
            self.menu_dirty = true;
            self.net.refresh = Instant::now()
        }
    }
}
// A cached mesh is relative to its own coordinate frame. The instance transform still updates every frame.
pub struct Actor {
    gpu: gpu::Gpu,
    id: String,
    avatar: usize,
    seat: i32,
    last: Instant,
    visible: bool,
    center: Vec3,
}
impl Actor {
    pub unsafe fn new() -> Self {
        Self {
            gpu: gpu::Gpu::new(&Mesh::default()),
            id: String::new(),
            avatar: usize::MAX,
            seat: -2,
            last: Instant::now(),
            visible: false,
            center: Vec3::ZERO,
        }
    }
    pub unsafe fn draw(&self, vp: Mat4) {
        if self.visible && render::in_view(vp, self.center, 2.21) {
            self.gpu.draw(1)
        }
    }
    pub unsafe fn update(&mut self, s: &Game, peer: Option<&Peer>) {
        self.visible = false;
        let Some(q) = peer else { return };
        let a = q.pose;
        let seated = q.p.seat >= 0;
        let standing = q.local.filter(|d| !seated && (0.0..=2.0).contains(&d[0]));
        let mut eye = vec3(a[0], a[1], a[2]);
        let mut yaw = a[3];
        if let Some(d) = standing {
            let slot = d[0] as usize;
            eye = s
                .vessel_at(slot)
                .tr
                .transform_point3(vec3(d[1], d[2], d[3]))
                + Vec3::Y * (1.685 - 0.55 * a[7]);
            yaw = s.ship_at(slot).z + d[4];
        }
        let transform = if seated {
            s.vessel_at(q.p.slot)
        } else {
            Ins::new(eye, -yaw, Vec3::ONE, Vec3::ONE)
        };
        let dist = transform.pos().distance_squared(s.eye);
        if dist > 90. * 90. {
            return;
        }
        self.visible = true;
        self.center = if seated {
            transform.tr.transform_point3(seat_position(q.p.seat))
        } else {
            eye - Vec3::Y * 0.81
        };
        self.gpu.set(&[transform]);
        let interval = if q.p.em > 0 || q.p.act > 0 {
            if dist < 144. {
                14
            } else {
                32
            }
        } else if q.p.seat == 0 && dist < 144. {
            24
        } else if seated && q.p.a <= 9 {
            215
        } else if dist > 35. * 35. {
            84
        } else if a[6] < 0.03 {
            42
        } else {
            15
        };
        if self.id == q.p.id
            && self.avatar == q.p.a
            && self.seat == q.p.seat
            && self.last.elapsed().as_millis() < interval
        {
            return;
        }
        self.id.clone_from(&q.p.id);
        self.avatar = q.p.a;
        self.seat = q.p.seat;
        self.last = Instant::now();
        let mut g = Game::new();
        g.time = s.time;
        g.play.em = q.p.em;
        g.play.et = q.p.et;
        g.play.act = q.p.act;
        g.play.wind = q.p.wind;
        g.hour = s.hour;
        g.ship = s.ship_at(q.p.slot);
        g.rudder = s.steering(q.p.slot.min(2));
        g.eye = Vec3::ZERO;
        g.yaw = 0.;
        g.pitch = a[4];
        g.step = a[5];
        g.stride = a[6];
        g.duck = a[7];
        g.swim = a[8] > 0.5;
        g.avatar = q.p.a.min(11);
        g.net.seat = q.p.seat;
        g.riding = seated;
        if seated {
            g.eye = g.seat();
            g.swim = false
        }
        let mut m = mesh::with_lod((!seated && dist > 6. * 6.) || dist > 10. * 10., || {
            body(&g, true)
        });
        if seated {
            let inv = transform.tr.inverse();
            for v in &mut m.v {
                let p = inv.transform_point3(Vec3::from_slice(&v[..3]));
                let n = inv.transform_vector3(Vec3::from_slice(&v[3..6]));
                v[..3].copy_from_slice(&p.to_array());
                v[3..6].copy_from_slice(&n.to_array())
            }
        }
        self.gpu.upload(&m)
    }
}
