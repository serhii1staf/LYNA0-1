use super::*;
pub const O: Vec3 = vec3(488., 1.88, -168.);
pub fn here(p: Vec3) -> bool {
    (p - O).xz().abs().max_element() < 167.
}
const W: Vec3 = Vec3::ONE;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const BLACK: Vec3 = vec3(0.068, 0.082, 0.106);
const GOLD: Vec3 = vec3(1., 0.62, 0.19);
const MINT: Vec3 = vec3(0.09, 0.88, 0.92);
impl Mesh {
    pub fn block(&mut self, p: Vec3, r: Vec3, c: Vec3, m: i32) {
        for (a, b, n) in [(Y, Z, X), (Z, X, Y), (X, Y, Z)] {
            for d in [-1., 1.] {
                self.grid(1, 1, m, |u, v| {
                    (
                        p + r * (d * n + (2. * u - 1.) * a * d + (2. * v - 1.) * b),
                        n * d,
                        c,
                    )
                });
            }
        }
    }
    pub fn place(&mut self, a: usize, t: Mat4) {
        for v in &mut self.v[a..] {
            let p = t.transform_point3(Vec3::from_slice(v));
            let n = t.transform_vector3(Vec3::from_slice(&v[3..]));
            v[..3].copy_from_slice(&p.to_array());
            v[3..6].copy_from_slice(&n.to_array());
        }
    }
}
fn plan(i: i32, j: i32) -> (usize, f32) {
    let seed = (i * 11 + j * 7 + i * j * 3).rem_euclid(13) as usize;
    let h = if i == 0 && j == -1 {
        83.
    } else if i.abs() <= 1 && j.abs() <= 1 {
        25. + (seed % 6) as f32 * 7.
    } else {
        7. + (seed % 7) as f32 * 3.
    };
    (seed, h)
}
pub fn support(p: Vec3, r: f32) -> Option<f32> {
    let q = (p - O).xz();
    if q.abs().max_element() > 151. {
        return None;
    }
    let ij = (q / 48.).floor();
    let a = (q - ij * 48. - 24.).abs();
    if a.max_element() > 17.5 + r {
        return Some(O.y);
    }
    let (seed, h) = plan(ij.x as i32, ij.y as i32);
    if a.max_element() < 13. + r {
        return Some(O.y + h + 0.25);
    }
    let local = q - ij * 48. - 24.;

    for k in 0..4 {
        let b = match k {
            0 => local,
            1 => vec2(-local.y, local.x),
            2 => -local,
            _ => vec2(local.y, -local.x),
        };
        if (seed + k) % 3 != 0 && (b - vec2(-16.62, 16.68)).length() < 0.10 + r {
            return Some(O.y + 4.);
        }
        if (b - vec2(-2., 16.81))
            .abs()
            .cmple(vec2(2.17 + r, 0.457 + r))
            .all()
        {
            return Some(O.y + 0.53);
        }
        if (b - vec2(-9., 15.))
            .abs()
            .cmple(vec2(1.28 + r, 0.31 + r))
            .all()
        {
            return Some(O.y + 0.69);
        }
        if (b - vec2(16.7, 14.)).length() < 0.12 + r {
            return Some(O.y + 5.9);
        }
    }
    Some(O.y + 0.16)
}

fn shop(g: &mut Mesh, kind: usize, neon: Vec3, level: usize) {
    let names = [
        "COSTA", "PALMA", "SOLARA", "LIDO", "MAREA", "ORO", "MARINA", "VISTA", "CAFE", "BAHIA",
    ];
    let place = kind % names.len();
    let x = if kind % 2 == 0 { -3.2 } else { 9.2 };
    let o = vec3(x, 3.02, 13.55);
    g.block(o, vec3(2.53, 0.49, 0.094), vec3(0.059, 0.111, 0.159), 18);
    g.block(o - Y * 0.46, vec3(2.52, 0.024, 0.111), neon, 48);
    if level > 0 {
        return;
    }
    let font = menu::font_for_sign();
    let mut offset = 0.;
    let start = g.v.len();
    for c in names[place].chars() {
        let (m, bits) = font.rasterize(c, 26.);
        for row in 0..m.height {
            let mut i = 0;
            while i < m.width {
                if bits[i + row * m.width] < 112 {
                    i += 1;
                    continue;
                }
                let first = i;
                i += 1;
                while i < m.width && bits[i + row * m.width] >= 112 {
                    i += 1;
                }
                g.grid(1, 1, 48, |u, v| {
                    (
                        vec3(
                            offset + first as f32 + (i - first) as f32 * u,
                            (m.height - row) as f32 + v,
                            0.,
                        ),
                        Z,
                        neon.lerp(W, 0.435),
                    )
                });
            }
        }
        offset += m.advance_width + 3.2;
    }
    let scale = 0.032_f32.min(4.57 / offset);
    g.place(
        start,
        Mat4::from_scale_rotation_translation(
            W * scale,
            Quat::IDENTITY,
            o + vec3(-0.5 * scale * offset, -9.5 * scale, 0.117),
        ),
    );
}
fn planter(g: &mut Mesh, k: usize) {
    let mut rng = Dice(314159 + k as u32 * 742);
    let p = vec3(-2., 0.161, 16.81);
    g.block(
        p + Y * 0.179,
        vec3(2.17, 0.18, 0.457),
        vec3(0.79, 0.723, 0.61),
        18,
    );
    g.block(
        p + Y * 0.358,
        vec3(2.08, 0.014, 0.395),
        vec3(0.171, 0.133, 0.106),
        18,
    );
    for i in 0..34 {
        let base = p + vec3(rng.r(-1.96, 1.96), 0.36, rng.r(-0.193, 0.193));
        let dir = forward(i as f32 * 2.4);
        let side = dir.cross(Y) * rng.r(0.10, 0.21);
        let h = rng.r(0.421, 0.99);
        let c = vec3(rng.r(0.13, 0.44), rng.r(0.394, 0.71), rng.r(0.114, 0.287));
        g.surface(2, 3, 18, c, |u, v| {
            base + dir * (v * v * 0.6)
                + Y * (v * h - (2. * u - 1.).abs() * 0.06 - v.powi(3) * 0.21)
                + side * (2. * u - 1.) * (v * PI).sin()
        });
        if i % 5 == 0 {
            g.twig(
                base + Y * (h * 0.57),
                base + Y * (h * 0.77) + dir * 0.206,
                0.049,
                0.006,
                vec3(1., 0.29, 0.05),
                18,
                6,
            );
        }
    }
}

