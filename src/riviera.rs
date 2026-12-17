use super::*;
use city::O;
use std::sync::LazyLock;
const C: Vec3 = vec3(O.x, 0., O.z);
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const W: Vec3 = Vec3::ONE;
const IVORY: Vec3 = vec3(0.994, 0.939, 0.843);
const IRON: Vec3 = vec3(0.126, 0.176, 0.187);
const TEAK: Vec3 = vec3(0.55, 0.298, 0.15);
const AMBER: Vec3 = vec3(1., 0.693, 0.283);
const PINK: Vec3 = vec3(0.918, 0.083, 0.338);
const AQUA: Vec3 = vec3(0.054, 0.64, 0.675);
const H: f32 = 1.88;
const LINKS: [f32; 3] = [-69., 0., 69.];
pub fn local(p: Vec3) -> Vec2 {
    (p - C).xz()
}
fn world(q: Vec2, y: f32) -> Vec3 {
    C + vec3(q.x, y, q.y)
}
fn river(z: f32) -> f32 {
    6.7 * (z * 0.043).sin() + 1.76 * (z * 0.073 + 0.68).sin()
}
pub fn canal(z: f32) -> Vec4 {
    let p = world(vec2(river(z), z), 0.);
    vec4(p.x, p.z, (river(z - 1.) - river(z + 1.)).atan2(2.), 0.)
}
fn yaw(f: Vec2) -> f32 {
    f.x.atan2(-f.y)
}
fn right(f: Vec2) -> Vec2 {
    vec2(-f.y, f.x)
}
fn q3(p: Vec2) -> Vec3 {
    vec3(p.x, 0., p.y)
}
#[derive(Clone, Copy, Default)]
pub struct Point {
    pub q: Vec2,
    pub f: Vec2,
    pub y: f32,
}
impl Point {
    fn pos(self, off: f32) -> Vec3 {
        world(self.q + right(self.f) * off, self.y)
    }
}
struct Ring {
    v: Vec<Vec3>,
    len: f32,
}
impl Ring {
    fn make(side: f32) -> Self {
        let mut knots = Vec::new();
        for j in -5..=5 {
            let z = -j as f32 * 19.;
            knots.push(vec3(river(z) + side * 23., H, z));
        }
        let points: &[(f32, f32, f32)] = if side < 0. {
            &[
                (-27., 2.2, -120.),
                (-59., 4., -133.),
                (-94., 8., -120.),
                (-112., 12., -96.),
                (-103., 10., -64.),
                (-107., 6., -37.),
                (-133., 3., -10.),
                (-126., H, 24.),
                (-98., H, 53.),
                (-91., H, 87.),
                (-73., H, 116.),
                (-48., H, 122.),
            ]
        } else {
            &[
                (40., H, -117.),
                (73., H, -120.),
                (96., H, -98.),
                (89., H, -68.),
                (97., H, -40.),
                (116., H, -17.),
                (119., H, 13.),
                (103., H, 47.),
                (98., H, 79.),
                (86., H, 110.),
                (59., H, 134.),
                (32., H, 121.),
            ]
        };
        for &(x, y, z) in points {
            knots.push(vec3(x, y, z));
        }
        let n = knots.len();
        let mut v = vec![knots[0]];
        let mut prev = knots[0];
        let mut arc = 0.;
        for i in 0..n {
            let [a, b, c, d] = [n - 1, 0, 1, 2].map(|k| knots[(i + k) % n]);
            for j in 1..=64 {
                let t = j as f32 / 64.;
                let p = b + 0.5
                    * t
                    * ((c - a) + t * ((2. * a - 5. * b + 4. * c - d) + t * (3. * (b - c) + d - a)));
                let ds = prev.xz().distance(p.xz());
                if arc + ds >= v.len() as f32 {
                    v.push(prev.lerp(p, (v.len() as f32 - arc) / ds));
                }
                arc += ds;
                prev = p;
            }
        }
        Self { v, len: arc }
    }
    fn at(&self, u: f32) -> Vec3 {
        let t = u.rem_euclid(self.len).min(self.len - 0.0001);
        let i = t as usize;
        if i + 1 < self.v.len() {
            self.v[i].lerp(self.v[i + 1], t - i as f32)
        } else {
            self.v[i].lerp(
                self.v[0],
                (t - i as f32) / (self.len - i as f32).max(0.0001),
            )
        }
    }
    fn sample(&self, u: f32) -> Point {
        let p = self.at(u);
        Point {
            q: p.xz(),
            f: (self.at(u + 0.85) - self.at(u - 0.85))
                .xz()
                .normalize_or_zero(),
            y: p.y,
        }
    }
}
struct Segment {
    p: Vec3,
    d: Vec3,
    inv: f32,
}
const GRID: usize = 48;
fn cell(q: Vec2) -> usize {
    let p = (q * 0.1 + 240. * 0.1).clamp(Vec2::ZERO, Vec2::splat(47.));
    p.y as usize * GRID + p.x as usize
}
fn mark(bins: &mut [Vec<usize>], p: Vec2, r: f32, id: usize) {
    let a = cell(p - r);
    let b = cell(p + r);
    for j in a / GRID..=b / GRID {
        for i in a % GRID..=b % GRID {
            bins[j * GRID + i].push(id)
        }
    }
}
struct Lane {
    rings: [Ring; 2],
    pieces: Vec<Segment>,
    bins: Vec<Vec<usize>>,
}
static LANES: LazyLock<Lane> = LazyLock::new(|| {
    let rings = [Ring::make(-1.), Ring::make(1.)];
    let mut pieces = vec![];
    let mut bins = vec![vec![]; GRID * GRID];
    for path in &rings {
        for i in (0..path.v.len()).step_by(3) {
            let p = path.v[i];
            let d = path.at((i as f32 + 3.).min(path.len)) - p;
            let size = d.xz().length_squared();
            if size < 0.00001 {
                continue;
            }
            mark(&mut bins, (p + d * 0.5).xz(), 22., pieces.len());
            pieces.push(Segment {
                p,
                d,
                inv: 1. / size,
            });
        }
    }
    Lane {
        rings,
        pieces,
        bins,
    }
});
fn nearest(q: Vec2) -> (f32, f32) {
    let mut best = 400.;
    let mut h = H;
    for &i in &LANES.bins[cell(q)] {
        let s = &LANES.pieces[i];
        let delta = q - s.p.xz();
        let t = (delta.dot(s.d.xz()) * s.inv).clamp(0., 1.);
        let d = (delta - s.d.xz() * t).length_squared();
        if d < best {
            h = s.p.y + s.d.y * t;
            best = d;
        }
    }
    (best.sqrt(), h)
}
pub fn path(i: usize, u: f32, off: f32) -> (Vec3, f32) {
    let r = LANES.rings[i % 2].sample(u);
    (r.pos(off), yaw(r.f))
}
pub fn length(i: usize) -> f32 {
    LANES.rings[i % 2].len
}
pub fn traffic(i: usize, t: f32) -> (Vec3, f32) {
    let k = (i / 2) % 2 == 0;
    let (p, a) = path(i, if k { t } else { -t }, if k { 1.88 } else { -1.88 });
    (p, if k { a } else { a + PI })
}
pub fn parking(i: usize) -> (Vec3, f32) {
    if i == 0 {
        return path(1, 39., 4.06);
    }
    let side = (i + 1) % 2;
    path(
        side,
        [
            13., 52., 80., 117., 157., 193., 242., 285., 343., 387., 424., 457., 485., 518., 546.,
        ][i - 1],
        if i % 3 == 0 { -4.06 } else { 4.06 },
    )
}
pub fn waypoint(job: usize, n: usize) -> Vec3 {
    let k = job / 5;
    let (bank, at) = match job % 5 {
        1 => (
            if n < 3 || n >= 6 { k % 2 } else { 1 - k % 2 },
            [61., 128., 192., 156., 94., 26., 57., 122.][n % 8] + (k / 2) as f32 * 6.,
        ),
        2 => (k % 2, 42. + n as f32 * 24. + k as f32 * 5.),
        3 => (k % 2, 234. + k as f32 * 41.),
        _ => ((k + n) % 2, ((job * 53 + n * 173 + 28) % 495) as f32),
    };
    path(bank, at, 0.).0
}

