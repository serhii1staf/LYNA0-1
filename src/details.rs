use super::*;
fn spray(g: &mut Mesh, p: Vec3, r: f32, h: f32, c: Vec3) {
    let i = g.v.len() as u32;
    let d = vec3(r, 0., -r * 0.65);
    for q in [p - d, p + d, p + Vec3::Y * h] {
        g.vert(q, Vec3::Y, Vec2::ZERO, c, 30)
    }
    g.i.extend([i, i + 1, i + 2])
}
pub fn activity(s: &Game) -> Mesh {
    let mut g = Mesh::default();
    let mut rng = Dice(48535);
    let t = s.time;
    let right = forward(s.yaw).cross(Vec3::Y);
    let mut fleck = |p: Vec3, w: f32, h: f32, c: Vec3| {
        let i = g.v.len() as u32;
        let n = Vec3::Y;
        g.vert(p + right * w, n, Vec2::ZERO, c, 30);
        g.vert(p - right * w, n, Vec2::ZERO, c, 30);
        g.vert(p + Vec3::Y * h, n, Vec2::ZERO, c, 30);
        g.i.extend([i, i + 1, i + 2]);
    };
    if s.under() {
        for _ in 0..2450 {
            let v = vec3(
                rng.r(-8., 8.) + 0.057 * t,
                rng.r(-8., 8.) + 0.082 * t,
                rng.r(-8., 8.),
            );
            let p = (v - s.eye + 8.).rem_euclid(Vec3::splat(16.)) - 8. + s.eye;
            if p.y > 0. || s.dir().dot(p - s.eye) < 0.63 {
                continue;
            }
            let r = rng.r(0.0011, 0.0073);
            fleck(p, r, r * 2., vec3(0.51, 0.86, 0.92) * rng.r(0.36, 0.97))
        }
    } else {
        let m = vessel(s).tr;
        for i in 0..4 {
            let a = if i == 0 {
                3.92 - s.ship.w.abs() * 0.243
            } else if i == 1 {
                3.95 - s.ship.w.abs() * 0.201
            } else {
                0.34 + i as f32 * 0.43
            };
            let p = vec3(-0.84 + i as f32 * 0.171, 0.893, -0.288);
            g.twig(
                m.transform_point3(p),
                m.transform_point3(p + vec3(a.cos(), a.sin(), 0.) * 0.048),
                0.0037,
                0.0019,
                vec3(1., 0.198, 0.086),
                12,
                7,
            );
        }
        let speed = (s.ship.w.abs() * 0.083).min(1.);
        if speed > 0.09 {
            for i in 0..6400 {
                let a = (t * rng.r(1.24, 2.21) + rng.unit()).fract();
                let side = if i % 2 == 0 { -1. } else { 1. };
                let x = side * (rng.r(0.85, 1.21) + a * rng.r(0.31, 1.91) * speed);
                let h = (a * (1. - a) * rng.r(0.46, 3.81) - 0.09) * speed;
                let z = rng.r(-1.16, 3.84) + a * speed * 4.69;
                let p = m.transform_point3(vec3(x, h, z));
                let r = rng.r(0.002, 0.017) * speed;
                spray(
                    &mut g,
                    p,
                    r,
                    r * rng.r(1.22, 3.91),
                    vec3(0.84, 0.935, 1.) * rng.r(0.72, 1.27),
                );
            }
        }
        // Long, swept wings that fold at the wrist
        for j in 0..12 {
            let a = t * 0.098 + j as f32 * 1.73;
            let p = vec3(
                25. + a.sin() * 34.,
                9. + (j as f32) * 1.16,
                -43. + a.cos() * 27.,
            );
            let dir = vec3(a.cos(), 0., -a.sin());
            let wing = dir.cross(Vec3::Y);
            let c = vec3(0.82, 0.84, 0.85);
            g.twig(p - dir * 0.28, p + dir * 0.296, 0.025, 0.054, c, 12, 7);
            g.oval(p + dir * 0.261, Vec3::splat(0.071), c, 12, 8);
            for side in [-1., 1.] {
                g.grid(10, 3, 12, |u, v| {
                    let h = (u * PI).sin() * 0.14 + (a * 42.).sin() * u * 0.27;
                    let pt = p
                        + wing * u * side * 0.79
                        + Vec3::Y * h
                        + dir * (0.14 - (v * 0.33 * (1. - u * u)) - 0.32 * u * u);
                    (pt, Vec3::Y, c * (1. - smooth(0.69, 0.81, u) * 0.82))
                })
            }
        }
    }
    g
}
pub fn occlusion(w: &World) -> Vec<u8> {
    let mut map = vec![255u8; 2048 * 2048];
    for b in &w.groups {
        let k = b.kind;
        if k > 11 || k == 10 {
            continue;
        }
        for o in &b.items {
            let p = o.pos();
            let (r, d) = match k {
                1 => (3.6, 0.42),
                2 => (1.2, 0.73),
                3 => (0.48, 0.43),
                6 => (0.85, 0.61),
                7 => (0.33, 0.37),
                9 => (0.57, 0.64),
                _ => (0.24, 0.39),
            };
            let radius = r * o.tr.x_axis.truncate().length() * 4.;
            let x = (p.x + 352.) * 4.;
            let z = (p.z + 256.) * 4.;
            for j in ((z - radius) as i32).max(0)..((z + radius + 1.) as i32).min(2048) {
                for i in ((x - radius) as i32).max(0)..((x + radius + 1.) as i32).min(2048) {
                    let rr = ((i as f32 - x).powi(2) + (j as f32 - z).powi(2)) / (radius * radius);
                    let v = &mut map[(i + j * 2048) as usize];
                    *v = ((*v as f32 * (1. - d * (1. - rr).max(0.).powi(2))).max(44.)) as u8;
                }
            }
        }
    }
    map
}
