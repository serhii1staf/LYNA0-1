use super::*;
pub const FLEET: [Vec4; 3] = [
    vec4(9., -11., 2.36, 0.),
    vec4(9., -20., 1.571, 0.),
    vec4(9., -3.85, 1.571, 0.),
];
pub const NAMES: [&str; 3] = ["Коралл", "Лазурь", "Янтарь"];
pub const ROUTE: [Vec2; 7] = [
    vec2(32., -10.),
    vec2(75., -30.),
    vec2(121., -6.),
    vec2(130., 49.),
    vec2(84., 74.),
    vec2(41., 46.),
    vec2(28., 8.),
];
#[derive(Default)]
pub struct Helm {
    pub fps: bool,
    pub measured: f32,
    pub speed: usize,
    pub fly: bool,
    pub target: String,
    pub orbit: bool,
    pub gate: usize,
    pub best: u32,
    pub start: f32,
    pub update: f32,
    pub last_speed: f32,
    pub drift: f32,
}
pub fn deck(p: Vec3, r: f32) -> Option<f32> {
    if (p.x - 4.18).abs() < 0.89 + r && p.z >= -21.48 - r && p.z <= -2.3 + r {
        Some(0.73)
    } else if p.x <= 3.32 && (p.z + 6.76).abs() < 4.14 + r && p.x >= 1.57 - r {
        Some(((((p.x + r - 1.57) / 0.34).floor()).clamp(0., 4.) - 1.) * 0.183)
    } else if (-3.8 - r..4.18 + r).contains(&p.x) && (p.z + 14.).abs() < 1.06 + r {
        Some(0.73 + (-p.x).max(0.) * 0.067)
    } else {
        None
    }
}
impl Game {
    pub fn is_owner(&self) -> bool {
        if self.net.active() {
            self.net.joined && self.net.owner
        } else {
            owner::local()
        }
    }
    pub fn revise_access(&mut self) {
        if (self.helm.speed != 0 || self.helm.fly || self.page == 5) && !self.is_owner() {
            self.helm.speed = 0;
            self.helm.fly = false;
            if self.page == 5 {
                self.switch(4)
            }
        }
    }
    pub fn ship_at(&self, i: usize) -> Vec4 {
        if i == self.net.slot {
            self.ship
        } else {
            self.net.fleet[i.min(2)]
        }
    }
    pub fn vessel_at(&self, i: usize) -> Ins {
        if i == self.net.slot {
            return vessel(self);
        }
        let (p, q) = boat_pose(self.ship_at(i), self.time);
        Ins::rot(p, q, Vec3::ONE, Vec3::ONE)
    }
    pub fn locate_ship(&mut self, i: usize) {
        if i == self.net.slot {
            return;
        }
        self.net.fleet[self.net.slot] = self.ship;
        self.ship = self.net.fleet[i];
        self.net.slot = i;
        self.helm.gate = 0;
        self.helm.drift = 0.;
        self.trail.fill(Vec4::ZERO);
    }
    pub fn embark(&mut self, i: usize) {
        self.city.clear();
        if self.riding {
            self.toast("Нажмите E, чтобы покинуть текущий катер".into());
            return;
        }
        self.helm.fly = false;
        self.stop_gesture();
        self.helm.gate = 0;
        if self.net.joined {
            self.net.seat_at(true, i);
            return;
        }
        self.locate_ship(i);
        self.deck = None;
        self.riding = true;
        self.zoom = 1.;
        self.aim_zoom = 1.;
        self.chase = true;
        self.swim = false;
        self.vel = Vec3::ZERO;
        self.duck = 0.;
        self.rudder = 0.;
        self.transit = 0.;
        self.yaw = self.ship.z;
        self.pitch = -0.222;
        self.eye = self.seat();
    }
    pub fn relocate(&mut self, mut p: Vec3) {
        self.city.clear();
        if self.riding && self.net.joined {
            self.net.leaving = true;
            self.net.seat_cmd(false)
        }
        self.deck = None;
        self.riding = false;
        self.helm.fly = false;
        self.play.act = 0;
        self.stop_gesture();
        self.play.planted = false;
        self.play.at_range = false;
        self.talk = -1;
        self.play.wheel = false;
        self.keys.clear();
        p.y =
            p.y.max(ground(p))
                .max(deck(p, 0.).unwrap_or(-100.))
                .max(-1.27);
        self.feet = p;
        self.eye = p + Vec3::Y * 1.685;
        self.swim = p.y < -0.86;
        self.grounded = false;
        self.duck = 0.;
        self.vel = Vec3::ZERO;
        self.stride = 0.;
        self.transit = 0.;
        self.menu_dirty = true
    }
    pub fn pier(&mut self) {
        self.relocate(vec3(4.28, 0.73, -11.));
        self.yaw = PI * 0.5;
        self.pitch = -0.166;
        self.toast("Пристань    ·    E  Кресло    ·    X  Палуба    ·    F8  Катера".into())
    }
    pub fn contacts(&self, p: Vec3, d: Vec3) -> bool {
        for j in 0..3 {
            if j == self.net.slot {
                continue;
            }
            let boat = self.ship_at(j);
            let f = forward(boat.z).xz();
            let delta = p.xz() - boat.xy();
            if delta.length_squared() > 66. {
                continue;
            }
            for k in [-2.34, 0., 2.45] {
                let q = delta + d.xz() * k;
                if (q - f * q.dot(f).clamp(-2.35, 2.35)).length_squared() < 5.67 {
                    return true;
                }
            }
        }
        false
    }
    pub fn navigate(&mut self, dt: f32) {
        self.helm.update -= dt;
        if self.helm.update <= 0. {
            self.helm.update = 0.43;
            if self.helm.fps || self.riding || self.helm.fly {
                self.menu_dirty = true
            }
        }
        if !self.riding || self.net.joined {
            if !self.riding {
                self.helm.gate = 0;
            }
            return;
        }
        if self.helm.gate != 0 && self.time - self.helm.start > 180. {
            self.helm.gate = 0
        }
        if self.ship.xy().distance(ROUTE[self.helm.gate]) < 8. {
            if self.helm.gate == 0 {
                self.helm.start = self.time
            }
            self.helm.gate += 1;
            self.fx = 10;
            self.menu_dirty = true;
            if self.helm.gate == ROUTE.len() {
                let t = ((self.time - self.helm.start) * 1000.) as u32;
                self.helm.best = if self.helm.best == 0 {
                    t
                } else {
                    t.min(self.helm.best)
                };
                self.toast(format!(
                    "Финиш    {:0.2} с     ·     Рекорд  {:0.2} с",
                    t as f32 * 0.001,
                    self.helm.best as f32 * 0.001
                ));
                self.helm.gate = 0;
            }
        }
    }
    pub fn admin_action(&mut self, d: i32) {
        if !self.is_owner() {
            return;
        }
        match self.selected {
            0 => self.helm.speed = (self.helm.speed as i32 + d).rem_euclid(4) as usize,
            1 if !self.riding => {
                self.helm.fly = !self.helm.fly;
                self.vel = Vec3::ZERO;
                self.swim = false;
                self.stop_gesture();
            }
            2 => {
                if !self.net.others.is_empty() {
                    let idx = self
                        .net
                        .others
                        .iter()
                        .position(|q| q.p.id == self.helm.target);
                    let next = idx.map_or(0, |j| {
                        (j as i32 + d).rem_euclid(self.net.others.len() as i32) as usize
                    });
                    self.helm.target = self.net.others[next].p.id.clone()
                }
            }
            3 if self.net.owner && !self.riding => {
                if self.net.others.iter().any(|q| q.p.id == self.helm.target) {
                    self.net.summon(self.helm.target.clone());
                    self.set_pause(false)
                }
            }
            4 => {
                self.helm.speed = 0;
                self.helm.fly = false;
                self.vel = Vec3::ZERO
            }
            5 => self.set_pause(false),
            _ => (),
        }
    }
}
pub fn pier_model() -> Mesh {
    let mut g = Mesh::default();
    let y = Vec3::Y;
    let steel = vec3(0.32, 0.364, 0.39);
    let wood = vec3(0.579, 0.379, 0.224);
    for i in 0..5 {
        let x = 1.74 + i as f32 * 0.34;
        let h = (i as f32 - 1.) * 0.183;
        for z in [-10.51, -7.84, -5.18, -2.97] {
            g.twig(
                vec3(x, -1.58, z),
                vec3(x, h - 0.038, z),
                0.071,
                0.075,
                wood * 0.67,
                34,
                8,
            );
        }
        g.pad(
            vec3(x, h - 0.056, -6.76),
            vec3(0.167, 0.056, 4.14),
            wood,
            34,
        );
    }
    for i in 0..=62 {
        let p = vec3(4.18, 0.676, -21.32 + i as f32 * 0.304);
        let c = wood * (0.89 + 0.21 * hash(i, 142));
        g.pad(p, vec3(0.904, 0.054, 0.148), c, 34);
        for d in [-1., 1.] {
            let q = p + Vec3::X * 0.787 * d;
            if i % 8 == 0 || i == 62 {
                if !(d < 0. && (q.z + 14.).abs() < 1.22) {
                    g.twig(q - y * 4., q + y * 0.392, 0.112, 0.099, c * 0.72, 34, 13);
                    g.oval(q + y * 0.389, vec3(0.104, 0.031, 0.104), steel, 16, 11);
                    for j in 0..4 {
                        let r = q + y * (0.14 + 0.038 * j as f32);
                        g.twig(
                            r,
                            r + y * 0.032,
                            0.113,
                            0.113,
                            vec3(0.804, 0.71, 0.501),
                            18,
                            12,
                        )
                    }
                    if i % 16 == 0 {
                        g.twig(
                            q + y * 0.398,
                            q + y * 0.603,
                            0.072,
                            0.071,
                            vec3(1., 0.759, 0.313),
                            30,
                            12,
                        );
                        g.oval(q + y * 0.61, vec3(0.105, 0.043, 0.105), steel, 16, 10)
                    }
                }
            }
        }
    }
    for i in 0..24 {
        let x = -3.66 + i as f32 * 0.296;
        let p = vec3(x, 0.676 + (-x).max(0.) * 0.067, -14.);
        g.pad(
            p,
            vec3(0.145, 0.056, 1.051),
            wood * (0.86 + 0.24 * hash(i, 83)),
            34,
        )
    }
    for d in [-1., 1.] {
        let p = vec3(4.18 + d * 0.658, 0.506, -21.38);
        g.twig(p, p + Vec3::Z * 19.14, 0.157, 0.157, wood * 0.64, 34, 8);
        let p = vec3(-3.66, 0.56, -14. + d * 0.83);
        g.twig(p, p + Vec3::X * 7.65, 0.118, 0.118, wood * 0.75, 34, 8)
    }
    g
}
pub fn buoys(g: &mut Mesh, s: &Game) {
    let y = Vec3::Y;
    for (i, gate) in ROUTE.iter().enumerate() {
        if gate.distance_squared(s.eye.xz()) > 148. * 148. {
            continue;
        }
        let v = (*gate - if i == 0 { vec2(9., -10.) } else { ROUTE[i - 1] }).normalize_or_zero();
        let right = vec3(-v.y, 0., v.x);
        for d in [-1., 1.] {
            let mut p = vec3(gate.x, 0., gate.y) + right * (8. * d);
            p.y = wave(p, s.time);
            let col = if s.helm.gate == i {
                vec3(1., 0.519, 0.053)
            } else {
                vec3(0.038, 0.532, 0.562)
            };
            g.oval(p, vec3(0.42, 0.234, 0.42), col, 15, 13);
            g.twig(p, p + y * 0.952, 0.27, 0.128, col, 15, 10);
            g.twig(
                p + y * 0.425,
                p + y * 0.643,
                0.218,
                0.196,
                Vec3::ONE,
                18,
                10,
            );
            g.twig(p + y * 0.88, p + y * 2.36, 0.036, 0.028, Vec3::ONE, 16, 7);
            g.surface(6, 1, 30, col, |a, b| {
                p + right * (a * 1.15 * d)
                    + y * (2.364 - b * 0.581 * (1. - a))
                    + Vec3::Z * (a * 0.116 * (6. * s.time + 5. * a).sin())
            });
        }
    }
}
