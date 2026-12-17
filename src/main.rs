#![windows_subsystem = "windows"]
#![allow(dead_code)]
use glam::*;
use miniquad::{window, EventHandler, KeyCode as K, KeyMods, MouseButton};
use std::{
    f32::consts::{PI, TAU},
    io::Write,
    time::{Duration, Instant},
};
mod city;
mod deck;
mod harbor;
mod heroes;
mod mesh;
mod net;
mod owner;
mod play;
mod riviera;
use mesh::*;
mod world;
use world::*;
mod details;
mod gpu;
mod reef;
mod render;
mod stream;
use render::*;
mod collision;
mod control;
mod grove;
mod village;
use control::*;
mod craft;
use craft::*;
mod audio;
mod menu;
fn read(name: &str) -> Vec<u8> {
    std::fs::read(format!("data/{name}")).unwrap_or_else(|e| panic!("{name} {e}"))
}
fn log(msg: &str) {
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("session.log")
    {
        let _ = writeln!(f, "{msg}");
    }
}
struct App {
    r: Renderer,
    s: Game,
    frame: u32,
    check: bool,
    bench: bool,
    last: Instant,
    audio: Option<std::sync::mpsc::SyncSender<audio::State>>,
    samples: Vec<f32>,
    locked: bool,
    photo: bool,
    drive: bool,
    crew: Vec<Game>,
    ride_frames: u32,
    coop_time: Instant,
}
impl App {
    fn new(check: bool, bench: bool) -> Self {
        let r = unsafe { Renderer::new() };
        let mut s = Game::new();
        if !check && !std::env::args().any(|a| a == "--drive") {
            s.load();
            s.net.load()
        }

        if std::env::args().any(|a| a == "--laptop") {
            s.quality = 0;
            s.scale = 0.67;
            s.distance = 0.78;
            s.cine = false;
        }
        if std::env::args().any(|a| a == "--ultra") {
            s.quality = 3;
            s.scale = 1.22;
        }
        if std::env::args().any(|a| a == "--max") {
            s.quality = 4;
            s.scale = 1.;
            s.distance = 1.20;
        }
        let audio = if !check || bench {
            Some(audio::start())
        } else {
            None
        };
        let mut crew = vec![];
        if std::env::args().any(|a| a == "--coop") {
            let room = format!(
                "QA{}",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .subsec_nanos()
            );
            let names = [
                "Мая",
                "Лев",
                "Искра",
                "Дана",
                "Лука",
                "Вал",
                "Мирон",
                "Зара",
                "Марк",
                "Ева",
                "Денис",
                "Нина",
                "Илья",
                "Лина",
            ];
            let count = if std::env::args().any(|a| a == "--fifteen") {
                14
            } else if std::env::args().any(|a| a == "--eight") {
                7
            } else {
                3
            };
            for (j, n) in names[..count].iter().enumerate() {
                let mut other = Game::new();
                other.net.name = n.to_string();
                other.avatar = (6 + j) % 12;
                if (3..7).contains(&j) && count == 14 {
                    let (x, z) =
                        [(-0.54, -1.67), (0.51, -1.84), (-0.55, 3.014), (0.55, 3.014)][j - 3];
                    other.avatar = [6, 7, 9, 8][j - 3];
                    other.yaw = other.ship.z + if j < 5 { PI } else { 0. };
                    other.stand_here(0, vec3(x, 0., z));
                    if j == 3 {
                        other.play.em = 1;
                    }
                } else if j >= 3 {
                    let p = level(vec3(
                        -2.5 + ((j - 3) % 5) as f32 * 0.38 - ((j - 3) / 5) as f32 * 1.63,
                        0.,
                        -6.4 + ((j - 3) % 5) as f32 * 1.91,
                    ));
                    other.feet = p;
                    other.eye = p + Vec3::Y * 1.685;
                    other.yaw = 0.91;
                    if j % 3 == 0 {
                        other.play.em = 2
                    }
                }
                other.net.room = room.clone();
                other.net.start();
                crew.push(other)
            }
            s.net.name = "Капитан".into();
            s.net.room = room;
            s.avatar = 5;
            s.net.start();
        }
        Self {
            crew,
            ride_frames: 0,
            coop_time: Instant::now(),
            r,
            s,
            check,
            bench,
            last: Instant::now(),
            frame: 0,
            audio,
            samples: Vec::with_capacity(1500),
            locked: false,
            photo: false,
            drive: std::env::args().any(|a| a == "--drive"),
        }
    }
    fn stats(&mut self) {
        let buf = &mut self.samples;
        if buf.len() < 10 {
            return;
        }
        buf.sort_unstable_by(f32::total_cmp);
        let late = buf.iter().filter(|t| **t > 1000. / 60.).count();
        let avg = buf.iter().sum::<f32>() / buf.len() as f32;
        let p95 = buf[buf.len() * 95 / 100];
        let p99 = buf[buf.len() * 99 / 100];
        let (w, h) = window::screen_size();
        log(&format!("{}x{} scale {:0.2} quality {} count {} avg {:0.1} FPS mean {:0.2} ms p95 {:0.2} ms p99 {:0.2} ms",w,h,self.s.scale,self.s.quality,buf.len(),1000./avg,avg,p95,p99));
        log(&format!(
            "over_budget {late} max {:0.2} ms",
            buf.last().unwrap()
        ));
        if self.s.auto && !self.check {
            let mut max: f32 = [0.8, 0.93, 1.08, 1.09, 1.0][self.s.quality];
            if self.s.net.others.len() >= 8 {
                max = max.min(0.88);
            }
            if p95 > 16.89 || avg > 16.49 {
                self.s.scale = (self.s.scale - 0.05)
                    .max(if self.s.quality == 0 { 0.50 } else { 0.61 })
                    .min(max)
            } else if p95 < 13.73 && self.s.scale < max {
                self.s.scale = (self.s.scale + 0.03).min(max)
            }
        }
        buf.clear()
    }
    fn capture(&mut self) {
        if !self.locked {
            window::show_mouse(false);
            window::set_cursor_grab(true);
            self.locked = true
        }
    }
}
impl EventHandler for App {
    fn update(&mut self) {}
    fn draw(&mut self) {
        let (w, h) = window::screen_size();
        let (w, h) = (w as i32, h as i32);
        if w < 32 || h < 32 || (!self.s.focus && !self.check && !self.drive) {
            std::thread::sleep(Duration::from_millis(80));
            self.last = Instant::now();
            return;
        }
        let ms = self.last.elapsed().as_secs_f32() * 1000.;
        let dt = (ms * 0.001).min(0.051);
        self.last = Instant::now();
        let frames = if self.bench { 158 } else { 30 };
        if !self.crew.is_empty() {
            let s = &mut self.s;
            s.multiplayer(dt);
            for o in &mut self.crew {
                if o.play.em != 0 {
                    o.play.et = (o.play.et + dt) % 6.2;
                }
                o.multiplayer(dt)
            }
            if self.frame % 30 == 0 {
                if s.net.others.len() == self.crew.len() && !s.riding {
                    s.net.seat_cmd(true)
                }
                if s.riding {
                    for o in self.crew.iter().take(3) {
                        if o.net.joined && !o.riding {
                            o.net.seat_cmd(true)
                        }
                    }
                }
            }
            let ready = (self.crew.len() != 14
                || s.net.others.iter().filter(|q| q.p.deck.is_some()).count() == 4)
                && s.net.seat == 0
                && s.net.others.len() == self.crew.len()
                && s.net.others.iter().filter(|p| p.p.seat > 0).count() == 3
                && self.crew.iter().enumerate().all(|(i, p)| {
                    p.net.others.len() == self.crew.len() && (i >= 3 || p.net.seat > 0)
                });
            if ready {
                self.ride_frames += 1;
                if (24..=109).contains(&self.ride_frames)
                    || (118..=200).contains(&self.ride_frames)
                    || (211..=272).contains(&self.ride_frames)
                {
                    self.samples.push(ms)
                }
                s.net.board = self.ride_frames <= 113;
                if self.ride_frames == 1 {
                    s.menu_dirty = true;
                    s.yaw = s.ship.z + 2.218;
                    s.aim_zoom = 0.67;
                    s.pitch = -0.219;
                }
                if self.ride_frames == 64 {
                    s.keys.insert(K::W);
                }
                if self.ride_frames == 114 {
                    s.yaw = s.ship.z + 1.99;
                    s.aim_zoom = 0.605;
                }
                if self.ride_frames == 205 {
                    s.yaw = s.ship.z;
                    s.pitch = -0.164;
                    s.chase = false;
                }
            }
            if self.frame % 120 == 0 {
                log(&format!(
                    "WSS {} peers {} seat {} ping {} status {}",
                    self.ride_frames,
                    s.net.others.len(),
                    s.net.seat,
                    s.net.ping,
                    s.net.status
                ))
            }
            s.tick(dt, &self.r.blocks);
            if self.coop_time.elapsed().as_secs() > 33 {
                log("WSS TIMEOUT");
                window::quit()
            }
        } else if self.drive {
            let s = &mut self.s;
            match self.frame {
                0 => {
                    s.keys.insert(K::W);
                    s.keys.insert(K::LeftShift);
                }
                129 => {
                    s.keys.clear();
                    s.board();
                    assert!(s.riding);
                }
                169 => {
                    s.keys.insert(K::W);
                }
                224 => {
                    s.chase = true;
                    s.yaw = s.ship.z;
                    s.pitch = -0.25;
                }
                249 => {
                    s.keys.insert(K::D);
                }
                279 => {
                    s.keys.remove(&K::D);
                }
                320 => {
                    s.keys.clear();
                    s.keys.insert(K::Space);
                }
                398 => {
                    s.keys.clear();
                    s.board();
                    s.keys.insert(K::C);
                }
                476 => {
                    s.keys.clear();
                    s.keys.insert(K::Space);
                }
                566 => {
                    s.reset();
                    s.toggle_full();
                }
                672 => {
                    s.toggle_full();
                    s.pause = true;
                }
                _ => {}
            }
            if self.frame < 129 {
                let d = vessel(s).pos() - s.eye;
                s.yaw = d.x.atan2(-d.z)
            }
            if !s.pause {
                for _ in 0..2 {
                    s.tick(1. / 120., &self.r.blocks)
                }
            }
            if self.frame > 16 {
                self.samples.push(ms)
            }
            if self.samples.len() % 30 == 0 && !self.samples.is_empty() {
                self.s.helm.measured =
                    1000. * self.samples.len() as f32 / self.samples.iter().sum::<f32>();
            }
            if self.samples.len() >= 180 {
                self.stats()
            }
        } else if self.check {
            let n = self.frame / frames;
            self.s.net.slot = 0;
            self.s.net.fleet = harbor::FLEET;
            self.s.ship = vec4(9., -11., 2.36, 0.);
            let elapsed = self.s.time;
            let n = if self.bench && n >= 23 {
                n + 27
            } else if std::env::args().any(|a| a == "--city") {
                n + 50
            } else {
                n
            };
            self.s.pose(n);
            if self.frame % frames == 0 {
                self.s.menu_dirty = true;
            }
            if n >= 32 {
                self.s.showcase(n);
            }
            if n == 3 && self.frame % frames > 0 {
                self.s.time = elapsed;
            }
            if self.bench {
                if n == 17 {
                    let a = forward(self.s.ship.z);
                    let p = vec3(9., 0., -11.) + a * (self.frame % frames) as f32 * 0.247;
                    self.s.ship.x = p.x;
                    self.s.ship.y = p.z;
                }
                let sweep = ((self.frame % frames) as f32 * TAU / (frames - 1) as f32).sin();
                self.s.yaw += sweep * 0.26;
                if self.s.chase && self.s.riding {
                    self.s.eye = self.s.seat()
                }
                if self.frame % frames > 12 {
                    self.samples.push(ms)
                }
            }
            self.s.time += dt;
        } else if !self.s.pause && self.s.talk < 0 {
            if self.frame > 12 {
                self.samples.push(ms)
            }
            if self.samples.len() >= 180 {
                self.stats()
            }
            let steps = (dt * 120.).ceil().max(1.) as usize;
            for _ in 0..steps {
                self.s.tick(dt / steps as f32, &self.r.blocks)
            }
        }
        if !self.check {
            let was_online = self.s.net.joined;
            self.s.multiplayer(dt);
            self.s.revise_access();
            if !was_online
                && self.s.net.joined
                && self.s.pause
                && self.s.page == 4
                && self.s.net.editing == 0
            {
                self.s.set_pause(false);
                self.locked = true;
                self.samples.clear()
            }
            if !self.s.pause {
                self.s.notice()
            }
            let dst = if self.s.pause { 1. } else { 0. };
            self.s.blend += (dst - self.s.blend) * (1. - (-dt * 19.).exp());
            if (dst - self.s.blend).abs() < 0.004 {
                self.s.blend = dst
            }
        }
        if let Some(tx) = &self.audio {
            let mut a = audio::listener(&self.s);
            if self.bench || self.drive {
                a = audio::State::default()
            }
            let _ = tx.try_send(a);
            self.s.fx = 0;
        }
        unsafe {
            if (self.s.pause || self.s.has_overlay()) && self.s.menu_dirty {
                self.s.menu(self.r.menu, w, h)
            }
            let hud = self.photo && !self.s.pause;
            self.s.play.hide = hud;
            let (stage, nearby, blend) = (self.s.quest, self.s.nearby, self.s.blend);
            if hud {
                self.s.quest = 0;
                self.s.nearby = -1;
                self.s.blend = 0.;
            }
            self.r.paint(&self.s, w, h, self.frame);
            self.s.play.hide = false;
            if hud {
                self.s.quest = stage;
                self.s.nearby = nearby;
                self.s.blend = blend;
            }
            if self.photo {
                self.photo = false;
                let _ = std::fs::create_dir_all("Кадры");
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_millis();
                let path = format!("Кадры/{now}.png");
                gpu::screenshot(w, h, &path);
                if self.s.photo_ready() && std::path::Path::new(&path).exists() {
                    self.s.quest = 2;
                    self.s.menu_dirty = true;
                    self.s.save()
                }
            }
            if self.drive && [50, 107, 214, 286, 365, 466, 560, 652, 744].contains(&self.frame) {
                let _ = std::fs::create_dir_all("checks");
                gpu::screenshot(w, h, &format!("checks/drive{}.png", self.frame));
                log(&format!(
                    "drive {} {}x{} pos {:?} speed {:0.2} riding {} underwater {} GL={}",
                    self.frame,
                    w,
                    h,
                    self.s.eye,
                    self.s.ship.w,
                    self.s.riding,
                    self.s.under(),
                    gl::GetError()
                ));
                if self.frame == 744 {
                    assert!(!self.s.riding);
                    window::quit()
                }
            }
            if !self.crew.is_empty() && [110, 200, 273].contains(&self.ride_frames) {
                let _ = std::fs::create_dir_all("checks");
                let name = match self.ride_frames {
                    110 => "crew",
                    200 => "ride",
                    _ => "pilot",
                };
                gpu::screenshot(w, h, &format!("checks/{name}.png"));
                let s = &self.s;
                log(&format!(
                    "On deck {}",
                    s.net.others.iter().filter(|q| q.local.is_some()).count()
                ));
                let delta = self
                    .crew
                    .iter()
                    .map(|p| p.ship.xy().distance(s.ship.xy()))
                    .fold(0.0, f32::max);
                log(&format!(
                    "WSS {name} peers={} speed={:0.2} delta={:0.2} seats={:?} latency={} GL={}",
                    s.net.others.len(),
                    s.ship.w,
                    delta,
                    s.net.others.iter().map(|q| q.p.seat).collect::<Vec<_>>(),
                    s.net.ping,
                    gl::GetError()
                ));
                if self.ride_frames == 273 {
                    if s.ship.w > 1. && delta < 6. && s.net.ping > 0 {
                        log("WSS PASS")
                    }
                    self.stats();
                    window::quit()
                }
            }
            if self.check && self.crew.is_empty() && self.frame % frames == frames - 1 {
                gl::Finish();
                let n = self.frame / frames;
                log(&format!("view {n} GL error {}", gl::GetError()));
                self.stats();
                let _ = std::fs::create_dir_all("checks");
                gpu::screenshot(w, h, &format!("checks/view{}.png", n));
                if n == (if std::env::args().any(|a| a == "--city") {
                    7
                } else if self.bench {
                    30
                } else {
                    57
                }) {
                    window::quit()
                }
            }
        }
        self.frame = self.frame.wrapping_add(1);
        if self.s.pause && self.s.blend > 0.999 && !self.check && !self.drive {
            std::thread::sleep(Duration::from_millis(5))
        }
    }
    fn char_event(&mut self, c: char, _: KeyMods, _: bool) {
        if self.s.pause && self.s.net.editing != 0 && !c.is_control() {
            self.s.net.character(c);
            self.s.menu_dirty = true;
        }
    }
    fn key_down_event(&mut self, k: K, _: KeyMods, repeat: bool) {
        if self.check {
            if k == K::Escape {
                window::quit()
            }
            return;
        }
        if self.s.net.editing != 0 {
            let net = &mut self.s.net;
            match k {
                K::Backspace => {
                    if net.editing == 1 {
                        net.name.pop();
                    } else {
                        net.room.pop();
                    }
                }
                K::Enter | K::Escape => {
                    let idx = net.editing;
                    net.finish(k == K::Enter);
                    if k == K::Enter {
                        self.s.selected = if idx == 1 { 1 } else { 3 }
                    }
                }
                _ => (),
            }
            self.s.menu_dirty = true;
            return;
        }
        if repeat {
            return;
        }
        let s = &mut self.s;
        if s.play.wheel {
            if k == K::Escape {
                s.play.wheel = false;
                s.menu_dirty = true
            }
            for (j, key) in [K::Key1, K::Key2, K::Key3, K::Key4, K::Key5, K::Key6]
                .into_iter()
                .enumerate()
            {
                if k == key {
                    s.gesture(j as u8 + 1);
                }
            }
            return;
        }
        match k {
            K::Escape if s.talk >= 0 => {
                s.talk = -1;
                s.menu_dirty = true
            }
            _ if s.talk >= 0 => {
                if k == K::E {
                    s.interaction()
                }
            }
            K::Escape => {
                s.set_pause(!s.pause);
                self.locked = !s.pause;
                self.samples.clear()
            }
            K::F10 => {
                s.quality = 0;
                s.scale = 0.67;
                s.distance = 0.78;
                s.cine = false;
                s.auto = true;
                s.menu_dirty = true;
                s.toast("Профиль «Ноутбук» • авторазрешение".into());
            }
            K::F11 => s.toggle_full(),
            K::P | K::F8 => {
                let panel = if k == K::P { 5 } else { 6 };
                if panel == 5 && !s.is_owner() {
                    if !s.pause {
                        s.toast("Панель доступна владельцу".into())
                    }
                    return;
                }
                if s.pause && s.page == panel {
                    s.set_pause(false);
                    self.locked = true
                } else {
                    s.set_pause(true);
                    self.locked = false;
                    s.switch(panel);
                    if panel == 5 {
                        s.helm.target = s
                            .net
                            .others
                            .first()
                            .map(|q| q.p.id.clone())
                            .unwrap_or_default()
                    }
                }
            }
            K::X if s.pause && s.page == 6 && s.selected < 3 => {
                let slot = s.selected;
                s.set_pause(false);
                self.locked = true;
                s.open_deck(slot)
            }
            K::X if !s.pause => s.climb(),
            K::F9 => {
                s.helm.fps = !s.helm.fps;
                s.menu_dirty = true
            }
            K::B if s.riding => {
                s.helm.orbit = !s.helm.orbit;
                if s.chase == s.helm.orbit {
                    s.yaw = s.ship.z
                }
                s.toast(
                    if s.chase != s.helm.orbit {
                        "Свободный обзор"
                    } else {
                        "Камера по курсу"
                    }
                    .into(),
                )
            }
            K::F6 => {
                s.set_pause(true);
                self.locked = false;
                s.switch(4);
                if s.net.name.is_empty() {
                    s.net.edit(1)
                }
            }
            K::Tab if !s.pause => {
                s.net.board = true;
                s.menu_dirty = true;
            }
            _ if s.pause => {
                s.menu_key(k);
                self.locked = !s.pause;
            }
            K::R if s.play.act == 0 => {
                s.play.wheel = true;
                s.play.pick = 0;
                s.play.cursor = Vec2::ZERO;
                s.net.board = false;
                s.menu_dirty = true;
                s.keys.clear();
                self.capture()
            }
            K::F | K::G if s.city.driver.is_none() => {
                s.city.gun = 0;
                s.city.aim = false;
                s.city.fire = false;
                s.prepare(if k == K::F { 1 } else { 2 });
                self.capture()
            }
            K::F7 => s.arena(),
            K::M => s.solara(),
            K::K => s.canal_trip(),
            K::U if s.city.driver.is_some() => s.tune_car(),
            K::E if !s.riding
                && s.city.driver.is_none()
                && riviera::mooring(s.feet).is_some()
                && vessel(s).pos().distance(s.eye) < 5.2 =>
            {
                s.interaction()
            }
            K::E if city::here(s.feet) && !s.riding && !s.swim && s.deck.is_none() => {
                s.enter_car(&self.r.blocks)
            }
            K::J | K::N if city::here(s.feet) && !s.riding => s.city_job(k == K::N),
            K::Key1 | K::Key2 | K::Key3
                if city::here(s.feet) && s.city.driver.is_none() && !s.riding =>
            {
                s.city.gun = if k == K::Key1 {
                    1
                } else if k == K::Key2 {
                    2
                } else {
                    0
                };
                s.stop_gesture();
                s.play.act = 0;
                s.city.fire = false;
                s.city.trigger = false;
                s.city.aim = false;
                s.city.reload = 0.;
                s.menu_dirty = true;
            }
            K::T if s.city.gun > 0 => s.city.reload = 1.,
            K::E => s.interaction(),
            K::F5 => s.visit(),
            K::V if !s.riding => s.chase = !s.chase,
            K::V if s.riding => {
                s.chase = !s.chase;
                s.yaw = s.ship.z;
                s.pitch = if s.chase && s.riding { -0.239 } else { -0.231 };
                s.from = s.eye;
                s.transit = 1.
            }
            K::F1 => s.reset(),
            K::F2 => {
                s.reset();
                s.pose(3);
                s.feet = s.eye - Vec3::Y * 1.685;
                s.swim = true;
                s.grounded = false;
            }
            K::F3 => {
                s.reset();
                s.pose(2);
                s.feet = level(s.eye);
                s.eye = s.feet + Vec3::Y * 1.685;
            }
            K::F4 => s.embark(0),
            K::F12 => self.photo = true,
            _ => {
                s.keys.insert(k);
                self.capture()
            }
        }
    }
    fn key_up_event(&mut self, k: K, _: KeyMods) {
        if k == K::R && self.s.play.wheel {
            self.s.gesture(self.s.play.pick)
        }
        if k == K::F {
            self.s.release(1)
        }
        if k == K::G {
            self.s.release(2)
        }
        if k == K::Tab {
            self.s.net.board = false;
            self.s.menu_dirty = true
        }
        self.s.keys.remove(&k);
    }
    fn raw_mouse_motion(&mut self, dx: f32, dy: f32) {
        let s = &mut self.s;
        if s.talk >= 0 || s.pause || !s.focus || self.check || !self.locked {
            return;
        }
        if s.play.wheel {
            let old = s.play.pick;
            s.play.radial(dx, dy);
            if old != s.play.pick {
                s.menu_dirty = true
            }
            return;
        }
        s.yaw += dx * 0.00205 * s.mouse;
        s.pitch = (s.pitch - dy * 0.00205 * s.mouse).clamp(-1.46, 1.42);
        if s.chase {
            s.pitch = s.pitch.clamp(-0.83, 0.52);
        }
    }
    fn mouse_motion_event(&mut self, x: f32, y: f32) {
        if self.s.pause {
            self.s.select_at(x, y);
        }
    }
    fn mouse_button_down_event(&mut self, b: MouseButton, x: f32, y: f32) {
        if self.check {
            return;
        }
        if self.s.pause {
            if let Some(v) = self.s.select_at(x, y) {
                self.s.action(if b == MouseButton::Right && v < 100 {
                    -1
                } else {
                    v
                });
                self.locked = !self.s.pause
            }
        } else {
            if self.locked && self.s.city.gun > 0 && !self.s.play.wheel {
                if b == MouseButton::Left {
                    self.s.city.fire = true;
                    self.s.city.trigger = true;
                }
                if b == MouseButton::Right {
                    self.s.city.aim = true;
                }
            }
            self.capture()
        }
    }
    fn mouse_button_up_event(&mut self, b: MouseButton, _: f32, _: f32) {
        if b == MouseButton::Left {
            self.s.city.fire = false;
        }
        if b == MouseButton::Right {
            self.s.city.aim = false;
        }
    }
    fn mouse_wheel_event(&mut self, _: f32, y: f32) {
        if !self.s.pause && self.s.talk < 0 && !self.check && !self.drive {
            if !self.s.play.wheel {
                self.s.play.comeback = false;
                self.s.wheel(y)
            }
        }
        if self.s.pause && (self.s.page == 1 || self.s.page == 2) {
            self.s.action(if y > 0. { 1 } else { -1 })
        }
    }
    fn resize_event(&mut self, _: f32, _: f32) {
        self.s.menu_dirty = true;
        self.samples.clear()
    }
    fn window_minimized_event(&mut self) {
        if !self.check {
            self.s.play.wheel = false;
            self.s.play.act = 0;
            self.s.city.aim = false;
            self.s.city.fire = false;
            self.s.city.trigger = false;
            self.s.focus = false;
            self.s.net.board = false;
            self.s.menu_dirty = true;
            self.s.keys.clear();
            window::show_mouse(true);
            window::set_cursor_grab(false);
            self.locked = false;
            if let Some(tx) = &self.audio {
                let _ = tx.try_send(audio::State::default());
            }
        }
    }
    fn window_restored_event(&mut self) {
        self.s.focus = true;
        self.last = Instant::now();
    }
    fn quit_requested_event(&mut self) {
        if !self.check && !self.drive {
            self.s.save();
            window::set_cursor_grab(false);
            window::show_mouse(true)
        }
    }
}
fn main() {
    let dir = std::env::current_exe().unwrap();
    std::env::set_current_dir(dir.parent().unwrap()).unwrap();
    std::fs::write("session.log", "").ok();
    std::panic::set_hook(Box::new(|i| log(&format!("{i}"))));
    let bench = std::env::args().any(|v| v == "--bench");
    let check = bench || std::env::args().any(|v| v == "--check" || v == "--coop");
    let w = if bench {
        1920
    } else if check {
        1280
    } else {
        1440
    };
    let cfg = miniquad::conf::Conf {
        icon: Some(miniquad::conf::Icon {
            small: *include_bytes!("../native/icon16.rgba"),
            medium: *include_bytes!("../native/icon32.rgba"),
            big: *include_bytes!("../native/icon64.rgba"),
        }),
        window_title: "Лагуна  V   •   0.7.0   •   Ривьера".into(),
        window_width: w,
        window_height: w * 9 / 16,
        high_dpi: true,
        platform: miniquad::conf::Platform {
            swap_interval: Some(if check { 0 } else { 1 }),
            ..Default::default()
        },
        ..Default::default()
    };
    miniquad::start(cfg, move || Box::new(App::new(check, bench)))
}
#[cfg(test)]
mod tests {
    use super::*;
    fn scene() -> &'static World {
        static WORLD: std::sync::OnceLock<World> = std::sync::OnceLock::new();
        WORLD.get_or_init(|| {
            if !std::path::Path::new("data").exists() {
                let p = ["../Laguna7", "../../outputs/Laguna7"]
                    .into_iter()
                    .find(|p| std::path::Path::new(p).join("data").exists())
                    .expect("put Laguna/data next to the source directory");
                std::env::set_current_dir(p).unwrap();
            }
            World::make()
        })
    }
    #[test]
    fn walk_stern_to_bow_and_turn() {
        let blocks = &scene().blocks;
        for i in 0..3 {
            let mut g = Game::new();
            g.embark(i);
            g.climb();
            assert!(!g.riding && g.deck.unwrap().slot == i);
            g.open_deck(i);
            assert!(g.deck.unwrap().local.z > 2.8);
            g.keys.insert(K::W);
            let mut sound = 0;
            for _ in 0..412 {
                g.fx = 0;
                g.tick(1. / 120., blocks);
                if g.fx == audio::WOOD {
                    sound += 1
                }
                assert!(g.grounded && !g.swim && g.deck.is_some())
            }
            assert!(sound >= 6);
            assert!(g.deck.unwrap().local.z < -3.36);
            g.keys.clear();
            g.ship = vec4(49., -12., 1.1, 14.);
            let mut slip = 0f32;
            for _ in 0..360 {
                g.ship.x += 0.068;
                g.ship.z += 0.009;
                g.tick(1. / 120., blocks);
                let local = g.deck.unwrap().local;
                slip = slip.max(
                    g.vessel_at(i)
                        .tr
                        .inverse()
                        .transform_point3(g.feet)
                        .distance(local),
                );
            }
            println!("slot {i}, stern to bow, wood steps {sound}, max drift {slip:0.6}");
            assert!(slip < 0.0002);
            g.keys.insert(K::S);
            for _ in 0..417 {
                g.tick(1. / 120., blocks)
            }
            assert!(g.deck.unwrap().local.z > 3.18);
            g.keys.clear();
            g.keys.extend([K::D, K::Space, K::LeftShift]);
            for _ in 0..145 {
                g.tick(1. / 120., blocks)
            }
            assert!(g.deck.is_none() && !g.riding, "overboard");
        }
    }
    #[test]
    fn jump_from_pier_and_back_to_seat() {
        let blocks = &scene().blocks;
        for slot in [1, 2, 0] {
            let mut g = Game::new();
            let v = g.vessel_at(slot);
            let end = v.tr.transform_point3(vec3(0., 0.7, 2.99));
            g.relocate(vec3(4.8, 0.73, end.z));
            g.yaw = PI * 0.5;
            g.grounded = true;
            g.keys.extend([K::W, K::Space]);
            for _ in 0..130 {
                g.tick(1. / 120., blocks);
                if g.deck.is_some() {
                    break;
                }
            }
            println!("Jump from pier to {slot} {:?} {:?}", g.feet, g.deck);
            assert_eq!(g.deck.unwrap().slot, slot);
            g.keys.clear();
            g.board();
            assert!(g.riding && g.deck.is_none());
            g.climb();
            assert_eq!(g.deck.unwrap().slot, slot);
            g.pier();
            assert!(g.deck.is_none());
        }
    }
    #[test]
    fn water_climb_and_jump_on_bow() {
        let blocks = &scene().blocks;
        for i in 0..3 {
            let mut g = Game::new();
            let v = g.vessel_at(i);
            g.relocate(v.tr.transform_point3(vec3(0., -1.24, -4.13)));
            g.climb();
            assert!(g.grounded && !g.swim);
            let q = g.deck.unwrap().local;
            assert!(q.z < -2.5);
            g.keys.insert(K::Space);
            let mut high = 0f32;
            for _ in 0..140 {
                g.tick(1. / 120., blocks);
                high = high.max(g.deck.unwrap().local.y - q.y)
            }
            assert!(g.grounded && high > 0.89);
            g.reset();
            assert!(g.deck.is_none())
        }
    }
    #[test]
    fn material_by_contact() {
        let field = &scene().blocks;
        assert_eq!(field.footstep(vec3(4.2, 0.73, -10.), -0.2), audio::WOOD);
        for (kind, sound) in [
            (2, audio::STONE),
            (6, audio::STONE),
            (8, audio::WOOD),
            (1, audio::WOOD),
        ] {
            let mut matches = 0;
            for group in scene().groups.iter().filter(|g| g.kind == kind) {
                for obj in &group.items {
                    let mut q = obj.pos();
                    if q.y < 0. || q.y > 10. {
                        continue;
                    }
                    q.y = field.surface(q, 0.205, 1.35);
                    if q.y > ground(q) + 0.05 && field.footstep(q, -0.2) == sound {
                        matches += 1;
                        if matches >= 3 {
                            break;
                        }
                    }
                }
            }
            println!("support group {kind}: {matches} samples of material {sound}");
            assert!(matches > 0, "contact kind {kind}");
        }
        let mut found = [0; 7];
        for x in -180..=0 {
            let p = level(vec3(x as f32 * 0.124, 0., 2.));
            found[field.footstep(p, -0.2)] += 1;
        }
        println!("Terrain samples {:?}", found);
        for m in [audio::SAND, audio::DAMP, audio::SOIL] {
            assert!(found[m] > 0)
        }
    }
    #[test]
    fn closed_stem() {
        // Cast rays down the old slit at three offsets. Require the outer skin to
        // intercept the ray before the camera could see any deck furniture.
        for reduced in [false, true] {
            let boat = mesh::with_lod(reduced, || hull(true));
            for x in [-0.005, 0., 0.005] {
                for i in 0..77 {
                    let y = 0.238 + i as f32 * 0.0105;
                    let start = vec3(x, y, -4.6);
                    let hit = boat.i.chunks_exact(3).any(|idx| {
                        let [a, b, c] =
                            [0, 1, 2].map(|n| Vec3::from_slice(&boat.v[idx[n] as usize]));
                        if a.z.min(b.z).min(c.z) > -3.451 {
                            return false;
                        }
                        let e = b - a;
                        let f = c - a;
                        let v = start - a;
                        let det = e.xy().perp_dot(f.xy());
                        if det.abs() < 1e-10 {
                            return false;
                        }
                        let u = v.xy().perp_dot(f.xy()) / det;
                        let w = e.xy().perp_dot(v.xy()) / det;
                        u >= -1e-4
                            && w >= -1e-4
                            && u + w <= 1.0001
                            && (a + u * e + w * f).z < -3.451
                    });
                    assert!(hit, "gap x={x} y={y} coarse={reduced}");
                }
            }
        }
    }
    #[test]
    fn steering_and_return() {
        let blocks = &scene().blocks;
        for i in 0..3 {
            let mut s = Game::new();
            s.embark(i);
            for (key, sign) in [(K::A, -1.), (K::D, 1.)] {
                let zero = helm_frame(0.);
                s.keys.insert(key);
                for _ in 0..90 {
                    s.tick(1. / 120., blocks)
                }
                let angle = s.steering(i);
                assert!(angle * sign > 0.98);
                let turned = helm_frame(angle);
                assert!(turned.w_axis.distance(zero.w_axis) < 0.00001);
                assert!(turned.y_axis.x * sign > 0.7);
                assert!((helm_grip(angle, -1.).y - helm_grip(angle, 1.).y) * sign > 0.2);
                assert_eq!(s.steering((i + 1) % 3), 0.);
                s.keys.clear();
                for _ in 0..142 {
                    s.tick(1. / 120., blocks)
                }
                assert!(s.steering(i).abs() < 0.001);
            }
        }
    }
    #[test]
    fn access_steps() {
        let field = &scene().blocks;
        let mut g = Game::new();
        g.keys.insert(K::W);
        g.keys.insert(K::LeftShift);
        for _ in 0..258 {
            let d = vessel(&g).pos() - g.eye;
            g.yaw = d.x.atan2(-d.z);
            g.tick(1. / 120., field);
        }
        println!("Stair approach {:?}", g.feet);
        assert!(g.feet.x > 3.34);
        g.keys.clear();
        g.board();
        assert!(g.riding);
    }
    #[test]
    fn harbor_and_camera() {
        let field = &scene().blocks;
        let mut g = Game::new();
        for j in 0..3 {
            g.pier();
            g.feet.z = harbor::FLEET[j].y;
            g.eye = g.feet + Vec3::Y * 1.685;
            g.board();
            assert!(g.riding, "slot {j}");
            assert_eq!(g.net.slot, j);
            g.chase = true;
            g.yaw = g.ship.z;
            let yaw = g.yaw;
            g.keys.insert(K::W);
            for _ in 0..200 {
                g.tick(1. / 120., field)
            }
            println!("pier {j} {:?}", g.ship);
            assert!(g.ship.w > 4.);
            g.keys.insert(K::D);
            for _ in 0..56 {
                g.tick(1. / 120., field)
            }
            assert!((g.yaw - yaw).abs() < 0.001 && (g.ship.z - yaw).abs() > 0.1);
            g.reset();
        }
        let mut last = 0.92;
        for j in 0..=80 {
            let x = -3.78 + j as f32 * 0.1;
            let y = field.surface(vec3(x, last, -14.), 0.205, 1.79);
            assert!((y - last).abs() < 0.312, "dock slope {x} {y} {last}");
            last = y;
        }
        g.embark(2);
        for (i, p) in harbor::ROUTE.iter().enumerate() {
            g.ship.x = p.x;
            g.ship.y = p.y;
            g.time += 3.;
            g.navigate(0.008);
            assert_eq!(g.helm.gate, (i + 1) % 7);
        }
        assert_eq!(g.helm.best, 18000);
        if owner::local() {
            g.pier();
            g.selected = 0;
            g.admin_action(1);
            assert_eq!(g.helm.speed, 1);
            g.selected = 1;
            g.admin_action(1);
            g.keys.insert(K::Space);
            for _ in 0..100 {
                g.tick(1. / 120., field)
            }
            assert!(g.feet.y > 5.);
        }
    }
    #[test]
    fn target_range_actions() {
        let field = &scene().blocks;
        let mut s = Game::new();
        s.arena();
        for (k, total) in [(1, 6), (2, 11)] {
            s.prepare(k);
            for _ in 0..51 {
                s.tick(1. / 120., field)
            }
            assert_eq!(s.play.act, k);
            s.release(k);
            for _ in 0..137 {
                s.tick(1. / 120., field)
            }
            assert_eq!(s.play.score, total);
            assert_eq!(s.play.ammo, 2);
        }
        s.feet = play::spot(4) - Vec3::Y * 0.145;
        for _ in 0..4 {
            s.tick(1. / 120., field)
        }
        assert_eq!(s.play.ammo, 3);
        assert!(s.play.fruit[4] > 11.);
        s.play.ammo = 0;
        s.prepare(1);
        assert_eq!(s.play.act, 0);
    }
    #[test]
    fn character_poses() {
        let _ = scene();
        let mut s = Game::new();
        s.arena();
        for id in 0..12 {
            s.avatar = id;
            for em in 1..=6 {
                s.gesture(em);
                s.play.et = 1.37;
                assert!(s.chase);
                for far in [false, true] {
                    let m = mesh::with_lod(far, || body(&s, true));
                    assert!(!m.i.is_empty());
                    assert!(
                        m.v.iter().flatten().all(|n| n.is_finite()),
                        "character {id} gesture {em}"
                    );
                    assert!(m.i.iter().all(|&i| (i as usize) < m.v.len()));
                }
                s.stop_gesture();
                assert!(!s.chase)
            }
        }
    }
    #[test]
    #[ignore = "requires deployed relay"]
    fn remote_play() {
        let field = &scene().blocks;
        let room = format!(
            "GAME{:X}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .subsec_nanos()
        );
        let mut a = Game::new();
        let mut b = Game::new();
        for (s, n) in [(&mut a, "Аля"), (&mut b, "Лео")] {
            s.arena();
            s.net.name = n.to_string();
            s.net.room = room.clone();
            s.net.start()
        }
        let mut seen = false;
        let mut hits = 0;
        let mut prev = false;
        let mut stage = 0;
        for _ in 0..800 {
            for s in [&mut a, &mut b] {
                s.tick(0.016, field);
                s.multiplayer(0.016);
            }
            if stage == 0 && a.net.others.len() == 1 && b.net.others.len() == 1 {
                a.gesture(2);
                stage = 1;
            }
            if stage == 1 && b.net.others.iter().any(|p| p.p.em == 2) && a.play.et > 0.6 {
                seen = true;
                a.prepare(1);
                a.release(1);
                stage = 2;
            }
            let now = b.play.blink[1] > 0.;
            if now && !prev {
                hits += 1
            }
            prev = now;
            if stage == 2 && hits == 1 && a.net.score == 6 && a.play.delay <= 0. && !now {
                a.prepare(2);
                a.release(2);
                stage = 3;
            }
            if stage == 3
                && hits == 2
                && a.net.score == 11
                && b.net.others.iter().any(|p| p.p.score == 11)
            {
                break;
            }
            std::thread::sleep(Duration::from_millis(16))
        }
        assert!(seen);
        assert_eq!(hits, 2);
        assert_eq!(a.net.score, 11);
        assert!(b.net.others.iter().any(|p| p.p.score == 11));
        a.net.seat_cmd(true);
        for _ in 0..160 {
            a.multiplayer(0.016);
            if a.riding {
                break;
            }
            std::thread::sleep(Duration::from_millis(16));
        }
        assert!(a.riding);
        a.arena();
        let spot = a.feet;
        for _ in 0..90 {
            a.multiplayer(0.016);
            a.tick(0.016, field);
            assert!(!a.riding);
            std::thread::sleep(Duration::from_millis(16));
        }
        assert!(a.feet.distance(spot) < 0.32 && !a.net.leaving);
        if owner::local() {
            assert!(a.net.owner && b.net.owner, "owner authentication");
            b.pier();
            b.embark(2);
            for _ in 0..115 {
                a.multiplayer(0.016);
                b.multiplayer(0.016);
                if b.net.seat == 0 && a.net.others.iter().any(|v| v.p.slot == 2 && v.p.seat == 0) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(16))
            }
            assert!(b.riding && b.net.slot == 2);
            let target = a.net.others[0].p.id.clone();
            a.net.summon(target);
            for _ in 0..120 {
                a.multiplayer(0.016);
                b.multiplayer(0.016);
                b.tick(0.016, field);
                std::thread::sleep(Duration::from_millis(16));
                if !b.riding && b.feet.distance(a.feet) < 3. {
                    break;
                }
            }
            assert!(!b.riding && b.feet.distance(a.feet) < 3.);
            println!("ECDSA owner login, third boat seat and cross-client teleport OK");
        }
        a.embark(1);
        let pump = |a: &mut Game, b: &mut Game, n| {
            for _ in 0..n {
                for g in [&mut *a, &mut *b] {
                    g.tick(0.008, field);
                    g.tick(0.008, field);
                    g.multiplayer(0.016);
                }
                std::thread::sleep(Duration::from_millis(16));
            }
        };
        pump(&mut a, &mut b, 36);
        assert!(a.riding && a.net.seat == 0);
        b.embark(1);
        pump(&mut a, &mut b, 32);
        assert!(b.riding && b.net.seat == 1);
        b.climb();
        b.keys.insert(K::W);
        a.keys.insert(K::W);
        pump(&mut a, &mut b, 106);
        b.keys.clear();
        a.keys.insert(K::D);
        pump(&mut a, &mut b, 38);
        let d = b.deck.unwrap();
        let on_deck = a.net.others[0].local.unwrap();
        assert!(d.slot == 1 && d.local.z < -2.8 && b.net.seat < 0 && !b.riding);
        assert_eq!(on_deck[0], 1.);
        assert!((on_deck[3] - d.local.z).abs() < 0.16);
        assert!(a.ship.w > 4.);
        println!(
            "Network walk while turning, speed {:0.1}, local z {:0.2}, captain saw {:0.2}",
            a.ship.w, d.local.z, on_deck[3]
        );
        b.board();
        pump(&mut a, &mut b, 32);
        assert!(b.deck.is_none() && b.net.seat == 1 && b.riding);
        assert!(a.net.others[0].local.is_none());
        a.net.disconnect();
        b.net.disconnect();
    }
    #[test]
    fn enter_village() {
        let field = &scene().blocks;
        let o = level(vec3(-24., 0., 25.));
        let mut prev = o.y;
        for j in 0..=90 {
            let p = o + Vec3::X * (4.4 - j as f32 * 0.05);
            let h = field.surface(vec3(p.x, prev, p.z), 0.205, 1.79);
            assert!(h - prev < 0.312, "blocked at {p:?} {prev} {h}");
            prev = h
        }
        assert!(prev > o.y + 0.47);
        let wall = field.surface(o + vec3(1.9, 0.5, 1.6), 0.205, 1.79);
        assert!(wall > o.y + 2.4);
    }
    #[test]
    fn wheel_profile_and_seats() {
        let field = &scene().blocks;
        let mut s = Game::new();
        s.wheel(-1.);
        s.tick(0.016, field);
        assert!(s.zoom > 0. && s.zoom < 0.4);
        for _ in 0..100 {
            s.tick(0.016, field)
        }
        assert!((s.zoom - 0.77).abs() < 0.001);
        for _ in 0..5 {
            s.wheel(1.)
        }
        for _ in 0..100 {
            s.tick(0.016, field)
        }
        assert_eq!(s.zoom, 0.);
        s.net.edit(1);
        for ch in "Моряк 5".chars() {
            s.net.character(ch)
        }
        s.net.finish(true);
        assert_eq!(s.net.name, "Моряк 5");
        s.net.edit(2);
        for ch in "bay-42".chars() {
            s.net.character(ch)
        }
        s.net.finish(true);
        assert_eq!(s.net.room, "BAY42");
        for i in 0..4 {
            for j in 0..i {
                assert!(net::seat_position(i).distance(net::seat_position(j)) > 0.9)
            }
        }
        s.net.joined = true;
        s.net.seat = 1;
        s.riding = true;
        s.keys.insert(K::W);
        let ship = s.ship;
        for _ in 0..50 {
            s.tick(0.01, field)
        }
        assert_eq!(ship, s.ship);
    }
    #[test]
    fn coast_to_reef() {
        let w = scene();
        let mut s = Game::new();
        let dt = 1. / 120.;
        let path = |s: &mut Game, n| {
            for _ in 0..n {
                s.tick(dt, &w.blocks);
                assert!(s.eye.is_finite())
            }
        };
        s.keys.insert(K::W);
        for _ in 0..850 {
            let d = vessel(&s).pos() - s.eye;
            s.yaw = d.x.atan2(-d.z);
            if d.length() < 4.7 {
                break;
            }
            path(&mut s, 1);
        }
        println!("board eye {:?} ship {:?}", s.eye, s.ship);
        s.board();
        assert!(s.riding);
        path(&mut s, 510);
        println!("speed {:0.2} ship {:?}", s.ship.w, s.ship);
        assert!(s.ship.w > 5.);
        s.keys.clear();
        s.keys.insert(K::Space);
        path(&mut s, 290);
        assert!(s.ship.w.abs() < 0.1);
        s.board();
        assert!(!s.riding);
        s.keys.clear();
        s.keys.insert(K::C);
        path(&mut s, 235);
        println!("dive {:?} floor {}", s.eye, ground(s.eye));
        assert!(s.under());
        assert!(s.eye.y > ground(s.eye));
        s.keys.clear();
        s.keys.insert(K::Space);
        path(&mut s, 410);
        println!("surface {:?}", s.eye);
        assert!(!s.under());
        s.reset();
        s.keys.insert(K::Space);
        path(&mut s, 35);
        assert!(s.eye.y - ground(s.eye) > 2.0);
        s.keys.clear();
        path(&mut s, 220);
        s.keys.insert(K::C);
        path(&mut s, 120);
        assert!(s.eye.y - ground(s.eye) < 1.28);
        s.reset();
        s.pose(3);
        s.feet = s.eye - Vec3::Y * 1.685;
        s.swim = true;
        s.grounded = false;
        path(&mut s, 200);
        println!("reef {:?} floor {}", s.eye, ground(s.eye));
        assert!(s.under());
    }
    #[test]
    fn reef_album() {
        let mut s = Game::new();
        s.visit();
        s.notice();
        assert_eq!(s.nearby, 0);
        s.interaction();
        assert_eq!(s.talk, 0);
        s.interaction();
        assert_eq!(s.quest, 1);
        assert!(!s.photo_ready());
        s.pose(3);
        assert!(s.photo_ready());
        s.quest = 2;
        s.visit();
        s.notice();
        s.interaction();
        s.interaction();
        assert_eq!((s.quest, s.avatar), (3, 4));
        assert!(s.chase);
        for j in 1..3 {
            s.feet = village::place(j) + Vec3::X;
            s.notice();
            s.interaction();
            assert_eq!(s.talk, j as i32);
            s.interaction();
            assert_eq!(s.hour, if j == 1 { 17.68 } else { 12. })
        }
    }
    #[test]
    fn silence_footsteps() {
        let mut s = Game::new();
        s.fx = 1;
        assert_eq!(audio::listener(&s).step, 1);
        s.pose(3);
        s.fx = 1;
        assert_eq!(audio::listener(&s).step, 0);
        s.feet = s.eye - Vec3::Y * 1.685;
        s.keys.insert(K::W);
        s.fx = 0;
        for _ in 0..360 {
            s.tick(1. / 120., &scene().blocks);
            assert!(s.under());
            assert_eq!(audio::listener(&s).step, 0);
        }
        assert_eq!(s.count, 0)
    }
    #[test]
    fn adjustable_jump() {
        let mut heights = vec![];
        for m in [1., 2., 3.] {
            let mut s = Game::new();
            s.jump = m;
            let h = s.feet.y;
            s.keys.insert(K::Space);
            let mut max: f32 = 0.;
            for _ in 0..240 {
                s.tick(1. / 120., &scene().blocks);
                s.keys.clear();
                max = max.max(s.feet.y - h)
            }
            assert!(s.grounded);
            heights.push(max);
        }
        println!("Jump heights {heights:?}");
        assert!(heights[2] > 2.8 * heights[0])
    }
    #[test]
    fn travel_islands_and_village() {
        let w = scene();
        for (x, z, r, _) in grove::ISLES {
            let trees = w
                .groups
                .iter()
                .filter(|g| g.kind == 1)
                .flat_map(|g| &g.items)
                .filter(|i| i.pos().xz().distance(vec2(x, z)) < r)
                .count();
            println!("Island {x}, {z} trees {trees}");
            assert!(trees > 100)
        }
        let mut s = Game::new();
        s.visit();
        s.keys.insert(K::W);
        for _ in 0..200 {
            s.tick(1. / 120., &w.blocks)
        }
        assert!(s.feet.x > -17.6 && s.feet.x < -17.3);
        for j in [1, 2] {
            s.visit();
            s.yaw = if j == 1 { 0. } else { PI };
            s.keys.insert(K::W);
            for _ in 0..360 {
                s.tick(1. / 120., &w.blocks)
            }
            s.notice();
            assert_eq!(s.nearby, j)
        }
    }
    #[test]
    fn rocks_palm_boat() {
        let field = &scene().blocks;
        let mut s = Game::new();
        let p = level(vec3(-3.8, 0., 0.3));
        let (tree, i) = scene()
            .groups
            .iter()
            .filter(|g| g.kind == 1)
            .flat_map(|g| g.items.iter().map(move |i| (g, i)))
            .find(|(_, i)| i.pos().distance_squared(p) < 0.001)
            .unwrap();
        let point = |k: usize| i.tr.transform_point3(Vec3::from_slice(&tree.lod[0].v[k]));
        let c = (point(4 * 17) + point(4 * 17 + 8)) * 0.5;
        let v = vec3(c.x, p.y, c.z);
        println!(
            "Palm foot {p:?} collision {}. Trunk {c:?} collision {}",
            field.surface(p, 0.205, 1.79),
            field.surface(v, 0.205, 1.79)
        );
        assert!(field.surface(p, 0.205, 1.79) > p.y + 0.31);
        assert!(field.surface(v, 0.205, 1.79) >= c.y);
        let mut walker = Game::new();
        walker.feet = level(p + Vec3::X * 1.5);
        walker.yaw = -PI * 0.5;
        walker.keys.insert(K::W);
        for _ in 0..140 {
            walker.tick(1. / 120., field);
        }
        println!("Palm blocking at {:?}", walker.feet);
        assert!(walker.feet.x > p.x + 0.19);
        let mut obj = Ins::at(s.feet);
        obj.tr = Mat4::from_scale_rotation_translation(
            Vec3::splat(0.58),
            Quat::from_rotation_y(0.28),
            s.feet,
        );
        let geom = Mesh::import("boulder_01", 6, 0);
        let peak = geom.v.iter().max_by(|a, b| a[1].total_cmp(&b[1])).unwrap();
        let q = obj.tr.transform_point3(Vec3::from_slice(peak));
        let rocks = collision::Field::new(&[Group {
            items: vec![obj],
            lod: vec![geom],
            kind: 2,
            size: 1.,
            cutoff: 10.,
        }]);
        let h = rocks.surface(q, 0.01, 1.7);
        println!("Rock top {q:?}, collision height {h}");
        assert!((h - q.y).abs() < 0.07);
        assert_eq!(rocks.footstep(q, -0.2), audio::STONE);
        s.riding = true;
        s.chase = true;
        s.yaw = s.ship.z;
        s.eye = s.seat();
        s.keys.insert(K::W);
        for _ in 0..480 {
            s.tick(1. / 120., field);
            assert!(s.eye.y > 0.)
        }
        println!("F4 boat {:?}", s.ship);
        assert!(s.ship.w > 12.);
        assert!(field.hull_hits(vec3(-1., 0., 1.), Vec3::Z, Vec3::splat(500.)));
    }
    #[test]
    fn twelve_avatars_and_profiles() {
        let mut s = Game::new();
        s.switch(1);
        s.action(1);
        s.action(1);
        assert_eq!(s.quality, 4);
        s.selected = 2;
        for _ in 0..10 {
            s.action(1)
        }
        assert_eq!(s.scale, 1.5);
        assert!(!s.auto);
        s.switch(3);
        s.selected = 11;
        s.avatar = 0;
        s.action(1);
        assert_eq!(s.avatar, 0);
        s.quest = 3;
        for i in 0..12 {
            s.selected = (7 + i) % 12;
            s.action(1);
            let g = body(&s, true);
            assert_eq!(s.avatar, i);
            assert!(g.v.iter().flatten().all(|x| x.is_finite()));
            assert!(g.i.len() > 3500)
        }
    }

    #[test]
    fn solara_drive_stop_exit() {
        let w = &scene().blocks;
        let mut g = Game::new();
        g.solara();
        for _ in 0..40 {
            g.tick(1. / 120., w);
        }
        assert_eq!(g.city.closest(g.feet), Some(0));
        g.enter_car(w);
        assert_eq!(g.city.driver, Some(0));
        g.keys.insert(K::W);
        let start = g.feet;
        for _ in 0..202 {
            g.tick(1. / 120., w);
        }
        assert!(start.z - g.feet.z > 9., "{:?} -> {:?}", start, g.feet);
        let speed = g.city.cars[0].speed;
        g.keys.remove(&K::W);
        g.keys.insert(K::Space);
        g.keys.insert(K::A);
        for _ in 0..105 {
            g.tick(1. / 120., w);
        }
        assert!(g.city.cars[0].speed < speed * 0.2);
        assert!(g.city.cars[0].yaw < riviera::parking(0).1 - 0.001);
        g.enter_car(w);
        assert!(g.city.driver.is_none());
        assert!(!g.city.obstruct(g.feet, None, 0.2));
    }
    #[test]
    fn solara_drive_over_all_bridges() {
        let w = &scene().blocks;
        for z in [-69., 0., 69.] {
            for dir in [-1., 1.] {
                let mut g = Game::new();
                g.solara();
                for car in &mut g.city.cars {
                    car.pos = Vec3::ZERO;
                }
                let center = riviera::canal(z);
                let start = vec3(center.x - 23. * dir, city::O.y, center.y + 2.71 * dir);
                g.city.cars[0].pos = start;
                g.city.cars[0].yaw = dir * PI * 0.5;
                g.city.driver = Some(0);
                g.feet = start;
                g.keys.insert(K::W);
                for _ in 0..570 {
                    g.drive_city(1. / 120., w);
                    if (g.feet.x - center.x) * dir > 21. {
                        break;
                    }
                }
                assert!(
                    (g.feet.x - center.x) * dir > 21.,
                    "{start:?} blocked at {:?}",
                    g.feet
                );
            }
        }
    }
    #[test]
    fn solara_disembark_and_walk() {
        let w = &scene().blocks;
        for (s, z) in [(-1., 42.), (1., -40.)] {
            let mut g = Game::new();
            g.canal_trip();
            g.ship = riviera::canal(z);
            g.ship.x += 4. * s;
            g.local_board();
            assert!(!g.riding && !g.swim);
            let mut q = g.feet;
            assert_eq!(w.footstep(q, 0.), audio::WOOD);
            for sign in [s, -s] {
                for _ in 0..50 {
                    let old = q;
                    q.x += sign * 0.09;
                    let top = w.walk(old, &mut q, &mut g.vel, false, 0.);
                    assert!((old.x - q.x).abs() > 0.08, "blocked {old}");
                    q.y = top;
                }
            }
            g.eye = q + Vec3::Y * 1.68;
            g.transit = 0.;
            g.board();
            assert!(g.riding);
        }
        for (x, z) in [(128., -13.), (129., 11.), (120., 34.)] {
            let mut p = city::O + vec3(x, 0.12, z);
            for _ in 0..100 {
                let old = p;
                p.x += 0.1;
                p.y = w.walk(old, &mut p, &mut Vec3::default(), false, 0.);
                assert!((1.78..2.1).contains(&p.y), "pier {p:?}");
            }
        }
    }
    #[test]
    fn solara_canal_navigation() {
        let w = &scene().blocks;
        let mut g = Game::new();
        g.canal_trip();
        assert!(g.riding);
        g.keys.insert(K::W);
        let start = g.ship.y;
        for _ in 0..240 {
            g.tick(1. / 120., w);
        }
        assert!(g.ship.y < start - 9.);
        for i in -166..=166 {
            let s = riviera::canal(i as f32);
            assert!(
                !w.hull_hits(vec3(s.x, 0., s.y), forward(s.z), Vec3::ZERO),
                "hit at {i}"
            );
        }
        g.net.joined = true;
        let ship = g.ship;
        g.canal_trip();
        assert_eq!(ship, g.ship);
    }
    #[test]
    fn solara_mission_points_and_access() {
        let w = &scene().blocks;
        let mut g = Game::new();
        g.solara();
        assert!(w.surface(city::O + vec3(1., 3., 0.), 0.2, 1.) > 5.);
        for i in 0..30 {
            g.city.job = i;
            g.city_job(false);
            for n in 0..g.city.count() {
                g.city.stage = n;
                let p = g.city.goal();
                assert!(
                    city::here(p) && (w.surface(p, 0.2, 1.) - p.y).abs() < 0.3,
                    "{i} / {n} {p:?}"
                );
            }
            g.city.left = 0.001;
            g.city_tick(0.01, w);
            assert!(!g.city.active);
        }
    }
    #[test]
    fn solara_hit_reload_occlusion() {
        let w = &scene().blocks;
        let mut g = Game::new();
        g.solara();
        g.city.job = 2;
        g.city_job(false);
        let t = g.city.drone(g.time);
        let aim = |p: Vec3, g: &mut Game| {
            g.eye = p;
            let f = (t - g.eye).normalize();
            g.yaw = f.x.atan2(-f.z);
            g.pitch = f.y.asin();
            g.city.fire = true;
            g.city.cool = 0.;
            g.gun_tick(0.01, w);
        };
        aim(t + vec3(-42., -2., 0.), &mut g);
        assert_eq!(g.city.stage, 0);
        aim(t + vec3(0., -2., 7.), &mut g);
        assert_eq!(g.city.stage, 1);
        assert_eq!(g.city.mag[1], 28);
        g.city.mag[1] = 0;
        g.city.cool = 0.;
        g.gun_tick(0.01, w);
        assert!(g.city.reload > 0.);
        g.gun_tick(1.1, w);
        assert_eq!(g.city.mag[1], 30);
        g.reset();
        assert!(!g.city.active && g.city.gun == 0 && !g.city.fire);
    }
    #[test]
    fn solara_weapon_mesh() {
        let mut g = Game::new();
        g.solara();
        for avatar in 0..12 {
            g.avatar = avatar;
            for kind in 0..3 {
                g.city.gun = kind;
                for head in [true, false] {
                    let m = body(&g, head);
                    assert!(m.v.iter().flatten().all(|n| n.is_finite()));
                    assert!(m.i.iter().all(|i| (*i as usize) < m.v.len()));
                }
            }
        }
    }

    #[test]
    fn solara_campaign_rewards_and_tuning() {
        let w = &scene().blocks;
        let mut g = Game::new();
        g.solara();
        for i in 0..city::TITLES.len() {
            assert_eq!(g.city.job, i);
            g.city_job(false);
            for _ in 0..g.city.count() {
                let target = g.city.goal();
                g.feet = target;
                g.eye = target + Vec3::Y * 1.67;
                if i % 5 == 2 {
                    g.city.driver = None;
                    g.city.gun = 2;
                    let t = g.city.drone(g.time);
                    g.eye = t + vec3(0., -1., 3.);
                    g.pitch = 1f32.atan2(3.);
                    g.yaw = 0.;
                    g.city.cool = 0.;
                    g.city.fire = true;
                } else if i % 5 == 3 {
                    g.city.driver = Some((i * 3 + 1) % 16);
                } else {
                    g.city.driver = Some(0);
                }
                g.city_tick(0.008, w);
            }
            assert!(!g.city.active, "{} failed", city::TITLES[i]);
        }
        assert_eq!(g.city.done.count_ones(), 30);
        let cash = g.city.cash;
        for _ in 0..4 {
            g.tune_car();
        }
        assert_eq!(cash - g.city.cash, 3000);
        assert_eq!(g.city.tune, 3);
        g.reset();
        assert_eq!(g.city.tune, 3);
        assert_eq!(g.city.done.count_ones(), 30);
    }
}
