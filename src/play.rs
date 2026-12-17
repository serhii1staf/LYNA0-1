use super::*;
pub const GESTURES: [&str; 6] = ["Привет", "Диско", "Хлопки", "Сёрф", "Прыжки", "Вертушка"];
pub const TARGETS: [Vec3; 3] = [
    vec3(-0.1, 1.15, 17.),
    vec3(2.5, 1.15, 20.),
    vec3(4.8, 1.15, 24.5),
];
const FRUIT: [(f32, f32); 17] = [
    (-3.05, 1.47),
    (-2.97, -1.93),
    (-5.24, 4.8),
    (-7.71, 12.02),
    (-7.26, 20.43),
    (-8.65, 18.16),
    (-6.88, 16.54),
    (-8.25, 23.2),
    (-7.68, 24.5),
    (-11.3, 21.3),
    (-14.2, 27.4),
    (-10.7, 30.7),
    (-17.3, 32.),
    (-9., -5.34),
    (-10.6, -13.),
    (-6.3, -17.),
    (-5.7, -21.24),
];
pub fn spot(i: usize) -> Vec3 {
    let (x, z) = FRUIT[i];
    level(vec3(x, 0., z)) + Vec3::Y * 0.145
}
#[derive(Default)]
pub struct Play {
    pub hide: bool,
    pub wheel: bool,
    pub cursor: Vec2,
    pub pick: u8,
    pub em: u8,
    pub et: f32,
    pub comeback: bool,
    pub act: u8,
    pub wind: f32,
    pub delay: f32,
    pub locked: bool,
    pub ammo: usize,
    pub score: u32,
    pub fruit: [f32; 17],
    pub message: String,
    pub notice: f32,
    pub at_range: bool,
    pub blink: [f32; 3],
    pub heading: f32,
    pub planted: bool,
    pub grace: f32,
    pub buffer: f32,
    pub latch: bool,
    shots: Vec<Shot>,
}
struct Shot {
    k: u8,
    p: Vec3,
    v: Vec3,
    life: f32,
    own: bool,
    landed: bool,
    water: bool,
    impact: f32,
}
impl Play {
    pub fn new() -> Self {
        Self {
            ammo: 3,
            ..Self::default()
        }
    }
    pub fn spawn(&mut self, k: u8, p: Vec3, v: Vec3, own: bool) {
        if !p.is_finite() || !v.is_finite() || v.length() > 33. {
            return;
        }
        if self.shots.len() >= 56 {
            self.shots.remove(0);
        }
        self.shots.push(Shot {
            k,
            p,
            v,
            own,
            life: 0.,
            landed: false,
            water: false,
            impact: 0.,
        })
    }
    pub fn radial(&mut self, dx: f32, dy: f32) {
        self.cursor = (self.cursor + vec2(dx, dy)).clamp_length_max(124.);
        self.pick = if self.cursor.length_squared() < 18. * 18. {
            0
        } else {
            1 + ((self.cursor.x.atan2(-self.cursor.y) / TAU * 6.).round() as i32).rem_euclid(6)
                as u8
        }
    }
}
pub fn hit(a: Vec3, b: Vec3) -> Option<(usize, f32, Vec3)> {
    if b.x <= a.x {
        return None;
    }
    for (i, o) in TARGETS.iter().enumerate() {
        if a.x <= o.x && b.x > o.x {
            let p = a.lerp(b, (o.x - a.x) / (b.x - a.x));
            let d = p.distance(*o);
            if d <= 0.86 {
                return Some((i, d, p));
            }
        }
    }
    None
}
fn flight(p: Vec3, v: Vec3, t: f32) -> Vec3 {
    p + v * t - Vec3::Y * (4.905 * t * t)
}
impl Game {
    pub fn score(&self) -> u32 {
        if self.net.joined {
            self.net.score
        } else {
            self.play.score
        }
    }
    pub fn toast(&mut self, msg: String) {
        self.play.message = msg;
        self.play.notice = 2.28;
        self.menu_dirty = true
    }
    pub fn has_overlay(&self) -> bool {
        if self.play.hide {
            return false;
        }
        city::here(self.feet)
            || self.riding
            || self.helm.fps
            || self.helm.fly
            || self.play.wheel
            || self.play.notice > 0.
            || self.play.at_range
            || self.play.act > 0
            || self.net.queue > 0
            || self.net.board
            || self.nearby >= 0
            || (1..=2).contains(&self.quest)
    }
    pub fn arena(&mut self) {
        self.reset();
        self.feet = level(vec3(-8.3, 0., 20.));
        self.eye = self.feet + Vec3::Y * 1.685;
        self.yaw = PI * 0.5;
        self.pitch = ((1.15 - self.eye.y) / 10.8).atan();
        self.play.ammo = self.play.ammo.max(3);
        self.play.at_range = true;
        self.toast("Мишени на воде   ·   Попадите в центр".into())
    }
    pub fn stop_gesture(&mut self) {
        self.play.em = 0;
        self.play.et = 0.;
        if self.play.comeback {
            self.chase = false;
            self.play.comeback = false
        }
    }
    pub fn gesture(&mut self, id: u8) {
        self.play.wheel = false;
        self.menu_dirty = true;
        if id == 0 || id == self.play.em {
            self.stop_gesture();
            return;
        }
        if self.swim {
            self.toast("Выйдите на берег для жеста".into());
            return;
        }
        self.play.em = id;
        self.play.et = 0.;
        self.play.comeback |= !self.chase;
        self.chase = true;
        if self.riding {
            self.play.em = 1
        }
    }
    pub fn prepare(&mut self, k: u8) {
        if self.play.delay > 0. || self.play.act != 0 || self.play.wheel {
            return;
        }
        if self.under() {
            self.toast("Всплывите для броска".into());
            return;
        }
        if k == 1 && self.play.ammo == 0 {
            self.toast("Подберите кокосы на песке у пальм".into());
            return;
        }
        self.stop_gesture();
        self.play.act = k;
        self.play.wind = 0.05;
        self.play.locked = false;
        self.menu_dirty = true
    }
    pub fn release(&mut self, k: u8) {
        if self.play.act == k && self.play.wind > 0. {
            self.play.wind = -1.;
            self.play.delay = if k == 1 { 0.63 } else { 0.88 };
        }
    }
    fn aim(&self) -> (Vec3, Vec3) {
        let dir = self.dir();
        let right = forward(self.yaw).cross(Vec3::Y);
        let from = if self.riding {
            vessel(self)
                .tr
                .transform_point3(net::seat_position(self.net.seat))
        } else {
            self.eye
        };
        let o = from + dir * 0.54 + right * 0.196 - Vec3::Y * 0.113;
        let mut dest = from + dir * 10.8;
        if self.riding {
            dest = self.eye + dir * (11. + self.eye.distance(from))
        }
        let speed = if self.play.act == 1 { 16.2 } else { 23.7 };
        let mut v = (dest - o).normalize_or_zero() * speed;
        v.y += 4.905 * (dest - o).length().min(14.) / speed;
        if self.riding {
            v += forward(self.ship.z) * self.ship.w * 0.41
        }
        (o, v.clamp_length_max(31.8))
    }
    pub fn play_tick(&mut self, dt: f32) {
        let in_range = self.feet.xz().distance_squared(vec2(-8.3, 20.)) < 5.3 * 5.3 && !self.riding;
        if self.play.at_range != in_range {
            self.play.at_range = in_range;
            self.menu_dirty = true
        }
        if self.play.notice > 0. {
            self.play.notice -= dt;
            if self.play.notice <= 0. {
                self.menu_dirty = true
            }
        }
        if self.play.em > 0 {
            self.play.et += dt;
            if self.play.et > if self.play.em == 1 { 3.4 } else { 6.2 }
                || self.swim
                || (!self.riding && self.vel.length() > 1.8)
            {
                self.stop_gesture()
            }
        }
        self.play.delay = (self.play.delay - dt).max(0.);
        for a in &mut self.play.blink {
            *a = (*a - dt).max(0.)
        }
        if self.play.act > 0 {
            if self.play.wind > 0. {
                self.play.wind = (self.play.wind + dt * 3.52).min(1.)
            } else {
                self.play.wind = (self.play.wind + dt * 2.05).min(0.);
                if self.play.wind > -0.762 && !self.play.locked {
                    self.play.locked = true;
                    let (o, v) = self.aim();
                    let k = self.play.act;
                    if k == 1 {
                        self.play.ammo = self.play.ammo.saturating_sub(1)
                    }
                    self.play.spawn(k, o, v, true);
                    if self.net.joined {
                        self.net.fire(k, o, v)
                    }
                    self.fx = 9;
                    self.menu_dirty = true
                }
                if self.play.wind >= 0. {
                    self.play.act = 0;
                    self.menu_dirty = true
                }
            }
        }
        for (i, (x, z)) in FRUIT.into_iter().enumerate() {
            if self.play.fruit[i] > 0. {
                self.play.fruit[i] -= dt;
                continue;
            }
            if !self.riding
                && !self.swim
                && self.play.ammo < 6
                && self.feet.xz().distance_squared(vec2(x, z)) < 0.94
                && self.feet.distance(spot(i)) < 1.15
            {
                self.play.fruit[i] = 12.;
                self.play.ammo += 1;
                self.fx = 10;
                self.toast(format!("Подобран кокос    ·    {} / 6", self.play.ammo))
            }
        }
        let mut note = None;
        for sh in &mut self.play.shots {
            sh.life += dt;
            if sh.landed {
                if sh.water {
                    sh.p.y = wave(sh.p, self.time) + 0.038
                }
                if sh.own
                    && sh.k == 1
                    && !self.riding
                    && self.play.ammo < 6
                    && self.feet.distance(sh.p) < 1.1
                {
                    sh.life = 10.;
                    self.play.ammo += 1;
                    note = Some("Кокос подобран".into())
                }
                continue;
            }
            let a = sh.p;
            sh.p = flight(sh.p, sh.v, dt);
            sh.v.y -= 9.81 * dt;
            if let Some((i, d, pos)) = hit(a, sh.p) {
                sh.p = pos;
                sh.landed = true;
                sh.impact = sh.life;
                self.play.blink[i] = 0.49;
                if sh.own {
                    let pts = (if d < 0.24 {
                        5
                    } else if d < 0.54 {
                        3
                    } else {
                        1
                    }) + u32::from(sh.k == 1);
                    if !self.net.joined {
                        self.play.score += pts
                    }
                    note = Some(format!(
                        "{}    +{}",
                        if d < 0.24 {
                            "В яблочко!"
                        } else {
                            "Попадание"
                        },
                        pts
                    ));
                    self.fx = 10
                }
            } else if sh.p.y < 3. || sh.life > 2. {
                let water = wave(sh.p, self.time);
                let floor = ground(sh.p);
                if sh.p.y <= floor.max(water) + 0.057 {
                    sh.water = water > floor;
                    sh.landed = true;
                    sh.impact = sh.life;
                    sh.p.y = if sh.water {
                        water + 0.038
                    } else {
                        floor + if sh.k == 1 { 0.14 } else { 0.025 }
                    };
                    if sh.own && sh.water {
                        self.fx = 11
                    }
                }
            }
        }
        self.play
            .shots
            .retain(|s| s.life < 7. && (s.k == 1 || !s.landed || s.life - s.impact < 2.4));
        if let Some(text) = note {
            self.toast(text)
        }
    }
}
const NUT: Vec3 = vec3(0.464, 0.259, 0.117);
const TEAL: Vec3 = vec3(0.034, 0.539, 0.509);
const CREAM: Vec3 = vec3(1., 0.902, 0.684);
pub fn prop(g: &mut Mesh, k: u8, p: Vec3, f: Vec3) {
    if k == 1 {
        g.oval(p, vec3(0.131, 0.145, 0.128), NUT, 39, 22);
        for i in 0..3 {
            let a = i as f32 * TAU / 3.;
            g.oval(
                p + vec3(0.034 * a.cos(), 0.134, 0.034 * a.sin()),
                Vec3::splat(0.016),
                NUT * 0.36,
                18,
                7,
            )
        }
    } else {
        let a = p - f * 0.856;
        let b = p + f * 0.585;
        g.twig(a, b, 0.017, 0.023, vec3(0.672, 0.411, 0.195), 34, 10);
        for i in 0..8 {
            let x = p + f * (0.05 + i as f32 * 0.026);
            g.twig(x, x + f * 0.022, 0.026, 0.026, TEAL, 18, 8)
        }
        g.twig(b, b + f * 0.034, 0.034, 0.048, CREAM, 16, 10);
        g.twig(
            b + f * 0.034,
            b + f * 0.238,
            0.052,
            0.002,
            vec3(0.695, 0.833, 0.9),
            16,
            8,
        );
        g.twig(a, a + f * 0.17, 0.025, 0.022, vec3(0.97, 0.29, 0.09), 15, 8)
    }
}
pub fn objects(s: &Game) -> Mesh {
    let mut g = Mesh::default();
    harbor::buoys(&mut g, s);
    let y = Vec3::Y;
    let x = Vec3::X;
    if s.eye.xz().distance_squared(vec2(0., 20.)) < 64. * 64. {
        for (j, p) in TARGETS.into_iter().enumerate() {
            let base = vec3(p.x, wave(p, s.time) * 0.61, p.z);
            let accent = if s.play.blink[j] > 0. {
                vec3(1., 0.58, 0.09)
            } else {
                TEAL
            };
            g.oval(base, vec3(0.58, 0.18, 0.76), accent, 15, 18);
            g.oval(base + y * 0.091, vec3(0.55, 0.102, 0.727), CREAM, 15, 18);
            g.twig(base, p - y * 0.81, 0.047, 0.044, NUT, 34, 10);
            g.twig(p - x * 0.049, p + x * 0.041, 0.864, 0.864, NUT, 34, 36);
            for side in [-1., 1.] {
                let radii = [0., 0.233, 0.26, 0.506, 0.538, 0.779, 0.865];
                for h in 0..6 {
                    let shade = [
                        vec3(1., 0.196, 0.072),
                        CREAM,
                        accent,
                        CREAM,
                        vec3(0.058, 0.126, 0.189),
                        CREAM,
                    ][h];
                    g.surface(
                        38,
                        1,
                        if s.play.blink[j] > 0. { 30 } else { 38 },
                        shade,
                        |a, b| {
                            let r = radii[h] * (1. - b) + radii[h + 1] * b;
                            p + vec3(0.05 * side, (a * TAU).cos() * r, (a * TAU).sin() * r)
                        },
                    )
                }
            }
            let top = p + vec3(0.035, 1.363, 0.);
            g.twig(p, top, 0.022, 0.017, NUT, 34, 7);
            g.surface(9, 1, 15, vec3(0.976, 0.277, 0.079), |u, v| {
                top + vec3(
                    0.068 * u * (8. * u + s.time * 4.).sin(),
                    -0.281 * v * (1. - u) - 0.107 * u,
                    0.494 * u,
                )
            })
        }
    }
    for (i, (u, v)) in FRUIT.into_iter().enumerate() {
        if s.play.fruit[i] <= 0. && s.eye.xz().distance_squared(vec2(u, v)) < 30. * 30. {
            prop(&mut g, 1, spot(i), x);
        }
    }
    if s.play.act != 0 && s.play.wind > 0. {
        let (o, v) = s.aim();
        let mut a = o;
        for j in 1..=24 {
            let p = flight(o, v, j as f32 * 0.043);
            if let Some((_, _, point)) = hit(a, p) {
                g.oval(
                    point - x * 0.11,
                    Vec3::splat(0.072),
                    vec3(0.09, 1., 0.819),
                    30,
                    9,
                );
                break;
            }
            if p.y < 0. {
                break;
            }
            if j > 2 {
                g.oval(p, Vec3::splat(0.013 + j as f32 * 0.0013), CREAM, 30, 7)
            }
            a = p
        }
    }
    for shot in &s.play.shots {
        if shot.p.distance_squared(s.eye) > 92. * 92. {
            continue;
        }
        let f = shot.v.normalize_or_zero();
        let center = if shot.landed && shot.k == 2 {
            shot.p - f * 0.763
        } else {
            shot.p
        };
        if !(shot.water && shot.k == 2) {
            prop(&mut g, shot.k, center, f)
        }
        if shot.landed {
            let dt = shot.life - shot.impact;
            if dt < 0.58 {
                for j in 0..14 {
                    let a = j as f32 * 2.39;
                    let q = shot.p
                        + vec3(
                            a.cos() * 1.06,
                            1.86 + (a * 1.77).sin() * 1.025,
                            a.sin() * 1.22,
                        ) * dt
                        - y * 4.905 * dt * dt;
                    g.oval(
                        q,
                        Vec3::splat(0.033 * (1. - dt / 0.58)),
                        if shot.water {
                            vec3(0.825, 0.964, 1.)
                        } else {
                            CREAM
                        },
                        30,
                        6,
                    )
                }
            }
        }
    }
    g
}
impl Game {
    pub fn showcase(&mut self, n: u32) {
        if n >= 50 {
            self.solara();
            self.time = 5.7;
            self.play.notice = 0.;
            self.avatar = 0;
            self.helm.fps = false;
            self.city.job = 1;
            self.exposure = 0.75;
            self.hour = 14.22;
            self.pause = false;
            self.blend = 0.;
            match n {
                52 | 53 => {
                    self.city.driver = Some(0);
                    let c = self.city.cars[0];
                    self.feet = c.pos;
                    self.eye = self.feet + Vec3::Y * 1.197 - forward(c.yaw).cross(Vec3::Y) * 0.385
                        + forward(c.yaw) * 0.085;
                    self.zoom = if n == 52 { 1. } else { 0. };
                    self.yaw = c.yaw;
                    self.pitch = if n == 53 { -0.076 } else { -0.098 };
                    self.city_job(false);
                }
                54 => {
                    self.city.gun = 2;
                    self.city.job = 2;
                    self.city.active = true;
                    self.city.left = 152.;
                }
                _ => {
                    let (p, target) = match n {
                        50 => {
                            self.ship = riviera::canal(46.);
                            self.ship.w = 7.;
                            for (j, t) in self.trail.iter_mut().enumerate() {
                                *t = riviera::canal(49. + j as f32 * 1.29);
                                t.w = (1. - j as f32 * 0.036).max(0.);
                            }
                            (vec3(-22., 19., 100.), vec3(3., 2., 14.))
                        }
                        51 => (vec3(131., 15., 64.), vec3(117., 4., -9.)),
                        55 => (vec3(140., 21., 118.), vec3(123., -2., -14.)),
                        56 => (vec3(87., 110., 290.), vec3(0., 6., 0.)),
                        _ => {
                            self.hour = 19.55;
                            self.exposure = 1.36;
                            (vec3(0., 5., 52.), vec3(1., 6., -32.))
                        }
                    };
                    self.eye = city::O + p;
                    let d = (target - p).normalize();
                    self.yaw = d.x.atan2(-d.z);
                    self.pitch = d.y.asin();
                    self.feet = Vec3::ZERO;
                }
            }
            return;
        }
        self.play = Play::new();
        self.menu_dirty = true;
        self.avatar = 5;
        if n == 32 || n == 33 || n == 34 {
            self.arena();
            self.play.notice = 0.;
            self.play.wind = 1.;
            self.play.act = if n == 33 {
                2
            } else if n == 32 {
                1
            } else {
                0
            };
            if n == 34 {
                self.play.wheel = true;
                self.play.pick = 2;
                self.chase = true;
                self.zoom = 0.88
            }
        }
        if n == 35 || n == 36 {
            self.arena();
            self.play.notice = 0.;
            self.chase = true;
            self.zoom = 0.78;
            self.play.em = if n == 35 { 2 } else { 4 };
            self.avatar = if n == 35 { 5 } else { 6 };
            self.play.et = 1.88;
            self.play.heading = self.yaw;
            self.play.planted = true;
        }
        if n == 38 || n == 39 {
            self.pier();
            self.play.notice = 0.;
            self.eye = vec3(-1.7, 5.53, -6.8);
            self.yaw = 0.99;
            self.pitch = -0.43;
            if n == 39 {
                self.pause = true;
                self.blend = 1.;
                self.page = 6;
                self.selected = 1
            }
        }
        if n == 40 && owner::local() {
            self.pause = true;
            self.blend = 1.;
            self.page = 5;
            self.selected = 1
        }
        if n == 41 || n == 42 {
            self.embark(if n == 41 { 1 } else { 2 });
            self.helm.fps = true;
            self.helm.measured = 0.;
            self.yaw = self.ship.z - 0.601;
            self.pitch = -0.209;
            self.eye = self.seat();
        }
        if (43..=46).contains(&n) {
            self.hour = 15.2;
            self.helm.fps = false;
            self.ship = vec4(42., -14., 0., if n == 43 { 0. } else { 9. });
            self.play.notice = 0.;
            self.net.slot = 0;
            self.transit = 0.;
            self.helm.fly = false;
            self.grounded = true;
            if n == 43 {
                self.eye = vec3(42., 1.045, -19.88);
                self.yaw = PI;
                self.pitch = -0.121;
                self.zoom = 0.;
                self.chase = false;
            } else {
                let (p, y, id) = match n {
                    44 => (vec3(0.04, 0., -2.34), 2.29, 6),
                    45 => (vec3(-0.36, 0., 3.), 0.612, 5),
                    _ => (vec3(0., 0., 2.78), 0., 5),
                };
                self.yaw = y;
                self.avatar = id;
                self.stand_here(0, p);
                self.pitch = if n == 46 { -0.378 } else { -0.253 };
                self.chase = n != 46;
                self.zoom = if n == 44 {
                    1.18
                } else if n == 45 {
                    1.29
                } else {
                    0.
                };
            }
        }
        if (47..=49).contains(&n) {
            self.ship = vec4(41., -14., 1.34, 0.);
            self.hour = 15.3;
            self.time = 3.4;
            self.helm.fps = false;
            self.riding = true;
            self.rudder = (n as f32 - 48.) * 0.99;
            self.net.seat = 0;
            self.pitch = -0.44;
            self.yaw = self.ship.z;
            self.chase = false;
            self.zoom = 0.;
            self.eye = self.seat();
        }
        if n == 37 {
            self.pause = true;
            self.page = 1;
            self.blend = 1.;
            self.selected = 7
        }
    }
}
// Offsets are evaluated in the character frame. +X is right and -Z is forward.
pub fn beat(s: &Game) -> (Vec3, Quat) {
    let t = s.play.et;
    let m = s.play.em;
    if m == 0 || s.riding {
        return (Vec3::ZERO, Quat::IDENTITY);
    }
    let w = t * 6.48;
    let f = smooth(0., 0.28, t) * smooth(0., 0.38, if m == 1 { 3.4 - t } else { 6.2 - t });
    let (x, h, roll, yaw) = match m {
        1 => (0.018 * w.sin(), 0.008 * w.sin(), 0.027 * w.sin(), 0.),
        2 => (
            0.112 * w.sin(),
            0.081 * (w * 2.).sin().abs(),
            -0.156 * w.sin(),
            0.46 * w.cos(),
        ),
        3 => (
            0.,
            -0.028 * w.sin().abs(),
            0.028 * w.sin(),
            0.141 * (w * 0.5).cos(),
        ),
        4 => (
            0.127 * (w * 0.5).sin(),
            -0.069 * w.cos().abs(),
            0.24 * (w * 0.5).sin(),
            0.32 * w.sin(),
        ),
        5 => (
            0.044 * w.cos(),
            0.387 * w.sin().max(0.),
            0.075 * w.cos(),
            0.21 * w.sin(),
        ),
        _ => (
            0.051 * w.sin(),
            0.125 * w.cos().abs(),
            0.08 * (w * 0.5).sin(),
            0.,
        ),
    };
    let spin = if m == 6 {
        TAU * 3. * smooth(0.3, 5.85, t)
    } else {
        0.
    };
    let turn = PI * smooth(0., 0.43, t) * smooth(0., 0.44, if m == 1 { 3.4 - t } else { 6.2 - t });
    (
        vec3(x, h, 0.) * f,
        Quat::from_rotation_y(turn + yaw * f + spin) * Quat::from_rotation_z(roll * f),
    )
}
pub fn arm(s: &Game, d: f32, p: Vec3, q: Vec3, r: Vec3, head: bool) -> (Vec3, Vec3) {
    if s.city.gun > 0 {
        let hand = vec3(
            if d > 0. { 0.212 } else { 0.164 },
            if s.avatar >= 5 { 1.112 } else { -0.345 },
            if d < 0. && s.city.gun == 2 {
                -0.812
            } else {
                -0.485
            },
        );
        return (p.lerp(hand, 0.48) + vec3(d * 0.109, -0.117, 0.), hand);
    }
    let t = s.play.et;
    let w = t * 6.48;
    let dir = Vec3::X * d;
    let mut goal = r;
    let mut flex = 0.;
    if s.play.em != 0 && head {
        let f =
            smooth(0., 0.24, t) * smooth(0., 0.37, if s.play.em == 1 { 3.4 - t } else { 6.2 - t });
        let off = match s.play.em {
            1 if d > 0. => vec3(
                0.219 + 0.142 * (w * 1.88).sin(),
                0.49 + 0.055 * w.cos(),
                -0.27,
            ),
            2 => vec3(
                d * (0.288 + 0.071 * w.cos()),
                0.512 * d * w.cos(),
                -0.23 - 0.169 * d * w.sin(),
            ),
            3 => vec3(
                d * (0.056 + 0.344 * (0.5 + 0.5 * (w * 1.96).cos())) - p.x,
                0.076,
                -0.462,
            ),
            4 => vec3(0.59 * d, 0.116 + 0.204 * d * (w * 0.5).cos(), -0.131),
            5 => vec3(0.315 * d, 0.462 * w.sin(), -0.247),
            6 => vec3(0.579 * d, 0.24 * w.sin() * d, -0.063),
            _ => r - p,
        };
        goal = p + off;
        flex = f
    }
    if s.play.act > 0 && d > 0. {
        let t = s.play.wind;
        let back = if head {
            p + vec3(0.195, 0.36, -0.146)
        } else {
            vec3(0.459, 1.382, -0.645)
        };
        let launch = if head {
            p + vec3(-0.11, 0.175, -0.61)
        } else {
            vec3(0.191, 1.443, -0.753)
        };
        let a = if t > 0. { 0. } else { smooth(0., 0.32, 1. + t) };
        flex = if t > 0. {
            smooth(0., 0.7, t)
        } else {
            smooth(0., 0.51, -t)
        };
        goal = back.lerp(launch, a);
    }
    if flex <= 0. {
        return (q, r);
    }
    let axis = (goal - p).normalize_or_zero();
    let pole = dir * 0.69 - Vec3::Y * 0.57 + Vec3::Z * 0.33;
    let bend = (pole - axis * pole.dot(axis)).normalize_or_zero();
    let reach = if s.avatar >= 5 { 0.349 } else { 0.304 };
    let joint = (goal + p) * 0.5
        + bend
            * (reach * reach - goal.distance_squared(p) * 0.25)
                .max(0.002)
                .sqrt();
    (q.lerp(joint, flex), r.lerp(goal, flex))
}
pub fn held(s: &Game, g: &mut Mesh, p: Vec3, f: Vec3) {
    if s.play.act > 0 && (s.play.wind > 0. || s.play.wind < -0.762) {
        let mut aim = f;
        if s.play.act == 2 {
            aim = (aim + Vec3::Y * 0.251 + Vec3::X * 0.333).normalize_or_zero()
        }
        prop(g, s.play.act, p + Vec3::Y * 0.058 + f * 0.07, aim)
    }
}
pub fn face(s: &Game) -> f32 {
    if s.city.gun == 0 && s.play.planted && !s.riding && !s.swim && s.play.act == 0 && s.chase {
        s.play.heading
    } else {
        s.yaw
    }
}
