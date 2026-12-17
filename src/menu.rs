use super::*;
use fontdue::{Font, FontSettings};
use std::sync::OnceLock;
const TABS: [&str; 5] = ["Маршрут", "Графика", "Игра", "Герой", "Сеть"];
const N: [usize; 5] = [7, 7, 7, 12, 4];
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
    fn text(&mut self, x: i32, y: i32, size: f32, c: [u8; 4], s: &str, bold: bool, right: bool) {
        static F: [OnceLock<Font>; 2] = [OnceLock::new(), OnceLock::new()];
        let font = F[bold as usize].get_or_init(|| {
            let dir = std::env::var("WINDIR").unwrap_or_else(|_| "C:/Windows".to_string());
            let file = if bold { "seguisb.ttf" } else { "segoeui.ttf" };
            let d = std::fs::read(format!("{dir}/Fonts/{file}"))
                .or_else(|_| std::fs::read(format!("{dir}/Fonts/arial.ttf")))
                .unwrap();
            Font::from_bytes(d, FontSettings::default()).unwrap()
        });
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
        self.selected = if p == 3 { (self.avatar + 7) % 12 } else { 0 };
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
        let rh = if self.page == 3 { 33. } else { 56. };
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
                self.scale = [0.74, 0.87, 1.08, 1.09, 1.0][self.quality];
                self.distance = if self.quality == 4 { 1.20 } else { 1. }
            }
            (1, 1) => {
                self.auto = !self.auto;
                if self.auto {
                    self.scale = [0.74, 0.87, 1.08, 1.09, 1.0][self.quality]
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
            (4, 0) | (4, 1) => {
                if !self.net.active() {
                    self.net.edit(self.selected + 1)
                }
            }
            (4, 2) => {
                if self.net.active() {
                    self.net.disconnect()
                } else {
                    if self.riding {
                        self.reset()
                    }
                    self.net.start();
                    if self.net.active() {
                        self.net.profile()
                    }
                }
            }
            (4, 3) => self.set_pause(false),
            _ => (),
        }
    }
    pub fn reset(&mut self) {
        let g = Self::new();
        self.eye = g.eye;
        self.feet = g.feet;
        self.pitch = g.pitch;
        self.yaw = g.yaw;
        if !self.net.joined {
            self.ship = g.ship
        } else if self.riding {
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
            K::Left | K::A if self.page == 1 || self.page == 2 => self.action(-1),
            K::Right | K::D if self.page == 1 || self.page == 2 => self.action(1),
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
                "А Р Х И П Е Л А Г     /     III",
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
                    ("Выйти из игры", "".into()),
                ],
                1 => vec![
                    (
                        "Качество",
                        ["Низкое", "Среднее", "Высокое", "Ультра", "Максимум"][self.quality].into(),
                    ),
                    ("Автомасштаб до 60 FPS", yn(self.auto)),
                    ("Разрешение рендера", pc(self.scale)),
                    ("Дальность прорисовки", pc(self.distance)),
                    ("Экспозиция", pc(self.gamma)),
                    ("Угол обзора", format!("{:0.0}°", self.fov.to_degrees())),
                    ("Полный экран", yn(self.full)),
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
                        "Код комнаты",
                        format!(
                            "{}{}",
                            self.net.room,
                            if self.net.editing == 2 { "│" } else { "" }
                        ),
                    ),
                    (
                        if self.net.active() {
                            "Отключиться"
                        } else {
                            "Подключиться"
                        },
                        self.net.status.clone(),
                    ),
                    ("Вернуться в игру", "Esc".into()),
                ],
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
                let h = if self.page == 3 { 33 } else { 56 };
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
                    if self.page == 3 { 19. } else { 22. },
                    c,
                    title,
                    sel,
                    false,
                );
                if self.page == 1 || self.page == 2 {
                    a.text(424, y + 36, 28., MUTE, "‹", false, false);
                    a.text(596, y + 36, 28., MUTE, "›", false, false);
                    a.text(
                        575,
                        y + 35,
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
            if self.page == 4 {
                for (j, line) in [
                    "1   Введите имя и нажмите Enter.",
                    "2   С друзьями укажите один и тот же код комнаты.",
                    "3   Нажмите «Подключиться» и вернитесь в игру.",
                    "Tab   Кто в комнате       F4   Занять место в катере",
                ]
                .iter()
                .enumerate()
                {
                    a.text(44, 464 + j as i32 * 35, 18., MUTE, line, false, false)
                }
            }
            let info = match self.page {
                4 => (
                    "До восьми игроков  ·  Четыре места на катере",
                    "Видны имя, герой, положение и задержка связи.",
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
            if self.quest == 1 || self.quest == 2 {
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
        if self.net.board && !self.pause {
            a.k = k.min(w as f32 / 680.);
            a.x = (w - (620. * a.k) as i32) / 2;
            a.y = (h as f32 * 0.046) as i32;
            let count = self.net.others.len() + 1;
            a.rect(0, 0, 620, 123 + count as i32 * 57, [4, 23, 31, 242]);
            a.rect(0, 0, 620, 3, CYAN);
            a.text(
                23,
                41,
                23.,
                SNOW,
                &if self.net.joined {
                    format!("{}     /     {} из 8", self.net.room, count)
                } else {
                    "Одиночная игра".into()
                },
                true,
                false,
            );
            a.text(593, 39, 17., CYAN, "TAB     УЧАСТНИКИ", true, true);
            for j in 0..count {
                let (name, avatar, ping, seat) = if j == 0 {
                    (
                        if self.net.name.is_empty() {
                            "Вы"
                        } else {
                            self.net.name.as_str()
                        },
                        self.avatar,
                        self.net.ping,
                        self.net.seat,
                    )
                } else {
                    let p = &self.net.others[j - 1].p;
                    (p.name.as_str(), p.a, p.ping, p.seat)
                };
                let y = 57 + j as i32 * 57;
                a.rect(
                    14,
                    y,
                    592,
                    54,
                    if j == 0 {
                        [20, 65, 72, 250]
                    } else {
                        [14, 43, 51, 243]
                    },
                );
                a.avatar(25, y + 5, avatar);
                a.text(84, y + 24, 19., SNOW, name, true, false);
                let hero = if avatar >= 5 {
                    net::HERO[(avatar - 5).min(6)]
                } else {
                    "Водолаз"
                };
                a.text(84, y + 45, 15., MUTE, hero, false, false);
                if seat >= 0 {
                    a.text(
                        433,
                        y + 33,
                        17.,
                        gold,
                        if seat == 0 {
                            "Капитан"
                        } else {
                            "Пассажир"
                        },
                        false,
                        true,
                    )
                }
                a.text(
                    587,
                    y + 34,
                    18.,
                    CYAN,
                    &if self.net.joined {
                        format!("{} мс", ping)
                    } else {
                        "—".into()
                    },
                    true,
                    true,
                );
            }
            a.text(
                24,
                95 + count as i32 * 57,
                17.,
                MUTE,
                "F6   Сетевая игра         F4   Катер         E   Выйти из катера",
                false,
                false,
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