fn tower(seed: usize, h: f32, l: usize) -> Mesh {
    let mut g = Mesh::default();
    let paint = [
        vec3(0.99, 0.90, 0.77),
        vec3(0.85, 0.51, 0.38),
        vec3(0.92, 0.95, 0.95),
        vec3(0.49, 0.72, 0.71),
        vec3(0.92, 0.76, 0.64),
    ][seed % 5];
    let neon = [GOLD, MINT, vec3(1., 0.28, 0.39)][seed % 3];
    let width = if seed % 2 == 0 { 10.8 } else { 12.45 };
    let cap = vec3(0.91, 0.90, 0.84);
    let dark = vec3(0.15, 0.21, 0.25);
    g.block(Y * 0.04, vec3(17.5, 0.12, 17.5), vec3(0.68, 0.68, 0.65), 45);
    g.block(Y * 2.2, vec3(12.98, 2.06, 12.98), dark, 47);
    g.block(Y * 4.2, vec3(13.62, 0.25, 13.62), paint, 18);
    g.block(
        Y * (h * 0.5 + 2.),
        vec3(width, h * 0.5 - 2., width),
        paint,
        46,
    );
    g.block(Y * h, vec3(width + 0.46, 0.25, width + 0.46), cap, 18);
    g.block(
        Y * (h + 1.65),
        vec3(width * 0.59, 1.5, width * 0.59),
        dark,
        46,
    );
    if h > 35. {
        g.block(Y * (h + 3.5), vec3(4., 0.5, 4.), paint, 18);
        g.twig(Y * (h + 4.), Y * (h + 14.), 0.22, 0.055, cap, 16, 6);
        g.block(Y * (h + 14.), W * 0.19, vec3(1., 0.14, 0.08), 48);
    }
    for k in 0..4 {
        let a = g.v.len();
        g.block(
            vec3(0., h - 0.26, width + 0.035),
            vec3(width, 0.115, 0.08),
            neon,
            48,
        );
        if l < 2 {
            let z = width + 0.06;
            let kind = seed + k;
            shop(&mut g, kind, neon, l);
            if l == 0 {
                planter(&mut g, kind);
            }
            if kind % 3 != 0 {
                let pole = vec3(-16.62, 0.16, 16.68);
                g.twig(pole, pole + Y * 3.92, 0.087, 0.069, dark, 16, 7);
                g.block(pole + Y * 3.53, vec3(0.204, 0.48, 0.154), dark, 18);
                for (i, col) in [vec3(0.09, 0.91, 0.62), GOLD, vec3(0.98, 0.14, 0.04)]
                    .iter()
                    .enumerate()
                {
                    let q = pole + Z * 0.164 + Y * (3.24 + 0.28 * i as f32);
                    g.oval(q, vec3(0.114, 0.114, 0.03), *col, 57, 7);
                }
            }
            g.block(vec3(0., 3.9, 13.17), vec3(13.18, 0.076, 0.21), neon, 48);
            for x in [-12.45, -6.2, 0., 6.2, 12.45] {
                g.block(vec3(x, 2., 13.08), vec3(0.29, 1.96, 0.41), cap, 18);
            }
            if seed % 3 == 0 {
                for f in 2..((h / 3.) as usize) {
                    g.block(
                        vec3(0., f as f32 * 3. + 0.10, z),
                        vec3(width, 0.119, 0.88),
                        cap,
                        18,
                    );
                    if l == 0 {
                        g.block(
                            vec3(0., f as f32 * 3. + 0.92, z + 0.8),
                            vec3(width, 0.04, 0.04),
                            dark,
                            16,
                        );
                    }
                }
            } else {
                for x in [-1., -0.43, 0.43, 1.] {
                    g.block(
                        vec3(x * (width - 0.31), h * 0.5 + 2.1, z),
                        vec3(0.22, h * 0.5 - 2.1, 0.26),
                        paint,
                        18,
                    );
                }
            }
            let p = vec3(16.7, 0.16, 14.);
            g.twig(p, p + Y * 5.65, 0.112, 0.062, dark, 18, 7);
            g.twig(
                p + Y * 5.55,
                p + Y * 5.91 + X * 1.65,
                0.072,
                0.066,
                dark,
                16,
                6,
            );
            g.block(
                p + Y * 5.88 + X * 1.56,
                vec3(0.62, 0.092, 0.181),
                vec3(1., 0.85, 0.58),
                48,
            );
            if l == 0 {
                g.block(
                    vec3(3., 3.12, 13.4),
                    vec3(2.77, 0.18, 1.16),
                    neon * 0.81,
                    18,
                );
                for j in 0..10 {
                    g.block(
                        vec3(0.53 + j as f32 * 0.55, 2.99, 14.48),
                        vec3(0.138, 0.21, 0.103),
                        cap,
                        18,
                    );
                }
                for x in [2., 4.] {
                    g.block(vec3(x, 1.41, 13.02), vec3(0.033, 1.26, 0.032), cap, 16);
                }
                for x in [-10., -8.] {
                    g.block(vec3(x, 0.4, 15.), vec3(0.088, 0.23, 0.25), dark, 18);
                }
                for i in 0..4 {
                    g.block(
                        vec3(-9., 0.64, 14.8 + i as f32 * 0.155),
                        vec3(1.28, 0.054, 0.065),
                        vec3(0.62, 0.33, 0.17),
                        34,
                    );
                }
            }
        }
        g.place(a, Mat4::from_rotation_y(k as f32 * PI * 0.5));
    }
    g
}
pub fn populate(w: &mut World) {
    let mut road = Mesh::default();
    road.block(-Y * 0.025, vec3(151., 0.025, 151.), W, 44);
    let group = w.group(vec![road], 216., 1280., 19);
    w.add(group, Ins::at(O));
    let mut rng = Dice(4199);
    let mut types = std::collections::HashMap::new();
    for i in -3..3 {
        for j in -3..3 {
            let (seed, h) = plan(i, j);
            let p = O + vec3(i as f32 * 48. + 24., 0., j as f32 * 48. + 24.);
            let group = *types.entry((seed, h as usize)).or_insert_with(|| {
                w.group(
                    (0..3).map(|l| tower(seed, h, l)).collect(),
                    (h + 15.).max(26.),
                    1160.,
                    19,
                )
            });
            w.add(group, Ins::at(p));
            for k in 0..4 {
                let a = k as f32 * PI * 0.5;
                for t in [-7.5, 9.] {
                    let b = p + Quat::from_rotation_y(a) * vec3(16., 0.14, t + rng.r(-1., 1.));
                    w.add(
                        (rng.unit() * 4.99) as usize,
                        Ins::new(
                            b,
                            rng.r(0., TAU),
                            W * rng.r(0.64, 0.96),
                            W * rng.r(0.88, 1.15),
                        ),
                    );
                }
            }
        }
    }
}

