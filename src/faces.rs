// Head-local geometry. Every layer of the iris is embedded in the same convex lens.
// The lid animation acts on that entire group, including the eye highlights.
fn lens(g: &mut Mesh, p: Vec3, r: Vec3, col: Vec3) {
    let start = g.v.len();
    g.oval(
        p + Vec3::Z * 0.019,
        r * vec3(1.037, 1.033, 0.97),
        vec3(0.26, 0.152, 0.095),
        M,
        28,
    );
    g.oval(p, r, W, 40, 32);
    let disc = |g: &mut Mesh, from: f32, to: f32, col: Vec3, delta: f32| {
        g.grid(28, 4, 40, |u, t| {
            let rad = from + (to - from) * t;
            let a = u * TAU;
            let n = vec3(
                a.cos() * rad,
                a.sin() * rad * 0.927,
                -(1. - rad * rad * (1. - 0.14 * a.sin().powi(2))).sqrt(),
            );
            let tone = if from > 0.25 {
                0.84 + 0.15 * t - 0.13 * a.sin() + 0.082 * (a * 13.).sin()
            } else {
                1.
            };
            (
                p + n * r - Vec3::Z * delta,
                (n / r).normalize_or_zero(),
                col * tone,
            )
        })
    };
    let blue = col == BLUE;
    if blue {
        disc(g, 0.462, 0.542, vec3(0.026, 0.106, 0.176), 0.0018);
        disc(g, 0.295, 0.47, vec3(0.161, 0.681, 1.), 0.0026)
    }
    disc(g, 0., if blue { 0.327 } else { 0.417 }, INK, 0.0038);
    for (x, y, s) in [(0.115, 0.149, 0.112), (-0.133, -0.086, 0.046)] {
        g.oval(
            p + vec3(x * r.x, y * r.y, -r.z * 0.982 - 0.004),
            Vec3::splat(r.x * s),
            W,
            40,
            12,
        )
    }
    for v in &mut g.v[start..] {
        v[6] = p.y;
        v[7] = p.z;
        v[11] = 40.
    }
}
fn mouth(
    g: &mut Mesh,
    center: f32,
    width: f32,
    h: f32,
    lip: impl Fn(f32, f32) -> f32,
    teeth: bool,
) {
    let pos = |u: f32, t: f32| {
        let x = (u * 2. - 1.) * width;
        let y = center - (1. - (x / width).powi(2)) * h * (0.182 + 0.818 * t);
        vec3(x, y, lip(x, y) - 0.006)
    };
    g.grid(38, 15, M, |u, v| {
        let p = pos(u, v);
        let x = 2. * u - 1.;
        let dark = vec3(0.171, 0.022, 0.06).lerp(vec3(0.47, 0.091, 0.129), v);
        let tongue = smooth(0.577, 0.665, v - 0.98 * x * x);
        let ink = dark.lerp(vec3(0.996, 0.408, 0.426), tongue);
        (p, vec3(x * 0.4, -0.08, -1.).normalize(), ink)
    });
    for edge in [0., 1.] {
        curve(g, INK, if edge == 0. { 0.008 } else { 0.004 }, 25, |u| {
            pos(u, edge)
        });
    }
    for d in [-1., 1.] {
        let p = pos(if d < 0. { 0.0 } else { 1. }, 0.);
        oval(g, p, Vec3::splat(0.012), INK);
        if teeth {
            let ht = center - h * 0.334;
            let x = d * width * 0.19;
            g.pad(
                vec3(x, ht, lip(x, ht) - 0.016),
                vec3(width * 0.161, h * 0.169, 0.022),
                W,
                M,
            )
        }
    }
}
// C1 cubic radius profile through waist, neck and tip.
fn star(y: f32) -> (f32, f32) {
    let knots = [
        (0.29, 0.265, 0.66),
        (0.46, 0.451, 0.58),
        (0.68, 0.488, 0.165),
        (0.845, 0.494, -0.094),
        (1.084, 0.401, -0.583),
        (1.284, 0.292, -0.445),
        (1.52, 0.216, -0.305),
        (1.803, 0.116, -0.375),
        (1.9, 0.058, -1.1),
        (1.922, 0.001, -3.62),
    ];
    let y = y.clamp(0.29, 1.922);
    let j = knots
        .partition_point(|&(h, _, _)| h < y)
        .clamp(1, knots.len() - 1);
    let (l, a, da) = knots[j - 1];
    let (r, b, db) = knots[j];
    let t = (y - l) / (r - l);
    let w = a + (b - a) * t * t * (3. - 2. * t) + (r - l) * t * (1. - t) * ((1. - t) * da - t * db);
    (w, 0.072 * smooth(1.45, 1.93, y))
}
fn star_face(x: f32, y: f32) -> f32 {
    let (r, ox) = star(y);
    -0.82 * (r * r - (x - ox).powi(2)).max(0.0).sqrt()
}
fn star_body(g: &mut Mesh, c: Vec3) {
    let y = Vec3::Y;
    g.surface(56, 58, M, c, |u, v| {
        let h = 0.29 + 1.632 * (1. - (1. - v).powf(1.26));
        let (r, b) = star(h);
        vec3(r * (u * TAU).cos() + b, h, 0.82 * r * (u * TAU).sin())
    });
    let lime = vec3(0.737, 0.876, 0.27);
    let pants = |u: f32, t: f32| {
        let a = u * TAU;
        let rad = 0.509 - 0.204 * (1. - t).powi(4) - 0.025 * t;
        vec3(
            rad * a.cos(),
            0.299 + t * 0.367 - 0.01 * (a * 3.).sin(),
            rad * 0.844 * a.sin(),
        )
    };
    g.grid(46, 18, 43, |u, t| {
        let p = pants(u, t);
        let a = TAU * u;
        let col = lime * (0.856 + 0.149 * t);
        (
            p,
            vec3(a.cos(), -0.5 * (1. - t).powi(3), a.sin()).normalize(),
            col,
        )
    });
    oval(g, y * 0.329, vec3(0.402, 0.066, 0.316), lime);
    for (t, r, col) in [(1., 0.018, vec3(0.318, 0.419, 0.111)), (0.962, 0.013, lime)] {
        curve(g, col, r, 48, |u| pants(u, t))
    }
    for d in [-1., 1.] {
        let x = d * 0.11;
        let h = 1.46;
        lens(
            g,
            vec3(x, h, star_face(x, h) + 0.011),
            vec3(0.105, 0.137, 0.088),
            INK,
        );
        for k in 0..2 {
            curve(g, INK, 0.011, 7, |t| {
                let a = star(1.635).1 + d * (0.059 + 0.084 * t);
                let b = 1.645 - 0.044 * t + 0.009 * (t * PI).sin() + k as f32 * 0.013;
                vec3(a, b, star_face(a, b) - 0.004)
            })
        }
        for (x, h, r) in [
            (0.252, 1.195, 0.014),
            (0.301, 1.092, 0.009),
            (0.368, 0.972, 0.017),
            (0.332, 0.945, 0.009),
            (0.201, 1.331, 0.009),
            (0.06, 1.715, 0.007),
            (0.297, 0.846, 0.008),
        ] {
            let (radius, offset) = star(h);
            let x = offset + d * (x as f32).min(radius * 0.84);
            oval(
                g,
                vec3(x, h, star_face(x, h)),
                vec3(r, r * 1.26, 0.006),
                vec3(0.916, 0.319, 0.309),
            )
        }
        // Short trouser cuffs blend into the two separate, tapered feet.
        oval(
            g,
            vec3(d * 0.204, 0.333, 0.),
            vec3(0.179, 0.113, 0.231),
            lime,
        );
    }
    mouth(g, 1.281, 0.19, 0.195, star_face, false);
    curve(g, vec3(0.653, 0.249, 0.224), 0.006, 11, |u| {
        let x = 0.064 * (u - 0.5);
        let h = 0.803 + 0.012 * (TAU * u).cos();
        vec3(x, h, star_face(x, h) - 0.004)
    });
}
fn sponge_shell(g: &mut Mesh, c: Vec3) {
    // A continuous rounded box with wavy edges and recessed pores on all four sides.
    let size = vec3(0.515, 0.482, 0.282);
    let center = vec3(0., 1.317, 0.);
    let rounded = |p: Vec3| {
        let d = (p.abs() - (size - Vec3::splat(0.072))).max(Vec3::ZERO);
        (
            p - p.signum() * d + p.signum() * d.normalize_or_zero() * 0.072,
            d.normalize_or_zero() * p.signum(),
        )
    };
    for side in 0..6 {
        let axis = side / 2;
        let sign = if side % 2 == 0 { 1. } else { -1. };
        let j = (axis + 1) % 3;
        let k = (axis + 2) % 3;
        let tiles = if axis == 2 { 42 } else { 23 };
        g.grid(tiles, tiles, 42, |u, v| {
            let mut boxp = Vec3::ZERO;
            boxp[axis] = sign;
            boxp[j] = 2. * u - 1.;
            boxp[k] = 2. * v - 1.;
            let (mut p, mut n) = rounded(boxp * size);
            let w = smooth(0.24, 0.47, p.x.abs().max(p.y.abs()));
            let wiggle = vec3(
                (p.y * 34. + p.z * 4.).sin(),
                (p.x * 32. + p.z * 6.).cos(),
                (p.x * 13. + p.y * 15.).sin(),
            );
            p += wiggle * vec3(0.012, 0.012, 0.004) * w;
            let mut tone = 1.;
            if axis != 1 {
                let uv = if axis == 2 { p.xy() } else { p.zy() };
                let zone = if axis == 2 { 0.424 } else { 0.202 };
                for i in 0..21 {
                    let a = (i * 17 + side * 23) as f32;
                    let q = vec2((a * 5.6).sin() * zone, ((i * 13 % 21) as f32 - 10.) * 0.041);
                    if side == 4 && q.x.abs() < 0.362 && q.y.abs() < 0.363 {
                        continue;
                    }
                    let dist = (uv - q) * vec2(1., 0.886);
                    let r = 0.014 + 0.037 * (0.5 + 0.5 * a.sin());
                    let f = dist.length() / r;
                    if f < 1.25 {
                        let t = 1. - smooth(0.39, 1.25, f);
                        let grad = if axis == 2 {
                            vec3(dist.x, dist.y, 0.)
                        } else {
                            vec3(0., dist.y, dist.x)
                        };
                        tone *= 1. - 0.27 * t;
                        p -= n * 0.016 * t;
                        n = (n - grad.normalize_or_zero() * (0.69 * (PI * t).sin()))
                            .normalize_or_zero()
                    }
                }
            }
            (p + center, n, c * tone)
        })
    }
}
