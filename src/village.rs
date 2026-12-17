use super::*;
const WOOD: Vec3 = vec3(0.47, 0.292, 0.158);
const TRIM: Vec3 = vec3(0.932, 0.775, 0.535);
const INK: Vec3 = vec3(0.09, 0.146, 0.145);
const PAINT: [Vec3; 3] = [
    vec3(0.115, 0.528, 0.51),
    vec3(0.774, 0.293, 0.148),
    vec3(0.214, 0.424, 0.608),
];
const UP: Vec3 = Vec3::Y;
const X: Vec3 = Vec3::X;
const Z: Vec3 = Vec3::Z;
pub const PEOPLE: [(&str, f32, f32); 3] =
    [("Мира", -18., 25.), ("Кай", -17.7, 15.), ("Ина", -17., 35.)];
pub fn place(i: usize) -> Vec3 {
    level(vec3(PEOPLE[i].1, 0., PEOPLE[i].2))
}
pub fn yard(x: f32, z: f32) -> f32 {
    let d = vec2(
        ((x + 20.).abs() - 9.).max(0.),
        ((z - 25.).abs() - 14.).max(0.),
    )
    .length();
    smooth(6., 0., d)
}
fn plank(g: &mut Mesh, c: Vec3, b: Vec3, color: Vec3, id: i32) {
    for (x, y, z) in [(X, UP, Z), (Z, X, UP), (UP, Z, X)] {
        for k in [-1., 1.] {
            let n = k * z;
            g.grid(1, 1, id, |u, v| {
                (
                    c + b * (n + x * (u * 2. - 1.) + y * (v * 2. - 1.)),
                    n,
                    color,
                )
            })
        }
    }
}
pub fn walls() -> Mesh {
    building(0, true, true)
}
fn home(i: usize, close: bool) -> Mesh {
    building(i, close, false)
}
fn building(i: usize, close: bool, proxy: bool) -> Mesh {
    let mut g = Mesh::default();
    let mut rng = Dice(765 + i as u32);
    let accent = PAINT[i];
    let dark = WOOD * 0.53;
    for x in [-2.48, 2.48] {
        for z in [-1.95, 1.94, 3.05] {
            g.twig(
                vec3(x, -1.47, z),
                vec3(x, 2.98, z),
                0.119,
                0.093,
                dark,
                34,
                10,
            );
            if close {
                for j in 0..5 {
                    let p = vec3(x, 2.53 + j as f32 * 0.046, z);
                    g.twig(p, p + UP * 0.04, 0.118, 0.118, TRIM * 0.74, 17, 12)
                }
            }
        }
    }
    plank(
        &mut g,
        vec3(0., 0.38, 0.56),
        vec3(2.69, 0.095, 2.71),
        WOOD,
        34,
    );

    // Leave the portal open in both levels of detail and in the collision mesh.
    for k in [-1., 1.] {
        plank(
            &mut g,
            vec3(k * 2.418, 1.65, 0.),
            vec3(0.066, 1.18, 1.94),
            TRIM * 0.72,
            34,
        );
        plank(
            &mut g,
            vec3(k * 1.565, 1.65, 1.891),
            vec3(0.921, 1.18, 0.067),
            TRIM * 0.83,
            34,
        );
        plank(
            &mut g,
            vec3(k * 0.676, 1.65, 1.979),
            vec3(0.052, 1.18, 0.079),
            dark,
            34,
        );
        plank(
            &mut g,
            vec3(k * 1.842, 1.65, -1.889),
            vec3(0.642, 1.18, 0.073),
            TRIM * 0.82,
            34,
        );
    }
    for (h, a) in [(0.826, 0.356), (2.623, 0.21)] {
        plank(
            &mut g,
            vec3(0., h, -1.889),
            vec3(1.22, a, 0.072),
            TRIM * 0.81,
            34,
        )
    }
    for x in [-1.57, 1.57] {
        let p = vec3(x, 1.77, 1.992);
        plank(&mut g, p, vec3(0.623, 0.639, 0.057), accent, 34);
        plank(
            &mut g,
            p + Z * 0.06,
            vec3(0.531, 0.554, 0.057),
            INK * 0.55,
            15,
        );
        for k in [-1., 1.] {
            plank(
                &mut g,
                p + X * (k * 0.432) + Z * 0.153,
                vec3(0.143, 0.579, 0.04),
                accent,
                34,
            );
            for j in 0..7 {
                plank(
                    &mut g,
                    p + X * (k * 0.432) + Z * 0.201 + UP * (j as f32 * 0.15 - 0.44),
                    vec3(0.141, 0.026, 0.015),
                    accent * 1.25,
                    34,
                );
            }
        }
        plank(&mut g, p + Z * 0.152, vec3(0.024, 0.56, 0.02), TRIM, 34);
        plank(
            &mut g,
            p - UP * 0.638 + Z * 0.136,
            vec3(0.685, 0.059, 0.18),
            TRIM,
            34,
        );
        plank(
            &mut g,
            vec3(x, 1.22, 3.05),
            vec3(0.962, 0.053, 0.073),
            accent,
            34,
        );
        for k in -3..=3 {
            let p = vec3(x + k as f32 * 0.283, 0.47, 3.053);
            g.twig(p, p + UP * 0.76, 0.034, 0.035, TRIM, 34, 6)
        }
    }
    for j in 0..3 {
        let y = 0.076 + j as f32 * 0.077;
        plank(
            &mut g,
            vec3(0., y, 3.82 - j as f32 * 0.245),
            vec3(0.76, y, 0.168),
            WOOD,
            34,
        )
    }

    if close {
        let bed = vec3(-1.671, 0.712, -0.547);
        plank(&mut g, bed, vec3(0.571, 0.144, 1.032), dark, 34);
        g.pad(bed + UP * 0.208, vec3(0.561, 0.104, 1.002), TRIM * 1.22, 17);
        g.pad(
            bed + UP * 0.331 - Z * 0.713,
            vec3(0.411, 0.094, 0.223),
            vec3(0.986, 0.922, 0.821),
            17,
        );
        g.pad(
            bed + UP * 0.31 + Z * 0.362,
            vec3(0.572, 0.054, 0.663),
            accent,
            17,
        );
        for j in 0..4 {
            plank(
                &mut g,
                bed + UP * 0.368 + Z * (j as f32 * 0.067 - 0.182),
                vec3(0.498, 0.004, 0.014),
                TRIM,
                17,
            )
        }
        let p = vec3(1.732, 1.27, -0.783);
        plank(&mut g, p, vec3(0.542, 0.061, 0.87), WOOD * 1.36, 34);
        for k in [-1., 1.] {
            for d in [-1., 1.] {
                plank(
                    &mut g,
                    p + vec3(k * 0.436, -0.406, d * 0.721),
                    vec3(0.049, 0.398, 0.049),
                    dark,
                    34,
                )
            }
        }
        for j in 0..4 {
            plank(
                &mut g,
                p + vec3(-0.092, 0.104 + 0.078 * j as f32, -0.27),
                vec3(0.183, 0.039, 0.258),
                PAINT[j % 3],
                17,
            )
        }
        let lamp = p + vec3(0.077, 0.069, 0.42);
        g.twig(lamp, lamp + UP * 0.482, 0.052, 0.028, dark, 16, 12);
        g.twig(
            lamp + UP * 0.267,
            lamp + UP * 0.526,
            0.187,
            0.128,
            vec3(1., 0.812, 0.438),
            30,
            22,
        );
        g.oval(lamp, vec3(0.164, 0.048, 0.164), dark, 16, 14);
        plank(
            &mut g,
            vec3(0., 0.508, 0.121),
            vec3(0.887, 0.012, 1.231),
            accent,
            17,
        );
        for k in [-1., 1.] {
            for j in 0..3 {
                plank(
                    &mut g,
                    vec3(0., 0.523, 0.121 + k * (1.128 - j as f32 * 0.083)),
                    vec3(0.876, 0.005, 0.017),
                    TRIM,
                    17,
                )
            }
        }
        for j in -2..=2 {
            plank(
                &mut g,
                vec3(j as f32 * 0.56, 1.823, -1.889),
                vec3(0.033, 0.644, 0.042),
                dark,
                34,
            )
        }
        plank(
            &mut g,
            vec3(0., 1.172, -1.867),
            vec3(1.32, 0.044, 0.147),
            WOOD,
            34,
        );
    }
    if proxy {
        return g;
    }
    plank(
        &mut g,
        vec3(0., 2.676, 1.904),
        vec3(0.71, 0.15, 0.087),
        WOOD,
        34,
    );

    for k in [-1., 1.] {
        plank(
            &mut g,
            vec3(2.51 * k, 1.22, 2.47),
            vec3(0.062, 0.057, 0.64),
            WOOD,
            34,
        );
        plank(
            &mut g,
            vec3(0.7 * k, 2.21, 2.16),
            vec3(0.062, 0.134, 0.088),
            vec3(1., 0.78, 0.27),
            30,
        );
    }
    if close {
        for j in 0..25 {
            let p = vec3(j as f32 * 0.213 - 2.556, 0.477, 0.551);
            plank(
                &mut g,
                p,
                vec3(0.103, 0.017, 2.70),
                WOOD * rng.r(0.8, 1.33),
                34,
            )
        }
        for j in 0..16 {
            let y = 0.575 + j as f32 * 0.144;
            for k in [-1., 1.] {
                plank(
                    &mut g,
                    vec3(2.477 * k, y, 0.),
                    vec3(0.048, 0.07, 1.966),
                    TRIM * rng.r(0.74, 1.07),
                    34,
                );
                for sign in [-1., 1.] {
                    let inner = if k > 0. {
                        0.658
                    } else if (1.18..2.42).contains(&y) {
                        1.201
                    } else {
                        0.
                    };
                    plank(
                        &mut g,
                        vec3((2.49 + inner) * 0.5 * sign, y, 1.952 * k),
                        vec3((2.49 - inner) * 0.5, 0.07, 0.024),
                        TRIM * rng.r(0.74, 1.07),
                        34,
                    )
                }
            }
        }
    }
    // Four overlapping faces of a woven hip roof, with individual bundles at the eaves.
    for j in 0..4 {
        let off = vec3(0., 2.847, 0.43);
        let a = forward(PI * 0.5 * j as f32);
        let b = a.cross(UP);
        let pos = |s: f32, t: f32| {
            off + a * (3.13 * (1. - t))
                + b * ((s * 2. - 1.) * (3.19 - 3.03 * t))
                + UP * (t * (1.59 + 0.63 * t) + 0.18 * (s * 2. - 1.).powi(2))
        };
        let layers = if close { 8 } else { 1 };
        for l in 0..layers {
            let t = l as f32 / layers as f32;
            g.grid(if close { 72 } else { 9 }, 3, 35, |s, v| {
                let u = t + v / layers as f32;
                let jag = (s * 3741. + j as f32 * 31.).cos();
                (
                    pos(s, u)
                        + a * (0.121 * (1. - v) + 0.038 * jag)
                        + UP * (0.051 * jag * (1. - v)),
                    (a * 0.637 + UP).normalize(),
                    vec3(0.657, 0.483, 0.274) * (0.79 + 0.24 * v + 0.12 * jag),
                )
            })
        }
        g.twig(pos(0.5, 1.), pos(0.5, 0.), 0.14, 0.062, WOOD, 34, 7);
        g.twig(pos(0., 0.), pos(1., 0.), 0.106, 0.097, dark, 34, 9);
    }
    g.twig(
        vec3(-0.27, 5.064, 0.43),
        vec3(0.27, 5.064, 0.43),
        0.213,
        0.213,
        WOOD,
        34,
        12,
    );
    g
}
pub fn populate(w: &mut World) {
    for g in &mut w.groups {
        g.items.retain(|i| {
            let p = i.pos();
            yard(p.x, p.z) < 0.83
                && (g.kind != 2 || p.distance(vec3(-20., 2., 25.)) > i.tr.x_axis.length() + 13.)
        })
    }
    for j in 0..3 {
        let id = w.group(vec![home(j, true), home(j, false)], 7., 260., 13 + j as i32);
        for (x, z, a) in [
            (-24., PEOPLE[j].2, PI * 0.5),
            (
                -13.6,
                if j == 0 { 39. } else { 11. },
                if j == 0 { PI } else { 0. },
            ),
        ] {
            if j == 2 && x > -20. {
                continue;
            }
            w.add(id, Ins::new(level(vec3(x, 0., z)), a, Vec3::ONE, Vec3::ONE))
        }
        let mut s = Game::new();
        s.eye = UP * 1.685;
        s.yaw = 0.;
        s.avatar = 5 + j;
        let id = w.group(vec![diver(&s, true)], 2.3, 67., 16 + j as i32);
        let mut i = Ins::new(place(j), -PI * 0.5, Vec3::ONE, Vec3::ONE);
        i.color.w = -3. - j as f32;
        w.add(id, i)
    }
    let mut r = Dice(9235);
    for &(x, z) in &[
        (-19., 20.),
        (-18., 30.),
        (-11., 18.),
        (-12., 33.),
        (-21., 40.),
        (-23., 9.),
        (-15., 7.),
        (-12., 12.),
        (-9., 26.),
    ] {
        let p = level(vec3(x, 0., z));
        w.add(
            (r.unit() * 5.) as usize,
            Ins::new(p, r.r(-PI, PI), Vec3::splat(r.r(0.82, 1.32)), Vec3::ONE),
        );
        for _ in 0..22 {
            let q = level(p + r.dir() * r.r(0.4, 1.68));
            w.add(
                if r.unit() < 0.44 { 7 } else { 6 },
                Ins::new(q, r.r(-PI, PI), Vec3::splat(r.r(0.71, 1.53)), Vec3::ONE),
            )
        }
    }
}
impl Game {
    pub fn visit(&mut self) {
        self.reset();
        self.feet = level(vec3(-15.81, 0., 25.));
        self.eye = self.feet + UP * 1.685;
        self.pitch = -0.128;
        self.yaw = -PI * 0.5;
        self.nearby = 0;
        self.hour = 14.7;
        self.menu_dirty = true;
    }
    pub fn notice(&mut self) {
        let near = if self.riding || self.swim {
            -1
        } else {
            (0..3)
                .find(|j| self.feet.distance(place(*j)) < 2.85)
                .map(|j| j as i32)
                .unwrap_or(-1)
        };
        if self.nearby != near {
            self.menu_dirty = true;
            self.nearby = near;
        }
    }
    pub fn interaction(&mut self) {
        if self.nearby < 0 {
            self.board();
            return;
        }
        self.menu_dirty = true;
        self.keys.clear();
        if self.talk >= 0 {
            match self.talk {
                0 => {
                    if self.quest == 0 {
                        self.quest = 1
                    } else if self.quest == 2 {
                        self.quest = 3;
                        self.avatar = 4;
                        self.chase = true
                    }
                }
                1 => self.hour = 17.68,
                2 => self.hour = 12.,
                _ => (),
            }
            self.talk = -1
        } else {
            self.talk = self.nearby
        }
    }
    pub fn photo_ready(&self) -> bool {
        self.quest == 1 && self.under() && self.eye.xz().distance(vec2(27., -12.)) < 17.
    }
    pub fn speech(&self) -> (&'static str, &'static str) {
        match self.talk {
            0 => match self.quest {
                0 => (
                    "Для альбома деревни нужен подводный снимок рифа. Поможешь?",
                    "E   Взять задание",
                ),
                1 => (
                    "Погрузись у рифа на F2. Снимай на F12 и возвращайся сюда на F5.",
                    "E   До встречи",
                ),
                2 => (
                    "Чудесный снимок! Держи костюм «Наутилус» из нашей мастерской.",
                    "E   Надеть костюм",
                ),
                _ => (
                    "Фото уже в альбоме. Отлив открыл тропу к скалам за домами.",
                    "E   До встречи",
                ),
            },
            1 => (
                "Здесь солнце садится прямо за островами. Подождём до заката?",
                "E   Встретить закат",
            ),
            _ => (
                "Ровно в полдень на рифе виден каждый коралл. Дождёмся солнца?",
                "E   Перейти к полудню",
            ),
        }
    }
}