// The coupe faces local -Z. The body profile doubles as a collision footprint.
const PAINT: [Vec3; 7] = [
    vec3(0.89, 0.119, 0.062),
    vec3(0.95, 0.65, 0.06),
    vec3(0.049, 0.52, 0.81),
    vec3(0.92, 0.94, 0.98),
    vec3(0.134, 0.18, 0.26),
    vec3(0.049, 0.64, 0.56),
    vec3(0.57, 0.23, 0.78),
];
const RIM: Vec3 = vec3(0.79, 0.815, 0.844);
fn coupe(l: usize) -> Mesh {
    let mut g = Mesh::default();
    // Rings through the nose, shoulders and tapered tail.
    g.grid(1, 1, 54, |u, v| {
        (vec3((u - 0.5) * 2.81, 0.011, (v - 0.5) * 5.9), Y, W)
    });
    let sections = [
        (-2.29, 0.68, 0.53),
        (-2.19, 0.884, 0.666),
        (-1.68, 0.971, 0.796),
        (-1.02, 0.959, 0.832),
        (0.65, 0.975, 0.888),
        (1.49, 0.996, 0.908),
        (2.11, 0.922, 0.89),
        (2.22, 0.828, 0.75),
    ];
    let point = |s: (f32, f32, f32), i: usize| {
        let (z, w, h) = s;
        let (x, y) = [
            (-0.9, 0.177),
            (-1., 0.36),
            (-1., h - 0.086),
            (-0.881, h),
            (-0.65, h + 0.032),
            (0.65, h + 0.032),
            (0.881, h),
            (1., h - 0.086),
            (1., 0.36),
            (0.9, 0.177),
        ][i];
        vec3(w * x, y, z)
    };
    for i in 0..10 {
        for pair in sections.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let j = (i + 1) % 10;
            g.surface(
                1,
                1,
                if i == 9 { 18 } else { 50 },
                if i == 9 { BLACK } else { W },
                |u, v| {
                    point(a, i)
                        .lerp(point(b, i), u)
                        .lerp(point(a, j).lerp(point(b, j), u), v)
                },
            );
        }
    }
    for s in [sections[0], sections[7]] {
        for i in 0..4 {
            g.surface(1, 1, 50, W, |u, v| {
                point(s, i)
                    .lerp(point(s, i + 1), u)
                    .lerp(point(s, 9 - i).lerp(point(s, 8 - i), u), v)
            });
        }
    }
    let roof = |d: f32, z: f32| vec3(d * 0.682, 1.371, z);
    let wind = |d: f32| vec3(d * 0.83, 0.844, -1.061);
    let rear = |d: f32| vec3(d * 0.82, 0.933, 1.541);
    g.block(vec3(0., 1.388, 0.223), vec3(0.689, 0.032, 0.546), W, 50);
    for d in [-1., 1.] {
        g.surface(1, 1, 49, BLACK, |u, v| {
            wind(d).lerp(rear(d), u).lerp(roof(d, -0.32 + u * 1.09), v)
        });
        for (a, b) in [
            (wind(d), roof(d, -0.32)),
            (rear(d), roof(d, 0.77)),
            (wind(d), rear(d)),
            (vec3(d * 0.824, 0.888, 0.54), roof(d, 0.47)),
        ] {
            g.twig(a, b, 0.047, 0.044, BLACK, 18, 6);
        }
        g.block(
            vec3(d * 0.683, 0.613, -2.178),
            vec3(0.18, 0.049, 0.064),
            vec3(0.86, 0.972, 1.),
            48,
        );
        g.block(
            vec3(d * 0.673, 0.714, 2.138),
            vec3(0.208, 0.057, 0.054),
            vec3(1., 0.015, 0.001),
            48,
        );
        for z in [-1.437, 1.445] {
            let p = vec3(d * 0.895, 0.342, z);
            g.twig(
                p - X * 0.133,
                p + X * 0.133,
                0.345,
                0.345,
                BLACK * 0.53,
                18,
                if l == 0 { 24 } else { 10 },
            );
            let rim = p + X * d * 0.14;
            let wheel_start = g.v.len();
            g.grid(if l == 0 { 24 } else { 10 }, 1, 18, |u, v| {
                (
                    rim + (Y * (u * TAU).cos() + Z * (u * TAU).sin()) * (v * 0.34),
                    d * X,
                    if v > 0.9 { BLACK * 0.61 } else { BLACK },
                )
            });
            if l == 0 {
                for i in 0..9 {
                    let a = i as f32 * TAU / 9.;
                    let dir = Y * a.cos() + Z * a.sin();
                    let b = Y * (a + 0.70).cos() + Z * (a + 0.70).sin();
                    g.twig(
                        rim + dir * 0.027 + X * d * 0.02,
                        rim + dir * 0.237 + X * d * 0.02,
                        0.023,
                        0.013,
                        RIM,
                        16,
                        6,
                    );
                    g.twig(
                        rim + dir * 0.237 + X * d * 0.02,
                        rim + b * 0.237 + X * d * 0.02,
                        0.021,
                        0.021,
                        RIM,
                        16,
                        6,
                    );
                }
                g.oval(rim + X * d * 0.032, W * 0.048, GOLD, 16, 8);
                for v in &mut g.v[wheel_start..] {
                    if v[11] == 16. {
                        v[11] = 56.;
                    }
                }
            }
        }
        if l == 0 {
            g.block(
                vec3(d * 0.981, 0.237, 0.0),
                vec3(0.032, 0.052, 1.09),
                BLACK,
                18,
            );
            g.block(
                vec3(d * 0.973, 0.758, 0.5),
                vec3(0.023, 0.02, 0.115),
                RIM,
                16,
            );
            g.twig(
                vec3(0.8 * d, 0.926, -0.64),
                vec3(1.068 * d, 1., -0.661),
                0.03,
                0.043,
                BLACK,
                18,
                7,
            );
            g.oval(
                vec3(1.09 * d, 1., -0.667),
                vec3(0.14, 0.071, 0.098),
                W,
                50,
                9,
            );
            g.oval(
                vec3(1.09 * d, 1., -0.62),
                vec3(0.12, 0.06, 0.06),
                RIM,
                16,
                9,
            );
            g.twig(
                vec3(0.59 * d, 0.25, 2.12),
                vec3(0.59 * d, 0.25, 2.277),
                0.082,
                0.082,
                RIM,
                16,
                12,
            );
            g.block(
                vec3(0.73 * d, 0.962, 1.978),
                vec3(0.028, 0.083, 0.04),
                BLACK,
                18,
            );
            g.block(
                vec3(0.43 * d, 1.02, 0.571),
                vec3(0.219, 0.191, 0.111),
                BLACK,
                18,
            );
        }
    }
    // Windscreen is kept separate for the cockpit camera.
    for (z, side) in [(-0.32, false), (0.77, true)] {
        g.surface(1, 1, 51, vec3(0.075, 0.165, 0.2), |u, v| {
            let d = 2. * u - 1.;
            (if side { rear(d) } else { wind(d) }).lerp(roof(d, z), v)
        });
    }
    g.block(vec3(0., 0.387, -2.288), vec3(0.62, 0.119, 0.036), BLACK, 18);
    g.block(vec3(0., 0.183, -2.16), vec3(0.874, 0.03, 0.192), BLACK, 18);
    g.block(vec3(0., 0.45, 2.226), vec3(0.273, 0.075, 0.016), W, 18);
    if l == 0 {
        g.block(vec3(0., 1.057, 1.99), vec3(0.825, 0.026, 0.10), BLACK, 18);
        for i in 0..5 {
            g.block(
                vec3(0., 0.314 + i as f32 * 0.039, -2.327),
                vec3(0.59, 0.005, 0.01),
                RIM,
                16,
            );
        }
        for i in 0..6 {
            g.block(
                vec3(-0.171 + i as f32 * 0.066, 0.45, 2.244),
                vec3(0.017, 0.045, 0.008),
                BLACK,
                18,
            );
        }
        g.block(vec3(0., 0.923, -0.81), vec3(0.807, 0.086, 0.176), BLACK, 18);
        g.block(
            vec3(-0.406, 1.01, -0.627),
            vec3(0.199, 0.053, 0.014),
            BLACK,
            18,
        );
        for i in [-1., 1.] {
            let p = vec3(-0.406 + i * 0.091, 1.013, -0.603);
            g.ring(p, X * 0.042, Y * 0.042, 0.002, MINT, 48);
            for j in 0..11 {
                let a = j as f32 * 0.48 - 0.8;
                let d = vec3(-a.cos(), a.sin(), 0.);
                g.twig(p + d * 0.028, p + d * 0.036, 0.002, 0.002, W, 48, 5);
            }
            g.twig(p, p + vec3(0.024, 0.019, 0.0), 0.003, 0.002, GOLD, 48, 6);
        }
        for i in 0..10 {
            g.block(
                vec3(-0.115 + i as f32 * 0.026, 0.97, -0.611),
                vec3(0.006, 0.027, 0.01),
                vec3(0.32, 0.34, 0.36),
                16,
            );
        }
        g.block(
            vec3(0.035, 0.894, -0.581),
            vec3(0.156, 0.052, 0.012),
            vec3(0.07, 0.147, 0.159),
            48,
        );
        for i in 0..7 {
            g.block(
                vec3(-0.082 + i as f32 * 0.03, 0.898, -0.565),
                vec3(0.009, 0.009, 0.004),
                MINT,
                48,
            );
        }
    }
    g
}
const CARS: usize = 28;
const PARKED: usize = 16;
#[derive(Clone, Copy, Default)]
pub struct Car {
    pub pos: Vec3,
    pub yaw: f32,
    pub speed: f32,
    route: f32,
    pub free: bool,
}
fn loop_road(k: f32, rad: f32) -> (Vec3, f32) {
    let a = k.rem_euclid(8. * rad);
    let side = (a / (2. * rad)).floor();
    let t = a - side * 2. * rad;
    let yaw = side * PI * 0.5;
    (
        O + Quat::from_rotation_y(-yaw) * vec3(-rad, 0., rad - t),
        yaw,
    )
}
fn cars() -> [Car; CARS] {
    std::array::from_fn(|i| {
        if i < PARKED {
            let x = [4.7, -43.3, 52.7, -91.3, 100.7][i % 5];
            let z = if i == 0 {
                119.
            } else {
                -123. + 48. * ((i * 5 + i / 5) % 6) as f32
            };
            Car {
                pos: O + vec3(x, 0., z),
                free: true,
                ..Default::default()
            }
        } else {
            let route = (i % 4) as f32 * 2. * traffic_lane(i) + 21.;
            let (pos, yaw) = loop_road(route, traffic_lane(i));
            Car {
                pos,
                yaw,
                speed: 7.5 + (i % 3) as f32,
                route,
                free: false,
            }
        }
    })
}
fn traffic_lane(i: usize) -> f32 {
    (1 + (i - PARKED) / 4) as f32 * 48. - 2.62
}