const CAPE: Vec2 = vec2(139., -99.);
fn mound(p: Vec2, c: Vec2, r: Vec2) -> f32 {
    (1. - ((p - c) / r).length_squared()).max(0.).powi(2)
}
fn embankment(q: Vec2) -> f32 {
    let z = q.y;
    let west =
        (1. - ((q - vec2(-71. + 12. * (z * 0.034).sin(), -7.)) / vec2(67., 149.)).length()) * 72.;
    let east =
        (1. - ((q - vec2(62. + 8. * (z * 0.048).cos(), 5.)) / vec2(61., 144.)).length()) * 70.;
    let head = 25. - ((q - CAPE) * vec2(1., 1.29)).length();
    let cove = 32. - ((q - vec2(119., 75.)) * vec2(0.91, 1.)).length();
    let spur = 32. - ((q - vec2(-131., -109.)) * vec2(0.84, 0.86)).length();
    let ridge = 36. - ((q - vec2(-56., -153.)) * vec2(0.56, 1.)).length();
    let isle = 18. - ((q - vec2(176., -54.)) * vec2(0.8, 1.1)).length();
    let bay = 31. - ((q - vec2(55., -137.)) * vec2(0.72, 1.)).length();
    east.max(west)
        .max(cove)
        .max(spur)
        .max(head)
        .max(ridge)
        .max(isle)
        .max(bay)
}
fn bridge(q: Vec2) -> Option<(f32, f32)> {
    for z in LINKS {
        if (q.y - z).abs() <= 6.3 {
            let x = q.x - river(z);
            if x.abs() <= 23. {
                return Some((H + 0.032 + 3.47 * (1. - smooth(0., 20., x.abs())), x));
            }
        }
    }
    None
}
pub fn relief(q: Vec2) -> f32 {
    let (d, ry) = nearest(q);
    let x = q.x;
    let z = q.y;
    let a = noise(x * 0.048, z * 0.048);
    let b = noise(x * 0.135, z * 0.135);
    let dist = embankment(q) + a * 4.6 + b * 1.6;
    let base = if dist < -11. {
        -2.35 + (dist + 11.) * 0.67
    } else {
        (dist * 0.157 - 0.6).min(1.63)
    };
    let ridge = 39. * mound(q, vec2(-85., -155.), vec2(84., 55.))
        + 26. * mound(q, vec2(-139., -96.), vec2(49., 68.))
        + 28. * mound(q, vec2(47., -144.), vec2(49., 46.))
        + 22. * mound(q, vec2(-65., -6.), vec2(52., 94.))
        + 15. * mound(q, vec2(69., -17.), vec2(36., 74.))
        + 11. * mound(q, CAPE, vec2(23., 21.))
        + 9. * mound(q, vec2(176., -54.), vec2(18., 18.));
    let raw = base + (ridge * (1. + a * 0.211) + a * 0.75 + b * 0.25) * smooth(-6., 9., dist);
    let shore = (ry - 0.14) - (d - 9.5).max(0.) * 0.31;
    let mut h = raw.max(shore - 54. * smooth(13., 20., d));
    h += (ry - 0.144 - h) * (1. - smooth(9., 19., d));
    let channel = (x - river(z)).abs();
    if z.abs() < 195. {
        let ends = smooth(101., 119., z.abs());
        let inside = smooth(195., 171., z.abs());
        let k = 1. - smooth(15. - 9. * ends, 19. - 8. * ends, channel);
        let y = -3.25 + a * 0.49 + smooth(10.8, 14.2, channel) * 4.83;
        h += (y.min(h + 40. * (1. - ends)) - h) * inside * k;
    }
    // A tidal inlet between the headland and the hotel waterfront.
    let port = smooth(119., 134., x)
        * smooth(56., 27., z.abs())
        * smooth(197., 151., x + 6. * a + 0.014 * z * z);
    h += (-4.4 + a * 0.91 - h) * port;
    h += (1.53 - h) * smooth(1.19, 0.937, park_radius(q)) * smooth(108., 112., x);
    h.max(-42.)
}
pub fn terrain(x: f32, z: f32) -> Option<f32> {
    if z < -402. && x > 334. {
        // Broken ridgeline on the north shore. Lower saddles leave two navigable bays.
        let q = vec2(x, z);
        let r = 1.0 - ((q - vec2(469., -537.)) / vec2(133., 110.)).length();
        let s = 1.0 - ((q - vec2(606., -547.)) / vec2(137., 85.)).length();
        let t = 1.0 - ((q - vec2(698., -460.)) / vec2(61., 42.)).length();
        let a = (r * 101.).max(s * 82.).max(t * 38.);
        let v = noise(x * 0.021, z * 0.021) * 17.
            + noise(x * 0.059, z * 0.059) * 7.
            + noise(x * 0.178, z * 0.178) * 2.3;
        return Some(
            (a + v - 9.).max(-42.) * smooth(-402., -426., z) - 42. * smooth(-426., -402., z),
        );
    }
    let q = vec2(x - C.x, z - C.z);
    if q.abs().max_element() >= 234. {
        return None;
    }
    let h = relief(q);
    Some(h + (-42. - h) * smooth(200., 234., q.abs().max_element()))
}
pub fn roadway(p: Vec3) -> Option<f32> {
    let q = local(p);
    if let Some((h, _)) = bridge(q) {
        if LINKS.iter().any(|z| (q.y - z).abs() < 4.54) {
            return Some(h);
        }
    }
    let (d, h) = nearest(q);
    (d < 5.98).then_some(h)
}
pub fn tilt(p: Vec3, yaw: f32) -> Quat {
    let f = forward(yaw);
    let dy = roadway(p + f).unwrap_or(p.y) - roadway(p - f).unwrap_or(p.y);
    Quat::from_rotation_y(-yaw) * Quat::from_rotation_x((dy * 0.5).atan())
}
#[derive(Clone, Copy)]
struct Lot {
    p: Vec3,
    a: f32,
    style: usize,
    half: Vec2,
    h: f32,
}
struct Town {
    lots: Vec<Lot>,
    bins: Vec<Vec<usize>>,
}
fn hotel(i: usize) -> bool {
    i >= 10 && i < 14
}
fn floors(style: usize) -> usize {
    [2, 3, 2, 3, 2, 3, 2, 4, 2, 3, 5, 7, 4, 6, 2, 2][style]
}
impl Town {
    fn add(&mut self, p: Vec3, a: f32, style: usize, half: Vec2, h: f32) {
        mark(
            &mut self.bins,
            local(p),
            half.length() + 2.,
            self.lots.len(),
        );
        self.lots.push(Lot {
            p,
            a,
            style,
            half,
            h,
        })
    }
    fn near(&self, q: Vec2, r: f32) -> Option<f32> {
        let mut y: Option<f32> = None;
        for &i in &self.bins[cell(q)] {
            let b = &self.lots[i];
            let v = q - local(b.p);
            let (s, c) = b.a.sin_cos();
            if (vec2(v.x * c - v.y * s, v.x * s + v.y * c).abs() - b.half).max_element() < r {
                y = Some(y.unwrap_or(0.).max(b.p.y + b.h));
            }
        }
        y
    }
}
static TOWN: LazyLock<Town> = LazyLock::new(|| {
    let mut town = Town {
        lots: vec![],
        bins: vec![vec![]; GRID * GRID],
    };
    let mut r = Dice(37295);
    for bank in 0..2 {
        let ring = &LANES.rings[bank];
        let sign = if bank == 0 { -1. } else { 1. };
        let mut u = 6.;
        let mut i = bank * 11;
        while u < ring.len - 7. {
            let pt = ring.sample(u);
            let x = pt.pos(sign * 15.94);
            let v = local(x);
            let ground = relief(v);
            let mut style = (i * 7 + bank * 3) % 10;
            if u > 215. && u < 410. && i % 3 != 2 {
                style = 10 + i % 4;
            }
            if u < 210. && i % 4 == 0 {
                style = 14 + i % 2;
            }
            let center = x.with_y((pt.y + 0.151).max(ground - 0.94));
            if ground > 0.
                && nearest(v).0 > 14.55
                && TOWERS.iter().all(|t| t.distance(v) > 10.6)
                && town
                    .lots
                    .iter()
                    .all(|b| b.p.xz().distance_squared(x.xz()) > 15.3 * 15.3)
            {
                let out = -right(pt.f) * sign;
                town.add(
                    center,
                    out.x.atan2(out.y),
                    style,
                    vec2(6.76, 5.36),
                    floors(style) as f32 * 3.24 + 1.24,
                );
            }
            u += r.r(15.8, 18.35);
            i += 1;
        }
    }
    // Smaller villas on contour terraces and across the northern ridge.
    for _ in 0..625 {
        let q = vec2(r.r(-161., 139.), r.r(-178., 117.));
        let h = relief(q);
        if h < 4.2
            || TOWERS.iter().any(|t| t.distance(q) < 10.6)
            || nearest(q).0 < 19.
            || q.distance(CAPE) < 25.
            || town
                .lots
                .iter()
                .any(|b| local(b.p).distance_squared(q) < 18. * 18.)
        {
            continue;
        }
        let g = vec2(
            relief(q + Vec2::X) - relief(q - Vec2::X),
            relief(q + Vec2::Y) - relief(q - Vec2::Y),
        );
        if g.length() > 1.84 {
            continue;
        }
        town.add(
            world(q, h + 0.12),
            (-g.x).atan2(-g.y),
            if r.unit() > 0.42 { 14 } else { 15 },
            vec2(6.74, 5.2),
            7.3,
        );
    }
    town
});
pub fn support(p: Vec3, r: f32) -> Option<f32> {
    let q = local(p);
    if q.abs().max_element() > 220. {
        return None;
    }
    if let Some(h) = TOWN.near(q, r) {
        return Some(h);
    }
    let mut h: f32 = -100.;
    if let Some((top, x)) = bridge(q) {
        if p.y > top - 1.89 || x.abs() > 11. {
            let dz = LINKS.iter().map(|z| (q.y - z).abs()).fold(100f32, f32::min);
            if dz < 6.15 + r && (x.abs() < 16.32 || dz < 4.54) {
                return Some(
                    top + if dz > 5.87 - r {
                        1.08
                    } else if dz > 4.55 {
                        0.145
                    } else {
                        0.
                    },
                );
            }
        }
    }
    let (d, y) = nearest(q);
    if d < 9.15 + r {
        h = y + if d > 5.96 { 0.154 } else { 0. };
    }
    let offset = (q.x - river(q.y)).abs();
    if let Some(y) = landing(q, r) {
        return Some(y);
    }
    if q.y.abs() < 102. && offset > 9.96 - r && offset < 15.75 + r {
        h = H + 0.154;
    }
    if (q - CAPE).length() < 3.45 + r {
        h = relief(CAPE) + 22.;
    }
    if (-27.0..=42.).contains(&q.y)
        && q.x > 102.
        && q.x < quay(q.y) + r
        && d > 9.
        && q.x >= inner_quay(q.y) - r
    {
        h = h.max(H + 0.12);
    }
    if q.distance(POOL) < 2.56 + r {
        h = h.max(1.93);
    }
    for center in TOWERS {
        if (q - center).abs().max_element() < 2.21 + r {
            return Some(24. + relief(center));
        }
    }
    if let Some(k) = pier_floor(q, r) {
        h = h.max(k);
    }
    if q.x > 124. && q.y.abs() < 83. {
        for (x, z, dir) in CRUISERS {
            let t = ((q.y - z) * dir + 9.) / 18.;
            if t >= -r / 18. && t < 1. + r / 18. && (q.x - x).abs() < hull_beam(t.clamp(0., 1.)) + r
            {
                h = h.max(if (q.x - x).abs() < 1.92 + r && (q.y - z).abs() < 4.7 + r {
                    3.47
                } else {
                    2.01
                });
            }
        }
        for (x, z) in DINGHIES {
            if (q.x - x).abs() < 1.12 + r && (q.y - z).abs() < 3.66 + r {
                h = h.max(0.89);
            }
        }
    }
    (h > -90.).then_some(h)
}
pub fn map_color(q: Vec2) -> [u8; 4] {
    let (d, _) = nearest(q);
    if d <= 5.97 || bridge(q).is_some() {
        return [184, 177, 151, 255];
    }
    if relief(q) < 0. && pier_floor(q, 0.).is_none() {
        return [15, 82, 108, 251];
    }
    if TOWN.near(q, 0.3).is_some() {
        return [106, 124, 115, 252];
    }
    [42, 91, 73, 248]
}

