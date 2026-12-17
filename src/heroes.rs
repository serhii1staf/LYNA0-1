//! Local-space rigs. Distances in metres, face points down -Z.
use super::*;
const INK: Vec3 = vec3(0.055, 0.038, 0.064);
const W: Vec3 = vec3(1., 0.997, 0.965);
const RED: Vec3 = vec3(0.97, 0.145, 0.092);
const GOLD: Vec3 = vec3(1., 0.858, 0.125);
const BLUE: Vec3 = vec3(0.12, 0.611, 0.97);
const TONGUE: Vec3 = vec3(1., 0.388, 0.45);
const M: i32 = 38;
fn oval(g: &mut Mesh, p: Vec3, r: Vec3, c: Vec3) {
    g.oval(p, r, c, M, if r.max_element() > 0.124 { 22 } else { 12 })
}
fn line(g: &mut Mesh, a: Vec3, b: Vec3, r: f32, e: f32, c: Vec3) {
    g.twig(a, b, r, e, c, M, 10)
}
fn curve(g: &mut Mesh, c: Vec3, r: f32, k: usize, f: impl Fn(f32) -> Vec3) {
    for i in 0..k {
        line(
            g,
            f((i as f32 - 0.085) / k as f32),
            f((i as f32 + 1.085) / k as f32),
            r,
            r,
            c,
        )
    }
}
include!("faces.rs");
fn eye(g: &mut Mesh, p: Vec3, r: f32, col: Vec3) {
    lens(g, p, vec3(r, r * 1.12, r * 0.55), col)
}
fn torso(g: &mut Mesh, id: usize, c: Vec3, t: f32) {
    let x = Vec3::X;
    let y = Vec3::Y;
    let z = Vec3::Z;
    let pair = [-1., 1.];
    match id {
        5 => {
            sponge_shell(g, c);
            let brown = vec3(0.577, 0.324, 0.155);
            g.pad(y * 0.613, vec3(0.482, 0.118, 0.255), brown, M);
            g.pad(y * 0.775, vec3(0.484, 0.08, 0.261), W, M);
            for i in -3..=3 {
                g.pad(
                    vec3(i as f32 * 0.126, 0.656, -0.257),
                    vec3(0.047, 0.018, 0.008),
                    INK,
                    M,
                )
            }
            line(
                g,
                vec3(0., 0.787, -0.276),
                vec3(0., 0.614, -0.28),
                0.029,
                0.06,
                RED,
            );
            line(
                g,
                vec3(0., 0.614, -0.28),
                vec3(0., 0.544, -0.28),
                0.06,
                0.002,
                RED,
            );
            oval(g, vec3(0., 0.802, -0.278), Vec3::splat(0.049), RED);
            for d in pair {
                // Shirt collar with a small shaded hem.
                let inner = vec3(0.009 * d, 0.819, -0.269);
                let outer = vec3(0.191 * d, 0.821, -0.268);
                let tip = vec3(0.12 * d, 0.733, -0.277);
                g.grid(2, 1, M, |u, v| (inner.lerp(outer, u).lerp(tip, v), -z, W));
                for e in [inner, outer] {
                    line(g, e, tip, 0.0038, 0.0038, vec3(0.54, 0.56, 0.595))
                }
                let p = vec3(0.161 * d, 1.446, -0.268);
                for i in -1..=1 {
                    let b = i as f32 * 0.62;
                    let a = vec3(b.sin(), b.cos(), 0.);
                    let tip = p + a * 0.263 - z * 0.018;
                    line(g, p + a * 0.161 - z * 0.018, tip, 0.012, 0.01, INK);
                    oval(g, tip, Vec3::splat(0.01), INK)
                }
                lens(g, p, vec3(0.161, 0.173, 0.102), BLUE);
                oval(
                    g,
                    vec3(0.306 * d, 1.249, -0.307),
                    vec3(0.106, 0.081, 0.037),
                    vec3(1., 0.701, 0.238),
                );
                for j in 0..3 {
                    oval(
                        g,
                        vec3(
                            d * (0.282 + j as f32 * 0.031),
                            1.26 + 0.023 * (j % 2) as f32,
                            -0.345,
                        ),
                        Vec3::splat(0.01),
                        RED,
                    )
                }
            }
            mouth(g, 1.209, 0.283, 0.256, |_, _| -0.287, true);
            curve(g, vec3(0.95, 0.435, 0.086), 0.007, 22, |u| {
                let x = (u - 0.5) * 0.314;
                vec3(x, 0.927 + 1.34 * x * x, -0.288)
            });
            line(
                g,
                vec3(0., 1.267, -0.317),
                vec3(0., 1.298, -0.517),
                0.051,
                0.057,
                c,
            );
            oval(g, vec3(0., 1.298, -0.517), Vec3::splat(0.058), c)
        }
        6 => star_body(g, c),
        7 => {
            oval(g, y * 1.61, vec3(0.429, 0.275, 0.295), c);
            oval(g, y * 1.305, vec3(0.228, 0.325, 0.212), c);
            oval(g, y * 1.174, vec3(0.346, 0.086, 0.238), c);
            line(g, y * 0.879, y * 1.24, 0.108, 0.094, c);
            oval(g, y * 0.566, vec3(0.264, 0.117, 0.165), c);
            oval(
                g,
                y * 0.818,
                vec3(0.239, 0.303, 0.182),
                vec3(0.685, 0.381, 0.142),
            );
            for d in pair {
                let p = vec3(0.102 * d, 1.429, -0.192);
                oval(g, p, vec3(0.108, 0.143, 0.095), vec3(0.997, 0.875, 0.618));
                g.pad(
                    p + vec3(-0.02 * d, -0.018, -0.092),
                    vec3(0.023, 0.043, 0.013),
                    vec3(0.431, 0.107, 0.066),
                    M,
                );
                oval(g, p + y * 0.072 - z * 0.008, vec3(0.116, 0.089, 0.104), c);
                line(
                    g,
                    p - x * 0.109 - z * 0.097 + y * 0.009,
                    p + x * 0.109 - z * 0.097 + y * 0.009,
                    0.009,
                    0.009,
                    vec3(0.106, 0.31, 0.308),
                );
            }
            for k in 0..3 {
                curve(g, vec3(0.22, 0.467, 0.438), 0.005, 14, |a| {
                    let q = a - 0.5;
                    let h = 0.075 + k as f32 * 0.043 - 0.104 * q * q;
                    vec3(
                        0.39 * q,
                        1.61 + h,
                        -0.297 * (1. - h * h / 0.0756 - q * q * 0.83).sqrt(),
                    )
                })
            }
            curve(g, INK, 0.008, 16, |a| {
                let q = a - 0.5;
                vec3(0.539 * q, 1.17 - 0.093 * q * q, -0.244 + 0.33 * q * q)
            });
            oval(g, vec3(0., 1.246, -0.319), vec3(0.099, 0.209, 0.101), c);
        }
        8 => {
            oval(
                g,
                y * 0.579,
                vec3(0.482, 0.295, 0.36),
                vec3(0.395, 0.427, 0.719),
            );
            oval(
                g,
                y * 0.882,
                vec3(0.472, 0.351, 0.332),
                vec3(0.456, 0.789, 1.),
            );
            oval(g, y * 0.724, vec3(0.488, 0.112, 0.36), INK);
            g.pad(vec3(0., 0.724, -0.364), vec3(0.097, 0.061, 0.025), GOLD, M);
            g.pad(vec3(0., 0.724, -0.383), vec3(0.072, 0.041, 0.019), INK, M);
            oval(g, y * 1.185, vec3(0.358, 0.273, 0.281), c);
            for d in pair {
                let p = vec3(0.139 * d, 1.627, -0.112);
                line(
                    g,
                    vec3(0.104 * d, 1.252, -0.139),
                    p,
                    0.032,
                    0.058,
                    vec3(0.929, 0.957, 0.598),
                );
                oval(g, p, vec3(0.084, 0.248, 0.078), vec3(0.937, 0.974, 0.693));
                oval(g, p - z * 0.078, vec3(0.031, 0.072, 0.02), INK);
                for i in -1..=1 {
                    line(
                        g,
                        p + y * 0.229,
                        p + y * 0.297 + x * (i as f32 * 0.048),
                        0.012,
                        0.01,
                        c,
                    )
                }
            }
            oval(g, vec3(0., 1.173, -0.261), vec3(0.245, 0.088, 0.052), INK);
            oval(g, vec3(0., 1.185, -0.27), vec3(0.229, 0.075, 0.052), W);
            curve(g, INK, 0.005, 14, |a| {
                vec3(
                    0.423 * (a - 0.5),
                    1.179 + 0.083 * (a - 0.5).powi(2),
                    -0.326 + 0.146 * (a - 0.5).powi(2),
                )
            });
            line(
                g,
                vec3(0., 1.267, -0.265),
                vec3(-0.173, 1.32, -0.437),
                0.04,
                0.012,
                c,
            );
        }
        9 => {
            oval(g, vec3(0.18, 0.836, 0.442), vec3(0.298, 0.503, 0.222), c);
            oval(g, vec3(0.343, 1.068, 0.432), vec3(0.236, 0.286, 0.187), c);
            oval(g, y * 0.779, vec3(0.36, 0.416, 0.284), W);
            g.ring(
                y * 1.09,
                x * 0.352,
                z * 0.338,
                0.045,
                vec3(0.428, 0.514, 0.59),
                M,
            );
            g.pad(vec3(0.14, 0.86, -0.257), vec3(0.071, 0.084, 0.026), GOLD, M);
            oval(g, y * 1.464, vec3(0.318, 0.312, 0.259), c);
            let cream = vec3(1., 0.877, 0.634);
            for d in pair {
                let p = vec3(0.221 * d, 1.704, 0.);
                oval(g, p, Vec3::splat(0.102), c);
                oval(g, p - z * 0.064, Vec3::splat(0.052), cream);
                eye(g, vec3(0.099 * d, 1.505, -0.22), 0.098, INK);
                oval(
                    g,
                    vec3(0.143 * d, 1.35, -0.203),
                    vec3(0.163, 0.119, 0.104),
                    cream,
                );
            }
            oval(g, vec3(0., 1.316, -0.194), vec3(0.21, 0.127, 0.119), cream);
            mouth(
                g,
                1.365,
                0.169,
                0.152,
                |x, y| -0.315 + 0.32 * x * x + 0.78 * (y - 1.34).powi(2),
                true,
            );
            curve(g, vec3(0.545, 0.575, 0.606), 0.005, 13, |t| {
                vec3(
                    0.,
                    0.584 + t * 0.493,
                    -0.289 + 0.84 * (0.584 + t * 0.493 - 0.779).powi(2),
                )
            });
            for d in pair {
                for k in -1..=1 {
                    let h = k as f32 * 0.46;
                    let start = vec3(
                        d * (0.099 + h.sin() * 0.087),
                        1.505 + 0.087 * h.cos(),
                        -0.245,
                    );
                    line(
                        g,
                        start,
                        start + vec3(d * 0.029 * h.sin(), 0.054 * h.cos(), 0.),
                        0.008,
                        0.006,
                        INK,
                    )
                }
            }
            oval(g, vec3(0., 1.399, -0.35), vec3(0.069, 0.039, 0.047), TONGUE);
            let p = vec3(0.337, 1.783, -0.174);
            for i in 0..6 {
                let a = TAU * i as f32 / 6.;
                oval(
                    g,
                    p + vec3(a.cos(), a.sin(), 0.) * 0.085,
                    Vec3::splat(0.061),
                    vec3(0.947, 0.237, 0.616),
                )
            }
            oval(g, p - z * 0.049, Vec3::splat(0.061), GOLD);
            g.ring(
                y * 1.459,
                x * 0.493,
                y * 0.493,
                0.012,
                vec3(0.64, 0.891, 0.955),
                M,
            );
            curve(g, W, 0.014, 12, |a| {
                let b = 1.716 + a * 0.527;
                vec3(0.442 * b.cos(), 1.459 + 0.442 * b.sin(), -0.221)
            });
        }
        10 => {
            let pink = vec3(1., 0.528, 0.539);
            oval(g, vec3(0., 0.152, 0.024), vec3(0.405, 0.124, 0.67), c);
            oval(g, vec3(0., 0.354, 0.076), vec3(0.416, 0.254, 0.696), c);
            oval(g, vec3(0., 0.909, 0.151), vec3(0.391, 0.643, 0.597), pink);
            for d in pair {
                for k in 0..6 {
                    let theta = 0.24 + k as f32 * 1.038;
                    let radius = if k % 2 == 0 { 0.087 } else { 0.063 };
                    g.grid(16, 3, M, |a, t| {
                        let u = theta.sin() * 0.858 + (a * TAU).cos() * t * radius;
                        let v = theta.cos() * 0.858 + (a * TAU).sin() * t * radius;
                        let n = vec3(d * (1. - u * u - v * v).sqrt(), u, v);
                        (
                            vec3(0., 0.909, 0.151) + vec3(0.395, 0.648, 0.602) * n,
                            (n / vec3(0.395, 0.648, 0.602)).normalize(),
                            vec3(0.601, 0.36, 0.776),
                        )
                    });
                }
                curve(g, vec3(0.717, 0.084, 0.202), 0.025, 53, |u| {
                    let a = u * TAU * 1.59;
                    vec3(
                        d * 0.395 * (1. - u * u * 0.776).sqrt(),
                        0.909 + u * 0.553 * a.sin(),
                        0.151 + u * 0.51 * a.cos(),
                    )
                });
                let p = vec3(d * 0.217, 1.383 + 0.039 * (t + d).sin(), -0.585);
                line(g, vec3(d * 0.136, 0.381, -0.403), p, 0.065, 0.031, c);
                oval(g, p, Vec3::splat(0.193), vec3(0.846, 0.96, 0.556));
                oval(g, p - z * 0.156, Vec3::splat(0.106), RED);
                oval(g, p - z * 0.224, Vec3::splat(0.059), INK);
                oval(g, p - z * 0.274 + y * 0.036, Vec3::splat(0.016), W);
            }
            g.surface(42, 5, M, vec3(0.643, 0.903, 0.384), |u, v| {
                let a = u * TAU;
                vec3(
                    a.cos() * (0.135 + 0.334 * v),
                    0.246 - 0.182 * v + 0.035 * (a * 9. + t * 7.).sin(),
                    a.sin() * (0.239 + 0.558 * v),
                )
            })
        }
        _ => {
            oval(g, y * 0.905, vec3(0.379, 0.639, 0.317), c);
            oval(
                g,
                vec3(0., 1.186, -0.261),
                vec3(0.212, 0.257, 0.103),
                vec3(0.991, 0.924, 0.692),
            );
            oval(g, vec3(0., 1.165, -0.35), vec3(0.095, 0.108, 0.03), RED);
            oval(g, vec3(0., 1.167, -0.377), vec3(0.04, 0.071, 0.01), INK);
            oval(g, vec3(0.024, 1.208, -0.384), Vec3::splat(0.023), W);
            oval(g, vec3(0., 1.426, -0.302), Vec3::splat(0.038), INK);
            for d in pair {
                line(
                    g,
                    vec3(0., 1.426, -0.302),
                    vec3(d * 0.215, 1.5, -0.22),
                    0.037,
                    0.023,
                    INK,
                );
                let f = |a: f32| {
                    vec3(
                        d * (0.093 + a * a * 0.253 + 0.035 * (t + a).cos()),
                        1.457 + 0.514 * a,
                        0.,
                    )
                };
                curve(g, INK, 0.015, 13, f);
                for i in 1..6 {
                    let p = f(i as f32 * 0.154);
                    line(g, p - x * 0.037, p + x * 0.037, 0.009, 0.008, INK)
                }
            }
            mouth(
                g,
                0.884,
                0.211,
                0.278,
                |x, y| {
                    -0.322
                        * (1. - (x / 0.379).powi(2) - ((y - 0.905) / 0.639).powi(2))
                            .max(0.12)
                            .sqrt()
                },
                true,
            )
        }
    }
}
pub fn model(s: &Game, head: bool) -> Mesh {
    let mut g = Mesh::default();
    let id = s.avatar;
    let i = (id - 5).min(6);
    let c = [
        GOLD,
        vec3(1., 0.49, 0.473),
        vec3(0.478, 0.764, 0.706),
        RED,
        vec3(0.672, 0.395, 0.212),
        vec3(0.42, 0.821, 0.929),
        vec3(0.198, 0.679, 0.523),
    ][i];
    let y = Vec3::Y;
    let z = Vec3::Z;
    let pace = s.step;
    let amp = if s.riding { 0. } else { s.stride };
    let (dance, tilt) = if head {
        play::beat(s)
    } else {
        (Vec3::ZERO, Quat::IDENTITY)
    };
    let bob = 0.006 * (s.time * 2.3).sin() + 0.024 * amp * (pace * 2.).sin();
    if head {
        if id <= 9 {
            // The rigid head and outfit are identical across clients. Only rig and limbs move.
            static SHAPES: [std::sync::OnceLock<Mesh>; 10] =
                [const { std::sync::OnceLock::new() }; 10];
            g = SHAPES[i + if mesh::reduced() { 5 } else { 0 }]
                .get_or_init(|| {
                    let mut base = Mesh::default();
                    torso(&mut base, id, c, 0.);
                    base
                })
                .clone();
            g.v.reserve(4800);
            g.i.reserve(21200)
        } else {
            torso(&mut g, id, c, s.time)
        }
    }
    let upper = g.v.len();
    if id == 10 && s.play.act > 0 {
        play::held(s, &mut g, vec3(0.291, 1.396, -0.714), -z)
    }
    if id != 10 {
        for d in [-1., 1.] {
            let sway = d * amp * (pace.sin() * 0.928 + (pace * 2.).sin() * 0.072);
            let x = Vec3::X * d;
            let mut p = x * [0.484, 0.339, 0.192, 0.371, 0.278, 0.16, 0.293][i]
                + y * [1.007, 1.061, 0.963, 0.941, 0.981, 0.63, 0.89][i];
            let mut q =
                p + x * (if id == 6 { 0.247 } else { 0.141 }) - y * 0.314 + z * sway * 0.194;
            let mut r = q + x * (0.038 + 0.018 * (s.time * 2.).sin()) - y * 0.233
                + z * (sway * 0.214 - 0.102);
            if s.swim {
                let a = pace + if d < 0. { PI } else { 0. };
                q = p + x * 0.324 + z * (0.31 * a.sin());
                r = q + x * 0.135 + z * (0.415 * a.sin()) + y * (0.22 * a.cos());
            }
            if s.riding {
                q = x * 0.427 + y * 0.895 - z * 0.208;
                r = x * 0.225 + y * 0.78 - z * 0.714;
                if s.net.seat > 0 {
                    r = x * 0.283 + y * 0.669 - z * 0.306
                }
            }
            if !head {
                p = vec3(0.398 * d, 1.144, 0.101);
                q = vec3(0.325 * d, 1.217, -0.226 + sway * 0.106);
                r = vec3(
                    d * (0.329 + 0.047 * sway),
                    1.241 + 0.128 * sway,
                    -0.574 - sway * 0.18,
                );
                if s.swim {
                    let a = pace + d * PI * 0.5;
                    r = vec3(
                        d * (0.376 + a.cos() * 0.222),
                        1.446 + 0.074 * a.cos(),
                        -0.733 - 0.281 * a.sin(),
                    )
                }
                if s.riding {
                    q = x * 0.42 + y * 0.953 - z * 0.312;
                    r = if s.net.seat > 0 {
                        x * 0.318 + y * 0.88 - z * 0.449
                    } else {
                        x * 0.213 + y * 1.082 - z * 0.717
                    }
                }
            }
            if s.riding && s.net.seat <= 0 {
                let grip = helm_grip(s.rudder, d) - net::seat_position(0);
                let center = if head { 1.382 } else { 1.685 };
                let grip = grip / vec3(0.693, 0.763, 0.76) + y * center;
                q += (grip - r) * 0.43;
                r = grip;
            }
            let (q, r) = play::arm(s, d, p, q, r, head);
            if d > 0. {
                play::held(s, &mut g, r, -z)
            }
            let hand = if id == 9 { W } else { c };
            let a = [0.036, 0.157, 0.057, 0.046, 0.098, 0.0, 0.039][i];
            if head && matches!(id, 5 | 7 | 8) {
                oval(
                    &mut g,
                    p,
                    vec3(0.108, 0.129, 0.109),
                    match id {
                        7 => vec3(0.685, 0.381, 0.142),
                        8 => vec3(0.456, 0.789, 1.),
                        _ => W,
                    },
                )
            }
            if id == 6 {
                oval(&mut g, p, Vec3::splat(a), c)
            }
            if id == 6 {
                // Sweep tapered skin around the elbow instead of attaching a ball at the wrist.
                let elbow = q * 1.47 - (p + r) * 0.235;
                let normal = (q - p).cross(r - q).try_normalize().unwrap_or(Vec3::Z);
                g.grid(16, 10, M, |u, t| {
                    let m = p.lerp(elbow, t);
                    let n = elbow.lerp(r, t);
                    let tangent = (n - m).normalize_or_zero();
                    let v = normal * (TAU * u).cos() + tangent.cross(normal) * (TAU * u).sin();
                    let rad = 0.049 + 0.108 * (1. - t * t);
                    (
                        m.lerp(n, t) + v * rad,
                        (v + tangent * (0.31 * t)).normalize_or_zero(),
                        hand,
                    )
                });
            } else {
                line(&mut g, p, q, a, a, hand);
                oval(&mut g, q, Vec3::splat(a), hand);
                line(&mut g, q, r, a, a * 0.86, hand);
            }
            oval(
                &mut g,
                r,
                Vec3::splat(if id == 6 {
                    0.049
                } else if id == 8 {
                    0.161
                } else {
                    a.max(0.058).min(0.099)
                }),
                hand,
            );
            if id == 8 {
                for l in [-1., 1.] {
                    let grip = 0.5 + 0.5 * (s.time * 2.3 + d * 0.4).sin();
                    let opening = if s.play.act > 0 {
                        0.23
                    } else {
                        0.072 + 0.065 * grip
                    };
                    g.grid(14, 10, M, |a, b| {
                        let angle = b * 1.21;
                        let axis = x * l * (angle.cos() * 0.51 - angle.sin() * 0.76)
                            + y * angle.cos()
                            - z * 0.263;
                        let side = axis.cross(z).normalize_or_zero();
                        let rim = z * (a * TAU).sin() + side * (a * TAU).cos();
                        let p = r
                            + x * l * (0.091 + 0.092 * (PI * b).sin() + opening * b - 0.116 * b)
                            + y * (0.055 + 0.201 * b)
                            - z * 0.064 * b;
                        (
                            p + rim * (0.105 - 0.098 * b * b),
                            rim,
                            c * (0.93 + 0.07 * b),
                        )
                    })
                }
            } else if id != 6 {
                let grip = d > 0. && s.play.act != 0 && (s.play.wind > 0. || s.play.wind < -0.762);
                let axis = (r - q).normalize_or_zero();
                let out = if grip { -z } else { axis };
                let across = (x - out * x.dot(out)).normalize_or_zero();
                let curl = if grip { y } else { -z * 0.24 };
                for j in -1..=1 {
                    let spread = across * j as f32;
                    let knuckle = r + out * 0.042 + spread * 0.031;
                    let tip = knuckle
                        + out * (if grip { 0.049 } else { 0.078 })
                        + spread * 0.018
                        + curl * 0.039;
                    line(&mut g, knuckle, tip, 0.023, 0.018, hand);
                    oval(&mut g, tip, Vec3::splat(0.019), hand)
                }
                let thumb = r - across * 0.078 + out * 0.028 + curl * 0.048;
                line(&mut g, r, thumb, 0.029, 0.023, hand);
                oval(&mut g, thumb, Vec3::splat(0.024), hand);
            }
            if id == 9 {
                for (u, col) in [(0.42, RED), (0.51, BLUE), (0.79, vec3(0.475, 0.536, 0.563))] {
                    line(
                        &mut g,
                        q.lerp(r, u),
                        q.lerp(r, u + 0.055),
                        0.099,
                        0.098,
                        col,
                    )
                }
            }
            if head {
                for k in 0..if id == 7 { 2 } else { 1 } {
                    let top =
                        x * (if id == 7 {
                            0.073 + k as f32 * 0.135
                        } else {
                            0.197
                        }) + y * (if id == 11 { 0.401 } else { 0.545 });
                    let phase = pace + if d < 0. { PI } else { 0. } + k as f32 * 0.61;
                    let drive = (phase.sin() * 0.933 - 0.067 * (3. * phase).sin()) * amp;
                    let lift = (phase.cos().max(0.)).powf(1.37) * amp;
                    let length = if id == 11 {
                        0.186
                    } else if id == 6 {
                        0.219
                    } else {
                        0.314
                    };
                    let mut end = vec3(
                        if id == 7 {
                            top.x + d * 0.039 * k as f32
                        } else {
                            top.x
                        },
                        0.091 + 0.131 * lift - bob + if id == 6 { -0.031 } else { 0. },
                        -drive * length,
                    );
                    if s.play.em > 0 {
                        let u = s.play.et * 6.48;
                        end.x += d * 0.042 * u.sin();
                        end.y += 0.089 * (u.sin() * d).max(0.)
                    }
                    if s.swim {
                        end.z = 0.132 * drive;
                        end.y = 0.079 + drive * 0.13
                    }
                    if s.duck > 0. {
                        end.z += 0.105 * s.duck;
                    }
                    let leg_delta = top - end;
                    let pole = vec3(0.045 * d, 0.012, -1.);
                    let axis = leg_delta.normalize_or_zero();
                    let bend = (pole - axis * pole.dot(axis)).normalize_or_zero();
                    let rest = (top.y - 0.085) * 0.528;
                    let mut mid = (top + end) * 0.5
                        + bend
                            * ((rest * rest - 0.25 * leg_delta.length_squared())
                                .max(0.0019)
                                .sqrt()
                                + 0.122 * s.duck);
                    if s.riding {
                        mid = top - z * 0.331;
                        end = mid - y * 0.309 - z * 0.05
                    }
                    if id == 6 && !s.riding {
                        let base = top - y * 0.184;
                        let axis = (end - base).normalize_or_zero();
                        let across = axis.cross(Vec3::Z).normalize_or_zero();
                        let side = across.cross(axis);
                        g.grid(21, 10, M, |a, t| {
                            let norm = across * (a * TAU).sin() + side * (a * TAU).cos();
                            let w = 0.131 * (1. - 0.69 * t.powf(1.61));
                            (
                                base.lerp(end, t) + norm * w,
                                (norm + axis * 0.26 * t).normalize_or_zero(),
                                c,
                            )
                        });
                        oval(&mut g, end, vec3(0.047, 0.049, 0.054), c);
                        continue;
                    }
                    let leg = if id == 9 { W } else { c };
                    let size = [0.036, 0.128, 0.052, 0.061, 0.131, 0.0, 0.063][i];
                    line(&mut g, top, mid, size, size, leg);
                    oval(&mut g, mid, Vec3::splat(size), leg);
                    line(
                        &mut g,
                        mid,
                        end,
                        size,
                        if id == 6 { 0.067 } else { size },
                        if id == 5 { W } else { leg },
                    );
                    if id == 5 {
                        oval(
                            &mut g,
                            end - z * 0.147,
                            vec3(0.098, 0.092, 0.112),
                            vec3(0.092, 0.078, 0.106),
                        );
                        oval(
                            &mut g,
                            end - z * 0.081 - y * 0.061,
                            vec3(0.102, 0.031, 0.189),
                            INK,
                        );
                        for (u, col) in [(0.24, RED), (0.35, BLUE)] {
                            line(
                                &mut g,
                                mid.lerp(end, u),
                                mid.lerp(end, u + 0.055),
                                size + 0.002,
                                size + 0.002,
                                col,
                            )
                        }
                    }
                    oval(
                        &mut g,
                        end - z * 0.065,
                        if id == 7 {
                            vec3(0.066, 0.077, 0.189)
                        } else {
                            vec3(size.max(0.092), 0.089, 0.176)
                        },
                        match id {
                            5 => INK,
                            9 => vec3(0.46, 0.495, 0.541),
                            _ => c,
                        },
                    )
                }
            }
        }
    }
    let anchor = if s.riding {
        vessel(s)
            .tr
            .transform_point3(net::seat_position(s.net.seat))
    } else if head && s.play.planted && !s.swim {
        s.feet + y * (1.685 - 0.55 * s.duck)
    } else {
        s.eye
    };
    let ori = if s.riding {
        vessel(s).tr.to_scale_rotation_translation().1
    } else {
        Quat::from_rotation_y(-if head { play::face(s) } else { s.yaw })
    };
    let rot = ori
        * Quat::from_rotation_x(if s.riding {
            0.
        } else if !head {
            s.pitch * 0.53
        } else if s.swim {
            -0.99
        } else {
            0.016 * s.duck
        });
    let scale = if s.riding {
        vec3(0.693, 0.763, 0.76)
    } else if head {
        vec3(1., 1. - s.duck * 0.301, 1.)
    } else {
        Vec3::ONE
    };
    let pivot = if head && !s.riding {
        y * 0.552
    } else {
        Vec3::ZERO
    };
    let breathe = (s.time * 2.52).sin() * 0.009;
    let body_rot = if head && !s.riding {
        tilt * Quat::from_rotation_z(0.029 * pace.sin() * amp)
            * Quat::from_rotation_y(0.086 * pace.sin() * amp)
    } else {
        Quat::IDENTITY
    };
    let blink = 1.
        - smooth(
            0.018,
            0.097,
            ((s.time + id as f32 * 0.631) % 3.91 - 1.827).abs(),
        );
    for (idx, v) in g.v.iter_mut().enumerate() {
        let mut local = Vec3::from_slice(&v[..3]);
        if head && !s.riding && s.play.em == 0 && local.y > 0.66 {
            let h = smooth(0.66, 1.43, local.y);
            let side = (s.time * 1.25).sin() * 0.018 * h;
            local.x += side + amp * 0.022 * (pace - 0.65).sin() * h;
            local.z -= (s.time * 2.29).cos() * 0.007 * h + amp * 0.056 * h;
        }
        if blink > 0. && v[11] == 40. {
            local.y += (v[6] - local.y) * blink * 0.944;
            local.z += (v[7] - local.z) * blink * 0.4;
        }
        if head && !s.riding && s.play.em == 0 && idx < upper {
            let breath = breathe;
            local.y += breath * (local.y - 0.65).max(0.)
        }
        local = body_rot * (local - pivot) + pivot + dance;
        let a = local
            - vec3(
                0.,
                if !head {
                    1.685
                } else if s.riding {
                    1.382
                } else {
                    1.685 - bob
                },
                if head && !s.riding { -0.153 } else { 0. },
            );
        let p = anchor + rot * (a * scale);
        let n = rot * body_rot * Vec3::from_slice(&v[3..6]);
        v[..3].copy_from_slice(&p.to_array());
        v[3..6].copy_from_slice(&n.to_array())
    }
    g
}