#[derive(Default)]
pub struct District {
    pub cars: [Car; CARS],
    pub driver: Option<usize>,
    pub steer: f32,
    pub heat: f32,
    pub gun: usize,
    pub mag: [u8; 2],
    pub aim: bool,
    pub fire: bool,
    pub trigger: bool,
    pub kick: f32,
    pub reload: f32,
    pub cool: f32,
    pub hit: f32,
    pub shot: Vec3,
    pub job: usize,
    pub active: bool,
    pub stage: usize,
    pub left: f32,
    pub cash: u32,
    pub tune: u8,
    pub done: u32,
    pub hud: f32,
}
pub const TITLES: [&str; 30] = [
    "Почта марины",
    "Огни проспекта",
    "Мёртвая зона",
    "Чужие ключи",
    "Смена у отеля",
    "Тающий лёд",
    "Северное кольцо",
    "Радиопомехи",
    "На виду",
    "Пятый причал",
    "Красный конверт",
    "По диагонали",
    "Над бульваром",
    "Спецзаказ",
    "Последний рейс",
    "Ночная доставка",
    "Большая петля",
    "Перехват",
    "Скрытый гараж",
    "На концерт",
    "Линия прибоя",
    "Сквозь кварталы",
    "Сбой системы",
    "Под прикрытием",
    "В аэропорт",
    "Подарок шефу",
    "Финальный круг",
    "Чистое небо",
    "Без следа",
    "Золотой маршрут",
];
impl District {
    pub fn new() -> Self {
        Self {
            cars: cars(),
            mag: [12, 30],
            ..Default::default()
        }
    }
    pub fn clear(&mut self) {
        if let Some(i) = self.driver.take() {
            self.cars[i].speed = 0.;
        }
        self.active = false;
        self.gun = 0;
        self.fire = false;
        self.trigger = false;
        self.aim = false;
        self.heat = 0.;
        self.steer = 0.;
        self.reload = 0.;
    }
    pub fn closest(&self, p: Vec3) -> Option<usize> {
        self.cars
            .iter()
            .enumerate()
            .filter(|(_, c)| c.pos.distance_squared(p) < 11.)
            .min_by(|(_, a), (_, b)| {
                a.pos
                    .distance_squared(p)
                    .total_cmp(&b.pos.distance_squared(p))
            })
            .map(|(i, _)| i)
    }
    pub fn count(&self) -> usize {
        [3, 6, 4, 2, 2][self.job % 5]
            + if matches!(self.job % 5, 1 | 2) {
                self.job / 10
            } else {
                0
            }
    }
    pub fn goal(&self) -> Vec3 {
        if self.job % 5 == 3 && self.stage == 0 {
            return self.cars[(self.job * 3 + 1) % PARKED].pos;
        }
        let k = self.job / 5;
        let n = self.stage as i32;
        let (x, z) = match self.job % 5 {
            1 => {
                let r = if k % 2 == 0 { 2 } else { 3 };
                [
                    (-r, 2),
                    (-r, -1),
                    (0, -1),
                    (0, -r),
                    (r, -r),
                    (r, 1),
                    (1, 1),
                    (1, 3),
                ][self.stage % 8]
            }
            2 => ((k as i32 - 3).max(-2), 2 - n),
            4 if n == 0 => (1, k as i32 - 3),
            _ => (
                (self.job as i32 * 3 + n * 5).rem_euclid(7) - 3,
                (self.job as i32 * 5 + n * 3).rem_euclid(7) - 3,
            ),
        };
        let p = vec2(x as f32, z as f32) * 48.;
        let p = if self.job % 5 == 1 {
            match k / 2 {
                1 => vec2(-p.y, p.x),
                2 => -p,
                _ => p,
            }
        } else {
            p
        };
        O + vec3(
            if k % 2 == 1 { -p.x } else { p.x },
            0.,
            p.y.clamp(-144., 144.),
        )
    }
    pub fn drone(&self, t: f32) -> Vec3 {
        self.goal()
            + vec3(
                2.4 * (t * 1.16).cos(),
                3.7 + 0.53 * (1.8 * t).sin(),
                1.93 * (t * 1.16).sin(),
            )
    }
    pub fn task(&self) -> &'static str {
        match self.job % 5 {
            0 => "Доставьте посылки по меткам",
            1 => "Пройдите ворота на машине",
            2 => "Сбейте дроны на маршруте",
            3 if self.stage == 0 => "Угоните отмеченное купе",
            3 => "Сбросьте погоню и доставьте купе",
            4 if self.stage == 0 => "Остановитесь у пассажира",
            _ => "Довезите пассажира и остановитесь",
        }
    }
    pub fn obstruct(&self, p: Vec3, skip: Option<usize>, r: f32) -> bool {
        self.cars.iter().enumerate().any(|(i, c)| {
            if Some(i) == skip || c.pos.distance_squared(p) > 20. {
                return false;
            }
            let v = p - c.pos;
            let f = forward(c.yaw);
            v.y < 1.42 && v.dot(f).abs() < 2.26 + r && v.dot(f.cross(Y)).abs() < 0.99 + r
        })
    }
}
impl Game {
    pub fn solara(&mut self) {
        self.reset();
        self.city.cars = cars();
        self.feet = O + vec3(2.8, 0., 121.32);
        self.eye = self.feet + Y * 1.68;
        self.yaw = 0.357;
        self.pitch = -0.105;
        self.hour = 14.22;
        self.toast("Солара   •   E  Угнать купе     J  Взять заказ".into())
    }
    pub fn enter_car(&mut self, blocks: &collision::Field) {
        if let Some(i) = self.city.driver {
            let c = self.city.cars[i];
            let f = forward(c.yaw);
            for off in [-f.cross(Y) * 1.58, f.cross(Y) * 1.58, -f * 2.89, f * 2.89] {
                let p = c.pos + off;
                let h = blocks.surface(p, 0.32, 1.7);
                if h > O.y + 0.45 || self.city.obstruct(p, None, 0.24) {
                    continue;
                }
                self.city.driver = None;
                self.city.cars[i].speed = 0.;
                self.feet = p.with_y(h);
                self.eye = self.feet + Y * 1.68;
                self.vel = Vec3::ZERO;
                self.menu_dirty = true;
                return;
            }
            self.toast("У двери препятствие".into());
            return;
        }
        if let Some(i) = self.city.closest(self.feet) {
            self.city.driver = Some(i);
            self.city.cars[i].free = true;
            self.city.heat = 12.;
            self.yaw = self.city.cars[i].yaw;
            self.pitch = -0.143;
            self.city.steer = 0.;
            self.city.gun = 0;
            self.city.aim = false;
            self.city.fire = false;
            self.city.trigger = false;
            self.chase = true;
            self.aim_zoom = 1.;
            self.zoom = 1.;
            self.helm.fly = false;
            self.deck = None;
            self.stop_gesture();
            self.play.act = 0;
            self.toast("Купе угнано   •   Уходите от наблюдения".into());
        }
    }
    pub fn drive_city(&mut self, dt: f32, blocks: &collision::Field) -> Vec3 {
        let i = self.city.driver.unwrap();
        let mut c = self.city.cars[i];
        let f = forward(c.yaw);
        let throttle = self.input(K::W) - self.input(K::S);
        let steer = self.input(K::D) - self.input(K::A);
        let brake = self.input(K::Space);
        self.city.steer += (steer - self.city.steer) * (1. - (-dt * 8.).exp());
        let boost = 1. + self.city.tune as f32 * 0.129;
        c.speed += dt
            * (throttle
                * if c.speed * throttle < 0. {
                    19.
                } else {
                    10.9 * boost
                }
                - c.speed * (0.13 + 0.0064 * c.speed.abs() + brake * 4.6));
        if throttle == 0. {
            c.speed *= (-dt * 0.61).exp();
        }
        c.speed = c.speed.clamp(-9., 34. + self.city.tune as f32 * 2.);
        let turn = self.city.steer
            * c.speed.signum()
            * (1.83 + brake * 0.82)
            * smooth(0., 6.5, c.speed.abs())
            / (1. + 0.023 * c.speed.abs());
        c.yaw += turn * dt;
        let aim = forward(c.yaw);
        self.vel = self
            .vel
            .lerp(aim * c.speed, 1. - (-dt * (12. - brake * 8.)).exp());
        let p = c.pos + self.vel * dt;
        let blocked = [-1.37, 0., 1.37].iter().any(|d| {
            let q = p + aim * *d;
            (q - O).xz().abs().max_element() > 149.5
                || blocks.surface(q, 1.02, 1.4) > O.y + 0.3
                || self.city.obstruct(q, Some(i), 0.95)
        });
        if blocked {
            if c.speed.abs() > 4. {
                self.fx = 11;
            }
            c.speed *= -0.22;
            self.vel = f * c.speed;
            c.yaw -= turn * dt;
        } else {
            c.pos = p;
        }
        c.route += c.speed * dt;
        self.city.cars[i] = c;
        self.feet = c.pos;
        self.swim = false;
        self.grounded = true;
        self.stride = 0.;
        self.duck = 0.;
        self.yaw += turn * dt;
        if c.speed.abs() > 1. && self.chase {
            self.yaw += ((c.yaw - self.yaw + PI).rem_euclid(TAU) - PI) * (1. - (-dt * 2.3).exp());
        }
        c.pos + Y * 1.197 - aim.cross(Y) * 0.385 + aim * 0.085
    }
    pub fn tune_car(&mut self) {
        let t = self.city.tune;
        let cost = (t as u32 + 1) * 500;
        if t >= 3 {
            self.toast("Мотор    •    Максимальная мощность".into());
        } else if self.city.cash < cost {
            self.toast(format!("Мотор   •   Уровень {} стоит {cost} $", t + 1));
        } else {
            self.city.cash -= cost;
            self.city.tune += 1;
            if !cfg!(test) {
                self.save();
            }
            self.toast(format!("Мотор    •   Уровень {} из 3", t + 1));
        }
    }
    pub fn city_job(&mut self, next: bool) {
        let d = &mut self.city;
        if next {
            d.active = false;
            d.job = (d.job + 1) % TITLES.len();
        } else {
            d.active = !d.active;
            d.stage = 0;
            d.left = [150., 109., 162., 136., 105.][d.job % 5] - (d.job / 5) as f32 * 4.;
            if d.active && d.job % 5 == 2 && d.driver.is_none() {
                d.gun = 2;
                d.mag = [12, 30];
            }
        }
        self.menu_dirty = true;
    }
    fn advance_job(&mut self) {
        let d = &mut self.city;
        d.stage += 1;
        self.fx = 10;
        self.menu_dirty = true;
        if d.stage >= d.count() {
            let prize = 350 + 75 * d.job as u32 + d.left.max(0.) as u32 * 2;
            d.cash = d.cash.saturating_add(prize);
            d.done |= 1 << d.job;
            d.active = false;
            d.job = (d.job + 1) % 30;
            self.toast(format!("Заказ выполнен    + {prize} $"));
            if !cfg!(test) {
                self.save();
            }
        }
    }
    pub fn city_tick(&mut self, dt: f32, blocks: &collision::Field) {
        if !here(self.feet) {
            if self.city.active || self.city.gun != 0 {
                self.city.clear();
                self.menu_dirty = true;
            }
            return;
        }
        let d = &mut self.city;
        d.hud -= dt;
        if d.hud <= 0. {
            d.hud = 0.127;
            self.menu_dirty = true;
        }
        let mut moving = false;
        for (i, c) in d.cars.iter_mut().enumerate() {
            if c.free {
                continue;
            }
            let delta = self.feet - c.pos;
            if delta.length_squared() < 43.
                && delta.dot(forward(c.yaw)) > 0.
                && delta.dot(forward(c.yaw).cross(Y)).abs() < 1.91
            {
                continue;
            }
            c.route += dt * c.speed;
            let (p, yaw) = loop_road(c.route, traffic_lane(i));
            c.pos = p;
            c.yaw += ((yaw - c.yaw + PI).rem_euclid(TAU) - PI) * (1. - (-dt * 9.).exp());
        }
        if let Some(i) = d.driver {
            moving = d.cars[i].speed.abs() > 5.;
        }
        d.heat = (d.heat - dt * if moving { 1. } else { 0.17 }).max(0.);
        let mut complete = false;
        if d.active {
            d.left -= dt;
            if d.left <= 0. {
                d.active = false;
                self.toast("Время истекло   •   J  Повторить".into());
                return;
            }
            let near = d.goal().xz().distance(self.feet.xz()) < 5.55;
            complete = match d.job % 5 {
                0 => near,
                1 => near && d.driver.is_some(),
                2 => false,
                3 => {
                    d.driver == Some((d.job * 3 + 1) % PARKED)
                        && (d.stage == 0 || near && d.heat <= 0.)
                }
                _ => near && d.driver.is_some_and(|i| d.cars[i].speed.abs() < 1.2),
            };
        }
        if complete {
            self.advance_job();
        }
        self.gun_tick(dt, blocks);
    }
}

