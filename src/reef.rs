use super::*;
fn coral(k: usize, l: usize) -> Mesh {
    let mut g = Mesh::default();
    let mut r = Dice(72103 + k as u32 * 33);
    if k == 2 {
        for j in 0..if l == 0 { 10 } else { 4 } {
            let o = r.dir() * r.r(0.03, 0.41) + Vec3::Y * (0.076 + j as f32 * 0.057);
            let rad = r.r(0.26, 0.57);
            g.grid(
                if l == 0 { 32 } else { 11 },
                if l == 0 { 7 } else { 2 },
                19,
                |a, t| {
                    let a = a * TAU;
                    let d = vec3(a.cos(), 0., a.sin());
                    let w = rad * (1. + 0.092 * (a * 7.).sin() + 0.061 * (a * 12.).sin());
                    let y = 0.13 * t + 0.065 * t.powi(4) + 0.036 * t * (a * 5.).sin();
                    (
                        o + d * t * w + Vec3::Y * y,
                        (Vec3::Y - d * 0.48).normalize(),
                        Vec3::splat(0.48 + 0.36 * t + 0.33 * t.powi(10)),
                    )
                },
            )
        }
    } else if k == 3 {
        for _ in 0..if l == 0 { 32 } else { 10 } {
            let d = r.dir();
            let p = d * r.r(0.01, 0.44);
            let h = r.r(0.26, 1.28);
            g.grid(1, if l == 0 { 8 } else { 3 }, 14, |u, t| {
                let width = 0.054 * (1. - t.powi(3));
                let x = d.cross(Vec3::Y) * (u - 0.5) * width;
                (
                    p + Vec3::Y * t * h + d * (0.17 * t + 0.12 * (t * 5. + p.x).sin()) + x,
                    d,
                    Vec3::splat(0.41 + t * 0.57),
                )
            })
        }
    } else {
        let count = if l == 0 { 22 } else { 10 };
        for _ in 0..count {
            let d = if k == 1 {
                vec3(r.r(-1., 1.), 0., r.r(-0.11, 0.11))
            } else {
                r.dir()
            };
            let mut o = Vec3::ZERO;
            let v = (d * r.r(0.27, 0.93) + Vec3::Y * r.r(0.38, 1.)).normalize();
            for j in 0..4 {
                let p = o + v * r.r(0.109, 0.25) + r.dir() * 0.04;
                let w = (4 - j) as f32 * 0.0083;
                g.twig(
                    o,
                    p,
                    w,
                    w * 0.81,
                    Vec3::splat(0.45 + 0.146 * j as f32),
                    19,
                    if l == 0 { 6 } else { 4 },
                );
                if j > 0 {
                    for _ in 0..if l == 0 { 4 } else { 1 } {
                        let v = (r.dir() + Vec3::Y * r.r(0.33, 2.)).normalize();
                        let v = if k == 1 { v * vec3(1., 1., 0.17) } else { v };
                        let b = p + v * r.r(0.05, 0.174);
                        g.twig(
                            p,
                            b,
                            w * 0.77,
                            0.011,
                            Vec3::splat(0.82 + 0.13 * j as f32),
                            19,
                            5,
                        );
                        if l == 0 {
                            g.oval(b, Vec3::splat(0.013), Vec3::splat(1.35), 19, 6);
                            let c = b.lerp(p, 0.52) + v.cross(d) * 0.042;
                            g.twig(b.lerp(p, 0.76), c, 0.009, 0.005, Vec3::splat(1.27), 19, 4);
                        }
                    }
                }
                o = p;
            }
        }
    }
    g
}
fn crab() -> Mesh {
    let mut g = Mesh::default();
    let red = vec3(0.76, 0.236, 0.079);
    g.oval(Vec3::Y * 0.058, vec3(0.106, 0.052, 0.087), red, 19, 14);
    for x in [-1., 1.] {
        for j in 0..4 {
            let a = vec3(x * 0.065, 0.05, 0.032 * j as f32 - 0.04);
            let b = a + vec3(0.088 * x, 0.029, 0.026 * (j as f32 - 1.5));
            g.twig(a, b, 0.014, 0.011, red, 19, 7);
            g.twig(
                b,
                b + vec3(0.037 * x, -0.086, 0.02),
                0.011,
                0.003,
                red,
                19,
                6,
            )
        }
        let a = vec3(0.102 * x, 0.084, -0.106);
        g.twig(vec3(0.065 * x, 0.046, -0.047), a, 0.022, 0.017, red, 19, 7);
        g.oval(a, vec3(0.032, 0.037, 0.052), red, 19, 10);
        g.twig(
            a,
            a + vec3(0.03 * x, 0.034, -0.067),
            0.021,
            0.005,
            red,
            19,
            7,
        );
        g.oval(
            vec3(0.047 * x, 0.094, -0.053),
            Vec3::splat(0.012),
            Vec3::splat(0.04),
            15,
            9,
        );
    }
    g
}
fn star() -> Mesh {
    let mut g = Mesh::default();
    for i in 0..5 {
        let d = forward(i as f32 * TAU * 0.2);
        g.twig(
            Vec3::Y * 0.022,
            d * 0.22,
            0.052,
            0.008,
            vec3(0.93, 0.315, 0.094),
            19,
            10,
        );
        for j in 0..6 {
            g.oval(
                d * j as f32 * 0.032 + Vec3::Y * (0.07 - 0.009 * j as f32),
                Vec3::splat(0.006),
                vec3(0.99, 0.78, 0.56),
                19,
                6,
            )
        }
    }
    g
}
fn fish(kind: i32, lo: bool) -> Mesh {
    let mut g = Mesh::default();
    let col = [
        vec3(0.976, 0.775, 0.106),
        vec3(1., 0.324, 0.048),
        vec3(0.111, 0.608, 0.904),
        vec3(0.985, 0.907, 0.667),
    ][kind as usize - 20];
    let h = [0.119, 0.081, 0.098, 0.15][kind as usize - 20];
    let fin = if kind == 21 {
        vec3(1., 0.35, 0.03)
    } else {
        vec3(0.987, 0.722, 0.091)
    };
    g.grid(
        if lo { 9 } else { 24 },
        if lo { 10 } else { 23 },
        kind,
        |u, v| {
            let a = u * TAU;
            let z = (v - 0.5) * 0.477;
            let s = (v * PI).sin().max(0.).powf(0.63) * (1.35 - 0.83 * v) + v * 0.082;
            let n = vec3(a.cos(), a.sin(), (v - 0.46) * 1.83);
            (
                vec3(
                    0.052 * s * a.cos(),
                    h * s * a.sin() - 0.018 * (1. - v).powi(6),
                    z,
                ),
                n.normalize(),
                col * (1. - 0.174 * a.sin()),
            )
        },
    );
    for x in [-1., 1.] {
        g.surface(12, 9, 32, fin, |s, t| {
            vec3(
                0.003 * t,
                0.109 * t * x * s,
                0.197 + 0.15 * t - 0.085 * t * (1. - s * s),
            )
        });
        g.surface(15, 6, 32, if kind == 22 { col } else { fin }, |s, t| {
            vec3(
                0.0,
                x * h
                    * ((s * PI).sin().max(0.).powf(0.87) * (0.73 + t * 0.45)
                        + 0.065
                        + t * (0.055 + s * 0.27)),
                -0.165 + s * 0.321 + 0.045 * t,
            )
        });
        if !lo {
            let o = vec3(x * 0.044, 0.027, -0.137);
            if kind == 23 && x > 0. {
                g.surface(3, 14, 32, Vec3::splat(0.96), |s, t| {
                    vec3(
                        0.001,
                        0.134 + t * 0.238 - 0.137 * t * t,
                        -0.03 + t * t * 0.34 + s * 0.028 * (1. - t),
                    )
                });
            }
            for j in 0..9 {
                let point = |t: f32| {
                    vec3(
                        x * (0.052 - 0.009 * (t * PI).cos().powi(2)),
                        0.053 - 0.103 * t,
                        -0.09 + 0.014 * (t * PI).sin(),
                    )
                };
                let t = j as f32 / 9.;
                g.twig(
                    point(t),
                    point(t + 0.112),
                    0.0017,
                    0.0013,
                    col * 0.63,
                    32,
                    5,
                )
            }
            g.twig(
                vec3(0.001, -0.021, -0.239),
                vec3(x * 0.025, -0.019, -0.213),
                0.0021,
                0.0016,
                Vec3::splat(0.16),
                32,
                6,
            );
            g.oval(
                o + vec3(x * 0.018, 0.005, -0.004),
                Vec3::splat(0.0032),
                Vec3::ONE,
                30,
                8,
            );
            g.oval(o, Vec3::splat(0.016), vec3(0.691, 0.623, 0.38), 15, 18);
            g.oval(
                o + Vec3::X * (x * 0.008),
                Vec3::splat(0.011),
                Vec3::splat(0.029),
                15,
                10,
            );
            g.surface(11, 8, 32, fin, |s, t| {
                vec3(
                    x * (0.045 + 0.025 * t + 0.027 * t * (s * PI).sin()),
                    -0.013 - 0.053 * s * t,
                    -0.076 + t * (0.069 + 0.063 * (s * PI).sin()),
                )
            });
        }
    }
    g
}
fn animal(k: i32) -> Mesh {
    if k < 24 {
        return fish(k, false);
    }
    let mut g = Mesh::default();
    let navy = vec3(0.067, 0.117, 0.153);
    let blue = vec3(0.296, 0.442, 0.536);
    let tan = vec3(0.721, 0.617, 0.372);
    if k == 28 {
        // Young whale shark. Tail moves in the horizontal plane.
        let gray = vec3(0.216, 0.321, 0.404);
        g.grid(42, 56, 36, |a, t| {
            let a = a * TAU;
            let h =
                (1. - t).powf(0.69) * (0.125 + 0.586 * (t * PI).sin().max(0.).powf(0.41)) + 0.047;
            let w = h * (1. + 0.46 * (1. - t).powi(4));
            let n = vec3(a.cos(), a.sin(), t - 0.42).normalize();
            (
                vec3(w * a.cos(), h * 0.87 * a.sin(), t * 4.86 - 2.21),
                n,
                gray.lerp(Vec3::splat(0.85), smooth(-0.148, -0.86, a.sin())),
            )
        });
        g.oval(
            vec3(0., 0., -2.153),
            vec3(0.357, 0.178, 0.118),
            gray,
            36,
            24,
        );
        g.oval(
            vec3(0., -0.045, -2.24),
            vec3(0.301, 0.048, 0.054),
            navy,
            36,
            24,
        );
        for s in [-1., 1.] {
            g.oval(
                vec3(s * 0.482, 0.024, -1.88),
                Vec3::splat(0.044),
                navy,
                15,
                14,
            );
            g.surface(14, 12, 36, gray, |u, t| {
                vec3(
                    s * (0.434 + t * 1.01),
                    -0.127 - t * 0.316,
                    -1.076 + u * 0.691 * (1. - t) + t * 0.897,
                )
            });
            g.surface(16, 13, 36, gray, |u, t| {
                vec3(
                    0.001,
                    s * t * (0.979 + s * 0.136),
                    2.441 + u * 0.411 * (1. - t) + 0.447 * t * t,
                )
            })
        }
        g.surface(16, 14, 36, gray, |u, t| {
            vec3(
                0.001,
                0.397 + t * 0.583 - 0.151 * t * t,
                -0.548 + u * 0.76 * (1. - t) + 0.657 * t,
            )
        })
    } else if k == 24 {
        g.oval(
            Vec3::ZERO,
            vec3(0.46, 0.205, 0.603),
            vec3(0.447, 0.298, 0.146),
            29,
            42,
        );
        for j in 0..36 {
            let pt = |t: f32| vec3(t.cos() * 0.457, -0.044, t.sin() * 0.592);
            let a = j as f32 * TAU / 36.;
            g.twig(pt(a), pt(a + 0.176), 0.017, 0.013, tan, 24, 8)
        }
        g.oval(vec3(0., -0.083, 0.), vec3(0.45, 0.142, 0.59), tan, 24, 32);
        g.twig(
            vec3(0., 0., -0.46),
            vec3(0., 0.067, -0.739),
            0.128,
            0.101,
            tan,
            24,
            16,
        );
        g.oval(
            vec3(0., 0.073, -0.747),
            vec3(0.142, 0.134, 0.189),
            tan,
            24,
            23,
        );
        for s in [-1., 1.] {
            g.oval(
                vec3(0.114 * s, 0.126, -0.815),
                Vec3::splat(0.034),
                navy,
                15,
                11,
            );
            g.oval(
                vec3(s * 0.129, 0.139, -0.834),
                Vec3::splat(0.009),
                Vec3::splat(0.89),
                30,
                9,
            );
            g.twig(
                vec3(0., 0.035, -0.931),
                vec3(s * 0.108, 0.035, -0.845),
                0.009,
                0.005,
                navy,
                24,
                8,
            );
            for t in [-1., 1.] {
                let w = if t < 0. { 0.71 } else { 0.35 };
                g.grid(14, 17, 24, |u, v| {
                    let a = u * TAU;
                    let f = (v * PI).sin() * 0.83 + 0.087;
                    (
                        vec3(
                            s * (0.238 + v * w),
                            -0.081 + 0.047 * a.sin() * f - 0.157 * v * v,
                            t * 0.321 + v * v * 0.371 + a.cos() * f * 0.142,
                        ),
                        vec3(0., a.sin(), a.cos()),
                        tan * (0.7 + 0.2 * v),
                    )
                });
            }
        }
    } else if k == 25 {
        g.grid(32, 40, 25, |u, v| {
            let a = TAU * u;
            let h =
                0.274 * (0.059 + ((v * 0.94 + 0.04) * PI).sin().max(0.).powf(0.71)) * (1.47 - v);
            (
                vec3(
                    a.cos() * h,
                    (a.sin() * h * 1.13 + 0.107 * (v * PI).sin()) - 0.085,
                    v * 2.5 - 1.11,
                ),
                vec3(a.cos(), a.sin(), v - 0.51).normalize(),
                blue.lerp(Vec3::splat(0.88), smooth(-0.32, -0.84, a.sin())),
            )
        });
        g.oval(
            vec3(0., -0.048, -1.147),
            vec3(0.104, 0.073, 0.238),
            blue,
            25,
            21,
        );
        g.surface(11, 6, 25, blue, |s, t| {
            vec3(
                0.027 * (1. - t),
                0.241 + t * 0.349 * (1. - s * 0.74),
                -0.15 + s * 0.437 + 0.34 * t * t,
            )
        });
        for s in [-1., 1.] {
            g.oval(
                vec3(s * 0.198, 0.021, -0.877),
                Vec3::splat(0.036),
                navy,
                15,
                10,
            );
            for j in 0..2 {
                g.surface(8, 8, 25, blue, |u, t| {
                    if j == 0 {
                        vec3(
                            s * (0.18 + 0.496 * t),
                            -0.142 - 0.261 * t,
                            -0.55 + 0.346 * u * (1. - t) + 0.57 * t,
                        )
                    } else {
                        vec3(
                            s * 0.539 * t,
                            -0.096 + 0.069 * t,
                            1.238 + 0.328 * u * (1. - t) + 0.357 * t,
                        )
                    }
                })
            }
        }
    } else if k == 26 {
        g.grid(38, 25, 26, |u, v| {
            let x = (u * 2. - 1.) * 1.31;
            let m = (1. - (x.abs() * 0.761).powf(1.44)).max(0.001).powf(0.694);
            (
                vec3(
                    x,
                    m * 0.14 * (v * PI).sin(),
                    (v - 0.5) * 1.518 * m + 0.217 * x.abs(),
                ),
                Vec3::Y,
                blue,
            )
        });
        for k in [-1., 1.] {
            g.grid(14, 16, 26, |a, t| {
                let a = a * TAU;
                let d = vec3(a.cos(), a.sin(), 0.);
                (
                    vec3(
                        k * (0.14 + 0.194 * t),
                        0.023 - 0.109 * (t * PI).sin(),
                        -0.543 - 0.551 * t,
                    ) + d * 0.098 * (1. - 0.69 * t),
                    d,
                    blue,
                )
            });
        }
        g.oval(
            vec3(0., -0.041, -0.412),
            vec3(0.418, 0.123, 0.362),
            vec3(0.633, 0.729, 0.753),
            26,
            24,
        );
        g.twig(Vec3::Z * 0.47, Vec3::Z * 1.826, 0.065, 0.008, navy, 26, 10);
        for s in [-1., 1.] {
            g.oval(
                vec3(s * 0.196, 0.096, -0.402),
                Vec3::splat(0.045),
                navy,
                26,
                9,
            )
        }
    } else {
        g.grid(28, 12, 27, |u, v| {
            let a = u * TAU;
            let z = v * 1.85;
            let n = vec3(a.cos() * z.sin(), z.cos(), a.sin() * z.sin());
            (
                n * 0.202,
                n,
                vec3(0.859, 0.581, 0.775) * (0.87 + 0.132 * (a * 16.).sin()),
            )
        });
        for i in 0..14 {
            let a = forward(i as f32 * TAU / 14.) * 0.141;
            let pt = |t: f32| {
                a * (1. - 0.44 * t) + forward(11. * t + i as f32) * (0.065 * t)
                    - Vec3::Y * t * (0.421 + 0.128 * (i as f32).sin())
            };
            for j in 0..10 {
                let t = j as f32 * 0.1;
                let r = (1. - t) * 0.009 + 0.002;
                g.twig(
                    pt(t),
                    pt(t + 0.1),
                    r,
                    r * 0.92,
                    vec3(0.937, 0.713, 0.849),
                    27,
                    6,
                );
            }
        }
    }
    g
}
pub fn populate(w: &mut World) {
    let mut r = Dice(67788);
    let start = w.groups.len();
    for i in 0..4 {
        w.group(
            vec![coral(i, 0), coral(i, 1)],
            1.13,
            if i == 3 { 28. } else { 39. },
            9,
        );
    }
    let cr = w.group(vec![crab()], 0.29, 26., 10);
    let star = w.group(vec![star()], 0.31, 24., 11);
    let colors = [
        vec3(0.91, 0.438, 0.196),
        vec3(0.94, 0.279, 0.327),
        vec3(0.637, 0.296, 0.758),
        vec3(0.937, 0.692, 0.351),
        vec3(0.304, 0.71, 0.59),
        vec3(0.842, 0.469, 0.657),
    ];
    for j in 0..5800 {
        let p = if j < 740 {
            vec3(r.r(14., 58.), 0., r.r(-51., 26.))
        } else {
            let f = r.dir();
            vec3(-148. + f.x * r.r(149., 197.), 0., f.z * r.r(193., 251.))
        };
        let p = level(p);
        if p.y > -1.46 || p.y < -12. {
            continue;
        }
        let id = (r.unit() * 4.) as usize;
        let c = if id == 3 {
            vec3(0.152, 0.476, 0.274)
        } else {
            colors[(r.unit() * 6.) as usize]
        };
        for _ in 0..3 {
            let o = level(p + r.dir() * r.r(0.014, 1.56));
            let s = r.r(0.29, 1.43);
            w.add(
                start + id,
                Ins::new(
                    o - Vec3::Y * 0.065,
                    r.unit() * TAU,
                    Vec3::splat(s),
                    c * r.r(0.71, 1.15),
                ),
            );
        }
        if j % 6 == 0 {
            w.add(
                star,
                Ins::new(
                    p + Vec3::Y * 0.032,
                    r.unit() * TAU,
                    Vec3::splat(r.r(0.53, 1.13)),
                    Vec3::ONE,
                ),
            )
        }
    }
    for _ in 0..59 {
        let p = level(vec3(r.r(-8., 2.), 0., r.r(-70., 65.)));
        if p.y > 0.26 && p.y < 1.15 {
            w.add(
                cr,
                Ins::new(p, r.unit() * TAU, Vec3::splat(0.81), Vec3::ONE),
            )
        }
    }
    let mut r2 = Dice(7331);
    for (x, z, rad, _) in grove::ISLES {
        for _ in 0..470 {
            let p = level(vec3(x, 0., z) + r2.dir() * rad * r2.r(0.83, 1.38));
            if p.y > -1.9 || p.y < -12. {
                continue;
            }
            for _ in 0..3 {
                let q = level(p + r2.dir() * r2.r(0.1, 2.));
                w.add(
                    start + (r2.unit() * 3.) as usize,
                    Ins::new(
                        q,
                        r2.r(-PI, PI),
                        Vec3::splat(r2.r(0.43, 1.24)),
                        colors[(r2.unit() * 6.) as usize],
                    ),
                )
            }
        }
    }
    let mut brain = Mesh::default();
    brain.grid(54, 23, 37, |u, t| {
        let a = TAU * u;
        let d = vec3(a.cos(), 0., a.sin());
        let b = (t - 0.13) * 1.8;
        let n = d * b.cos() + Vec3::Y * b.sin();
        (
            n * vec3(0.547, 0.499, 0.547)
                * (1. + 0.049 * (a * 9. + 3. * b).sin() + 0.032 * (a * 11. - 13. * b).sin()),
            n,
            vec3(0.875, 0.572, 0.279) * (0.53 + 0.46 * t),
        )
    });
    let id = w.group(vec![brain], 0.83, 24., 9);
    for _ in 0..173 {
        let q = level(vec3(r2.r(18., 53.), 0., r2.r(-35., 11.)));
        if q.y < -1.42 {
            w.add(
                id,
                Ins::new(q, r2.unit() * TAU, Vec3::splat(r2.r(0.52, 1.53)), Vec3::ONE),
            )
        }
    }
    for k in 20..=28 {
        let id = w.group(
            if k < 24 {
                vec![animal(k), fish(k, true)]
            } else {
                vec![animal(k)]
            },
            if k < 24 { 0.395 } else { 1.78 },
            if k < 24 { 32. } else { 64. },
            k,
        );
        if k == 28 {
            for p in [
                vec3(51., -3.26, -38.),
                vec3(71., -5., 30.),
                vec3(99., -6., 205.),
            ] {
                w.add(id, Ins::at(p))
            }
            continue;
        }
        if k == 24 {
            w.add(
                id,
                Ins::new(
                    vec3(29.84, -1.31, -20.24),
                    -0.37,
                    Vec3::splat(1.14),
                    Vec3::ONE,
                ),
            )
        }
        for (x, z, rad, _) in grove::ISLES {
            for _ in 0..if k < 24 { 17 } else { 4 } {
                let p = vec3(x, 0., z) + r2.dir() * rad * r2.r(1.01, 1.29);
                if ground(p) > -3.1 {
                    continue;
                }
                w.add(
                    id,
                    Ins::new(
                        p - Vec3::Y * r2.r(1.04, 2.91),
                        r2.r(-PI, PI),
                        Vec3::splat(r2.r(0.55, 0.98)),
                        Vec3::ONE,
                    ),
                )
            }
        }
        for i in 0..if k < 24 { 30 } else { 12 } {
            let center = if i < 4 {
                vec3(r.r(24., 42.), -r.r(1.07, 3.63), r.r(-29., -9.))
            } else {
                let d = r.dir();
                vec3(-148. + d.x * 183., -r.r(1., 5.), d.z * 228.)
            };
            for _ in 0..if k < 24 { 8 } else { 1 } {
                let p = center + vec3(r.r(-2.37, 2.37), r.r(-0.77, 0.77), r.r(-1.22, 1.22));
                let s = if k < 24 {
                    r.r(0.32, 0.957)
                } else {
                    r.r(0.61, 1.1)
                };
                w.add(id, Ins::new(p, i as f32 * 0.853, Vec3::splat(s), Vec3::ONE));
            }
        }
    }
}
pub fn animate(k: i32, ins: Ins, eye: Vec3, t: f32) -> Ins {
    let p = ins.pos();
    let a = ins.tr.x_axis.z.atan2(ins.tr.x_axis.x);
    let speed = match k {
        20..=23 => 0.304,
        24 => 0.148,
        25 => 0.38,
        28 => 0.163,
        26 => 0.176,
        10 => 0.8,
        _ => 0.092,
    };
    let r = match k {
        20..=23 => 2.73,
        25 => 6.11,
        28 => 10.,
        24 | 26 => 3.47,
        10 => 0.31,
        _ => 0.91,
    };
    let f = a + t * speed;
    let mut o = p + forward(f) * r;
    if k == 10 {
        o = level(o)
    } else {
        o.y += (f * 2.47 + p.z).sin() * 0.283;
        o.y =
            o.y.max(ground(o) + if k >= 24 { 1.08 } else { 0.57 })
                .min(-0.68);
        let avoid = o - eye;
        if avoid.length_squared() < 3.2 {
            o += avoid.normalize_or_zero() * (1.79 - avoid.length()) * 0.85;
        }
    }
    if k != 10 {
        let margin = match k {
            25 | 26 => 0.984,
            28 => 1.62,
            24 => 0.666,
            _ => 0.41,
        };
        let floor = ground(o) + margin;
        if floor > -margin {
            return Ins::at(Vec3::splat(9000.));
        }
        o.y = o.y.clamp(floor, -margin);
    }
    let mut m = Ins::new(
        o,
        -f - PI * 0.5,
        Vec3::splat(ins.tr.x_axis.length()),
        Vec3::ONE,
    );
    m.color.w = match k {
        20..=23 => 6.31,
        24 => 2.15,
        25 => 3.69,
        _ => 2.36,
    };
    m
}