fn band(g: &mut Mesh, o: Vec3, half: Vec3, col: Vec3) {
    g.block(o, half, col, 58);
}
fn arch(g: &mut Mesh, p: Vec3, w: f32, h: f32, col: Vec3, k: usize) {
    let glass = vec3(0.087, 0.207, 0.247);
    let center = p + Y * h;
    g.block(p + Y * h * 0.5, vec3(w, h * 0.5, 0.057), glass, 62);
    for d in [-1., 1.] {
        band(
            g,
            p + Y * h * 0.5 + X * (w + 0.09) * d,
            vec3(0.11, h * 0.5, 0.15),
            col,
        );
    }
    let a = |u: f32| X * (u * PI).cos() + Y * (u * PI).sin();
    g.surface(k, 1, 62, glass, |u, v| center + a(u) * v * w + Z * 0.06);
    g.surface(k, 1, 58, col, |u, v| {
        center + a(u) * (w + 0.201 * v) + Z * 0.162
    });
    g.surface(k, 1, 58, col, |u, v| {
        center + a(u) * w + Z * (0.05 + 0.115 * v)
    });
    band(g, center + Z * 0.084, vec3(w, 0.034, 0.041), col);
    if k > 7 {
        for s in [-1., 1.] {
            let knob = p + vec3(s * 0.112, 0.929, 0.162);
            g.twig(knob, knob + Y * 0.382, 0.023, 0.023, AMBER, 16, 6);
            g.block(
                p + vec3(s * 0.549, 0.189, 0.079),
                vec3(0.525, 0.17, 0.038),
                TEAK,
                34,
            );
        }
        for j in 1..6 {
            let t = center + Z * 0.088;
            g.twig(t, t + a(j as f32 / 6.) * w, 0.021, 0.021, col, 58, 5);
        }
    }
    g.block(
        p + Y * (h + w) * 0.5 + Z * 0.081,
        vec3(0.031, (h + w) * 0.5, 0.034),
        IRON,
        18,
    );
}
fn terrace(g: &mut Mesh, p: Vec3, w: f32, l: usize) {
    band(g, p, vec3(w, 0.124, 0.65), IVORY);
    for h in [0.21, 0.956] {
        g.block(p + Y * h + Z * 0.594, vec3(w, 0.036, 0.036), IRON, 18);
    }
    let steps = (w * if l == 0 { 11. } else { 4. }) as usize;
    for j in 0..=steps {
        g.block(
            p + Y * 0.543 + Z * 0.594 + X * w * (2. * j as f32 / steps as f32 - 1.),
            vec3(0.017, 0.423, 0.017),
            IRON,
            18,
        );
    }
    for d in [-1., 1.] {
        g.block(
            p + Y * 0.956 + X * w * d,
            vec3(0.034, 0.031, 0.59),
            IRON,
            18,
        );
    }
}
fn roof(g: &mut Mesh, p: Vec3, w: f32, d: f32, h: f32, seed: usize) {
    let brick = [
        vec3(0.822, 0.363, 0.179),
        vec3(0.72, 0.266, 0.137),
        vec3(0.91, 0.441, 0.241),
        vec3(0.689, 0.292, 0.181),
    ][seed % 4];
    let top = (w - d * 0.73).max(0.);
    for s in [-1., 1.] {
        g.surface(1, 1, 59, brick, |u, t| {
            p + vec3(
                (2. * u - 1.) * (w * (1. - t) + top * t),
                t * h,
                d * s * (1. - t),
            )
        });
        g.surface(1, 1, 59, brick * 0.91, |u, t| {
            p + vec3(
                s * (w * (1. - t) + top * t),
                t * h,
                d * (2. * u - 1.) * (1. - t),
            )
        });
        for k in [-1., 1.] {
            g.twig(
                p + vec3(w * s, 0., d * k),
                p + vec3(s * top, h, 0.),
                0.116,
                0.1,
                brick * 1.14,
                58,
                6,
            );
        }
    }
    if top > 0.01 {
        g.twig(
            p + vec3(-top, h, 0.),
            p + vec3(top, h, 0.),
            0.126,
            0.126,
            brick * 1.08,
            58,
            8,
        );
    }
    band(g, p - Y * 0.091, vec3(w, 0.092, d), IVORY);
}
fn bougainvillea(g: &mut Mesh, p: Vec3, seed: u32, width: f32, l: usize) {
    let mut dice = Dice(seed.wrapping_mul(11311) + 837);
    for i in 0..if l == 0 { 109 } else { 21 } {
        let f = dice.r(-1., 1.);
        let tip = p + vec3(
            f * width,
            dice.r(-0.32, 0.3) - f * f * 0.19,
            dice.r(-0.18, 0.17),
        );
        let c = if i % 3 == 0 {
            vec3(0.158, 0.37, 0.07)
        } else if i % 2 == 0 {
            PINK
        } else {
            vec3(0.854, 0.122, 0.516)
        };
        let size = if l == 0 {
            dice.r(0.117, 0.274)
        } else {
            dice.r(0.24, 0.44)
        };
        let col = c * dice.r(0.63, 1.17);
        let drop = 0.61 * (f * 8.1).sin().powi(6) * dice.unit();
        let axis = vec3(dice.r(-0.5, 0.5), 1., dice.r(0.12, 0.68));
        for side in [X, Z] {
            g.grid(1, 1, 64, |u, v| {
                (
                    tip - Y * drop + (side * (u - 0.5) + axis * (v - 0.5)) * size * 2.,
                    (Y + Z).normalize(),
                    col * (0.62 + 0.58 * v),
                )
            });
        }
    }
}
fn house(s: usize, l: usize) -> Mesh {
    let mut g = Mesh::default();
    let n = floors(s);
    let h = n as f32 * 3.24 + 0.76;
    let modern = hotel(s);
    let mut paint = [
        vec3(0.973, 0.571, 0.474),
        vec3(0.99, 0.783, 0.368),
        vec3(0.471, 0.783, 0.858),
        vec3(0.943, 0.738, 0.583),
        vec3(0.51, 0.821, 0.716),
        vec3(0.958, 0.597, 0.682),
        vec3(0.892, 0.513, 0.311),
        vec3(0.987, 0.898, 0.678),
        vec3(0.61, 0.76, 0.899),
        vec3(0.936, 0.692, 0.398),
    ][s % 10];
    if modern {
        paint = IVORY * 0.94;
    }
    let glass = vec3(0.097, 0.19, 0.237);
    let side = if modern {
        AQUA * 0.599
    } else {
        [
            vec3(0.106, 0.298, 0.237),
            vec3(0.105, 0.265, 0.391),
            vec3(0.454, 0.205, 0.094),
        ][s % 3]
    };
    g.block(
        -Y * 7.49,
        vec3(6.81, 7.53, 5.41),
        vec3(0.736, 0.641, 0.512),
        60,
    );
    band(&mut g, Y * h * 0.5, vec3(6.67, h * 0.5, 5.26), paint);
    if s >= 14 {
        band(&mut g, -Y * 0.155, vec3(6.94, 0.157, 5.78), IVORY);
        for side in [-1., 1.] {
            band(
                &mut g,
                X * side * 6.42 - Y * 3.44,
                vec3(0.31, 3.52, 5.631),
                IVORY * 0.73,
            );
        }
    }
    band(&mut g, Y * 0.245, vec3(6.745, 0.24, 5.36), IVORY * 0.86);
    band(&mut g, Y * 3.77, vec3(6.94, 0.134, 5.55), IVORY);
    for k in 0..4 {
        let start = g.v.len();
        let (w, z) = if k % 2 == 0 {
            (6.67, 5.26)
        } else {
            (5.26, 6.67)
        };
        let front = Z * z;
        if !modern {
            for sign in [-1., 1.] {
                band(
                    &mut g,
                    vec3(sign * (w - 0.18), h * 0.5, z + 0.033),
                    vec3(0.211, h * 0.5, 0.08),
                    IVORY,
                );
            }
        }
        let count = if k % 2 == 0 { 4 } else { 3 };
        let spacing = 2. * (w - 0.5) / count as f32;
        for a in 0..count {
            let b = front + X * spacing * (a as f32 - (count - 1) as f32 * 0.5) + Z * 0.028;
            if l < 2 {
                arch(&mut g, b, 1.119, 2.02, IVORY, if l == 0 { 13 } else { 7 });
            } else {
                g.block(b + Y * 1.65, vec3(1.03, 1.49, 0.055), glass, 62);
            }
            if k == 0 && l == 0 && s < 14 {
                let p = b + Y * 3.06;
                let cap = if s % 3 == 0 {
                    vec3(0.97, 0.48, 0.063)
                } else if s % 3 == 1 {
                    AQUA
                } else {
                    vec3(0.88, 0.218, 0.172)
                };
                for j in 0..9 {
                    let c = if j % 2 == 0 { cap } else { IVORY };
                    g.surface(1, 1, 58, c, |u, v| {
                        p + vec3((j as f32 - 4.5 + u) * 0.294, 0.214 - v * 0.592, v * 1.468)
                    });
                    band(
                        &mut g,
                        p + vec3((j as f32 - 4.) * 0.294, -0.468, 1.468),
                        vec3(0.147, 0.113, 0.024),
                        c,
                    );
                }
            }
            for j in 1..n {
                let y = 4. + (j - 1) as f32 * 3.24;
                let p = b + Y * (y + 1.44);
                let wide = if modern { spacing * 0.488 } else { 0.764 };
                if !modern {
                    band(&mut g, p, vec3(0.884, 1.245, 0.068), IVORY);
                }
                g.block(p + Z * 0.092, vec3(wide, 1.094, 0.036), glass, 62);
                if l < 2 {
                    g.block(p + Z * 0.139, vec3(0.037, 1.09, 0.026), side, 18);
                    g.block(
                        p + Y * 0.438 + Z * 0.136,
                        vec3(wide, 0.034, 0.037),
                        side,
                        18,
                    );
                    if !modern {
                        for d in [-1., 1.] {
                            g.block(
                                p + X * d * 1.031 + Z * 0.136,
                                vec3(0.17, 1.11, 0.059),
                                side,
                                63,
                            );
                        }
                        band(
                            &mut g,
                            p + Y * 1.23 + Z * 0.055,
                            vec3(0.99, 0.083, 0.176),
                            IVORY,
                        );
                        band(
                            &mut g,
                            p - Y * 1.166 + Z * 0.069,
                            vec3(0.96, 0.093, 0.188),
                            IVORY,
                        );
                    }
                }
                if !modern && k == 0 && j == 1 && l < 2 && s % 2 == 1 {
                    terrace(&mut g, b + Y * y + Z * 0.579, 1.31, l);
                }
            }
        }
        if modern || s % 2 == 0 {
            for j in 1..n {
                let p = front + Y * (3.99 + (j - 1) as f32 * 3.24);
                if modern || k == 0 {
                    if l < 2 {
                        terrace(&mut g, p + Z * 0.57, w + 0.17, l);
                    } else {
                        band(&mut g, p + Z * 0.32, vec3(w + 0.17, 0.116, 0.67), IVORY);
                    }
                }
            }
        }
        if k == 0 && l < 2 && s < 10 {
            let anchor = g.v.len();
            city::shop(&mut g, s, IVORY, l);
            g.place(
                anchor,
                Mat4::from_scale_rotation_translation(
                    W * 0.641,
                    Quat::IDENTITY,
                    vec3(-0.641 * if s % 2 == 0 { -3.2 } else { 9.2 }, 1.91, -2.96),
                ),
            );
        }
        if k == 0 && l < 2 {
            bougainvillea(&mut g, vec3(-4.13, 4.837, z + 1.23), s as u32, 1.91, l);
            if s % 3 != 1 {
                bougainvillea(&mut g, vec3(3.61, 4.87, z + 1.23), s as u32 + 57, 1.77, l);
            }
        }
        g.place(start, Mat4::from_rotation_y(k as f32 * PI * 0.5));
    }
    if modern || s == 7 {
        band(&mut g, Y * h, vec3(7.24, 0.184, 5.94), IVORY);
        band(&mut g, Y * (h + 1.15), vec3(3.2, 1.15, 3.119), paint);
        band(&mut g, Y * (h + 2.31), vec3(3.61, 0.155, 3.49), IVORY);
        for d in [-1., 1.] {
            band(
                &mut g,
                vec3(d * 5.8, h * 0.5, 5.87),
                vec3(0.316, h * 0.5, 0.53),
                if s % 2 == 0 {
                    IVORY
                } else {
                    vec3(0.956, 0.524, 0.42)
                },
            );
        }
    } else {
        roof(
            &mut g,
            Y * (h + 0.05),
            7.06,
            5.751,
            1.36 + (s % 3) as f32 * 0.297,
            s,
        );
        band(
            &mut g,
            vec3(-3.34, h + 0.86, -1.89),
            vec3(0.478, 1.26, 0.57),
            IVORY * 0.916,
        );
    }
    g
}

