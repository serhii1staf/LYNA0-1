use super::*;
use fontdue::{Font, FontSettings};
use std::sync::OnceLock;
const TABS: [&str; 5] = ["Маршрут", "Видео", "Игра", "Герой", "Сеть"];
const N: [usize; 7] = [11, 10, 7, 12, 5, 6, 5];
const CYAN: [u8; 4] = [114, 230, 207, 255];
const SNOW: [u8; 4] = [245, 250, 251, 255];
const MUTE: [u8; 4] = [166, 190, 196, 255];
const BW: i32 = 644;
const BH: i32 = 745;
struct Canvas {
    v: Vec<u8>,
    w: i32,
    h: i32,
    x: i32,
    y: i32,
    k: f32,
}
pub fn font_for_sign() -> &'static Font {
    Canvas::font(true)
}
impl Canvas {
    fn avatar(&mut self, x: i32, y: i32, n: usize) {
        let face = [
            [242, 204, 44, 255],
            [248, 140, 131, 255],
            [141, 192, 180, 255],
            [224, 58, 45, 255],
            [180, 113, 51, 255],
            [240, 151, 165, 255],
            [75, 161, 115, 255],
            [54, 151, 172, 255],
        ][if n >= 5 { (n - 5).min(6) } else { 7 }];
        for j in 0..44 {
            for i in 0..44 {
                let u = i - 22i32;
                let v = j - 22i32;
                let inside = if n == 5 {
                    u.abs() < 19 && v.abs() < 18
                } else if n == 6 {
                    u.abs() < 11 + v / 2 && v.abs() < 21
                } else {
                    u * u + v * v < 404
                };
                if inside {
                    self.rect(x + i, y + j, 1, 1, face)
                }
            }
        }
        for k in if n == 11 { vec![0] } else { vec![-7, 7] } {
            for j in -8i32..=8 {
                for i in -6i32..=6 {
                    if i * i * 2 + j * j < 69 {
                        self.rect(
                            x + 22 + k + i,
                            y + 18 + j,
                            1,
                            1,
                            if i * i + j * j < 10 {
                                [4, 30, 38, 255]
                            } else {
                                SNOW
                            },
                        )
                    }
                }
            }
        }
        self.rect(x + 16, y + 31, 12, 2, [48, 20, 20, 255])
    }
    fn pixel(&mut self, x: i32, y: i32, c: [u8; 4]) {
        if x < 0 || x >= self.w || y < 0 || y >= self.h {
            return;
        }
        let i = ((y * self.w + x) * 4) as usize;
        self.v[i..i + 4].copy_from_slice(&c)
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: [u8; 4]) {
        for j in (y as f32 * self.k) as i32..((y + h) as f32 * self.k) as i32 {
            for i in (x as f32 * self.k) as i32..((x + w) as f32 * self.k) as i32 {
                self.pixel(self.x + i, self.y + j, c)
            }
        }
    }
    fn font(bold: bool) -> &'static Font {
        static F: [OnceLock<Font>; 2] = [OnceLock::new(), OnceLock::new()];
        let font = F[bold as usize].get_or_init(|| {
            let dir = std::env::var("WINDIR").unwrap_or_else(|_| "C:/Windows".to_string());
            let file = if bold { "seguisb.ttf" } else { "segoeui.ttf" };
            let d = std::fs::read(format!("{dir}/Fonts/{file}"))
                .or_else(|_| std::fs::read(format!("{dir}/Fonts/arial.ttf")))
                .unwrap();
            Font::from_bytes(d, FontSettings::default()).unwrap()
        });
        font
    }
    fn text_size(&self, size: f32, s: &str, bold: bool) -> f32 {
        let f = Self::font(bold);
        s.chars()
            .map(|c| f.metrics(c, (size * self.k).round()).advance_width)
            .sum()
    }
    fn center(&mut self, x: i32, y: i32, sz: f32, c: [u8; 4], s: &str, b: bool) {
        let width = self.text_size(sz, s, b);
        self.text(
            x - (width * 0.5 / self.k).round() as i32,
            y,
            sz,
            c,
            s,
            b,
            false,
        )
    }
    fn figure(&mut self, x: i32, y: i32, j: usize, c: [u8; 4]) {
        let arm = [
            (-20, 2, 14, -27),
            (-19, 9, 24, -31),
            (-4, -16, 4, -16),
            (-28, -7, 30, -14),
            (-23, -29, 22, -29),
            (-23, -19, 23, 4),
        ][j];
        let mut dot = |a: i32, b: i32, r: i32| {
            for i in -r..=r {
                for l in -r..=r {
                    if i * i + l * l <= r * r {
                        self.rect(x + a + i, y + b + l, 1, 1, c)
                    }
                }
            }
        };
        dot(0, -23, 7);
        let mut line = |a: i32, b: i32, u: i32, v: i32, r: i32| {
            for t in 0..=26 {
                dot(a + (u - a) * t / 26, b + (v - b) * t / 26, r)
            }
        };
        line(0, -11, 0, 8, 5);
        for d in [-1, 1] {
            line(
                0,
                -10,
                if d < 0 { arm.0 } else { arm.2 },
                if d < 0 { arm.1 } else { arm.3 },
                3,
            );
            line(
                0,
                8,
                d * if j == 3 { 24 } else { 13 },
                if (j == 4 || j == 5) && d < 0 { 11 } else { 27 },
                3,
            )
        }
    }
    fn text(&mut self, x: i32, y: i32, size: f32, c: [u8; 4], s: &str, bold: bool, right: bool) {
        let font = Self::font(bold);
        let px = (size * self.k).round();

        let mut left = x as f32 * self.k + self.x as f32;
        if right {
            left -= s
                .chars()
                .map(|c| font.metrics(c, px).advance_width)
                .sum::<f32>()
        }
        for ch in s.chars() {
            // Cache the glyph masks used to refresh the network overlay.
            type Glyph = (fontdue::Metrics, std::rc::Rc<Vec<u8>>);
            thread_local! {static CACHE:std::cell::RefCell<std::collections::HashMap<(char,u32,bool),Glyph>>=Default::default();}
            let (m, b) = CACHE.with(|c| {
                let mut c = c.borrow_mut();
                if c.len() > 4096 {
                    c.clear()
                }
                c.entry((ch, px as u32, bold))
                    .or_insert_with(|| {
                        let (m, b) = font.rasterize(ch, px);
                        (m, std::rc::Rc::new(b))
                    })
                    .clone()
            });
            for j in 0..m.height {
                for i in 0..m.width {
                    let a = b[j * m.width + i] as f32 / 255.;
                    if a == 0. {
                        continue;
                    }
                    let x = left.round() as i32 + i as i32 + m.xmin;
                    let y =
                        self.y + (y as f32 * self.k) as i32 + j as i32 - m.height as i32 - m.ymin;
                    let mut col = c;
                    if x < 0 || x >= self.w || y < 0 || y >= self.h {
                        continue;
                    }
                    let idx = ((y * self.w + x) * 4) as usize;
                    for k in 0..3 {
                        col[k] = (c[k] as f32 * a + self.v[idx + k] as f32 * (1. - a)) as u8
                    }
                    self.pixel(x, y, col)
                }
            }
            left += m.advance_width;
        }
    }
}
fn geometry(w: i32, h: i32) -> (i32, i32, f32) {
    let k = ((h as f32 - 22.) / BH as f32)
        .min(w as f32 / (BW + 24) as f32)
        .min(1.3);
    (
        ((w - (BW as f32 * k) as i32) / 2).min((w as f32 * 0.066) as i32),
        (h - (BH as f32 * k) as i32) / 2,
        k,
    )
}
fn yn(x: bool) -> String {
    if x {
        "Вкл.".into()
    } else {
        "Выкл.".into()
    }
}
impl Game {
    pub fn switch(&mut self, p: usize) {
        self.page = p;
        self.menu_dirty = true;
        self.selected = if p == 3 {
            (self.avatar + 7) % 12
        } else if p == 4 && !self.net.name.is_empty() && !self.net.active() {
            1
        } else {
            0
        };
    }
    pub fn select_at(&mut self, u: f32, v: f32) -> Option<i32> {
        let (w, h) = window::screen_size();
        let (x, y, k) = geometry(w as _, h as _);
        let (dx, dy) = ((u - x as f32) / k, (v - y as f32) / k);
        if !(30.0..614.).contains(&dx) {
            return None;
        }
        if (108.0..171.).contains(&dy) {
            return Some(100 + ((dx - 30.) / 116.8) as i32);
        }
        let rh = [36., 40., 56., 33., 56., 58., 63.][self.page];
        if !(191.0..(191. + N[self.page] as f32 * rh)).contains(&dy) {
            return None;
        }
        let row = ((dy - 191.) / rh) as usize;
        if row != self.selected {
            self.selected = row;
            self.menu_dirty = true
        }
        Some(if dx < 453. { -1 } else { 1 })
    }
    pub fn action(&mut self, d: i32) {
        if self.net.editing != 0 {
            self.net.finish(true)
        }
        if d >= 100 {
            self.switch((d - 100) as usize);
            return;
        }
        self.menu_dirty = true;
        let f = d as f32;
        match (self.page, self.selected) {
            (0, 0) => self.set_pause(false),
            (0, 6) => {
                self.arena();
                self.set_pause(false)
            }
            (0, 7) => {
                self.switch(4);
                if self.net.name.is_empty() {
                    self.net.edit(1)
                }
            }
            (0, 8) => self.switch(6),
            (5, _) => self.admin_action(d),
            (6, 0..=2) => {
                let i = self.selected;
                self.set_pause(false);
                self.embark(i)
            }
            (6, 3) => {
                self.pier();
                self.set_pause(false)
            }
            (6, 4) => self.set_pause(false),
            (0, 9) => {
                self.solara();
                self.set_pause(false)
            }
            (0, 10) => {
                self.save();
                window::quit()
            }
            (0, 4) if self.net.joined => {
                self.net.seat_cmd(true);
                self.set_pause(false)
            }
            (0, n) => {
                self.reset();
                match n {
                    2 => {
                        self.pose(3);
                        self.feet = self.eye - Vec3::Y * 1.685;
                        self.grounded = false
                    }
                    3 => {
                        self.pose(2);
                        self.feet = level(self.eye);
                        self.eye = self.feet + Vec3::Y * 1.685
                    }
                    4 => {
                        self.riding = true;
                        self.zoom = 1.;
                        self.chase = true;
                        self.yaw = self.ship.z;
                        self.eye = self.seat();
                        self.pitch = -0.222;
                    }
                    5 => self.visit(),
                    _ => (),
                }
                self.set_pause(false)
            }
            (1, 0) => {
                self.quality = (self.quality as i32 + d).rem_euclid(5) as usize;
                self.scale = [0.67, 0.87, 1.08, 1.09, 1.0][self.quality];
                self.distance = if self.quality == 4 { 1.20 } else { 1. }
            }
            (1, 1) => {
                self.auto = !self.auto;
                if self.auto {
                    self.scale = [0.67, 0.87, 1.08, 1.09, 1.0][self.quality]
                }
            }
            (1, 2) => {
                self.scale = ((self.scale * 20. + f).round() / 20.).clamp(0.55, 1.5);
                self.auto = false;
            }
            (1, 3) => self.distance = (self.distance + 0.1 * f).clamp(0.6, 1.6),
            (1, 4) => self.gamma = (self.gamma + 0.05 * f).clamp(0.6, 1.45),
            (1, 5) => self.fov = (self.fov + 0.03491 * f).clamp(0.82, 1.55),
            (1, 6) => self.toggle_full(),
            (1, 7) => self.cine = !self.cine,
            (1, 8) => self.heat = (self.heat + f * 0.1).clamp(-1., 1.),
            (1, 9) => self.color = (self.color + f * 0.05).clamp(0.5, 1.45),
            (2, 0) => self.hour = (self.hour + 0.25 * f).rem_euclid(24.),
            (2, 1) => {
                let list = [0., 0.25, 1., 3.];
                let i = list.iter().position(|x| *x == self.speed).unwrap_or(0);
                self.speed = list[(i as i32 + d).rem_euclid(4) as usize]
            }
            (2, 2) => self.jump = (self.jump + 0.25 * f).clamp(0.75, 3.),
            (2, 3) => self.mouse = (self.mouse + 0.1 * f).clamp(0.2, 3.),
            (2, 4) => self.bob = (self.bob + 0.05 * f).clamp(0., 1.),
            (2, 5) => self.volume = (self.volume + 0.05 * f).clamp(0., 1.),
            (2, 6) => {
                self.chase = !self.chase;
                if self.riding {
                    self.eye = self.seat()
                }
            }
            (3, n) => {
                let n = (n + 5) % 12;
                if n != 4 || self.quest == 3 {
                    self.avatar = n;
                    self.chase = true;
                    if self.riding {
                        self.eye = self.seat()
                    }
                }
            }
            (4, 0) | (4, 2) => {
                if !self.net.active() {
                    self.net.edit(if self.selected == 0 { 1 } else { 2 })
                }
            }
            (4, 1) | (4, 3) => {
                if self.net.active() {
                    if self.selected == 1 {
                        self.net.disconnect();
                        if self.riding {
                            self.reset()
                        }
                    } else {
                        self.arena();
                        self.set_pause(false)
                    }
                } else {
                    if self.riding {
                        self.reset()
                    }
                    self.net.auto = self.selected == 1;
                    self.net.start();
                    if self.net.active() {
                        self.net.profile()
                    }
                }
            }
            (4, 4) => self.set_pause(false),
            _ => (),
        }
    }
    pub fn reset(&mut self) {
        self.city.clear();
        self.play.wheel = false;
        self.play.act = 0;
        self.stop_gesture();
        self.helm.fly = false;
        self.helm.orbit = false;
        self.helm.gate = 0;
        self.play.planted = false;
        self.play.buffer = 0.;
        self.play.grace = 0.;
        self.play.latch = false;
        self.play.at_range = false;
        let g = Self::new();
        self.eye = g.eye;
        self.deck = None;
        self.feet = g.feet;
        self.pitch = g.pitch;
        self.yaw = g.yaw;
        if !self.net.joined {
            self.net.fleet = harbor::FLEET;
            self.net.slot = 0;
            self.ship = g.ship
        } else if self.riding {
            self.net.leaving = true;
            self.net.seat_cmd(false)
        }
        self.zoom = 0.;
        self.aim_zoom = 1.;
        self.vel = Vec3::ZERO;
        self.riding = false;
        self.swim = false;
        self.chase = false;
        self.transit = 0.;
        self.wet = 0.;
        self.exposure = 0.72 * self.gamma;
        self.stride = 0.;
        self.stir = 0.;
        self.fx = 0;
        self.talk = -1;
        self.nearby = -1;
        self.rudder = 0.;
        self.grounded = true;
        self.trail.fill(Vec4::ZERO);
        self.menu_dirty = true;
        self.duck = 0.;
        self.keys.clear();
    }
    pub fn set_pause(&mut self, p: bool) {
        self.keys.clear();
        self.pause = p;
        self.city.fire = false;
        self.city.trigger = false;
        self.city.aim = false;
        self.play.wheel = false;
        self.play.act = 0;
        self.net.board = false;
        if p {
            self.selected = 0;
        }
        if p {
            self.page = 0;
        }
        self.menu_dirty = true;
        window::set_cursor_grab(!p);
        window::show_mouse(p);
        if !p {
            self.save()
        }
    }
    pub fn toggle_full(&mut self) {
        self.full = !self.full;
        window::set_fullscreen(self.full);
        if !self.full {
            window::set_window_size(1440, 810);
            window::set_window_position(100, 80);
        }
        self.menu_dirty = true
    }