fn gun(g: &mut Mesh, kind: usize, t: Mat4) {
    let start = g.v.len();
    let steel = vec3(0.234, 0.264, 0.303);
    let frame = vec3(0.115, 0.138, 0.164);
    let c = vec3(0.71, 0.355, 0.113);
    let long = kind == 2;
    let b = if long { 0.307 } else { 0.134 };
    g.block(vec3(0., 0.055, -b * 0.61), vec3(0.033, 0.043, b), frame, 18);
    g.block(
        vec3(0., 0.108, -b * 0.61),
        vec3(0.028, 0.013, b * 0.97),
        steel,
        16,
    );
    g.block(vec3(0., 0.001, 0.001), vec3(0.026, 0.075, 0.036), BLACK, 18);
    for side in [-1., 1.] {
        for i in 0..7 {
            g.block(
                vec3(0.032 * side, 0.065, 0.021 - i as f32 * 0.011),
                vec3(0.003, 0.022, 0.0028),
                steel,
                16,
            );
        }
        g.block(
            vec3(0.034 * side, 0.055, -b),
            vec3(0.002, 0.009, 0.034),
            c,
            18,
        );
        g.block(
            vec3(0.021 * side, 0.132, 0.022),
            vec3(0.008, 0.012, 0.008),
            BLACK,
            18,
        );
    }
    g.block(
        vec3(0., 0.132, -b * 1.48),
        vec3(0.004, 0.012, 0.004),
        GOLD,
        48,
    );
    g.twig(
        vec3(0., 0.069, -b * 1.57),
        vec3(0., 0.069, -b * 1.83),
        0.018,
        0.019,
        steel,
        16,
        10,
    );
    g.oval(
        vec3(0., 0.069, -b * 1.83),
        vec3(0.018, 0.018, 0.002),
        BLACK,
        18,
        8,
    );
    if long {
        g.block(vec3(0., 0.048, 0.205), vec3(0.027, 0.034, 0.12), frame, 18);
        g.block(vec3(0., 0.009, 0.306), vec3(0.034, 0.079, 0.026), BLACK, 18);
        g.block(
            vec3(0., -0.056, -0.152),
            vec3(0.027, 0.095, 0.043),
            steel,
            18,
        );
        g.block(vec3(0., -0.145, -0.152), vec3(0.029, 0.008, 0.044), c, 18);
        g.twig(
            vec3(0., 0.164, 0.043),
            vec3(0., 0.164, -0.147),
            0.04,
            0.039,
            BLACK,
            18,
            14,
        );
        g.oval(
            vec3(0., 0.164, 0.043),
            vec3(0.038, 0.038, 0.006),
            vec3(0.084, 0.388, 0.395),
            49,
            10,
        );
        g.oval(vec3(0., 0.164, 0.051), W * 0.003, GOLD, 48, 5);
        for j in 0..11 {
            g.block(
                vec3(0., 0.117, -0.207 - 0.023 * j as f32),
                vec3(0.038, 0.013, 0.006),
                BLACK,
                18,
            );
        }
    }
    g.place(start, t);
}
pub fn body(s: &Game, head: bool) -> Mesh {
    if s.city.driver.is_some() {
        return Mesh::default();
    }
    let d = &s.city;
    let armed = d.gun > 0 && here(s.feet);
    if !head && armed {
        let mut g = Mesh::default();
        let hand = vec3(
            if d.aim { 0.004 } else { 0.167 },
            if d.aim { -0.246 } else { -0.295 },
            -0.434 + d.kick * 0.052,
        ) + vec3(
            s.step.sin() * 0.015 * s.stride,
            (s.step * 2.).cos() * 0.013 * s.stride - 0.16 * (d.reload * PI).sin(),
            0.,
        );
        let grip = Mat4::from_rotation_translation(
            Quat::from_rotation_x(0.047 + d.kick * 0.124)
                * Quat::from_rotation_z(-0.49 * (d.reload * PI).sin()),
            hand,
        );
        gun(&mut g, d.gun, grip);
        for side in [-1., 1.] {
            let p = vec3(side * 0.269, -0.32, 0.09);
            let q = if side > 0. {
                hand
            } else if d.gun == 2 {
                hand + vec3(-0.028, 0.0, -0.344)
            } else {
                hand + vec3(-0.044, 0.0, -0.054)
            };
            let elbow = p.lerp(q, 0.39) - Y * 0.104;
            g.twig(p, elbow, 0.092, 0.071, vec3(0.10, 0.25, 0.28), 18, 12);
            g.twig(elbow, q, 0.069, 0.042, vec3(0.641, 0.392, 0.27), 18, 12);
            g.twig(q.lerp(elbow, 0.28), q, 0.052, 0.051, BLACK, 18, 12);
            g.oval(q, vec3(0.063, 0.059, 0.067), BLACK, 18, 11);
            for i in 0..4 {
                g.oval(
                    q + vec3(-side * 0.028, i as f32 * 0.02 - 0.028, -0.045),
                    vec3(0.039, 0.014, 0.022),
                    vec3(0.22, 0.21, 0.19),
                    18,
                    7,
                );
            }
            g.oval(
                q + vec3(-side * 0.054, 0.026, 0.0),
                vec3(0.022, 0.017, 0.047),
                vec3(0.25, 0.254, 0.22),
                18,
                7,
            );
        }
        if d.kick > 0.72 {
            g.oval(
                hand + vec3(0., 0.11, if d.gun == 2 { -0.641 } else { -0.305 }),
                vec3(0.053, 0.052, 0.106),
                GOLD,
                48,
                7,
            );
        }
        g.place(
            0,
            Mat4::from_rotation_translation(
                Quat::from_rotation_y(-s.yaw) * Quat::from_rotation_x(s.pitch),
                s.eye,
            ),
        );
        return g;
    }
    let mut g = if s.avatar >= 5 {
        heroes::model(s, head)
    } else {
        diver(s, head)
    };
    if head && here(s.feet) && !s.swim && !s.riding {
        let tr = Mat4::from_rotation_translation(Quat::from_rotation_y(-play::face(s)), s.feet);
        if armed {
            let q = Quat::from_rotation_x(s.pitch.clamp(-0.82, 0.82) + d.kick * 0.11);
            gun(
                &mut g,
                d.gun,
                tr * Mat4::from_rotation_translation(
                    q,
                    vec3(
                        0.212,
                        if s.avatar >= 5 { 1.112 } else { 1.34 } - s.duck * 0.53,
                        -0.485,
                    ),
                ),
            );
        }
        if d.gun != 2 {
            let offset = if s.avatar >= 5 { 0.388 } else { 0.247 };
            gun(
                &mut g,
                2,
                tr * Mat4::from_rotation_translation(
                    Quat::from_rotation_z(-0.62) * Quat::from_rotation_x(1.53),
                    vec3(-0.082, 0.972 - s.duck * 0.53, offset),
                ),
            );
        }
    }
    g
}
impl Game {
    pub fn gun_tick(&mut self, dt: f32, blocks: &collision::Field) {
        let dir = self.dir();
        let d = &mut self.city;
        d.cool = (d.cool - dt).max(0.);
        d.kick = (d.kick - dt * 7.4).max(0.);
        d.hit = (d.hit - dt).max(0.);
        if d.gun == 0 || d.driver.is_some() {
            return;
        }
        let index = d.gun - 1;
        if d.reload > 0. {
            d.reload = (d.reload - dt).max(0.);
            if d.reload == 0. {
                d.mag[index] = [12, 30][index];
                self.menu_dirty = true;
            }
            return;
        }
        if (!d.fire && !d.trigger) || d.cool > 0. {
            return;
        }
        if d.mag[index] == 0 {
            d.reload = 1.;
            return;
        }
        d.trigger = false;
        d.mag[index] -= 1;
        d.cool = [0.236, 0.099][index];
        d.kick = 1.;
        self.fx = 12;
        let mut end = 135.;
        if d.active && d.job % 5 == 2 {
            let v = d.drone(self.time) - self.eye;
            let dist = v.dot(dir);
            if dist > 0. && dist < end && (v - dir * dist).length() < 0.98 {
                end = dist;
            }
        }
        let mut t = 0.31;
        while t < end {
            let p = self.eye + dir * t;
            if blocks.surface(p, 0.02, 0.015) > p.y || d.obstruct(p, None, 0.) {
                end = t;
                break;
            }
            t += 0.43;
        }
        d.shot = self.eye + dir * end;
        if d.active && d.job % 5 == 2 && d.shot.distance(d.drone(self.time)) < 1. {
            d.hit = 0.24;
            self.advance_job();
        }
    }
}

