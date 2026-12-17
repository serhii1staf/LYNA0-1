use super::*;
const IVORY: Vec3 = vec3(0.94, 0.88, 0.75);
const BLUE: Vec3 = vec3(0.048, 0.11, 0.148);
const CHROME: Vec3 = vec3(0.73, 0.78, 0.83);
const TEAK: Vec3 = vec3(0.53, 0.299, 0.159);
const LEATHER: Vec3 = vec3(0.7, 0.37, 0.18);
const RED: Vec3 = vec3(0.67, 0.067, 0.042);
impl Mesh {
    pub fn ring(&mut self, o: Vec3, a: Vec3, b: Vec3, r: f32, c: Vec3, m: i32) {
        for i in 0..36 {
            let f = |x: f32| o + a * (x * TAU / 36.).cos() + b * (x * TAU / 36.).sin();
            self.twig(
                f(i as f32 - 0.083),
                f((i + 1) as f32 + 0.083),
                r,
                r,
                c,
                m,
                10,
            )
        }
    }
    pub fn pad(&mut self, o: Vec3, s: Vec3, c: Vec3, m: i32) {
        let f = |a: f32| a.signum() * a.abs().powf(0.28);
        self.grid(32, 16, m, |u, t| {
            let a = TAU * u;
            let b = PI * (t - 0.5);
            let n = vec3(a.cos() * b.cos(), b.sin(), a.sin() * b.cos());
            let v = vec3(f(n.x), f(n.y), f(n.z));
            (o + v * s, (v.powf_abs(6.) / s).normalize_or_zero(), c)
        })
    }
}
trait Rounded {
    fn powf_abs(self, p: f32) -> Vec3;
}
impl Rounded for Vec3 {
    fn powf_abs(self, p: f32) -> Vec3 {
        self.signum() * self.abs().powf(p)
    }
}
fn windshield(side: f32, u: f32, v: f32) -> Vec3 {
    let u = 0.398 + 0.602 * u;
    vec3(
        side * u * (1.14 - v * 0.102),
        0.83 + v * 0.57,
        -1.04 + 0.24 * u * u + v * 0.33,
    )
}
pub fn glass() -> Mesh {
    let mut g = Mesh::default();
    for side in [-1., 1.] {
        let rail = |u, v| windshield(side, u, v);
        let tint = vec3(0.16, 0.411, 0.463);
        g.surface(24, 3, 28, tint, rail);
        g.surface(6, 2, 28, tint, |u, v| {
            rail(1., v).lerp(vec3(side * 1.237, 0.735, 0.66), u)
        });
    }
    g
}
pub fn beam(t: f32) -> f32 {
    (0.86 + 0.14 * (t * 3.7).sin()) * (1. - t.powf(4.23)).max(0.).powf(0.615) * 1.32 + 0.008
}
pub fn sheer(t: f32) -> f32 {
    0.708 + 0.325 * t.powi(4)
}
pub fn hull(large: bool) -> Mesh {
    let mut g = Mesh::default();
    let width = beam;
    let deck = sheer;
    let point =
        |t: f32, x: f32, y: f32| vec3(x * width(t), deck(t) + y, 3.4 - t * 7.24 - y * (0.44 * t));
    let layers = [
        (0., -1.31, BLUE),
        (0.66, -0.947, IVORY),
        (0.79, -0.838, BLUE),
        (0.81, -0.762, IVORY),
        (0.89, -0.65, if large { RED } else { BLUE }),
        (0.997, -0.149, CHROME),
        (1., -0.113, BLUE),
        (1., -0.067, CHROME),
        (0.97, -0.034, IVORY),
        (0.91, 0.017, if large { RED } else { TEAK }),
        (0.824, 0.012, IVORY),
        (0.777, -0.48, TEAK),
        (0., -0.48, TEAK),
    ];
    for side in [-1., 1.] {
        for k in 1..layers.len() {
            let (x0, y0, c) = layers[k - 1];
            let (x1, y1, _) = layers[k];
            g.surface(
                54,
                2,
                if c == CHROME {
                    16
                } else if c == TEAK {
                    17
                } else {
                    15
                },
                c,
                |t, b| point(t, side * (x0 + (x1 - x0) * b), y0 + (y1 - y0) * b),
            );
            // The terminal station is narrow but non-zero. Bridge both skins exactly,
            // using the same layer boundaries (including the chrome stripe) in both LODs.
            if side > 0. && k <= 10 {
                g.surface(2, 2, if c == CHROME { 16 } else { 15 }, c, |u, b| {
                    point(1., (2. * u - 1.) * (x0 + (x1 - x0) * b), y0 + (y1 - y0) * b)
                });
            }
            if k < 10 {
                g.surface(1, 1, 15, c, |t, b| {
                    point(0., t * side * (x0 + (x1 - x0) * b), y0 + (y1 - y0) * b)
                })
            }
        }
        for j in 0..28 {
            let t = j as f32 / 28.;
            g.twig(
                point(t, side * 0.972, -0.04),
                point(t + 0.03571, side * 0.972, -0.04),
                0.026,
                0.026,
                CHROME,
                16,
                8,
            )
        }
        for t in [0.114, 0.67, 0.909] {
            let p = point(t, 0.87 * side, 0.071);
            g.twig(
                p - Vec3::Z * 0.133,
                p + Vec3::Z * 0.133,
                0.022,
                0.022,
                CHROME,
                16,
                9,
            );
            g.twig(p, p - Vec3::Y * 0.082, 0.036, 0.036, CHROME, 16, 9)
        }
        if large {
            // Rubbing strakes, windscreen braces, aft step, running lamps and outboard fittings.
            for j in 0..52 {
                let t = j as f32 / 52.;
                for k in [-0.21, -0.244] {
                    let line = |a: f32| point(a, side * (0.998 + (k + 0.149) * 0.201), k);
                    g.twig(
                        line(t),
                        line(((j + 1) as f32) / 52.),
                        0.009,
                        0.009,
                        if k > -0.23 { IVORY } else { CHROME },
                        16,
                        7,
                    )
                }
            }
            if side > 0. {
                // Continue each stripe over the stem face, not just to each edge.
                for k in [-0.21, -0.244] {
                    let c = if k > -0.23 { IVORY } else { CHROME };
                    let tip = point(1., 0., k);
                    g.twig(
                        tip - Vec3::X * 0.008,
                        tip + Vec3::X * 0.008,
                        0.009,
                        0.009,
                        c,
                        16,
                        10,
                    );
                    for side in [-1., 1.] {
                        g.oval(tip + Vec3::X * 0.008 * side, Vec3::splat(0.009), c, 16, 10)
                    }
                }
            }
            let p = point(0.883, side * 0.941, 0.047);
            g.oval(p, vec3(0.057, 0.034, 0.128), CHROME, 16, 16);
            g.oval(
                p + Vec3::Y * 0.021,
                vec3(0.036, 0.029, 0.089),
                if side > 0. {
                    vec3(0.06, 0.652, 0.352)
                } else {
                    RED
                },
                30,
                16,
            );
            for j in 0..4 {
                let p = vec3(0.973 * side, 0.252, 3.449 + j as f32 * 0.113);
                g.pad(p, vec3(0.207, 0.023, 0.053), TEAK, 17);
            }
            let x = side * 0.59;
            g.pad(vec3(x, 0.135, 3.65), vec3(0.305, 0.601, 0.32), BLUE, 15);
            g.pad(
                vec3(x, 0.467, 3.71),
                vec3(0.323, 0.304, 0.386),
                vec3(0.094, 0.107, 0.133),
                15,
            );
            g.pad(vec3(x, 0.41, 3.72), vec3(0.33, 0.027, 0.389), RED, 15);
            for k in [-1., 1.] {
                let p = vec3(x + k * 0.192, 0.681, 3.991);
                g.twig(
                    p,
                    p + vec3(-k * 0.103, 0.047, 0.022),
                    0.016,
                    0.009,
                    CHROME,
                    16,
                    9,
                )
            }
            for j in 0..5 {
                g.twig(
                    vec3(x - 0.17, 0.48 + j as f32 * 0.029, 4.097),
                    vec3(x + 0.17, 0.48 + j as f32 * 0.029, 4.097),
                    0.009,
                    0.01,
                    CHROME,
                    16,
                    6,
                )
            }
            for i in 0..2 {
                let o = vec3(side * 0.73, 0.51, 0.383 + i as f32 * 1.37);
                g.pad(o, vec3(0.336, 0.141, 0.435), IVORY, 18);
                g.pad(o + Vec3::Y * 0.119, vec3(0.302, 0.037, 0.375), LEATHER, 18);
                g.pad(
                    o + vec3(0., 0.333, 0.405),
                    vec3(0.349, 0.426, 0.117),
                    IVORY,
                    18,
                );
                g.pad(
                    o + vec3(0., 0.38, 0.314),
                    vec3(0.305, 0.306, 0.044),
                    LEATHER,
                    18,
                );
                for k in [-1., 1.] {
                    let b = o + vec3(k * 0.274, 0.097, 0.525);
                    g.twig(b, b + Vec3::Y * 0.458, 0.012, 0.012, TEAK, 17, 7);
                    let a = b + Vec3::Y * 0.254;
                    g.oval(a, Vec3::splat(0.031), CHROME, 16, 8)
                }
                let b = o + vec3(0., 0.609, 0.405);
                g.pad(b, vec3(0.294, 0.146, 0.133), LEATHER, 18);
                g.pad(b, vec3(0.285, 0.012, 0.136), IVORY, 18);
                for k in -3..4 {
                    let a = o + vec3(k as f32 * 0.081, 0.148, 0.271);
                    g.twig(a, a + Vec3::Y * 0.451, 0.005, 0.005, IVORY, 18, 5)
                }
            }
            let x = side * 0.752;
            g.pad(vec3(x, 0.666, -0.697), vec3(0.38, 0.345, 0.334), IVORY, 15);
            g.pad(vec3(x, 0.858, -0.388), vec3(0.338, 0.175, 0.051), BLUE, 15);
            let rail = |u, v| windshield(side, u, v);
            for j in 0..14 {
                for h in [0., 1.] {
                    g.twig(
                        rail(j as f32 / 14., h),
                        rail((j + 1) as f32 / 14., h),
                        0.024,
                        0.024,
                        CHROME,
                        16,
                        9,
                    )
                }
            }
            for t in [0., 1.] {
                g.twig(rail(t, 0.), rail(t, 1.), 0.022, 0.022, CHROME, 16, 8)
            }
            g.twig(
                rail(1., 1.),
                point(0.378, 0.948 * side, 0.02),
                0.023,
                0.023,
                CHROME,
                16,
                9,
            );
        } else {
            for t in [0.24, 0.52, 0.76] {
                g.pad(
                    point(t, 0.4 * side, -0.11),
                    vec3(width(t) * 0.426, 0.05, 0.23),
                    TEAK,
                    17,
                )
            }
            g.twig(
                vec3(side * 0.96, 0.672, 2.6),
                vec3(side * 1.24, 0.91, -1.1),
                0.033,
                0.031,
                TEAK,
                17,
                8,
            );
        }
    }
    if large {
        // A single foredeck crosses the centerline. The matching strip below seals
        // the leading rim even at grazing angles from underwater.
        g.surface(36, 12, 15, IVORY, |u, v| {
            point(0.603 + u * 0.397, (2. * v - 1.) * 0.96, 0.012)
        });
        g.surface(30, 8, 17, TEAK, |u, v| {
            point(0.639 + u * 0.33, (2. * v - 1.) * 0.722, 0.023)
        });
        g.surface(4, 2, 15, IVORY, |u, v| {
            point(0.603, (2. * u - 1.) * 0.84, 0.012 - 0.492 * v)
        });
        g.surface(4, 2, 15, IVORY, |u, v| {
            point(1., (2. * u - 1.) * 0.96, 0.012 - 0.046 * v)
        });
        let nose = point(1., 0., 0.017);
        g.oval(nose, vec3(0.039, 0.031, 0.068), CHROME, 16, 12);
        // Walk-through windshield and uninterrupted companionway. Top faces
        // use the same station table as the foot collision.
        for &(start, end, height, width) in deck::PLANKS.iter() {
            let center = vec3(0., height - 0.062, (start + end) * 0.5);
            g.pad(
                center,
                vec3(width, 0.062, (end - start) * 0.5 + 0.014),
                TEAK,
                17,
            );
            if start != -0.34 {
                g.twig(
                    vec3(-width * 0.91, height - 0.007, end - 0.022),
                    vec3(width * 0.91, height - 0.007, end - 0.022),
                    0.011,
                    0.011,
                    IVORY,
                    18,
                    6,
                );
            }
        }
        for j in -3..=3 {
            let side = j as f32 * 0.147;
            for i in 0..12 {
                let line = |i: i32| point(0.641 + i as f32 * 0.0269, side, 0.024);
                g.twig(
                    line(i),
                    line(i + 1),
                    0.0036,
                    0.0036,
                    vec3(0.23, 0.127, 0.075),
                    17,
                    5,
                );
            }
        }
        g.twig(
            HELM_ORIGIN,
            vec3(-0.709, 0.821, -0.435),
            0.066,
            0.093,
            CHROME,
            16,
            12,
        );
        for i in 0..4 {
            let p = vec3(-0.984 + i as f32 * 0.154, 0.893, -0.321);
            g.oval(p, vec3(0.072, 0.072, 0.021), CHROME, 16, 18);
            g.oval(p + Vec3::Z * 0.009, vec3(0.061, 0.061, 0.019), BLUE, 15, 18);
            for tick in 0..31 {
                let a = tick as f32 * 0.161 - 0.84;
                let v = vec3(a.cos(), a.sin(), 0.);
                let o = p + Vec3::Z * 0.029;
                g.twig(
                    o + v * 0.058,
                    o + v * if tick % 5 == 0 { 0.046 } else { 0.052 },
                    0.0013,
                    0.0011,
                    if tick < 5 { RED } else { IVORY },
                    12,
                    5,
                );
            }
            g.oval(p + Vec3::Z * 0.031, Vec3::splat(0.006), CHROME, 16, 8);
            g.ring(
                p + Vec3::Z * 0.022,
                Vec3::X * 0.061,
                Vec3::Y * 0.061,
                0.003,
                CHROME,
                16,
            );
        }
        g.pad(
            vec3(0.733, 0.87, -0.32),
            vec3(0.255, 0.103, 0.025),
            BLUE,
            15,
        );
        g.grid(1, 1, 31, |u, v| {
            (
                vec3(0.733 + (u - 0.5) * 0.472, 0.87 + (v - 0.5) * 0.175, -0.292),
                Vec3::Z,
                Vec3::ONE,
            )
        });
        for i in 0..5 {
            let p = vec3(-0.851 + i as f32 * 0.089, 0.732, -0.331);
            g.oval(p, vec3(0.026, 0.026, 0.014), CHROME, 16, 16);
            g.oval(
                p + Vec3::Z * 0.011,
                vec3(0.019, 0.019, 0.014),
                if i == 0 { RED } else { BLUE },
                15,
                12,
            );
        }
        for side in [-1., 1.] {
            for k in 0..9 {
                let t = 0.61 + k as f32 * 0.036;
                g.twig(
                    point(t, side * 0.854, 0.086),
                    point(t + 0.036, side * 0.854, 0.086),
                    0.013,
                    0.013,
                    CHROME,
                    16,
                    8,
                );
                if k % 3 == 0 {
                    g.twig(
                        point(t, side * 0.854, 0.),
                        point(t, side * 0.854, 0.086),
                        0.014,
                        0.014,
                        CHROME,
                        16,
                        8,
                    )
                }
            }
        }
    }
    g
}
const HELM_ORIGIN: Vec3 = vec3(-0.709, 0.944, -0.057);
const RADIUS: f32 = 0.195;
// Both hands and the instance use the same tilted wheel plane, in hull coordinates.
pub fn helm_frame(rudder: f32) -> Mat4 {
    Mat4::from_translation(HELM_ORIGIN)
        * Mat4::from_rotation_x(-0.076_f32.atan2(0.18))
        * Mat4::from_rotation_z(-rudder.clamp(-1., 1.) * 0.88)
}
pub fn helm_grip(rudder: f32, side: f32) -> Vec3 {
    helm_frame(rudder).transform_point3(vec3(side * 0.19, 0.044, 0.012))
}
pub fn steering_wheel() -> Mesh {
    let mut g = Mesh::default();
    let up = Vec3::Y * RADIUS;
    g.ring(Vec3::ZERO, Vec3::X * RADIUS, up, 0.024, BLUE, 18);
    for a in [0., PI, PI * 1.5] {
        let end = vec3(a.cos(), a.sin(), 0.) * 0.187;
        g.twig(Vec3::ZERO, end, 0.027, 0.018, CHROME, 16, 10);
        g.twig(
            end * 0.28 + Vec3::Z * 0.024,
            end * 0.82 + Vec3::Z * 0.019,
            0.006,
            0.004,
            BLUE,
            18,
            7,
        );
    }
    g.oval(Vec3::ZERO, vec3(0.056, 0.056, 0.046), CHROME, 16, 16);
    g.oval(Vec3::Z * 0.034, vec3(0.042, 0.042, 0.016), BLUE, 18, 14);
    // Amber alignment mark at twelve o'clock.
    for i in -2..2 {
        let edge = |j: i32| vec3((j as f32 * 0.068).sin(), (j as f32 * 0.068).cos(), 0.) * RADIUS;
        g.twig(
            edge(i),
            edge(i + 1),
            0.026,
            0.026,
            vec3(1., 0.56, 0.077),
            18,
            12,
        );
    }
    g
}
pub fn boat_pose(ship: Vec4, t: f32) -> (Vec3, Quat) {
    let p = vec3(ship.x, 0., ship.y);
    let f = forward(ship.z);
    let right = f.cross(Vec3::Y);
    let bow = wave(p + f * 2.25, t);
    let stern = wave(p - f * 2.25, t);
    let pitch = (bow - stern) * 0.204
        + 0.0051 * ship.w
        + 0.033 * smooth(1., 7., ship.w) * (1. - smooth(7., 15., ship.w));
    let roll = (wave(p + right, t) - wave(p - right, t)) * 0.35;
    (
        p + Vec3::Y * (wave(p, t) * 0.47 + 0.173 * (bow + stern) + 0.0074 * ship.w.abs()),
        Quat::from_euler(EulerRot::YXZ, -ship.z, pitch, roll),
    )
}
pub fn vessel(s: &Game) -> Ins {
    let (p, q) = boat_pose(s.ship, s.time);
    Ins::rot(
        p,
        q * Quat::from_rotation_z(-0.115 * s.rudder * s.ship.w / 15.),
        Vec3::ONE,
        Vec3::ONE,
    )
}
pub fn skiff(s: &Game) -> Ins {
    let (p, q) = boat_pose(vec4(3.7, 8., -1.26, 0.), s.time);
    Ins::rot(p, q, Vec3::splat(0.64), Vec3::ONE)
}
pub fn body(s: &Game, head: bool) -> Mesh {
    if s.avatar >= 5 {
        heroes::model(s, head)
    } else {
        diver(s, head)
    }
}
pub fn diver(s: &Game, head: bool) -> Mesh {
    let mut g = Mesh::default();
    let id = s.avatar;
    let cloth = [
        vec3(0.074, 0.165, 0.206),
        vec3(0.02, 0.335, 0.382),
        vec3(0.323, 0.192, 0.56),
        vec3(0.294, 0.176, 0.084),
        vec3(0.056, 0.145, 0.249),
        vec3(0.057, 0.461, 0.44),
        vec3(0.711, 0.259, 0.102),
        vec3(0.357, 0.267, 0.673),
    ][id];
    let gold = vec3(0.952, 0.665, 0.256);
    let face = [
        vec3(0.704, 0.463, 0.325),
        vec3(0.677, 0.421, 0.286),
        vec3(0.45, 0.248, 0.146),
        vec3(0.745, 0.485, 0.326),
    ][id.saturating_sub(4)];
    let skin = if (1..=4).contains(&id) {
        cloth * 0.69
    } else {
        face
    };
    let shorts = if id == 0 {
        vec3(0.659, 0.277, 0.108)
    } else if id >= 5 {
        vec3(0.17, 0.196, 0.227)
    } else {
        cloth * 0.81
    };
    let ride = s.riding;
    let swim = s.swim && !ride;
    let y = if ride {
        s.ship.z
    } else if head {
        play::face(s)
    } else {
        s.yaw
    };
    let f = forward(y);
    let right = f.cross(Vec3::Y);
    let up = Vec3::Y;
    let eye = s.eye;
    let anchor = if ride {
        vessel(s)
            .tr
            .transform_point3(net::seat_position(s.net.seat))
    } else {
        eye
    };
    let torso = anchor - up * 0.39 - f * if swim { 0.24 } else { 0.184 };
    let hip = torso
        - up * if swim { 0.14 } else { 0.38 }
        - f * if swim {
            0.48
        } else if ride {
            -0.04
        } else {
            0.02
        };
    let skinseg = |g: &mut Mesh, a: Vec3, b: Vec3, r: f32, k: f32, c: Vec3| {
        g.twig(a, b, r, k, c, 18, 16);
        g.oval(a, Vec3::splat(r), c, 18, 14);
        g.oval(b, Vec3::splat(k), c, 18, 14);
    };
    if head {
        let o = anchor - f * 0.115 - up * 0.023;
        skinseg(&mut g, o - up * 0.249, o - up * 0.093, 0.084, 0.078, skin);
        if id == 0 || id >= 5 {
            let hair = vec3(0.162, 0.095, 0.058);
            g.oval(o, vec3(0.104, 0.15, 0.104), face, 18, 26);
            g.oval(
                o - f * 0.019 + up * 0.065,
                vec3(0.113, 0.102, 0.113),
                hair,
                18,
                24,
            );
            g.oval(
                o + f * 0.102 - up * 0.021,
                vec3(0.017, 0.031, 0.017),
                face,
                18,
                12,
            );
            for k in [-1., 1.] {
                let e = o + right * (k * 0.04) + f * 0.094;
                g.oval(e, vec3(0.014, 0.009, 0.014), IVORY * 0.88, 18, 12);
                g.oval(e + f * 0.009, Vec3::splat(0.0084), BLUE, 15, 10);
                g.twig(
                    e + up * 0.017 - right * 0.019,
                    e + up * 0.019 + right * 0.02,
                    0.004,
                    0.004,
                    hair,
                    18,
                    8,
                );
                g.oval(
                    o + right * (k * 0.103) - up * 0.016,
                    vec3(0.019, 0.032, 0.019),
                    face,
                    18,
                    14,
                );
                if id == 5 || id == 7 {
                    g.oval(
                        o + right * (k * 0.105) - up * 0.052,
                        Vec3::splat(0.012),
                        gold,
                        16,
                        10,
                    );
                    g.oval(
                        o - f * 0.053 + right * (k * 0.086),
                        vec3(0.044, 0.146, 0.048),
                        hair,
                        18,
                        14,
                    )
                }
                let lip = o + f * 0.097 - up * 0.059;
                g.twig(
                    lip,
                    lip + right * (k * 0.026) + up * 0.006 - f * 0.003,
                    0.004,
                    0.003,
                    vec3(0.333, 0.108, 0.085),
                    18,
                    8,
                );
            }
            if id == 5 || id == 6 {
                let hat = if id == 5 {
                    vec3(0.8, 0.568, 0.305)
                } else {
                    BLUE
                };
                g.oval(o + up * 0.111, vec3(0.129, 0.089, 0.129), hat, 17, 24);
                g.oval(
                    o + up * 0.09 + f * 0.018,
                    vec3(0.204, 0.013, 0.204),
                    hat,
                    17,
                    32,
                );
                g.twig(o + up * 0.099, o + up * 0.13, 0.132, 0.128, cloth, 18, 24)
            }
            if id == 7 {
                g.oval(o - f * 0.111 + up * 0.119, Vec3::splat(0.083), hair, 18, 20)
            }
        } else {
            let rim = if id == 2 { vec3(0.71, 0.828, 1.) } else { gold };
            let shell = if id == 3 {
                vec3(0.788, 0.451, 0.209)
            } else {
                cloth * 1.37
            };
            g.oval(
                o,
                vec3(0.204, 0.216, 0.204),
                shell,
                if id == 3 { 16 } else { 15 },
                40,
            );
            let glass = o + f * 0.141;
            g.oval(
                glass,
                vec3(0.146, 0.147, 0.146),
                vec3(0.032, 0.142, 0.174),
                15,
                32,
            );
            g.ring(glass + f * 0.052, right * 0.148, up * 0.149, 0.014, rim, 16);
            for j in 0..12 {
                let a = j as f32 * TAU / 12.;
                let d = right * a.cos() + up * a.sin();
                g.oval(
                    glass + f * 0.066 + d * 0.148,
                    Vec3::splat(0.008),
                    CHROME,
                    16,
                    8,
                )
            }
            for k in [-1., 1.] {
                let v = right * k;
                g.twig(o + v * 0.166, o + v * 0.22, 0.088, 0.072, rim, 16, 20);
                g.oval(o + v * 0.22, Vec3::splat(0.048), cloth, 15, 16);
                g.oval(
                    glass + f * 0.138 + v * 0.052,
                    vec3(0.018, 0.037, 0.018),
                    vec3(0.45, 0.943, 0.828),
                    30,
                    14,
                );
                let pack = torso + v * 0.091 - f * 0.177;
                g.twig(
                    pack - up * 0.251,
                    pack + up * 0.116,
                    0.079,
                    0.077,
                    shell,
                    16,
                    18,
                );
                g.oval(pack + up * 0.116, Vec3::splat(0.074), rim, 16, 14);
                g.twig(
                    pack - up * 0.051,
                    pack + up * 0.026,
                    0.085,
                    0.085,
                    BLUE,
                    17,
                    18,
                )
            }
            if id == 1 {
                for j in 0..7 {
                    let a = j as f32 * TAU / 7.;
                    let d = right * a.sin() + up * a.cos();
                    let end = o + d * 0.348 - f * 0.074;
                    g.twig(
                        o + d * 0.14,
                        end,
                        0.088,
                        0.018,
                        vec3(0.97, 0.531, 0.12),
                        17,
                        16,
                    );
                    g.oval(end, Vec3::splat(0.02), rim, 16, 12)
                }
            } else if id == 2 {
                g.grid(48, 21, 27, |a, t| {
                    let d = forward(a * TAU);
                    let b = t * PI * 0.59;
                    (
                        o + up * (0.129 + 0.196 * b.cos()) + d * (0.292 * b.sin()),
                        d * b.sin() + up * b.cos(),
                        vec3(0.594, 0.428, 0.942) * (0.86 + 0.14 * (a * TAU * 12.).cos()),
                    )
                });
                for j in 0..9 {
                    let a = j as f32 * PI / 8. - PI * 0.5;
                    let d = right * a.sin() - f * a.cos();
                    let p = o + d * 0.257 + up * 0.104;
                    for k in 0..8 {
                        let pt = |t: f32| {
                            p - up * t * 0.048 + d * ((t * 0.87 + a + s.time * 2.).sin() * 0.041)
                        };
                        g.twig(
                            pt(k as f32),
                            pt(k as f32 + 1.),
                            0.012,
                            0.009,
                            vec3(0.69, 0.496, 0.894),
                            27,
                            7,
                        )
                    }
                }
            } else if id == 4 {
                let pt = |t: f32| {
                    o - f * 0.163
                        + up * 0.159
                        + (0.011 + t * 0.172) * (up * (t * 11.).cos() + right * (t * 11.).sin())
                };
                for j in 0..48 {
                    let t = j as f32 / 48.;
                    g.twig(
                        pt(t),
                        pt(t + 0.021),
                        0.035 + 0.051 * t,
                        0.034 + 0.052 * t,
                        if j % 3 == 0 { rim } else { IVORY },
                        17,
                        12,
                    )
                }
            } else {
                g.ring(o - up * 0.199, right * 0.202, f * 0.202, 0.036, shell, 16);
                g.twig(o + up * 0.156, o + up * 0.246, 0.081, 0.067, rim, 16, 16);
                g.oval(o + up * 0.247, Vec3::splat(0.055), IVORY, 30, 18)
            }
        }
    }
    g.oval(torso + up * 0.15, vec3(0.243, 0.067, 0.135), cloth, 18, 24);
    g.grid(32, 22, 18, |a, t| {
        let d = a * TAU;
        let n = right * d.cos() + f * d.sin();
        let p = hip.lerp(torso + up * 0.174, t);
        let z = 1. + 0.025 * (d * 8. + t * 4.).sin() + 0.025 * (t * 42. + d * 2.).sin();
        (
            p + (right * (0.163 + 0.093 * t) * d.cos() + f * 0.127 * d.sin()) * z,
            n,
            if t < 0.12 { BLUE } else { cloth },
        )
    });
    for side in [-1., 1.] {
        let swing = s.step.sin() * side * s.stride;
        let lift = (s.step.cos() * side).max(0.) * s.stride;
        let upper = hip + right * (side * 0.1);
        let knee = upper
            + f * if ride {
                0.392
            } else if swim {
                -0.38
            } else {
                0.105 + 0.20 * swing + 0.245 * s.duck
            }
            - up * if ride || swim {
                0.118
            } else {
                0.408 - 0.119 * s.duck - 0.09 * lift
            };
        let foot = if swim {
            knee - f * 0.445 + up * (0.16 * swing)
        } else if ride {
            knee - up * 0.323 + f * 0.149
        } else {
            upper + f * (0.347 * swing + 0.049) - up * (0.808 - 0.548 * s.duck - 0.12 * lift)
        };
        skinseg(&mut g, upper, knee, 0.105, 0.073, skin);
        skinseg(&mut g, knee, foot, 0.079, 0.049, skin);
        skinseg(&mut g, upper, upper.lerp(knee, 0.659), 0.124, 0.103, shorts);
        let sole = foot + f * 0.105;
        skinseg(
            &mut g,
            sole - f * 0.096,
            sole + f * 0.083,
            0.066,
            0.067,
            BLUE,
        );
        g.twig(
            sole - f * 0.1 - up * 0.041,
            sole + f * 0.115 - up * 0.041,
            0.044,
            0.044,
            IVORY,
            18,
            12,
        );
        if id != 0 {
            let d = torso + right * (side * 0.135) + f * 0.107;
            g.twig(
                d + up * 0.116,
                d - up * 0.273,
                0.027,
                0.022,
                if id >= 5 { IVORY } else { gold },
                17,
                9,
            );
            g.oval(
                d - up * 0.014,
                Vec3::splat(0.038),
                if id >= 5 { cloth } else { CHROME },
                16,
                12,
            );
        }
        let shoulder = torso + right * (side * 0.21) + up * 0.089;
        let elbow = shoulder
            + right * side * 0.068
            + f * if ride {
                0.135
            } else if swim {
                0.25
            } else {
                -0.113 * swing
            }
            - up * if swim { 0.04 } else { 0.303 };
        let hand = if ride && s.net.seat > 0 {
            hip + f * 0.264 + right * (side * 0.173) + up * 0.167
        } else if ride {
            vessel(s)
                .tr
                .transform_point3(helm_grip(s.rudder, side) + Vec3::Z * 0.056)
        } else if swim {
            shoulder + f * (0.514 + 0.153 * swing) + right * side * (0.1 - 0.11 * swing)
                - up * (0.18 + 0.117 * (s.step * 1.1).cos())
        } else {
            elbow + f * (0.225 - 0.205 * swing + s.stride * 0.055) + right * side * 0.023
                - up * (0.253 - 0.109 * s.stride)
        };
        let elbow = if ride && s.net.seat <= 0 {
            elbow + (hand - anchor + up * 0.55) * 0.25
        } else {
            elbow
        };
        let frame = Quat::from_rotation_y(-y);
        let (eq, hq) = play::arm(
            s,
            side,
            frame.inverse() * (shoulder - anchor),
            frame.inverse() * (elbow - anchor),
            frame.inverse() * (hand - anchor),
            true,
        );
        let elbow = anchor + frame * eq;
        let hand = anchor + frame * hq;
        if side > 0. {
            play::held(s, &mut g, hand, f)
        }
        skinseg(&mut g, shoulder, elbow, 0.076, 0.056, skin);
        skinseg(
            &mut g,
            shoulder,
            shoulder.lerp(elbow, 0.51),
            0.091,
            0.083,
            cloth,
        );
        skinseg(&mut g, elbow, hand, 0.061, 0.039, skin);
        let d = (hand - elbow).normalize_or_zero();
        let palm = hand + d * 0.072;
        skinseg(&mut g, hand, palm, 0.04, 0.046, skin);
        for i in -1..=2 {
            let a = palm + right * (i as f32 - 0.5) * 0.021;
            let b = a + d * (0.078 - 0.006 * (i as f32).abs()) - up * 0.019;
            skinseg(&mut g, a, b, 0.012, 0.009, skin)
        }
        skinseg(
            &mut g,
            palm - right * side * 0.023,
            palm + d * 0.035 - right * side * 0.066,
            0.018,
            0.013,
            skin,
        );
        if side < 0. {
            g.twig(
                hand - d * 0.061,
                hand - d * 0.023,
                0.052,
                0.051,
                BLUE,
                18,
                14,
            );
            let face = hand - d * 0.045 + up * 0.058;
            g.oval(face, vec3(0.033, 0.014, 0.033), CHROME, 16, 24);
            g.oval(face + up * 0.008, vec3(0.029, 0.01, 0.029), BLUE, 15, 24);
            for i in 0..12 {
                let a = forward(i as f32 * PI / 6.);
                g.twig(
                    face + up * 0.017 + a * 0.02,
                    face + up * 0.017 + a * 0.025,
                    0.0013,
                    0.0011,
                    IVORY,
                    12,
                    5,
                );
            }
            let h = face + up * 0.019;
            g.twig(
                h,
                h + forward(-s.hour * TAU / 12.) * 0.016,
                0.0014,
                0.001,
                IVORY,
                12,
                5,
            );
            g.twig(
                h,
                h + forward(-s.time * TAU / 60.) * 0.024,
                0.0011,
                0.0009,
                RED,
                12,
                5,
            );
        }
    }
    if head && s.play.em != 0 {
        let (ofs, spin) = play::beat(s);
        let frame = Quat::from_rotation_y(-y);
        let pivot = hip;
        let rotation = frame * spin * frame.inverse();
        for v in &mut g.v {
            let p = pivot + frame * ofs + rotation * (Vec3::from_slice(&v[..3]) - pivot);
            let normal = rotation * Vec3::from_slice(&v[3..6]);
            v[..3].copy_from_slice(&p.to_array());
            v[3..6].copy_from_slice(&normal.to_array())
        }
    }
    g
}