    pub fn menu_key(&mut self, k: K) {
        self.menu_dirty = true;
        let n = N[self.page];
        match k {
            K::Up | K::W => self.selected = (self.selected + n - 1) % n,
            K::Down | K::S => self.selected = (self.selected + 1) % n,
            K::Q => self.switch((self.page + 4) % 5),
            K::Tab | K::E => self.switch((self.page + 1) % 5),
            K::Left | K::A
                if self.page == 1 || self.page == 2 || (self.page == 5 && self.selected < 3) =>
            {
                self.action(-1)
            }
            K::Right | K::D
                if self.page == 1 || self.page == 2 || (self.page == 5 && self.selected < 3) =>
            {
                self.action(1)
            }
            K::Enter | K::Space => self.action(1),
            _ => (),
        }
    }
    pub fn save(&self) {
        let options = [
            self.quality as f32,
            self.scale,
            self.auto as u8 as f32,
            self.volume,
            self.bob,
            self.mouse,
            self.gamma,
            self.hour,
            self.speed,
            self.jump,
            self.distance,
            self.fov,
            self.avatar as f32,
            self.quest as f32,
            self.cine as u8 as f32,
            self.heat,
            self.color,
            self.helm.fps as u8 as f32,
            self.city.cash as f32,
            (self.city.done & 65535) as f32,
            (self.city.done >> 16) as f32,
            self.city.job as f32,
            self.city.tune as f32,
        ];
        let _ = std::fs::write("laguna.ini", options.map(|v| v.to_string()).join(" "));
    }
    pub fn load(&mut self) {
        if let Ok(cfg) = std::fs::read_to_string("laguna.ini") {
            let vals: Vec<f32> = cfg
                .split_whitespace()
                .filter_map(|v| v.parse().ok())
                .filter(|x: &f32| x.is_finite())
                .collect();
            if vals.len() >= 9 {
                self.quality = vals[0].clamp(0., 4.) as usize;
                self.scale = vals[1].clamp(0.55, 1.5);
                self.auto = vals[2] == 1.;
                self.volume = vals[3].clamp(0., 1.);
                self.bob = vals[4].clamp(0., 1.);
                self.mouse = vals[5].clamp(0.2, 3.);
                self.gamma = vals[6].clamp(0.6, 1.45);
                self.hour = vals[7].rem_euclid(24.);
                self.speed = vals[8].clamp(0., 3.);
                if vals.len() >= 23 {
                    self.city.tune = (vals[22] as u8).min(3);
                }
                if vals.len() >= 22 {
                    self.city.cash = vals[18] as u32;
                    self.city.done = (vals[19] as u32 & 65535) | ((vals[20] as u32 & 16383) << 16);
                    self.city.job = (vals[21] as usize).min(29);
                }
                if vals.len() > 17 {
                    self.helm.fps = vals[17] > 0.
                }
                if vals.len() >= 17 {
                    self.cine = vals[14] > 0.;
                    self.heat = vals[15].clamp(-1., 1.);
                    self.color = vals[16].clamp(0.5, 1.45)
                }
                if vals.len() >= 14 {
                    self.jump = vals[9].clamp(0.75, 3.);
                    self.distance = vals[10].clamp(0.6, 1.6);
                    self.fov = vals[11].clamp(0.82, 1.55);
                    self.avatar = vals[12].clamp(0., 11.) as usize;
                    self.quest = vals[13].clamp(0., 3.) as u8;
                }
            }
        }
    }
    pub unsafe fn menu(&mut self, id: u32, w: i32, h: i32) {
        let (w, h) = if !self.pause && !self.play.wheel && !self.net.board && w > 1440 {
            (1440, 1440 * h / w)
        } else {
            (w, h)
        };
        let (x, y, k) = geometry(w, h);
        let mut a = Canvas {
            v: vec![0; (w * h * 4) as usize],
            w,
            h,
            x,
            y,
            k,
        };

        let bg = [6, 23, 29, 233];
        let dim = [95, 136, 137, 146];
        let gold = [246, 197, 122, 255];
        if self.pause {
            a.rect(0, 0, BW, BH, bg);
            for j in 0..3 {
                for i in 0..55 {
                    let v = (i as f32 * 0.13 + j as f32 * 0.31).sin() * 4.;
                    a.rect(
                        35 + i,
                        49 + j * 10 + v as i32,
                        2,
                        4,
                        if j == 0 { SNOW } else { CYAN },
                    )
                }
            }
            a.text(111, 75, 43., SNOW, "Лагуна", true, false);
            a.text(
                605,
                61,
                16.,
                CYAN,
                match self.page {
                    5 => "В Л А Д Е Л Е Ц    /    P",
                    6 => "П Р И С Т А Н Ь    /    F8",
                    _ => "А Р Х И П Е Л А Г     /     V",
                },
                true,
                true,
            );
            a.rect(32, 165, 577, 1, dim);
            for (i, t) in TABS.iter().enumerate() {
                let c = if self.page == i { CYAN } else { MUTE };
                let x = 32 + i as i32 * 116;
                if self.page == i {
                    a.rect(x, 163, 108, 3, c)
                }
                a.text(x + [6, 10, 30, 25, 28][i], 143, 21., c, t, true, false)
            }
            let mins = (self.hour * 60.).round() as i32 % 1440;
            let pc = |x: f32| format!("{:0.0} %", x * 100.);
            let rows: Vec<(&str, String)> = match self.page {
                0 => vec![
                    ("Продолжить", "Esc".into()),
                    ("Песчаная коса", "F1".into()),
                    ("Коралловый риф", "F2".into()),
                    ("Закат в пальмовой роще", "F3".into()),
                    ("За штурвалом катера", "F4".into()),
                    ("Деревня Тала", "F5".into()),
                    ("Мишени на воде", "F7".into()),
                    ("Играть онлайн", "F6".into()),
                    ("Пристань и гонка", "F8".into()),
                    ("Солара   ·   Город", "M".into()),
                    ("Выйти из игры", "".into()),
                ],
                1 => vec![
                    (
                        "Качество",
                        ["Ноутбук", "Среднее", "Высокое", "Ультра", "Максимум"][self.quality]
                            .into(),
                    ),
                    ("Автомасштаб до 60 FPS", yn(self.auto)),
                    ("Разрешение рендера", pc(self.scale)),
                    ("Дальность прорисовки", pc(self.distance)),
                    ("Экспозиция", pc(self.gamma)),
                    ("Угол обзора", format!("{:0.0}°", self.fov.to_degrees())),
                    ("Полный экран", yn(self.full)),
                    ("Объёмное освещение", yn(self.cine)),
                    ("Теплота света", pc(self.heat)),
                    ("Насыщенность", pc(self.color)),
                ],
                2 => vec![
                    ("Время суток", format!("{:02}:{:02}", mins / 60, mins % 60)),
                    (
                        "Ход времени",
                        if self.speed == 0. {
                            "Пауза".into()
                        } else {
                            format!("{} ч / мин", self.speed)
                        },
                    ),
                    ("Высота прыжка", pc(self.jump)),
                    ("Чувствительность мыши", format!("{:0.1}", self.mouse)),
                    ("Покачивание камеры", pc(self.bob)),
                    ("Громкость", pc(self.volume)),
                    (
                        "Камера",
                        if self.chase {
                            "От третьего лица".into()
                        } else {
                            "От первого лица".into()
                        },
                    ),
                ],
                4 => vec![
                    (
                        "Имя игрока",
                        if self.net.editing == 1 {
                            format!("{}│", self.net.name)
                        } else if self.net.name.is_empty() {
                            "Ввести имя".into()
                        } else {
                            self.net.name.clone()
                        },
                    ),
                    (
                        if self.net.queue > 0 {
                            "Покинуть очередь"
                        } else if self.net.active() {
                            "Отключиться"
                        } else {
                            "Играть онлайн"
                        },
                        if self.net.active() || self.net.status != "Одиночная игра" {
                            self.net.status.clone()
                        } else {
                            "Быстрый подбор".into()
                        },
                    ),
                    (
                        "Код комнаты",
                        if self.net.active() {
                            self.net.code.clone()
                        } else {
                            format!(
                                "{}{}",
                                self.net.room,
                                if self.net.editing == 2 { "│" } else { "" }
                            )
                        },
                    ),
                    (
                        if self.net.active() {
                            "К мишеням"
                        } else {
                            "Войти по коду"
                        },
                        if self.net.active() {
                            "F7".into()
                        } else {
                            "С друзьями".into()
                        },
                    ),
                    ("Вернуться в игру", "Esc".into()),
                ],
                5 => vec![
                    (
                        "Скорость",
                        ["× 1", "× 1,5", "× 2", "× 3"][self.helm.speed].into(),
                    ),
                    (
                        "Полёт",
                        if self.riding {
                            "Выйдите на берег".into()
                        } else {
                            yn(self.helm.fly)
                        },
                    ),
                    (
                        "Выбрать игрока",
                        self.net
                            .others
                            .iter()
                            .find(|v| v.p.id == self.helm.target)
                            .map_or_else(
                                || {
                                    if !self.net.joined {
                                        "F6   Сеть".into()
                                    } else {
                                        "Нет выбора".into()
                                    }
                                },
                                |v| v.p.name.clone(),
                            ),
                    ),
                    (
                        "Телепортировать ко мне",
                        if self.riding {
                            "Сначала выйдите".into()
                        } else if self.net.owner && !self.helm.target.is_empty() {
                            "Enter".into()
                        } else {
                            "—".into()
                        },
                    ),
                    ("Сбросить скорость и полёт", "".into()),
                    ("Вернуться в игру", "P".into()),
                ],
                6 => {
                    let boat = |i: usize| {
                        let count = self
                            .net
                            .others
                            .iter()
                            .filter(|q| q.p.seat >= 0 && q.p.slot == i)
                            .count()
                            + usize::from(self.riding && self.net.slot == i);
                        let dist = self.eye.xz().distance(self.ship_at(i).xy());
                        (
                            harbor::NAMES[i],
                            format!("{:0.0} м   ·   кресла {} / 4", dist, count),
                        )
                    };
                    vec![
                        boat(0),
                        boat(1),
                        boat(2),
                        ("На причал", "Пешком".into()),
                        ("Вернуться в игру", "F8".into()),
                    ]
                }
                _ => [
                    "Губка Боб",
                    "Патрик",
                    "Сквидвард",
                    "Мистер Крабс",
                    "Сэнди",
                    "Гэри",
                    "Планктон",
                    "Исследователь",
                    "Семилучевая звезда",
                    "Медуза",
                    "Водолаз",
                    "Наутилус",
                ]
                .iter()
                .enumerate()
                .map(|(i, t)| {
                    (
                        *t,
                        if (i + 5) % 12 == self.avatar {
                            "Надето"
                        } else if i == 11 && self.quest != 3 {
                            "За снимок рифа"
                        } else {
                            "Примерить"
                        }
                        .to_string(),
                    )
                })
                .collect(),
            };
            for (i, (title, value)) in rows.iter().enumerate() {
                let h = [36, 40, 56, 33, 56, 58, 63][self.page];
                let y = 191 + i as i32 * h;
                let base = y + h / 2 + 7;
                let sel = self.selected == i;
                if sel {
                    a.rect(26, y, 592, h - 2, [28, 77, 81, 247]);
                    a.rect(26, y, 4, h - 2, CYAN)
                }
                let c = if sel { CYAN } else { SNOW };
                a.text(
                    47,
                    base,
                    if self.page == 3 || self.page == 5 {
                        19.
                    } else {
                        22.
                    },
                    c,
                    title,
                    sel,
                    false,
                );
                if self.page == 1 || self.page == 2 || (self.page == 5 && i < 3) {
                    a.text(424, base, 26., MUTE, "‹", false, false);
                    a.text(596, base, 26., MUTE, "›", false, false);
                    a.text(
                        575,
                        base,
                        18.,
                        if sel { CYAN } else { SNOW },
                        value,
                        true,
                        true,
                    );
                } else {
                    a.text(
                        592,
                        base,
                        18.,
                        if sel { CYAN } else { MUTE },
                        value,
                        true,
                        true,
                    )
                }
            }
            if self.page == 6 {
                a.text(
                    44,
                    540,
                    18.,
                    CYAN,
                    "Спринт   ·   7 ворот между буями",
                    true,
                    false,
                );
                a.text(
                    44,
                    573,
                    17.,
                    MUTE,
                    "Стартуйте у золотых флажков. Водитель задаёт курс.",
                    false,
                    false,
                );
                a.text(
                    44,
                    603,
                    17.,
                    MUTE,
                    "Четыре кресла и свободная палуба для друзей.",
                    false,
                    false,
                );
            }
            if self.page == 4 {
                for (j, line) in [
                    "Введите имя и нажмите Enter. Подбор найдёт сервер.",
                    "Для игры с друзьями используйте общий код.",
                    "Tab   Участники       F4   Катер       F7   Мишени",
                ]
                .iter()
                .enumerate()
                {
                    a.text(44, 504 + j as i32 * 35, 18., MUTE, line, false, false)
                }
            }
            let info = match self.page {
                5 => (
                    "Личный ключ   ·   Владелец",
                    "Пробел   Вверх      Ctrl   Вниз      Shift   Ускорение",
                ),
                6 => (
                    "Enter   Занять кресло        X   Встать на палубу",
                    "X  Встать с кресла     Пробел + движение  Спрыгнуть",
                ),

                4 => (
                    "До 15 игроков    ·    F8   Выбрать катер",
                    "F9    Показывать FPS      ·      Tab    Табло",
                ),
                1 => {
                    if self.quality == 4 || self.scale > 1.2 {
                        (
                            "Высокая нагрузка на видеокарту",
                            "Для GTX 970 выберите «Высокое» и автомасштаб.",
                        )
                    } else {
                        (
                            "Профиль GTX 970",
                            "Автомасштаб меняет разрешение по времени кадра.",
                        )
                    }
                }
                2 => (
                    "WASD   Ходьба     Shift   Бег     C   Нырок     Пробел   Вверх",
                    "E   Диалог или катер       V   Камера       F12   Снимок",
                ),
                3 => (
                    "Коллекция героев",
                    "Для смены вида крутите колёсико мыши или нажмите V.",
                ),
                _ => match self.quest {
                    0 => (
                        "Деревня Тала",
                        "Загляните к Мире за первым заданием. Нажмите F5.",
                    ),
                    1 => (
                        "Альбом Миры",
                        "Нырните у рифа на F2 и сделайте снимок на F12.",
                    ),
                    2 => (
                        "Альбом Миры",
                        "Возвращайтесь в деревню на F5 и поговорите с Мирой.",
                    ),
                    _ => (
                        "Альбом Миры   •   Готово",
                        "Костюм «Наутилус» добавлен в коллекцию.",
                    ),
                },
            };
            a.rect(36, 602, 570, 1, dim);
            a.text(40, 639, 18., gold, info.0, true, false);
            a.text(40, 669, 18., SNOW, info.1, false, false);
            a.text(
                40,
                718,
                16.,
                MUTE,
                "Q  /  E    Разделы       Enter    Выбрать       Esc    Вернуться",
                false,
                false,
            )
        } else {
            if (self.quest == 1 || self.quest == 2) && !city::here(self.feet) {
                a.x = (w as f32 * 0.029) as i32;
                a.y = (h as f32 * 0.049) as i32;
                a.rect(0, 0, 421, 71, bg);
                a.rect(0, 0, 3, 71, gold);
                a.text(19, 29, 19., gold, "Альбом Миры", true, false);
                a.text(
                    19,
                    54,
                    17.,
                    SNOW,
                    if self.quest == 1 {
                        "F2   Погрузитесь у рифа     F12   Снимок"
                    } else {
                        "F5   Вернитесь к Мире в деревню"
                    },
                    false,
                    false,
                )
            }
            if self.nearby >= 0 {
                let name = village::PEOPLE[self.nearby as usize].0;
                if self.talk >= 0 {
                    a.k = k.min(w as f32 / 801.);
                    a.x = (w - (771. * a.k) as i32) / 2;
                    a.y = h - (206. * a.k) as i32;
                    let (line, reaction) = self.speech();
                    a.rect(0, 0, 771, 166, bg);
                    a.rect(0, 0, 4, 166, CYAN);
                    a.text(29, 42, 24., CYAN, name, true, false);
                    a.text(29, 84, 20., SNOW, line, false, false);
                    a.text(29, 137, 20., gold, reaction, true, false);
                    a.text(735, 137, 18., MUTE, "Esc   Уйти", false, true)
                } else {
                    a.x = (w - (298. * k) as i32) / 2;
                    a.y = h - (118. * k) as i32;
                    a.rect(0, 0, 298, 57, bg);
                    a.text(22, 37, 22., CYAN, "E", true, false);
                    a.text(
                        53,
                        37,
                        20.,
                        SNOW,
                        &format!("Говорить  •  {name}"),
                        true,
                        false,
                    )
                }
            }
        }
        if !self.pause && !self.net.board && !self.play.wheel {
            a.k = k.min(w as f32 / 746.);
            a.x = (w - (618. * a.k) as i32) / 2;
            a.y = (h as f32 * 0.052) as i32;
            if self.net.queue > 0 || self.play.notice > 0. {
                let msg = if self.net.queue > 0 {
                    format!(
                        "{}   ·   Вы в очереди № {}     F6  Отменить",
                        self.net.code, self.net.queue
                    )
                } else {
                    self.play.message.clone()
                };
                a.rect(0, 0, 618, 49, bg);
                a.rect(0, 0, 4, 49, CYAN);
                a.center(309, 32, 19., SNOW, &msg, true);
            }
            if (self.play.at_range || self.play.act > 0) && self.talk < 0 {
                a.y = h - (92. * a.k) as i32;
                a.rect(0, 0, 618, 65, bg);
                a.rect(0, 0, 618, 2, CYAN);
                a.text(
                    20,
                    28,
                    18.,
                    SNOW,
                    &format!(
                        "F   Кокосы  {} / 6        G   Копьё        R   Жесты",
                        self.play.ammo
                    ),
                    true,
                    false,
                );
                a.text(
                    598,
                    29,
                    21.,
                    gold,
                    &format!("{} очк.", self.score()),
                    true,
                    true,
                );
                a.text(
                    20,
                    52,
                    16.,
                    MUTE,
                    "Удерживайте для прицела и отпустите для броска",
                    false,
                    false,
                );
            }
        }
        if !self.pause && !self.net.board && !self.play.wheel && self.talk < 0 {
            a.k = k.min(w as f32 / 790.);
            if self.helm.fps || self.helm.fly {
                a.x = w - (157. * a.k) as i32;
                a.y = (24. * a.k) as i32;
                a.rect(0, 0, 134, 39, bg);
                let msg = if self.helm.measured > 0. {
                    format!("{:0.0} FPS", self.helm.measured)
                } else if self.helm.fps {
                    "FPS  ···".into()
                } else {
                    "ПОЛЁТ".into()
                };
                a.center(
                    67,
                    26,
                    18.,
                    CYAN,
                    if self.helm.fps { &msg } else { "ПОЛЁТ" },
                    true,
                )
            }
            if self.riding && self.play.act == 0 {
                let slot = self.net.slot;
                let gate = self.helm.gate;
                let delta = harbor::ROUTE[gate] - self.ship.xy();
                let df = delta.normalize_or_zero().dot(forward(self.ship.z).xz());
                let side = delta.dot(vec2(self.ship.z.cos(), self.ship.z.sin()));
                let arrow = if df < -0.35 {
                    "Разворот"
                } else if df > 0.966 {
                    "Прямо"
                } else if side > 0. {
                    "Вправо"
                } else {
                    "Влево"
                };
                let elapsed = if gate > 0 {
                    format!("{:0.1} с", (self.time - self.helm.start).max(0.))
                } else if self.helm.best > 0 {
                    format!("Лучшее   {:0.2} с", self.helm.best as f32 * 0.001)
                } else {
                    "Старт".into()
                };
                a.x = (w as f32 * 0.028) as i32;
                a.y = h - (102. * a.k) as i32;
                a.rect(0, 0, 427, 73, bg);
                a.rect(0, 0, 4, 73, gold);
                a.text(
                    20,
                    28,
                    18.,
                    SNOW,
                    &format!(
                        "{}  ·  {:0.0} км/ч    ·    {}",
                        harbor::NAMES[slot],
                        self.ship.w.abs() * 3.6,
                        elapsed
                    ),
                    true,
                    false,
                );
                a.text(
                    20,
                    55,
                    17.,
                    CYAN,
                    &format!(
                        "Ворота  {} / 7     {}  {:0.0} м     ·    X  Палуба",
                        gate + 1,
                        arrow,
                        delta.length()
                    ),
                    false,
                    false,
                );
            }
        }
        if city::here(self.feet)
            && !self.riding
            && !self.pause
            && !self.net.board
            && !self.play.wheel
            && self.talk < 0
        {
            let d = &self.city;
            a.k = k.min(w as f32 / 935.);
            let ink = [5, 19, 30, 217];
            let amber = [255, 193, 91, 255];
            a.x = (25. * a.k) as i32;
            a.y = h - (199. * a.k) as i32;
            a.rect(0, 0, 174, 174, ink);
            static MAP: OnceLock<Vec<[u8; 4]>> = OnceLock::new();
            let map = MAP.get_or_init(|| {
                (0..86 * 86)
                    .map(|i| {
                        riviera::map_color(
                            vec2((i % 86) as f32 - 42.5, (i / 86) as f32 - 42.5) * 4.72,
                        )
                    })
                    .collect()
            });
            for (i, c) in map.iter().enumerate() {
                a.rect(1 + (i % 86) as i32 * 2, 1 + (i / 86) as i32 * 2, 2, 2, *c);
            }
            let dot = |p: Vec3| {
                let q = (p - city::O) / 2.36;
                (87 + q.x as i32, 87 + q.z as i32)
            };
            let (x, y) = dot(self.feet);
            let dir = forward(self.yaw);
            for i in 0..=9 {
                a.rect(
                    x + (dir.x * i as f32) as i32 - 1,
                    y + (dir.z * i as f32) as i32 - 1,
                    3,
                    3,
                    CYAN,
                );
            }
            a.rect(x - 3, y - 3, 7, 7, SNOW);
            for c in &d.cars {
                let (cx, cy) = dot(c.pos);
                a.rect(cx - 1, cy - 1, 3, 3, [151, 173, 184, 240]);
            }
            if d.active {
                let (tx, ty) = dot(d.goal());
                a.rect(tx - 5, ty - 5, 11, 11, amber);
                a.rect(tx - 2, ty - 2, 5, 5, ink);
            }
            a.x += (187. * a.k) as i32;
            a.y += (62. * a.k) as i32;
            a.rect(0, 0, 388, 112, ink);
            a.rect(0, 0, 3, 112, if d.active { amber } else { CYAN });
            a.text(
                16,
                25,
                15.,
                CYAN,
                &format!("С О Л А Р А     /     {} из 30", d.done.count_ones()),
                true,
                false,
            );
            a.text(372, 25, 16., SNOW, &format!("{} $", d.cash), true, true);
            a.text(16, 52, 21., SNOW, city::TITLES[d.job], true, false);
            if d.active {
                a.text(
                    374,
                    52,
                    16.,
                    amber,
                    &format!(
                        "{} / {}    {} с",
                        d.stage + 1,
                        d.count(),
                        d.left.ceil() as u32
                    ),
                    true,
                    true,
                );
                a.text(16, 78, 16., SNOW, d.task(), false, false);
                a.text(
                    16,
                    101,
                    15.,
                    amber,
                    &format!(
                        "{} м      J   Отменить",
                        d.goal().xz().distance(self.feet.xz()).round() as u32
                    ),
                    true,
                    false,
                );
            } else {
                a.text(16, 77, 16., MUTE, d.task(), false, false);
                a.text(
                    16,
                    101,
                    16.,
                    amber,
                    "J   Принять       N   Следующий заказ",
                    true,
                    false,
                );
            }
            a.x = w - (306. * a.k) as i32;
            a.y = h - (137. * a.k) as i32;
            a.rect(0, 0, 280, 112, ink);
            if let Some(i) = d.driver {
                a.text(
                    15,
                    33,
                    24.,
                    SNOW,
                    &format!("{:03}   км/ч", (d.cars[i].speed.abs() * 3.6) as u32),
                    true,
                    false,
                );
                a.text(
                    15,
                    61,
                    16.,
                    CYAN,
                    "WASD   Руль и газ     E   Выйти",
                    true,
                    false,
                );
                a.text(
                    15,
                    88,
                    15.,
                    MUTE,
                    "Пробел   Ручник   U   Тюнинг",
                    false,
                    false,
                );
                if d.heat > 0. {
                    a.text(
                        264,
                        31,
                        15.,
                        [255, 118, 82, 255],
                        &format!("Слежка  {} с", d.heat.ceil() as u32),
                        true,
                        true,
                    );
                    a.rect(0, 109, (280. * d.heat / 12.) as i32, 3, [255, 106, 62, 255]);
                }
            } else {
                if d.gun == 0 {
                    a.text(
                        15,
                        33,
                        19.,
                        CYAN,
                        if d.closest(self.feet).is_some() {
                            "E    Угнать машину"
                        } else {
                            "Пешком"
                        },
                        true,
                        false,
                    );
                    a.text(
                        15,
                        62,
                        16.,
                        SNOW,
                        "1   Пистолет     2   Карабин",
                        true,
                        false,
                    );
                    a.text(
                        15,
                        89,
                        15.,
                        MUTE,
                        "V   Камера     F10   Ноутбук",
                        false,
                        false,
                    );
                } else {
                    let name = if d.reload > 0. {
                        "Зарядка"
                    } else if d.gun == 1 {
                        "Пистолет"
                    } else {
                        "Карабин"
                    };
                    a.text(
                        15,
                        33,
                        20.,
                        CYAN,
                        &format!("{}       {:02}", name, d.mag[d.gun - 1]),
                        true,
                        false,
                    );
                    a.text(
                        15,
                        62,
                        16.,
                        SNOW,
                        "ЛКМ   Огонь    ПКМ   Прицел",
                        true,
                        false,
                    );
                    a.text(
                        15,
                        89,
                        15.,
                        MUTE,
                        "T   Зарядить    3   Убрать",
                        false,
                        false,
                    );
                    a.x = w / 2;
                    a.y = h / 2;
                    a.k = a.k.max(1.);
                    let col = if d.hit > 0. { amber } else { SNOW };
                    for sign in [-1, 1] {
                        a.rect(sign * 10 - 4, -2, 9, 4, ink);
                        a.rect(-2, sign * 10 - 4, 4, 9, ink);
                        a.rect(sign * 10 - 3, -1, 7, 2, col);
                        a.rect(-1, sign * 10 - 3, 2, 7, col);
                    }
                    a.rect(-2, -2, 5, 5, ink);
                    a.rect(-1, -1, 3, 3, col);
                }
            }
        }
        if self.play.wheel && !self.pause {
            a.k = (h as f32 / 676.).min(w as f32 / 600.).min(1.65);
            a.x = w / 2;
            a.y = h / 2;
            let choice = self.play.pick;
            let radius = (241. * a.k).ceil() as i32;
            for v in -radius..=radius {
                for u in -radius..=radius {
                    let p = vec2(u as f32, v as f32) / a.k;
                    let r = p.length();
                    if r > 240. || r > 89. && r < 97. {
                        continue;
                    }
                    let sector = (p.x.atan2(-p.y) / TAU * 6.).rem_euclid(6.);
                    let active = (sector.round() as u8 % 6) + 1 == choice;
                    let face = if r <= 89. {
                        if r > 86. {
                            CYAN
                        } else {
                            [5, 25, 32, 239]
                        }
                    } else if (sector.fract() - 0.5).abs() < 0.014 {
                        continue;
                    } else if active {
                        if r > 233. {
                            [213, 255, 239, 255]
                        } else {
                            CYAN
                        }
                    } else if r > 237. {
                        [110, 173, 180, 239]
                    } else {
                        [6, 27, 36, 222]
                    };
                    a.pixel(a.x + u, a.y + v, face)
                }
            }
            for (j, name) in play::GESTURES.iter().enumerate() {
                let theta = TAU * j as f32 / 6.;
                let (x, y) = ((theta.sin() * 168.) as i32, (-theta.cos() * 168.) as i32);
                let pick = choice == j as u8 + 1;
                let ink = if pick { [4, 43, 50, 255] } else { SNOW };
                a.figure(x, y - 12, j, ink);
                a.center(x, y + 38, 18., ink, &format!("{}  {}", j + 1, name), true);
            }
            a.center(0, -21, 14., CYAN, "Э М О Ц И И", true);
            a.center(
                0,
                9,
                21.,
                SNOW,
                if choice == 0 {
                    "Стоп"
                } else {
                    play::GESTURES[choice as usize - 1]
                },
                true,
            );
            a.center(0, 37, 15., MUTE, "Отпустите R", false);
            a.rect(-162, 259, 324, 38, [4, 23, 31, 210]);
            a.center(0, 278, 17., SNOW, "Мышь  ·  1–6      Esc   Отмена", true);
        }
        if self.net.board && !self.pause {
            let count = self.net.others.len() + 1;
            let cols = if count > 8 { 2 } else { 1 };
            let width = if cols == 2 { 1104 } else { 560 };
            let rows = (count.min(8)) as i32;
            let height = 118 + rows * 58;
            a.k = k
                .min(w as f32 / (width as f32 + 48.))
                .min((h as f32 * 0.904) / height as f32);
            a.x = (w - (width as f32 * a.k) as i32) / 2;
            a.y = (h as f32 * 0.046) as i32;
            a.rect(0, 0, width, height, [4, 23, 31, 242]);
            a.rect(0, 0, width, 3, CYAN);
            let title = if self.net.joined {
                format!("{}    /    {} из 15", self.net.code, count)
            } else if self.net.queue > 0 {
                self.net.status.clone()
            } else {
                "Одиночная игра".into()
            };
            a.text(24, 40, 22., SNOW, &title, true, false);
            a.text(width - 22, 39, 16., CYAN, "ТАБЛО     /     TAB", true, true);
            for j in 0..count {
                let (name, avatar, ping, seat, score) = if j == 0 {
                    (
                        if self.net.name.is_empty() {
                            "Вы"
                        } else {
                            self.net.name.as_str()
                        },
                        self.avatar,
                        self.net.ping,
                        self.net.seat,
                        self.score(),
                    )
                } else {
                    let p = &self.net.others[j - 1].p;
                    (p.name.as_str(), p.a, p.ping, p.seat, p.score)
                };
                let x = 14 + (j / 8) as i32 * 544;
                let y = 57 + (j % 8) as i32 * 58;
                a.rect(
                    x,
                    y,
                    532,
                    54,
                    if j == 0 {
                        [20, 65, 72, 250]
                    } else {
                        [14, 43, 51, 243]
                    },
                );
                a.avatar(x + 9, y + 5, avatar);
                a.text(x + 65, y + 23, 18., SNOW, name, true, false);
                let hero = if avatar >= 5 {
                    net::HERO[(avatar - 5).min(6)]
                } else {
                    ["Исследователь", "Звезда", "Медуза", "Водолаз", "Наутилус"][avatar]
                };
                let standing = if j == 0 {
                    self.deck.map(|d| d.slot)
                } else {
                    self.net.others[j - 1].p.deck.map(|d| d[0] as usize)
                };
                let role = match seat {
                    0 => "    ·    Капитан",
                    1..=3 => "    ·    Пассажир",
                    _ if standing.is_some() => "    ·    Палуба",
                    _ => "",
                };
                a.text(
                    x + 65,
                    y + 44,
                    15.,
                    MUTE,
                    &format!(
                        "{hero}{role}{}",
                        if let Some(k) = standing {
                            format!("  {}", k + 1)
                        } else if seat >= 0 {
                            format!(
                                "  {}",
                                1 + if j == 0 {
                                    self.net.slot
                                } else {
                                    self.net.others[j - 1].p.slot
                                }
                            )
                        } else {
                            String::new()
                        }
                    ),
                    false,
                    false,
                );
                let best = if j == 0 {
                    self.helm.best
                } else {
                    self.net.others[j - 1].p.best
                };
                if best > 0 {
                    a.text(
                        x + 401,
                        y + 44,
                        14.,
                        MUTE,
                        &format!("{:0.2} с", best as f32 * 0.001),
                        false,
                        true,
                    )
                }
                a.text(
                    x + 401,
                    y + if best > 0 { 23 } else { 34 },
                    17.,
                    gold,
                    &format!("{score} очк."),
                    true,
                    true,
                );
                a.text(
                    x + 513,
                    y + 34,
                    17.,
                    CYAN,
                    &if self.net.joined {
                        format!("{ping} мс")
                    } else {
                        "—".into()
                    },
                    true,
                    true,
                )
            }
            a.center(
                width / 2,
                91 + rows * 58,
                16.,
                MUTE,
                "F6   Сеть       F4   Катер       F7   Мишени       R   Жесты",
                true,
            );
        }
        gpu::bind(11, id);
        gl::TexImage2D(
            gl::TEXTURE_2D,
            0,
            gl::RGBA8 as i32,
            w,
            h,
            0,
            gl::RGBA,
            gl::UNSIGNED_BYTE,
            a.v.as_ptr() as _,
        );
        self.menu_dirty = false;
    }
}
