use super::*;
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
pub fn hash(x: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(347123) ^ (z as u32).wrapping_mul(19349663);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    (h ^ (h >> 16)) as f32 / 2147483648. - 1.
}
pub fn noise(x: f32, z: f32) -> f32 {
    let (i, j) = (x.floor() as i32, z.floor() as i32);
    let (u, v) = (smooth(0., 1., x - i as f32), smooth(0., 1., z - j as f32));
    let f = |z| hash(i, z) * (1. - u) + hash(i + 1, z) * u;
    f(j) * (1. - v) + f(j + 1) * v
}
pub fn height(x: f32, z: f32) -> f32 {
    if let Some(y) = riviera::terrain(x, z) {
        if x > 320. {
            return y;
        }
    }
    let a = ((x + 148.).powi(2) + (z * 0.77).powi(2)).sqrt();
    let s = smooth(10., 85., x.abs() + z.abs());
    let shore = 148. - a - 3.5 * (z * 0.075).sin()
        + s * (noise(x * 0.022, z * 0.022) * 24. + noise(x * 0.061, z * 0.061) * 4.9);
    let n = noise(x * 0.13 + 4., z * 0.13) * 0.26
        + noise(x * 0.36, z * 0.36) * 0.074
        + noise(x * 0.82, z * 0.82) * 0.027;
    let mut y = shore * 0.135
        + n * smooth(-0.7, 5., shore).max(0.23)
        + smooth(2., 16., shore) * (0.4 + 0.75 * noise(x * 0.17, z * 0.097))
        + smooth(17., 92., shore)
            * (25. + noise(x * 0.018, z * 0.018) * 19. + noise(x * 0.062, z * 0.062) * 4. + n * 4.)
        + smooth(-3., -22., shore)
            * (noise(x * 0.064, z * 0.061) * 1.42 + noise(x * 0.23, z * 0.23) * 0.32 - 0.95)
        - smooth(-33., -82., shore) * 10.;
    for (cx, cz, r, h) in grove::ISLES {
        let d = vec2(x - cx, z - cz).length();
        if d < r * 1.55 {
            y = y.max(
                (1. - d / r) * h
                    + noise(x * 0.028, z * 0.032) * 11.
                    + noise(x * 0.062, z * 0.062) * 5.4
                    + noise(x * 0.113, z * 0.113) * 1.9,
            )
        }
    }
    if x > 250. && x <= 320. {
        if let Some(h) = riviera::terrain(x, z) {
            y = y.max(h);
        }
    }
    let blend = village::yard(x, z);
    y.max(-42.) * (1. - blend) + (1.71 + n * 0.21) * blend
}
pub fn ground(p: Vec3) -> f32 {
    height(p.x, p.z)
}
pub fn level(p: Vec3) -> Vec3 {
    vec3(p.x, ground(p), p.z)
}
pub fn terrain(x: f32, z: f32, step: f32, ct: usize) -> Mesh {
    let mut g = Mesh::default();
    g.grid(ct, ct, 0, |u, v| {
        let (a, b) = (x + u * step * ct as f32, z + v * step * ct as f32);
        let h = height(a, b);
        let n = vec3(
            height(a - 0.3, b) - height(a + 0.3, b),
            0.6,
            height(a, b - 0.3) - height(a, b + 0.3),
        )
        .normalize();
        let color = vec3(
            noise(a * 0.123, b * 0.127),
            noise(a * 0.035, b * 0.035),
            noise(a * 0.52, b * 0.52),
        );
        (vec3(a, h, b), n, color)
    });
    // skirts join neighbouring terrain tiles of different resolutions
    for t in 0..4 {
        let base = g.v.len() as u32;
        for j in 0..=ct {
            let i = [j, j * (ct + 1), ct * (ct + 1) + j, j * (ct + 1) + ct][t];
            let mut a = g.v[i];
            g.v.push(a);
            a[1] -= 3.;
            g.v.push(a);
            if j > 0 {
                let k = base + j as u32 * 2;
                g.i.extend([k - 2, k, k - 1, k - 1, k, k + 1]);
            }
        }
    }
    g
}
pub fn ocean(ct: usize) -> Mesh {
    let mut g = Mesh::default();
    g.grid(ct, ct, 0, |u, v| {
        let x = u * 2. - 1.;
        let z = v * 2. - 1.;
        let f = |a: f32| a * (16. + a * a * (93. + a.powi(8) * 920.));
        (vec3(f(x), 0., f(z)), Vec3::Y, Vec3::ONE)
    });
    g
}
pub struct Group {
    pub lod: Vec<Mesh>,
    pub items: Vec<Ins>,
    pub size: f32,
    pub cutoff: f32,
    pub kind: i32,
}
pub struct World {
    pub groups: Vec<Group>,
    pub blocks: collision::Field,
}
impl World {
    pub fn group(&mut self, lod: Vec<Mesh>, size: f32, cutoff: f32, kind: i32) -> usize {
        let i = self.groups.len();
        self.groups.push(Group {
            lod,
            items: vec![],
            size,
            cutoff,
            kind,
        });
        i
    }
    pub fn add(&mut self, i: usize, ins: Ins) {
        self.groups[i].items.push(ins)
    }
    pub fn make() -> Self {
        let mut w = Self {
            groups: vec![],
            blocks: Default::default(),
        };
        let mut r = Dice(74457);
        for id in 0..5 {
            w.group((0..4).map(|l| palm(id, l)).collect(), 15., 482., 1);
        }
        for (i, (name, rad, dist)) in [
            ("boulder_01", 1.6, 176.),
            ("fern_02", 0.72, 54.),
            ("periwinkle_plant", 0.46, 32.),
            ("lambis_shell", 0.12, 16.),
            ("rock_07", 1.2, 97.),
        ]
        .iter()
        .enumerate()
        {
            w.group(
                (0..2)
                    .map(|l| Mesh::import(name, 6 + i as i32, l))
                    .collect(),
                *rad,
                *dist,
                2 + i as i32,
            );
        }
        for i in 0..2 {
            w.group(
                (0..2).map(|l| grass(i, l)).collect(),
                1.,
                if i == 0 { 39. } else { 71. },
                7,
            );
        }
        let mut tree = |w: &mut Self, p: Vec3, s: f32, a: f32| {
            let p = level(p);
            w.add(
                (r.unit() * 5.) as usize,
                Ins::new(
                    p,
                    a,
                    Vec3::splat(s),
                    vec3(r.r(0.76, 1.1), r.r(0.85, 1.04), r.r(0.71, 1.12)),
                ),
            );
        };
        for (x, z, s, a) in [
            (-10., 4., 1.16, 0.64),
            (-9., -6.8, 1.17, 0.96),
            (-6.2, -10., 0.92, -0.51),
            (-12., -17., 1.24, 1.3),
            (-5., -19., 1.04, 0.17),
            (-8., -19.6, 0.8, 1.6),
            (-6., -26., 1.23, 0.46),
            (-5., -36., 0.92, 0.27),
            (-8., 9., 1.3, 1.75),
            (-9., -2., 0.48, 2.),
        ] {
            tree(&mut w, vec3(x, 0., z), s, a)
        }
        let mut r = Dice(726);
        for _ in 0..5500 {
            let p = level(vec3(r.r(-325., 39.), 0., r.r(-238., 238.)));
            if p.y > 1.12
                && p.y < 32.
                && ((p.x + 4.).abs() > 8. || p.z.abs() > 38.)
                && noise(p.x * 0.039, p.z * 0.039) > -0.43
            {
                let s = r.r(0.46, 1.56);
                tree(&mut w, p, s, r.r(-PI, PI))
            }
        }
        for _ in 0..1200 {
            let p = level(vec3(r.r(-410., 345.), 0., r.r(-408., 300.)));
            if p.y > 0.95 && p.y < 15. && p.x.abs() + p.z.abs() > 235. {
                tree(&mut w, p, r.r(0.65, 1.48), r.r(-PI, PI))
            }
        }
        // Keep the original reef and harbor layout independent of distant tree counts.
        let mut r = Dice(2_627_435_542);
        for _ in 0..22000 {
            let p = level(vec3(r.r(-320., 20.), 0., r.r(-226., 226.)));
            if p.y > 1.49 + noise(p.x * 0.29, p.z * 0.29) * 0.66 && p.y < 31. {
                let id = if r.unit() < 0.68 { 6 } else { 11 };
                let s = r.r(0.75, 2.26);
                w.add(
                    id,
                    Ins::new(
                        p - Vec3::Y * 0.064,
                        r.unit() * TAU,
                        Vec3::splat(s),
                        Vec3::splat(r.r(0.55, 1.06)),
                    ),
                );
                if r.unit() < 0.54 {
                    for _ in 0..4 {
                        let o = level(p + r.dir() * r.r(0.18, 2.));
                        let id = if r.unit() < 0.23 { 7 } else { 10 };
                        w.add(
                            id,
                            Ins::new(
                                o,
                                r.unit() * TAU,
                                Vec3::splat(r.r(0.58, 1.56)),
                                Vec3::splat(r.r(0.64, 1.14)),
                            ),
                        );
                    }
                }
            }
        }
        for _ in 0..880 {
            let p = level(vec3(r.r(-23., 1.), 0., r.r(-53., 32.)));
            if p.y > 0.65
                && noise(p.x * 0.38, p.z * 0.38) > 0.2
                && p.distance(vec3(-4., 0., 0.)) > 3.8
            {
                let id = [6, 7, 10, 11][(r.unit() * 4.) as usize];
                w.add(
                    id,
                    Ins::new(
                        p,
                        r.unit() * TAU,
                        Vec3::splat(r.r(0.48, 1.52)),
                        Vec3::splat(r.r(0.73, 1.22)),
                    ),
                );
            }
        }
        for j in 0..990 {
            let p = if j == 0 {
                vec3(1.4, 0., -22.)
            } else if j == 1 {
                vec3(-8.1, 0., -23.2)
            } else if j == 2 {
                vec3(-1., 0., 6.)
            } else {
                vec3(r.r(-335., 85.), 0., r.r(-245., 245.))
            };
            let p = level(p);
            if p.y < -17. || (j > 2 && p.x.abs() < 19. && p.z.abs() < 22.) {
                continue;
            }
            let radius = if j < 3 {
                1.47
            } else {
                r.r(0.41, if p.y > 4. { 9. } else { 3.8 })
            };
            for i in 0..11 {
                let s = radius * r.r(0.17, 1.32);
                let o = level(p + r.dir() * radius * r.r(0.08, 2.41));
                let id = if i % 3 == 0 { 9 } else { 5 };
                let col = vec3(0.66, 0.75, 0.85) * r.r(0.52, 1.12);
                let h = r.r(0.52, 1.51);
                let base = o - Vec3::Y * 0.26 * s;
                w.add(
                    id,
                    Ins::new(
                        base,
                        r.unit() * TAU,
                        vec3(s, s * h, s * r.r(0.62, 1.44)),
                        col,
                    ),
                );
            }
        }
        for _ in 0..3750 {
            let p = level(vec3(r.r(-24., 8.), 0., r.r(-93., 93.)));
            if p.y > 1.72 || p.y < -0.55 {
                continue;
            }
            let shell = r.unit() < 0.22;
            let s = if shell {
                r.r(0.27, 1.24)
            } else {
                r.r(0.012, 0.092)
            };
            w.add(
                if shell { 8 } else { 9 },
                Ins::new(
                    p - Vec3::Y * (if shell { 0.002 } else { s * 0.22 }),
                    r.unit() * TAU,
                    vec3(s, s * 0.81, s),
                    Vec3::splat(r.r(0.88, 1.74)),
                ),
            );
        }
        // Rock shelters with a walkable opening
        for (x, z) in [(-19., -42.), (-24., 36.), (-92., 159.)] {
            let c = level(vec3(x, 0., z));
            for i in 0..12 {
                let a = 1.07 + 4.2 * i as f32 / 11.;
                let o = c + vec3(a.cos() * 4., -1.35, a.sin() * 4.);
                w.add(5, Ins::new(o, a, vec3(3., 5.5, 2.9), Vec3::splat(0.68)));
            }
            w.add(
                5,
                Ins::new(
                    c + Vec3::Y * 2.91,
                    0.57,
                    vec3(7.46, 3.4, 6.8),
                    Vec3::splat(0.67),
                ),
            );
        }
        let mut log = Mesh::default();
        log.grid(15, 8, 2, |a, b| {
            let n = vec3(0., (a * TAU).cos(), (a * TAU).sin());
            (
                n * (0.23 - 0.1 * b) + vec3(b * 5., 0.12, 0.),
                n,
                vec3(0.46, 0.41, 0.37),
            )
        });
        for _ in 0..7 {
            log.twig(
                vec3(0.24, 0.12, 0.),
                vec3(-0.43, r.r(-0.23, 0.52), r.r(-0.6, 0.6)),
                0.086,
                0.012,
                vec3(0.25, 0.18, 0.11),
                12,
                7,
            )
        }
        let id = w.group(vec![log], 6., 90., 8);
        for _ in 0..320 {
            let p = level(vec3(r.r(-296., 6.), 0., r.r(-178., 178.)));
            if p.y > 0.43 && p.y < 3. {
                w.add(
                    id,
                    Ins::new(p, r.r(-3., 3.), Vec3::splat(r.r(0.57, 1.24)), Vec3::ONE),
                )
            }
        }
        for (x, z, a, s) in [
            (-3.8, 0.3, 1.31, 1.21),
            (-4.3, -5.3, 0.45, 1.27),
            (-5.9, 5.4, 0.59, 1.14),
            (-3.3, 9.3, 1.2, 1.25),
        ] {
            tree(&mut w, vec3(x, 0., z), s, a)
        }
        grove::populate(&mut w);
        village::populate(&mut w);
        reef::populate(&mut w);
        riviera::populate(&mut w);
        w.blocks = collision::Field::new(&w.groups);
        w
    }
}