fn prop(w: &mut World, mut g: Mesh, p: Vec3, size: f32, range: f32) {
    g.place(0, Mat4::from_translation(-p));
    let id = w.group(vec![g], size, range, 19);
    w.add(id, Ins::at(p));
}
fn strip(g: &mut Mesh, n: usize, c: Vec3, m: i32, f: impl Fn(f32, f32) -> Vec3) {
    g.grid(n, 1, m, |u, v| (f(u, v), Y, c))
}
fn segment(g: &mut Mesh, a: Vec3, b: Vec3, r: f32, t: f32, c: Vec3, m: i32) {
    let f = b - a;
    if f.length_squared() < 0.0001 {
        return;
    }
    let p = g.v.len();
    g.block(Vec3::ZERO, vec3(0.5 * f.length() + 0.012, t, r), c, m);
    g.place(
        p,
        Mat4::from_rotation_translation(Quat::from_rotation_arc(X, f.normalize()), (a + b) * 0.5),
    );
}
fn fence(g: &mut Mesh, a: Vec3, b: Vec3, step: usize) {
    for i in 0..step {
        let p = a.lerp(b, i as f32 / step as f32);
        let q = a.lerp(b, (i + 1) as f32 / step as f32);
        g.block(p + Y * 0.516, vec3(0.117, 0.54, 0.117), IVORY * 0.9, 60);
        for side in [0.18, 0.96] {
            segment(g, p + Y * side, q + Y * side, 0.044, 0.044, IRON, 18);
        }
        for j in [1., 2., 3., 4., 5.] {
            let m = p.lerp(q, j / 6.);
            g.block(m + Y * 0.56, vec3(0.024, 0.41, 0.024), IRON, 18);
        }
    }
}
fn streets(w: &mut World) {
    for ring in &LANES.rings {
        let chunks = (ring.len / 42.).ceil() as usize;
        for i in 0..chunks {
            let mut g = Mesh::default();
            let get = |u: f32| ring.sample(ring.len * (i as f32 + u) / chunks as f32);
            strip(&mut g, 40, W, 44, |u, v| get(u).pos(12. * v - 6.));
            for side in [1., -1.] {
                strip(&mut g, 40, IVORY, 45, |u, v| {
                    get(u).pos(side * (6. + 3.26 * v)) + Y * 0.153
                });
                g.surface(40, 1, 60, IVORY, |u, v| {
                    get(u).pos(side * 6.) + Y * (0.154 - 0.47 * v)
                });
                g.surface(40, 1, 60, IVORY * 0.823, |u, v| {
                    get(u).pos(side * 9.26) + Y * (0.154 - v * 4.)
                });
                strip(&mut g, 40, IVORY, 58, |u, v| {
                    get(u).pos(side * (6. + v * 0.211)) + Y * 0.16
                });
            }
            prop(w, g, get(0.5).pos(0.), 29., 1180.);
        }
    }
    // The two promenades match the river banks, including the bends near the mouths.
    for sign in [-1., 1.] {
        let mut g = Mesh::default();
        for j in 0..102 {
            let at = |u: f32, v: f32| {
                let z = -102. + 2. * (j as f32 + u);
                world(vec2(river(z) + sign * (10. + v * 6.41), z), H + 0.144)
            };
            strip(&mut g, 2, IVORY, 45, at);
            g.surface(2, 1, 60, vec3(0.85, 0.71, 0.57), |u, v| {
                at(u, 0.) - Y * (6. * v)
            });
            let a = at(0., 0.);
            let b = at(1., 0.);
            if LANDINGS
                .iter()
                .any(|&(s, z)| s == sign && (local(a).y + 1. - z).abs() < 2.)
            {
                continue;
            }
            segment(&mut g, a, b, 0.219, 0.124, IVORY, 58);
            if LINKS.iter().all(|z| (local(a).y - z).abs() > 7.) && j % 12 < 10 {
                fence(&mut g, a, b, 1);
            }
        }
        prop(w, g, world(vec2(13. * sign, 0.), 2.), 111., 1140.);
    }
    for z in LINKS {
        let p = world(vec2(river(z), z), H + 0.032);
        let mut g = Mesh::default();
        let get = |x: f32| p + X * x + Y * (3.47 * (1. - smooth(0., 20., x.abs())));
        strip(&mut g, 80, W, 44, |u, v| {
            get(46. * u - 23.) + Z * (9.2 * v - 4.6)
        });
        for sign in [-1., 1.] {
            let f = |u: f32| get(u * 32.6 - 16.3) + Z * sign * 6.12;
            strip(&mut g, 60, IVORY, 45, |u, v| {
                f(u) + Y * 0.16 - Z * (1. - v) * 1.52 * sign
            });
            let border = |u: f32| f(u) + Y * 0.151;
            for j in 0..15 {
                let a = border(j as f32 / 15.);
                let b = border((j + 1) as f32 / 15.);
                segment(&mut g, a, b, 0.167, 0.149, IVORY, 58);
                fence(&mut g, a, b, 1);
            }
            let inner = |u: f32| {
                let x = u * 32.6 - 16.3;
                p + X * x
                    + Z * sign * 6.12
                    + Y * (if x.abs() < 9.5 {
                        5.1 * (1. - (x / 9.5).powi(2)).max(0.).sqrt() - 2.39
                    } else {
                        -3.7
                    })
            };
            g.surface(100, 1, 60, vec3(0.873, 0.691, 0.466), |u, v| {
                inner(u).lerp(f(u), v)
            });
            for i in 0..21 {
                let mark = |u: f32, v: f32| {
                    let a = (i as f32 + u * 0.968) * PI / 21.;
                    p + vec3(
                        (9.5 + v * 0.61) * a.cos(),
                        (5.1 + 0.583 * v) * a.sin() - 2.39,
                        sign * 6.149,
                    )
                };
                g.surface(3, 1, 58, IVORY, mark);
            }
            if sign > 0. {
                g.surface(100, 1, 60, IVORY * 0.815, |u, v| inner(u) - Z * 12.24 * v);
            }
            for d in [-1., 1.] {
                let q = get(10.3 * d) + Z * 6.045 * sign;
                g.block(q - Y * 2., vec3(0.71, 2.63, 0.698), IVORY * 0.89, 60);
                g.block(q + Y * 0.665, vec3(0.804, 0.145, 0.804), IVORY, 58);
                g.twig(q + Y * 0.78, q + Y * 2.77, 0.084, 0.071, IRON, 18, 8);
                g.oval(q + Y * 2.75, vec3(0.244, 0.312, 0.244), AMBER, 48, 9);
            }
        }
        prop(w, g, p, 27., 950.);
    }
}
const LANDINGS: [(f32, f32); 2] = [(-1., 42.), (1., -40.)];
fn landing(q: Vec2, r: f32) -> Option<f32> {
    for (s, z) in LANDINGS {
        let d = (q.x - river(q.y)) * s;
        if (q.y - z).abs() < 5. + r && d >= 6. - r && d <= 10.08 {
            let step = if (q.y - z).abs() < 1.86 + r {
                ((d + r - 7.95) / 0.38).ceil().clamp(0., 5.)
            } else {
                0.
            };
            return Some(0.78 + step * 0.211);
        }
    }
    None
}
pub fn mooring(p: Vec3) -> Option<Vec3> {
    let q = local(p);
    for (s, z) in LANDINGS {
        let v = q.y.clamp(z - 4.43, z + 4.43);
        let t = vec2(river(v) + s * 6.79, v);
        if q.distance(t) < 4.72 {
            return Some(world(t, 0.78));
        }
    }
    None
}
pub fn wooden(p: Vec3, r: f32, y: f32) -> bool {
    let q = local(p);
    landing(q, r).is_some() || pier_floor(q, r) == Some(y)
}
const PIERS: [(f32, f32, f32, f32); 5] = [
    (126., -13., 32., 3.2),
    (126., 11., 36., 3.2),
    (118.5, 34., 35.5, 3.2),
    (108., 67., 61., 3.25),
    (169., 67., 11., 11.),
];
fn pier_floor(q: Vec2, r: f32) -> Option<f32> {
    for (x, z, w, b) in PIERS {
        if q.x > x - r && q.x < x + w + r && (q.y - z).abs() < b * 0.5 + r {
            return Some(deck_y(z));
        }
    }
    None
}
fn deck_y(z: f32) -> f32 {
    if z < 50. {
        1.786
    } else {
        1.606
    }
}
fn quay(z: f32) -> f32 {
    130.85 - (z.max(8.) - 8.) * 0.347 + z.min(-7.) * 0.287
}
fn inner_quay(z: f32) -> f32 {
    static EDGE: LazyLock<[f32; 70]> = LazyLock::new(|| {
        std::array::from_fn(|i| {
            let z = i as f32 - 27.;
            let mut x = quay(z);
            while x > 102. && nearest(vec2(x, z)).0 > 8.5 {
                x -= 0.125;
            }
            x
        })
    });
    let t = (z + 27.).clamp(0., 69.);
    let i = (t as usize).min(68);
    EDGE[i] + (EDGE[i + 1] - EDGE[i]) * (t - i as f32)
}
const CRUISERS: [(f32, f32, f32); 2] = [(157.8, 22.53, -1.), (168.1, -4.3, 1.)];
const DINGHIES: [(f32, f32); 7] = [
    (138., -8.),
    (147., -8.),
    (143., 6.),
    (156., 6.),
    (134., 17.),
    (146., 29.),
    (165., 73.),
];
fn hull_beam(t: f32) -> f32 {
    2.496 * (1. - 0.97 * t.powi(5) - 0.17 * (1. - t).powi(5))
}
fn cruiser() -> Mesh {
    let mut g = Mesh::default();
    let navy = vec3(0.041, 0.122, 0.162);
    let shell = |t: f32, side: f32, v: f32| {
        vec3(
            side * hull_beam(t) * (0.65 + 0.35 * v.sqrt()),
            -0.94 + v * (2.683 + 0.62 * t.powi(3)),
            (t - 0.5) * 18. - 1.64 * (1. - v) * t,
        )
    };
    for side in [-1., 1.] {
        for (a, b, c, m) in [
            (0., 0.42, navy, 15),
            (0.42, 0.48, AQUA, 15),
            (0.48, 0.79, IVORY, 15),
            (0.79, 0.864, navy, 55),
            (0.864, 1., W, 15),
        ] {
            g.surface(27, 2, m, c, |t, v| shell(t, side, a + (b - a) * v));
        }
        for j in 0..24 {
            let a = shell(j as f32 / 24., side, 1.);
            let b = shell((j + 1) as f32 / 24., side, 1.);
            g.twig(a, b, 0.066, 0.066, IVORY, 16, 6);
            g.twig(a, a + Y * 0.55, 0.025, 0.025, IVORY, 16, 5);
            g.twig(a + Y * 0.55, b + Y * 0.55, 0.033, 0.033, IVORY, 16, 6);
        }
    }
    g.surface(27, 1, 34, TEAK, |t, v| shell(t, 2. * v - 1., 1.));
    for e in [0., 1.] {
        g.surface(1, 8, 15, W, |u, v| shell(e, 2. * u - 1., v));
    }
    g.block(vec3(0., 1.16, -9.21), vec3(1.974, 0.114, 0.588), IVORY, 15);
    g.block(vec3(0., 1.293, -9.21), vec3(1.89, 0.029, 0.541), TEAK, 34);
    g.oval(vec3(0., 1.928, 0.621), vec3(2.22, 0.414, 6.37), W, 15, 30);
    for (y, z, r, d) in [(2.12, 0.24, 2.09, 5.32), (3.71, -1.12, 1.51, 2.93)] {
        g.surface(39, 2, 55, navy, |u, v| {
            vec3(
                (TAU * u).sin() * r * (1. - v * 0.16),
                y + 1.162 * v,
                z + (TAU * u).cos() * d * (1. - v * 0.194) - v * 0.84,
            )
        });
        g.oval(
            vec3(0., y + 1.168, z - 0.84),
            vec3(r * 1.047, 0.161, d * 1.02),
            W,
            15,
            36,
        );
        g.oval(
            vec3(0., y + 1.343, z - 0.735),
            vec3(r * 0.94, 0.342, d * 0.65),
            IVORY,
            15,
            24,
        );
        for j in 0..12 {
            let t = j as f32 * TAU / 12.;
            let p = vec3(t.sin() * r, 0., t.cos() * d);
            let a = vec3(0., y, z);
            g.twig(
                a + p,
                a + p * 0.84 + Y * 1.15 - Z * 0.84,
                0.045,
                0.04,
                IVORY,
                15,
                6,
            );
        }
    }
    for s in [-1., 1.] {
        let p = vec3(s * 0.85, 5.014, -2.31);
        g.oval(p, vec3(0.333, 0.367, 0.328), W, 15, 12);
        g.twig(p, p + Y * 1.58 - Z * 0.431, 0.051, 0.024, IRON, 16, 6);
    }
    g
}
fn marina(w: &mut World) {
    let model = w.group(vec![cruiser()], 12., 465., 19);
    for (x, z, dir) in CRUISERS {
        w.add(
            model,
            Ins::new(world(vec2(x, z), 0.), if dir > 0. { 0. } else { PI }, W, W),
        );
    }
    for (s, z) in LANDINGS {
        let mut g = Mesh::default();
        let at = |u: f32, d: f32, y: f32| world(vec2(river(z + u) + d * s, z + u), y);
        for i in 0..=5 {
            let len = if i == 0 { 5. } else { 1.86 };
            let d = if i == 0 {
                6.
            } else {
                7.95 + 0.38 * (i - 1) as f32
            };
            let h = 0.78 + 0.211 * i as f32;
            strip(&mut g, 16, TEAK, 34, |u, v| {
                at((u * 2. - 1.) * len, d + (10.065 - d) * v, h)
            });
            g.surface(16, 1, 34, TEAK * 0.82, |u, v| {
                at((u * 2. - 1.) * len, d, h - 0.33 * v)
            });
            for f in [-1., 1.] {
                g.surface(1, 1, 34, TEAK, |u, v| {
                    at(f * len, d + (10.065 - d) * u, h - v * (h - 0.46))
                });
            }
        }
        for u in [-4.71, -2.5, 2.5, 4.71] {
            let b = at(u, 6.21, 1.);
            g.twig(b - Y * 5., b + Y * 0.52, 0.161, 0.143, TEAK, 34, 9);
            g.oval(b + Y * 0.52, vec3(0.154, 0.082, 0.154), AMBER, 48, 8);
        }
        prop(w, g, at(0., 8., 0.), 8., 290.);
    }
    let mut g = Mesh::default();
    for (x, z, width, depth) in PIERS {
        let a = world(vec2(x, z), deck_y(z));
        g.block(
            a + X * width * 0.5 - Y * 0.16,
            vec3(width * 0.5, 0.16, depth * 0.5),
            TEAK,
            34,
        );
        for side in [-1., 1.] {
            for j in 0..=(width / 3.) as usize {
                let p = a + X * j as f32 * 3. + Z * side * (depth * 0.5 - 0.11);
                g.twig(p - Y * 7., p + Y * 0.81, 0.17, 0.15, TEAK * 0.69, 34, 9);
                g.twig(p + Y * 0.63, p + Y * 0.79, 0.161, 0.167, IVORY, 18, 9);
                g.oval(p + Y * 0.811, vec3(0.163, 0.056, 0.163), IVORY, 18, 6);
            }
        }
    }
    let p = world(vec2(174.5, 67.), 1.606);
    for s in [-1., 1.] {
        fence(
            &mut g,
            p + vec3(-5.31, 0., 5.24 * s),
            p + vec3(5.24, 0., 5.24 * s),
            5,
        );
        let t = p + vec3(0., 0., 3.32 * s);
        g.block(t + Y * 0.498, vec3(3.6, 0.092, 0.291), TEAK * 0.71, 34);
        for x in [-3., 0., 3.] {
            g.block(t + X * x + Y * 0.228, vec3(0.142, 0.228, 0.176), TEAK, 34);
        }
    }
    fence(
        &mut g,
        p + vec3(5.24, 0., -5.24),
        p + vec3(5.24, 0., 5.24),
        5,
    );
    for i in [-1., 1.] {
        for j in [-1., 1.] {
            let a = p + vec3(i * 4.32, 0., j * 4.3);
            g.block(a + Y * 2., vec3(0.18, 2., 0.18), TEAK, 34);
        }
    }
    roof(&mut g, p + Y * 4., 5.6, 5.51, 2.13, 1);
    prop(w, g, p - X * 26. - Z * 34., 66., 921.);
    // The sea wall only covers the berths. Beyond it the path opens onto the sand.
    let mut g = Mesh::default();
    for i in -27..42 {
        let z = i as f32;
        let at = |u: f32, v: f32| {
            let z = z + u;
            let x = quay(z);
            world(vec2(x + v * (inner_quay(z) - x), z), H + 0.12)
        };
        strip(&mut g, 1, W, 45, at);
        g.surface(1, 1, 60, IVORY * 0.714, |u, v| at(u, 0.) - Y * 6.7 * v);
        if [-13., 11., 34.].iter().all(|k| (z + 1. - k).abs() > 2.5) && i % 2 == 0 {
            fence(&mut g, at(0., 0.), at(2., 0.), 1);
        }
    }
    prop(w, g, world(vec2(126., 4.), 2.), 43., 815.);
}