fn walker() -> Mesh {
    let mut g = Mesh::default();
    let skin = vec3(0.67, 0.429, 0.30);
    g.oval(Y * 1.259, vec3(0.217, 0.331, 0.151), W, 52, 10);
    g.twig(Y * 0.891, Y * 1.328, 0.176, 0.21, W, 52, 10);
    g.oval(Y * 0.901, vec3(0.186, 0.14, 0.149), BLACK, 53, 8);
    g.twig(Y * 1.441, Y * 1.64, 0.072, 0.074, skin, 53, 8);
    g.oval(Y * 1.671, vec3(0.116, 0.154, 0.119), skin, 53, 10);
    g.oval(
        Y * 1.756 + Z * 0.021,
        vec3(0.124, 0.091, 0.122),
        BLACK,
        53,
        9,
    );
    for side in [-1., 1.] {
        let leg = X * side * 0.098;
        g.twig(leg + Y * 0.89, leg + Y * 0.469, 0.098, 0.074, BLACK, 53, 8);
        g.twig(leg + Y * 0.47, leg + Y * 0.097, 0.075, 0.051, BLACK, 53, 8);
        g.oval(
            leg + Y * 0.081 - Z * 0.05,
            vec3(0.071, 0.068, 0.154),
            W * 0.94,
            53,
            7,
        );
        let a = leg * 2. + Y * 1.384;
        let b = leg * 2.65 + Y * 1.091;
        let q = b - Y * 0.25 - Z * 0.096;
        g.twig(a, b, 0.073, 0.053, W, 52, 8);
        g.twig(b, q, 0.052, 0.039, skin, 53, 8);
        g.oval(q, W * 0.052, skin, 53, 7);
        g.oval(
            vec3(0.053 * side, 1.696, -0.097),
            vec3(0.051, 0.031, 0.019),
            BLACK,
            53,
            6,
        );
    }
    g
}
pub struct Streets {
    cars: [gpu::Gpu; 2],
    people: gpu::Gpu,
    fx: gpu::Gpu,
    n: [usize; 3],
    active: bool,
}
impl Streets {
    pub unsafe fn new() -> Self {
        Self {
            cars: [gpu::Gpu::new(&coupe(0)), gpu::Gpu::new(&coupe(1))],
            people: gpu::Gpu::new(&walker()),
            fx: gpu::Gpu::new(&Mesh::default()),
            n: [0; 3],
            active: false,
        }
    }
    pub unsafe fn update(&mut self, s: &Game) {
        self.active = (s.eye - O).xz().abs().max_element() < 305.;
        if !self.active {
            return;
        }
        let mut batches: [Vec<Ins>; 3] = Default::default();
        for (i, c) in s.city.cars.iter().enumerate() {
            let dist = c.pos.distance(s.eye);
            if dist > 169. {
                continue;
            }
            let mut ins = Ins::new(c.pos, -c.yaw, W, PAINT[i % 7]);
            ins.color.w = 4.;
            ins.tr.x_axis.w = -c.route / 0.345;
            if s.city.driver == Some(i) && s.zoom < 0.17 {
                ins.color.w = 0.;
            }
            batches[if dist < if s.quality == 0 { 22. } else { 46. } {
                0
            } else {
                1
            }]
            .push(ins);
        }
        for i in 0..84 {
            let k = i as f32;
            let rad = 48. * ((i % 3 + 1) as f32) - 8.7;
            let (p, yaw) = loop_road(s.time * (1.22 + 0.12 * (i % 4) as f32) + k * 74.32, rad);
            if p.distance_squared(s.eye) < (if s.quality == 0 { 42. * 42. } else { 83. * 83. }) {
                batches[2].push(Ins::new(
                    p + Y * 0.16,
                    -yaw,
                    W * (0.93 + 0.09 * (k * 7.).sin()),
                    PAINT[(i * 5) % 7],
                ));
            }
        }
        for (j, b) in batches.iter().enumerate() {
            self.n[j] = b.len();
            if b.is_empty() {
                continue;
            }
            if j < 2 {
                self.cars[j].set(b);
            } else {
                self.people.set(b);
            }
        }
        let d = &s.city;
        let mut g = Mesh::default();
        if let Some(i) = d.driver {
            let c = d.cars[i];
            let f = forward(c.yaw);
            let a = g.v.len();
            g.ring(Vec3::ZERO, X * 0.174, Y * 0.174, 0.021, BLACK, 18);
            for j in [X, -X, -Y] {
                g.twig(Vec3::ZERO, j * 0.172, 0.025, 0.015, RIM, 16, 8);
            }
            g.oval(
                Vec3::ZERO,
                vec3(0.066, 0.066, 0.055),
                vec3(0.174, 0.183, 0.205),
                18,
                10,
            );
            g.block(vec3(0., 0., 0.056), vec3(0.018, 0.011, 0.003), GOLD, 16);
            if s.zoom < 0.17 {
                for side in [-1., 1.] {
                    let grip = X * side * 0.173;
                    g.oval(
                        grip,
                        vec3(0.052, 0.061, 0.049),
                        vec3(0.181, 0.162, 0.138),
                        18,
                        9,
                    );
                    g.twig(
                        grip,
                        grip + vec3(side * 0.094, -0.119, 0.299),
                        0.035,
                        0.065,
                        vec3(0.66, 0.429, 0.309),
                        18,
                        10,
                    );
                    for j in 0..4 {
                        g.oval(
                            grip + vec3(-side * 0.016, j as f32 * 0.019 - 0.033, -0.023),
                            vec3(0.029, 0.012, 0.017),
                            vec3(0.252, 0.225, 0.191),
                            18,
                            7,
                        );
                    }
                }
            }
            g.place(
                a,
                Mat4::from_rotation_translation(
                    Quat::from_rotation_y(-c.yaw)
                        * Quat::from_rotation_x(-0.435)
                        * Quat::from_rotation_z(-d.steer * 1.75),
                    c.pos + f * 0.498 + Y * 0.949 - f.cross(Y) * 0.385,
                ),
            );
        }
        if d.kick > 0.57 {
            g.twig(
                s.eye + s.dir() * 0.76 - Y * 0.09 + forward(s.yaw).cross(Y) * 0.10,
                d.shot,
                0.006,
                0.002,
                GOLD,
                48,
                4,
            );
        }
        if d.active {
            let p = d.goal() + Y * 0.093;
            if d.job % 5 == 2 {
                let dr = d.drone(s.time);
                drone(&mut g, dr, GOLD);
            } else {
                g.ring(p, X * 3.3, Z * 3.3, 0.061, GOLD, 48);
                let q = p + Y * (3.32 + 0.3 * (s.time * 3.).sin());
                for d in [-1., 1.] {
                    g.twig(
                        q,
                        q + Y * 0.56 + forward(s.yaw).cross(Y) * d * 0.57,
                        0.12,
                        0.12,
                        GOLD,
                        48,
                        7,
                    );
                }
                if d.job % 5 == 0 {
                    g.block(
                        p + Y * 0.31,
                        vec3(0.48, 0.35, 0.34),
                        vec3(0.78, 0.50, 0.24),
                        34,
                    );
                    g.block(p + Y * 0.31, vec3(0.082, 0.36, 0.35), GOLD, 48);
                }
            }
        }
        if d.active && d.job % 5 == 4 && d.stage == 0 {
            let mut passenger = walker();
            passenger.place(0, Mat4::from_translation(d.goal() + X * 2.6));
            let idx = g.v.len() as u32;
            g.v.extend(passenger.v);
            g.i.extend(passenger.i.iter().map(|v| v + idx));
        }
        if d.heat > 0. {
            drone(
                &mut g,
                s.feet + Y * 5.23 + forward(s.yaw + 0.741) * 5.1,
                vec3(1., 0.061, 0.022),
            );
        }
        self.fx.upload(&g);
    }
    pub unsafe fn draw(&self) {
        if !self.active {
            return;
        }
        self.cars[0].draw(self.n[0]);
        self.cars[1].draw(self.n[1]);
        self.people.draw(self.n[2]);
        self.fx.draw(1);
    }
}
fn drone(g: &mut Mesh, p: Vec3, c: Vec3) {
    g.oval(p, vec3(0.51, 0.29, 0.42), BLACK, 18, 10);
    for side in [X, -X, Z, -Z] {
        let q = p + side * 0.68;
        g.twig(p, q, 0.084, 0.06, RIM, 16, 7);
        g.ring(q, X * 0.29, Z * 0.29, 0.023, c, 48);
        g.oval(q, vec3(0.276, 0.023, 0.276), BLACK, 18, 8);
    }
    g.ring(p, X * 0.518, Z * 0.425, 0.061, c, 48);
}
