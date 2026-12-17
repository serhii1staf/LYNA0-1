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
    pub p: Player,
    pub pose: [f32; 9],
}
pub enum Cmd {
    Motion(Player, [f32; 4]),
    Seat(bool),
    Fire(u8, [f32; 3], [f32; 3]),
    Close,
}
struct Link {
    tx: SyncSender<Cmd>,
    rx: Receiver<Snapshot>,
}
pub struct Session {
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
                json!({"t":"join","v":4,"name":name,"room":room,"auto":auto}).to_string(),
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
                    Ok(Cmd::Seat(on)) => {
                        restore = false;
                        let _ = socket.send(Message::text(json!({"t":"seat","on":on}).to_string()));
                    }
                    Err(TryRecvError::Empty) => break,
                }
            }
            if seen.elapsed() > Duration::from_secs(7) {
                break;
            }
            if last.elapsed() >= Duration::from_millis(48) {
                let msg = json!({"t":"move","n":clock.elapsed().as_millis() as u64+1,"a":current.a,"em":current.em,"et":current.et,"act":current.act,"wind":current.wind,"body":current.body,"boat":boat,"ping":rtt});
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
                            let _ = socket.send(Message::text(r#"{"t":"seat","on":true}"#));
                            continue;
                        }
                        if world.echo > 0 {
                            let ms = (clock.elapsed().as_millis() as u64 + 1)
                                .saturating_sub(world.echo)
                                .min(9999);
                            rtt = if rtt == 0 { ms } else { (rtt * 3 + ms) / 4 };
                        }
                        world.echo = rtt;
                        ride = world
                            .players
                            .iter()
                            .any(|p| p.id == world.id && p.seat >= 0)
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
    pub fn seat_cmd(&self, on: bool) {
        if let Some(l) = &self.link {
            let _ = l.tx.try_send(Cmd::Seat(on));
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
        if i == 1 || i == 3 { 0.538 } else { -0.49 },
        1.518,
        if i > 1 { 1.81 } else { 0.44 },
    )
}
impl Game {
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
                        self.scale = self.scale.min(1.);
                    }
                    if !self.net.joined {
                        self.net.code = w.room;
                        self.net.queue = 0;
                        self.toast(format!("В игре   ·   {}", self.net.code));
                    }
                    if self.net.score != me.score {
                        self.menu_dirty = true
                    }
                    self.net.score = me.score;
                    self.net.ping = w.echo as u32;
                    self.net.boat = Vec4::from_array(w.boat);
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
                            self.net.others.push(Peer { pose: p.body, p })
                        }
                    }
                    if self.net.flash <= 0. {
                        self.net.status =
                            format!("{}  ·  {} / 15", self.net.code, self.net.others.len() + 1)
                    }
                }
                "busy" => {
                    self.net.status = "Катер занят".into();
                    self.toast("Все четыре места заняты".into());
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
                self.yaw += next.z - self.ship.z
            }
            self.ship = next;
            if self.riding && self.pause {
                self.eye = self.seat()
            }
        }
        for q in &mut self.net.others {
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
        if self.net.refresh.elapsed().as_millis() > 430
            && (self.net.board || (self.pause && self.page == 4))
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
        }
    }
    pub unsafe fn draw(&self) {
        if self.visible {
            self.gpu.draw(1)
        }
    }
    pub unsafe fn update(&mut self, s: &Game, peer: Option<&Peer>) {
        self.visible = false;
        let Some(q) = peer else { return };
        let a = q.pose;
        let seated = q.p.seat >= 0;
        let eye = vec3(a[0], a[1], a[2]);
        let transform = if seated {
            vessel(s)
        } else {
            Ins::new(eye, -a[3], Vec3::ONE, Vec3::ONE)
        };
        let dist = transform.pos().distance_squared(s.eye);
        if dist > 90. * 90. {
            return;
        }
        self.visible = true;
        self.gpu.set(&[transform]);
        let interval = if q.p.em > 0 || q.p.act > 0 {
            if dist < 400. {
                14
            } else {
                32
            }
        } else if seated && q.p.a <= 9 {
            500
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
        g.ship = s.ship;
        g.rudder = s.rudder;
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
        let mut m = mesh::with_lod(!seated && dist > 8. * 8., || body(&g, true));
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