fn beacon() -> Mesh {
    let mut g = Mesh::default();
    g.twig(-Y * 7., Y * 17., 3.69, 1.84, IVORY, 58, 34);
    for y in [10., 11., 12.] {
        let r = 1.84 + (17. - y) * 0.077;
        g.twig(
            Y * y,
            Y * (y + 1.),
            r + 0.034,
            r - 0.043,
            vec3(0.876, 0.181, 0.106),
            58,
            34,
        );
    }
    for j in 0..4 {
        let a = g.v.len();
        for y in [2., 6., 10., 14.] {
            arch(
                &mut g,
                vec3(0., y, 1.84 + (17. - y) * 0.077),
                0.356,
                0.685,
                IRON,
                9,
            );
        }
        g.place(a, Mat4::from_rotation_y(j as f32 * PI * 0.5));
    }
    g.twig(Y * 16.34, Y * 17.21, 1.98, 2.84, IRON, 18, 28);
    g.oval(Y * 17.17, vec3(2.85, 0.154, 2.85), IVORY, 18, 26);
    g.ring(Y * 18.24, X * 2.71, Z * 2.71, 0.053, IRON, 18);
    g.twig(Y * 17., Y * 19.63, 1.59, 1.59, AMBER, 48, 24);
    for j in 0..16 {
        let f = forward(TAU * j as f32 / 16.);
        for (r, h) in [(1.65, 19.66), (2.71, 18.23)] {
            g.twig(f * r + Y * 17.12, f * r + Y * h, 0.049, 0.049, IRON, 18, 6);
        }
    }
    g.twig(
        Y * 19.56,
        Y * 21.17,
        2.14,
        0.114,
        vec3(0.69, 0.176, 0.085),
        58,
        24,
    );
    g.twig(Y * 21., Y * 22.66, 0.111, 0.039, IRON, 16, 6);
    g
}
fn belfry() -> Mesh {
    let mut g = Mesh::default();
    band(
        &mut g,
        Y * 5.86,
        vec3(3.038, 13.4, 3.038),
        vec3(0.988, 0.826, 0.547),
    );
    for k in 0..4 {
        let a = g.v.len();
        for x in [-2.71, 2.71] {
            band(&mut g, vec3(x, 10.1, 3.06), vec3(0.207, 9.42, 0.24), IVORY);
        }
        for h in [2., 8., 14.2] {
            for x in [-1.13, 1.13] {
                arch(&mut g, vec3(x, h, 3.078), 0.665, 2.71, IVORY, 11);
            }
        }
        g.place(a, Mat4::from_rotation_y(k as f32 * PI * 0.5));
    }
    for y in [1., 7., 13., 18.79, 19.54] {
        band(&mut g, Y * y, vec3(3.4, 0.177, 3.4), IVORY);
    }
    g.twig(
        Y * 19.62,
        Y * 22.,
        2.56,
        2.5,
        vec3(0.948, 0.726, 0.455),
        58,
        16,
    );
    g.oval(
        Y * 22.01,
        vec3(2.65, 2.71, 2.65),
        vec3(0.902, 0.357, 0.232),
        58,
        24,
    );
    for i in 0..12 {
        let f = forward(TAU * i as f32 / 12.);
        g.twig(
            Y * 19.53 + f * 2.56,
            Y * 22. + f * 2.56,
            0.181,
            0.152,
            IVORY,
            58,
            6,
        );
    }
    g.twig(Y * 24.68, Y * 26.28, 0.121, 0.069, AMBER, 16, 7);
    g.oval(Y * 25.3, W * 0.237, AMBER, 16, 9);
    g
}
fn palm_tree(w: &mut World, p: Vec3, s: f32, a: f32, k: usize) {
    w.add(k % 5, Ins::new(p, a, W * s, vec3(1.134, 1.214, 0.841)));
}
fn garden(seed: u32, l: usize) -> Mesh {
    let mut g = Mesh::default();
    let mut d = Dice(seed * 98531 + 627);
    let n = [72, 37, 16][l];
    for i in 0..n {
        let a = i as f32 * 2.399;
        let f = forward(a);
        let side = f.cross(Y);
        let v = d.unit();
        let b = f * v * 1.44 + Y * (d.r(0.18, 0.73) + 0.49 * (1. - v));
        let c = if seed == 0 {
            vec3(0.162, 0.287, 0.079)
        } else {
            vec3(0.263, 0.359, 0.089)
        };
        let flower = seed >= 2 && i % 3 == 1;
        let hue = if !flower {
            c
        } else if seed == 2 {
            vec3(0.939, 0.128, 0.384)
        } else {
            vec3(0.997, 0.498, 0.069)
        };
        let size = d.r(0.363, 0.69) * [0.869, 1.16, 1.51][l] * if flower { 0.824 } else { 1. };
        let axis = (f * d.r(0.41, 1.) + Y * d.r(0.38, 0.99)).normalize();
        let base = hue * d.r(0.57, 1.13);
        g.grid(1, 1, 64, |u, w| {
            let p = b + size * (axis * (w - 0.5) * 2. + side * (u * 2. - 1.));
            (p, (Y + f * 0.64).normalize(), base * (0.57 + 0.55 * w))
        });
    }
    g
}
fn lamp() -> Mesh {
    let mut g = Mesh::default();
    g.twig(Vec3::ZERO, Y * 0.58, 0.17, 0.12, IRON, 18, 7);
    g.twig(Y * 0.49, Y * 3.77, 0.099, 0.055, IRON, 18, 9);
    g.twig(
        Y * 3.67,
        Y * 4.26,
        0.163,
        0.248,
        vec3(1., 0.88, 0.69),
        48,
        6,
    );
    g.twig(Y * 4.22, Y * 4.61, 0.346, 0.036, IRON, 18, 6);
    for j in 0..6 {
        let f = forward(j as f32 * PI / 3.);
        g.twig(
            f * 0.172 + Y * 3.67,
            f * 0.255 + Y * 4.25,
            0.021,
            0.022,
            IRON,
            18,
            4,
        );
    }
    g
}
fn cafe(s: usize) -> Mesh {
    let mut g = Mesh::default();
    let c = [
        vec3(0.976, 0.398, 0.191),
        vec3(1., 0.716, 0.186),
        vec3(0.905, 0.223, 0.353),
        AQUA,
    ][s % 4];
    g.twig(Vec3::ZERO, Y * 3.1, 0.051, 0.04, TEAK, 34, 7);
    for j in 0..12 {
        let a = forward(j as f32 * PI / 6.);
        let b = forward((j + 1) as f32 * PI / 6.);
        g.surface(1, 3, 58, if j % 2 == 0 { c } else { c * 0.881 }, |u, v| {
            Y * (3.14 - 0.59 * v.sqrt()) + a.lerp(b, u) * v * 1.739
        });
    }
    g.oval(Y * 0.844, vec3(0.801, 0.061, 0.801), IVORY, 58, 13);
    for j in 0..3 {
        let a = g.v.len();
        g.block(vec3(0., 0.48, 1.001), vec3(0.238, 0.043, 0.244), TEAK, 34);
        g.block(vec3(0., 0.749, 1.228), vec3(0.243, 0.239, 0.042), c, 58);
        for d in [-1., 1.] {
            for t in [-1., 1.] {
                g.block(
                    vec3(0.216 * d, 0.24, 1. + t * 0.172),
                    vec3(0.021, 0.24, 0.021),
                    IRON,
                    18,
                );
            }
        }
        g.place(a, Mat4::from_rotation_y(TAU * j as f32 / 3.));
    }
    g
}
const TOWERS: [Vec2; 2] = [vec2(-42., -47.), vec2(73., -91.)];
const POOL: Vec2 = vec2(125., 80.);
fn park_radius(q: Vec2) -> f32 {
    ((q - vec2(125., 72.)) / vec2(20., 23.)).length()
}
fn park(w: &mut World, light: usize, hedges: &[usize; 4], cafes: &[usize; 4]) {
    let mut g = Mesh::default();
    let mut dice = Dice(2875);
    let p = world(vec2(125., 72.), 1.575);
    let ring = |a: f32, r: f32| p + vec3((13. + r) * a.cos(), 0., (16. + r) * a.sin());
    strip(&mut g, 100, IVORY, 45, |u, v| ring(u * TAU, 2.4 * v - 1.2));
    for side in [-1., 1.] {
        strip(&mut g, 100, TEAK, 58, |u, v| {
            ring(u * TAU, side * (1.2 + 0.135 * v)) + Y * 0.007
        });
    }
    let o = world(POOL, 1.589);
    strip(&mut g, 64, IVORY, 45, |u, v| {
        o + forward(u * TAU) * v * 5.76
    });
    strip(&mut g, 1, IVORY, 45, |u, v| {
        o + X * (2.3 * v - 1.15) + Z * (32. * u - 24.) - Y * 0.006
    });
    g.twig(
        o - Y * 0.14,
        o + Y * 0.248,
        2.46,
        2.46,
        IVORY * 0.84,
        60,
        32,
    );
    g.twig(o + Y * 0.24, o + Y * 0.38, 2.58, 2.58, IVORY, 58, 32);
    g.oval(o + Y * 0.39, vec3(2.29, 0.035, 2.29), AQUA, 62, 24);
    for j in 0..2 {
        let b = o + Y * (0.37 + j as f32 * 0.87);
        let s = 1. - j as f32 * 0.45;
        g.twig(b, b + Y * 0.63, 0.32 * s, 0.15 * s, IVORY, 58, 14);
        g.twig(b + Y * 0.56, b + Y * 0.92, 0.15 * s, 1.1 * s, IVORY, 58, 24);
        g.oval(b + Y * 0.93, vec3(s, 0.06, s), AQUA, 62, 16);
        for n in 0..12 {
            let f = forward(n as f32 * TAU / 12.) * s;
            g.surface(4, 4, 62, vec3(0.55, 0.93, 0.99), |u, v| {
                b + Y * (0.93 - 0.87 * v * v) + f * (1.06 + 0.37 * v) + forward(TAU * u) * 0.022
            });
        }
    }
    for i in 0..32 {
        let a = TAU * (i as f32 + 0.5) / 32.;
        let b = ring(a, 2.8);
        if (b.z - C.z - 67.).abs() < 2.9 || b.x - C.x < 110.4 {
            continue;
        }
        if i % 2 == 0 {
            palm_tree(w, b - Y * 0.12, dice.r(0.68, 1.15), a, i);
        }
        if i % 4 == 1 {
            w.add(light, Ins::at(ring(a, 1.57)));
        }
        for j in 0..3 {
            let t = ring(a + j as f32 * 0.049, 2.8);
            if (t.z - C.z - 67.).abs() > 2.54 {
                w.add(
                    hedges[if i % 3 == 1 { 3 } else { 2 }],
                    Ins::new(t - Y * 0.16, a, W * dice.r(0.61, 1.12), W),
                );
            }
        }
    }
    for (i, (x, z)) in [
        (118., 62.),
        (132., 62.),
        (117., 73.),
        (133., 73.),
        (145., 62.),
        (145., 73.),
    ]
    .into_iter()
    .enumerate()
    {
        let t = world(vec2(x, z), 1.567);
        strip(&mut g, 32, IVORY, 45, |u, v| t + forward(u * TAU) * v * 2.1);
        w.add(cafes[i % 4], Ins::at(t));
    }
    for a in [0.14, 0.63, 2.51, 2.95, 4.1, 5.31] {
        let b = ring(a, -1.88);
        let d = vec3(-a.sin(), 0., a.cos());
        let f = d.cross(Y);
        for j in [-1., 1.] {
            let t = b + d * 0.874 * j;
            g.block(t + Y * 0.23, vec3(0.085, 0.23, 0.151), IRON, 18);
            g.twig(
                t + f * 0.236 + Y * 0.37,
                t + f * 0.264 + Y,
                0.041,
                0.041,
                IRON,
                18,
                6,
            );
        }
        for j in 0..4 {
            let t = b + Y * 0.454 + f * (j as f32 * 0.14 - 0.21);
            segment(&mut g, t - d * 1.15, t + d * 1.15, 0.06, 0.045, TEAK, 34);
            let t = b + Y * (0.61 + 0.107 * j as f32) + f * 0.259;
            segment(&mut g, t - d * 1.15, t + d * 1.15, 0.044, 0.046, TEAK, 34);
        }
    }
    prop(w, g, p, 29., 340.);
    for (center, r) in [(CAPE, vec2(20., 15.)), (vec2(176., -54.), vec2(16., 11.))] {
        for i in 0..84 {
            let t = i as f32 * 2.4;
            let q = center + r * vec2(t.sin(), t.cos()) * dice.r(0.68, 1.28);
            let size = dice.r(0.79, 3.95);
            w.add(
                5,
                Ins::new(
                    world(q, relief(q) - size * 0.23),
                    t,
                    vec3(1., dice.r(0.66, 1.23), 1.) * size,
                    W * dice.r(0.73, 1.17),
                ),
            );
        }
    }
}
pub fn populate(w: &mut World) {
    streets(w);
    marina(w);
    let homes: [usize; 16] = std::array::from_fn(|i| {
        w.group(
            (0..3).map(|l| house(i, l)).collect(),
            floors(i) as f32 * 3.24 + 7.,
            970.,
            19,
        )
    });
    for b in &TOWN.lots {
        w.add(homes[b.style], Ins::new(b.p, b.a, W, W));
    }
    let light = w.group(vec![lamp()], 4.72, 182., 19);
    let cafes: [usize; 4] = std::array::from_fn(|i| w.group(vec![cafe(i)], 4., 178., 19));
    let hedges: [usize; 4] = std::array::from_fn(|i| {
        w.group(
            (0..3).map(|l| garden(i as u32, l)).collect(),
            3.22,
            650.,
            -4,
        )
    });
    let mut dice = Dice(72943);
    for bank in 0..2 {
        let ring = &LANES.rings[bank];
        let dir = if bank == 0 { 1. } else { -1. };
        for i in 0..(ring.len / 10.) as usize {
            let r = ring.sample(i as f32 * 10. + 3.);
            let p = r.pos(7.58 * dir) + Y * 0.15;
            if bridge(local(p)).is_none() {
                palm_tree(w, p, dice.r(0.725, 1.216), dice.r(0., TAU), i + bank);
                if i % 2 == 0 {
                    w.add(
                        light,
                        Ins::at(r.pos(dir * 6.49) + Y * 0.15 + q3(r.f) * 3.27),
                    );
                }
                w.add(
                    hedges[if i % 4 == 0 { 2 } else { 1 }],
                    Ins::new(p, 0., W * 0.61, W),
                );
            }
            let pp = r.pos(-7.11 * dir) + Y * 0.146;
            if i % 2 == 1 {
                w.add(light, Ins::at(pp));
            } else {
                palm_tree(w, pp, dice.r(0.68, 0.964), dice.r(0., TAU), i);
            }
        }
        for (i, z) in [-89., -52., -29., -19., 18., 36., 54., 85., 95.]
            .into_iter()
            .enumerate()
        {
            let p = world(vec2(river(z) - dir * 12.13, z), H + 0.146);
            if i % 2 == 1 {
                w.add(cafes[(i + bank) % 4], Ins::at(p));
            } else {
                w.add(hedges[2], Ins::new(p, 0., W * 0.782, W));
            }
        }
    }
    park(w, light, &hedges, &cafes);
    let mut hills = Dice(34920);
    for i in 0..3470 {
        let p = level(vec3(hills.r(349., 758.), 0., hills.r(-635., -416.)));
        if p.y > 0.49 {
            if i % 8 == 0 {
                palm_tree(w, p, hills.r(0.81, 1.38), hills.r(0., TAU), i);
            } else {
                w.add(
                    hedges[i % 2],
                    Ins::new(p - Y * 0.72, hills.r(0., TAU), W * hills.r(1.96, 4.57), W),
                );
            }
        }
    }
    for i in 0..7910 {
        let q = vec2(dice.r(-172., 181.), dice.r(-188., 146.));
        let h = relief(q);
        if h < 0.24
            || park_radius(q) < 1.23
            || nearest(q).0 < 10.31
            || TOWN.near(q, 1.).is_some()
            || pier_floor(q, 1.).is_some()
            || bridge(q).is_some()
            || q.distance(CAPE) < 4.9
        {
            continue;
        }
        let p = world(q, h);
        if i % 9 == 0 {
            palm_tree(w, p, dice.r(0.57, 1.24), dice.r(0., TAU), i);
        } else if h > 1. {
            let s = if h > 6. {
                dice.r(1.52, 3.49)
            } else {
                dice.r(0.55, 1.73)
            };
            w.add(
                hedges[if h > 6. { i % 2 } else { i % 4 }],
                Ins::new(p, dice.r(0., TAU), W * s, W * dice.r(0.86, 1.21)),
            );
        }
    }
    let v = world(CAPE, relief(CAPE));
    let a = w.group(vec![beacon()], 24., 1024., 19);
    w.add(a, Ins::at(v));
    for q in TOWERS {
        let y = relief(q).max(2.3);
        let b = w.group(vec![belfry()], 28., 960., 19);
        w.add(b, Ins::at(world(q, y)));
    }
    let boats = w.group(
        vec![mesh::with_lod(true, || craft::hull(false))],
        5.,
        233.,
        19,
    );
    for (i, (x, z)) in DINGHIES.into_iter().enumerate() {
        w.add(
            boats,
            Ins::new(
                world(vec2(x, z), 0.16),
                if i % 2 == 0 { PI } else { 0. },
                W * 1.18,
                W,
            ),
        );
    }
}
#[cfg(test)]
mod checks {
    use super::*;
    #[test]
    fn traffic_both_banks() {
        for j in 0..4 {
            for k in 0..(length(j) as usize) {
                let (p, _) = traffic(j, k as f32);
                let h = support(p, 0.75).unwrap();
                assert!((p.y - h).abs() < 0.35, "lane {j} at {k}: {p:?} -> {h}");
            }
        }
    }
    #[test]
    fn canal_keel_and_bridge_decks() {
        for k in -95..96 {
            let z = k as f32;
            let q = vec2(river(z), z);
            assert!(relief(q) < -1.7);
            assert!(support(world(q, -0.54), 0.99).is_none());
        }
        for z in LINKS {
            for k in -21..22 {
                let p = world(vec2(river(z) + k as f32, z), 4.);
                let top = roadway(p).unwrap();
                assert!((support(p.with_y(top), 0.24).unwrap() - top).abs() < 0.12);
            }
        }
    }
}
// Red holds contact light, green stores the elevation of buildings and tree crowns.
pub fn district_map(w: &World) -> Vec<u8> {
    let mut map = vec![0u8; 768 * 768 * 2];
    for a in map.chunks_exact_mut(2) {
        a[0] = 255;
    }
    let mut stamp = |p: Vec3, half: Vec2, angle: f32, h: f32, amount: f32| {
        let q = local(p);
        if q.abs().max_element() > 191. {
            return;
        }
        let c = q * 2. + 384.;
        let (s, cs) = angle.sin_cos();
        let r = (half.length() + 3.) * 2.;
        for j in ((c.y - r) as i32).max(0)..=((c.y + r) as i32).min(767) {
            for i in ((c.x - r) as i32).max(0)..=((c.x + r) as i32).min(767) {
                let v = (vec2(i as f32, j as f32) + 0.5 - c) * 0.5;
                let f = vec2(v.x * cs - v.y * s, v.x * s + v.y * cs).abs() - half;
                let d = f.max(Vec2::ZERO).length();
                let k = (j * 768 + i) as usize * 2;
                let a = 1. - amount * (1. - smooth(0., 2.7, d));
                map[k] = map[k].min((255. * a) as u8);
                if d < 0.31 {
                    map[k + 1] = map[k + 1].max(((p.y + h) * 4.).clamp(0., 255.) as u8);
                }
            }
        }
    };
    for b in &TOWN.lots {
        stamp(b.p, b.half, b.a, b.h - 0.72, 0.71);
    }
    for batch in &w.groups {
        if !matches!(batch.kind, 1 | -4) {
            continue;
        }
        for ins in &batch.items {
            let p = ins.pos();
            let s = ins.tr.y_axis.y;
            if batch.kind == 1 {
                stamp(p, Vec2::splat(0.42 * s), 0., 1., 0.58);
                let top = ins.tr.transform_point3(vec3(1.89, 7.87, 0.));
                stamp(top, Vec2::splat(1.81 * s), 0.57, 0.2, 0.27);
            } else {
                stamp(p, Vec2::splat(1.03 * s), 0.47, 0.63 * s, 0.59);
            }
        }
    }
    map
}
