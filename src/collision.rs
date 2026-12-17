use super::*;
use std::collections::HashMap;
const N: usize = 96;
#[derive(Default)]
pub struct Field {
    map: HashMap<(i32, i32), Vec<usize>>,
    solids: Vec<Solid>,
    profiles: Vec<Profile>,
}
struct Profile {
    lo: Vec2,
    mul: Vec2,
    range: Vec<Vec2>,
}
impl Profile {
    // Rasterise both sides of each triangle once per shared mesh.
    fn new(m: &Mesh) -> Self {
        let positions: Vec<_> = m.v.iter().map(|v| Vec3::from_slice(v)).collect();
        let lo = positions
            .iter()
            .fold(Vec2::splat(1e6), |a, b| a.min(b.xz()));
        let hi = positions
            .iter()
            .fold(Vec2::splat(-1e6), |a, b| a.max(b.xz()));
        let mul = Vec2::splat((N - 1) as f32) / (hi - lo);
        let mut range = vec![vec2(1e6, -1e6); N * N];
        for tri in m.i.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|k| positions[tri[k] as usize]);
            let [p, q, r] = [a, b, c].map(|v| (v.xz() - lo) * mul);
            let u = q - p;
            let v = r - p;
            let det = u.perp_dot(v);
            if det.abs() < 1e-6 {
                continue;
            }
            let start = p.min(q).min(r).floor().as_uvec2();
            let end = p
                .max(q)
                .max(r)
                .ceil()
                .min(Vec2::splat((N - 1) as f32))
                .as_uvec2();
            for z in start.y..=end.y {
                for x in start.x..=end.x {
                    let d = vec2(x as f32, z as f32) - p;
                    let s = d.perp_dot(v) / det;
                    let t = u.perp_dot(d) / det;
                    if s >= -0.001 && t >= -0.001 && s + t <= 1.001 {
                        let y = a.y + (b.y - a.y) * s + (c.y - a.y) * t;
                        let h = &mut range[x as usize + N * z as usize];
                        h.x = h.x.min(y);
                        h.y = h.y.max(y)
                    }
                }
            }
        }
        Self { lo, mul, range }
    }
    fn at(&self, q: Vec2) -> Vec2 {
        let i = ((q - self.lo) * self.mul).round().as_ivec2();
        if i.x < 0 || i.y < 0 || i.x >= N as i32 || i.y >= N as i32 {
            return vec2(1e6, -1e6);
        }
        self.range[i.x as usize + i.y as usize * N]
    }
}
enum Solid {
    Disc(Vec3, f32, f32),
    Shape(Mat4, usize, Vec2),
}
fn cell(p: Vec2) -> (i32, i32) {
    let c = (p * 0.125).floor().as_ivec2();
    (c.x, c.y)
}
impl Field {
    fn add(&mut self, p: Vec2, r: f32, s: Solid) {
        let (x, z) = cell(p - Vec2::splat(r + 1.2));
        let (a, b) = cell(p + Vec2::splat(r + 1.2));
        for i in x..=a {
            for j in z..=b {
                self.map.entry((i, j)).or_default().push(self.solids.len())
            }
        }
        self.solids.push(s)
    }
    pub fn new(groups: &[Group]) -> Self {
        let mut f = Self::default();
        for g in groups {
            let proxy;
            let m = if matches!(g.kind, 13..=15) {
                proxy = village::walls();
                &proxy
            } else {
                &g.lod[0]
            };
            match g.kind {
                1 => {
                    for i in &g.items {
                        for j in 0..=32 {
                            let point = |k: usize| {
                                i.tr.transform_point3(Vec3::from_slice(&m.v[j * 17 + k]))
                            };
                            let (a, b) = (point(0), point(8));
                            let p = (a + b) * 0.5;
                            let r = a.distance(b) * 0.5;
                            let h = i.tr.y_axis.y * 0.22;
                            f.add(p.xz(), r, Solid::Disc(p - Vec3::Y * h, r, h * 2.))
                        }
                    }
                }
                2 | 6 | 8 | 13 | 14 | 15 => {
                    let id = f.profiles.len();
                    f.profiles.push(Profile::new(m));
                    let r =
                        m.v.iter()
                            .map(|v| vec2(v[0], v[2]).length())
                            .fold(0., f32::max);
                    for i in &g.items {
                        let size = i.tr.x_axis.length().max(i.tr.z_axis.length()) * r;
                        if size < 0.095 {
                            continue;
                        }
                        f.add(
                            i.pos().xz(),
                            size,
                            Solid::Shape(i.tr.inverse(), id, vec2(i.pos().y, i.tr.y_axis.y)),
                        )
                    }
                }
                16..=18 => {
                    for i in &g.items {
                        f.add(i.pos().xz(), 0.26, Solid::Disc(i.pos(), 0.26, 1.8))
                    }
                }
                _ => (),
            }
        }
        f
    }
    fn near(&self, p: Vec3) -> impl Iterator<Item = &Solid> {
        self.map
            .get(&cell(p.xz()))
            .into_iter()
            .flatten()
            .map(|i| &self.solids[*i])
    }
    pub fn surface(&self, p: Vec3, r: f32, h: f32) -> f32 {
        let mut top = ground(p).max(harbor::deck(p, r).unwrap_or(-90.));
        for s in self.near(p) {
            match *s {
                Solid::Disc(c, rad, dy) => {
                    if c.y < p.y + h && c.xz().distance_squared(p.xz()) < (r + rad).powi(2) {
                        top = top.max(c.y + dy)
                    }
                }
                Solid::Shape(inv, id, y) => {
                    let m = &self.profiles[id];
                    let a = inv.transform_point3(p).xz();
                    let x = inv.x_axis.xz() * r;
                    let z = inv.z_axis.xz() * r;
                    let u = (x + z) * 0.707;
                    let v = (x - z) * 0.707;
                    for d in [Vec2::ZERO, x, -x, z, -z, u, -u, v, -v] {
                        let b = m.at(a + d) * y.y + Vec2::splat(y.x);
                        if b.x < p.y + h {
                            top = top.max(b.y)
                        }
                    }
                }
            }
        }
        top
    }
    pub fn walk(&self, old: Vec3, p: &mut Vec3, v: &mut Vec3, swim: bool, duck: f32) -> f32 {
        let h = 1.79 - duck * 0.55;
        let cap = old.y.max(p.y) + if swim { 1.2 } else { 0.31 };
        let mut q = vec3(old.x, p.y, old.z);
        // Stop an upward jump before the head crosses the underside of a rock shelter.
        if p.y > old.y && self.surface(old, 0.205, h) <= cap && self.surface(q, 0.205, h) > cap {
            q.y = old.y;
            v.y = 0.;
        }
        // Resolve axes separately to slide along cliffs. Always allow escape from overlap.
        for k in [0, 2] {
            let mut t = q;
            t[k] = p[k];
            let top = self.surface(t, 0.205, h);
            if top <= cap || top <= self.surface(q, 0.205, h) {
                q = t
            } else {
                v[k] = 0.
            }
        }
        *p = q;
        let g = self.surface(q, 0.205, h);
        if g > cap {
            ground(q)
        } else {
            g
        }
    }
    pub fn hull_hits(&self, p: Vec3, d: Vec3, other: Vec3) -> bool {
        [-2.45, -1.25, 0., 1.3, 2.65].into_iter().any(|x| {
            let mut q = p + d * x;
            q.y = -0.54;
            let r = if x > 2. { 0.57 } else { 0.99 };
            self.surface(q, r, 1.72) > if x > 2. { -0.27 } else { -0.45 }
                || q.xz().distance_squared(other.xz()) < 5.4
        })
    }
    pub fn camera(&self, p: Vec3, end: Vec3) -> Vec3 {
        let mut q = p;
        for j in 1..=24 {
            let t = p.lerp(end, j as f32 / 24.);
            if self.surface(t, 0.10, 0.10) > t.y - 0.10 {
                break;
            }
            q = t
        }
        q
    }
}
