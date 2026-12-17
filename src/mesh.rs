use super::*;
thread_local! {static COARSE:std::cell::Cell<bool>=const {std::cell::Cell::new(false)};}
pub fn reduced() -> bool {
    COARSE.get()
}
pub fn with_lod<T>(coarse: bool, make: impl FnOnce() -> T) -> T {
    let prev = COARSE.replace(coarse);
    let val = make();
    COARSE.set(prev);
    val
}
#[derive(Default, Clone)]
pub struct Mesh {
    pub v: Vec<[f32; 12]>,
    pub i: Vec<u32>,
}
impl Mesh {
    pub fn vert(&mut self, p: Vec3, n: Vec3, u: Vec2, c: Vec3, m: i32) {
        self.v.push([
            p.x, p.y, p.z, n.x, n.y, n.z, u.x, u.y, c.x, c.y, c.z, m as f32,
        ])
    }
    pub fn grid(
        &mut self,
        nx: usize,
        ny: usize,
        m: i32,
        f: impl Fn(f32, f32) -> (Vec3, Vec3, Vec3),
    ) {
        let (nx, ny) = if reduced() {
            ((nx / 2).max(7).min(nx), (ny / 2).max(5).min(ny))
        } else {
            (nx, ny)
        };
        let start = self.v.len() as u32;
        for j in 0..=ny {
            for i in 0..=nx {
                let (s, t) = (i as f32 / nx as f32, j as f32 / ny as f32);
                let (p, n, c) = f(s, t);
                self.vert(p, n, vec2(s, t), c, m);
                if j * i > 0 {
                    let a = start + (j * (nx + 1) + i) as u32;
                    let b = a - nx as u32 - 1;
                    self.i.extend([b - 1, b, a, a, a - 1, b - 1]);
                }
            }
        }
    }
    pub fn surface(&mut self, x: usize, y: usize, m: i32, c: Vec3, f: impl Fn(f32, f32) -> Vec3) {
        self.grid(x, y, m, |s, t| {
            let a = f((s + 0.001).min(1.), t) - f((s - 0.001).max(0.), t);
            let b = f(s, (t + 0.001).min(1.)) - f(s, (t - 0.001).max(0.));
            (f(s, t), a.cross(b).normalize_or_zero(), c)
        })
    }
    pub fn oval(&mut self, p: Vec3, r: Vec3, c: Vec3, m: i32, l: usize) {
        self.grid(l, l / 2, m, |s, t| {
            let a = s * TAU;
            let b = (t - 0.5) * PI;
            let n = vec3(a.cos() * b.cos(), b.sin(), a.sin() * b.cos());
            (p + r * n, (n / r).normalize(), c)
        })
    }
    pub fn twig(&mut self, a: Vec3, b: Vec3, r: f32, e: f32, c: Vec3, m: i32, k: usize) {
        let z = (b - a).normalize_or_zero();
        let x = z.any_orthonormal_vector();
        let y = z.cross(x);
        self.grid(k, 1, m, |s, t| {
            let n = x * (TAU * s).cos() + y * (TAU * s).sin();
            (a.lerp(b, t) + n * (r + (e - r) * t), n, c)
        })
    }
    pub fn import(n: &str, m: i32, l: usize) -> Self {
        let d = read(&format!("{}{}.mesh", n, l));
        let mut o = Self::default();
        let ct = u32::from_le_bytes(d[0..4].try_into().unwrap()) as usize;
        for v in d[8..8 + ct * 32].chunks_exact(32) {
            let f = |i: usize| f32::from_le_bytes(v[4 * i..4 * i + 4].try_into().unwrap());
            o.vert(
                vec3(f(0), f(1), f(2)),
                vec3(f(3), f(4), f(5)),
                vec2(f(6), f(7)),
                Vec3::ONE,
                m,
            )
        }
        o.i = d[8 + ct * 32..]
            .chunks_exact(4)
            .map(|a| u32::from_le_bytes(a.try_into().unwrap()))
            .collect();
        o
    }
}
pub struct Dice(pub u32);
impl Dice {
    pub fn unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as f32 / 16777216.
    }
    pub fn r(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
    pub fn dir(&mut self) -> Vec3 {
        let a = self.unit() * TAU;
        vec3(a.sin(), 0., a.cos())
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ins {
    pub tr: Mat4,
    pub color: Vec4,
}
impl Ins {
    pub fn new(p: Vec3, a: f32, s: Vec3, c: Vec3) -> Self {
        Self::rot(p, Quat::from_rotation_y(a), s, c)
    }
    pub fn rot(p: Vec3, q: Quat, s: Vec3, c: Vec3) -> Self {
        Self {
            tr: Mat4::from_scale_rotation_translation(s, q, p),
            color: c.extend(1.),
        }
    }
    pub fn at(p: Vec3) -> Self {
        Self::new(p, 0., Vec3::ONE, Vec3::ONE)
    }
    pub fn pos(self) -> Vec3 {
        self.tr.w_axis.truncate()
    }
}
pub fn palm(id: i32, l: usize) -> Mesh {
    let mut g = Mesh::default();
    let mut r = Dice(5731 + id as u32 * 1111);
    let h = r.r(7.6, 11.4);
    let lean = r.r(0.9, 4.7);
    let bend = r.r(-0.8, 1.2);
    let stem = |t: f32| {
        vec3(
            lean * (1. - (1. - t).powi(2)),
            h * t - 0.27,
            bend * (PI * t).sin(),
        )
    };
    g.grid([16, 9, 6, 4][l], [32, 13, 6, 3][l], 2, |s, t| {
        let n = vec3((s * TAU).sin(), -0.12 * (1. - t), (s * TAU).cos());
        let rad = 0.118
            + 0.083 * (1. - t)
            + 0.215 * (1. - t).powi(22)
            + 0.068 * t.powi(18)
            + 0.006 * (t * 82.).sin();
        (stem(t) + n * rad, n, Vec3::splat(0.64 + 0.21 * t))
    });
    let top = stem(1.);
    if l == 0 {
        // Scars from old leaf bases spiral up the upper trunk.
        for k in 0..11 {
            let t = 0.814 + k as f32 * 0.016;
            let dir = vec3((k as f32 * 2.397).sin(), 0., (k as f32 * 2.397).cos());
            let side = dir.cross(Vec3::Y);
            g.surface(5, 4, 12, vec3(0.377, 0.274, 0.149), |u, v| {
                stem(t)
                    + dir * (0.078 + 0.092 * v + 0.113 * v * v)
                    + side * ((u - 0.5) * (0.243 - 0.125 * v))
                    + Vec3::Y * (v * 0.26 - 0.069 * (2. * u - 1.).abs())
            })
        }
    }
    let count = [26, 24, 19, 15][l];
    for i in 0..count {
        let t = i as f32 / 26.;
        let a = i as f32 * 2.4 + r.r(-0.19, 0.19);
        let dir = vec3(a.cos(), 0., a.sin());
        let side = dir.cross(Vec3::Y);
        let len = r.r(3.51, 4.93) * (1. - 0.34 * t.powi(5));
        let rise = r.r(0.23, 0.62) + t * 1.28;
        let droop = r.r(0.91, 1.2);
        let twist = r.r(-0.24, 0.24);
        let width = r.r(0.633, 0.926);
        let c = if t < 0.09 {
            vec3(0.68, 0.45, 0.22)
        } else {
            vec3(r.r(0.5, 0.87), r.r(0.63, 0.98), r.r(0.34, 0.78))
        } * (0.76 + t * 0.35);
        let curve = |s: f32| {
            top + dir * (s * len * (1. - 0.32 * s * s - 0.51 * t.powi(5)))
                + Vec3::Y * (len * (rise * s - droop * s * s) + 0.48 * t)
                + side * (s * s * twist * len)
        };
        g.grid([8, 4, 2, 1][l], [20, 9, 4, 3][l], 11, |u, s| {
            let w = u * 2. - 1.;
            let slope = (curve(s + 0.01) - curve(s - 0.01)).normalize();
            let up = side.cross(slope).normalize();
            let fold = (s * 42. + a).sin() * 0.047 * w.abs();
            let pos = curve(s)
                + side * w * width * (0.76 + 0.24 * (PI * s).sin())
                + dir * w.abs() * 0.14
                - Vec3::Y * fold
                - Vec3::Y
                    * (w.abs() * (0.49 - 0.25 * t) + w * twist + (s * 29. + a).sin() * 0.043 * w);
            let n = (up + side * (w * 0.986 + twist) + dir * fold * 2.3).normalize();
            (pos, n, c * (0.44 + 0.52 * s.sqrt()))
        });
        let coconut = r.r(0.07, 0.36);
        if l == 0 {
            for j in 0..9 {
                let u = j as f32 * 0.104;
                g.twig(
                    curve(u),
                    curve(u + 0.104),
                    0.039 * (1. - u),
                    0.031 * (1. - u),
                    vec3(0.39, 0.41, 0.13),
                    12,
                    5,
                )
            }
            if i < 11 {
                g.oval(
                    top + dir * 0.24 - Vec3::Y * coconut,
                    vec3(0.112, 0.165, 0.121),
                    vec3(0.26, 0.27, 0.07),
                    12,
                    9,
                )
            }
        }
    }
    g
}
pub fn grass(id: i32, l: usize) -> Mesh {
    let mut g = Mesh::default();
    let mut r = Dice(8363 + id as u32);
    for _ in 0..if l == 0 { 46 } else { 15 } {
        let d = r.dir();
        let side = d.cross(Vec3::Y);
        let o = d * r.r(0.01, 0.37) - Vec3::Y * 0.05;
        let h = r.r(0.21, 0.85);
        let w = if id == 0 { 0.014 } else { 0.079 };
        let bend = r.r(0.14, 0.68);
        let col = vec3(r.r(0.19, 0.37), r.r(0.29, 0.44), r.r(0.11, 0.22));
        g.grid(
            if l == 0 { 2 } else { 1 },
            if l == 0 { 6 } else { 3 },
            13,
            |u, t| {
                let f = (u - 0.5) * 2.;
                let width = w * (0.08 + 0.92 * (PI * t.powf(1.09)).sin()) * (1. - t.powi(6));
                let n = (Vec3::Y * t * 1.7 - d + side * f * 0.54).normalize();
                (
                    o + d * bend * t * t
                        + Vec3::Y * (h * (t * 1.47 - t * t * 0.64) - w * 0.32 * f.abs() * (1. - t))
                        + side * f * width,
                    n,
                    col * (0.26 + t * 0.83),
                )
            },
        )
    }
    g
}
