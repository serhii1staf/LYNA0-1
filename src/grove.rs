use super::*;
pub const ISLES: [(f32, f32, f32, f32); 5] = [
    (175., -306., 83., 34.),
    (-60., -362., 71., 38.),
    (281., 198., 107., 69.),
    (-394., 205., 104., 57.),
    (53., 242., 66., 18.),
];
fn fan(lo: usize) -> Mesh {
    let mut g = Mesh::default();
    let mut r = Dice(72653);
    for j in 0..[14, 10, 7][lo] {
        let a = j as f32 * 2.4;
        let d = forward(a);
        let side = d.cross(Vec3::Y);
        let h = r.r(1.56, 2.64);
        let w = r.r(0.272, 0.445);
        let spread = r.r(0.243, 1.12);
        let sag = r.r(0.47, 0.79);
        let c = vec3(r.r(0.171, 0.33), r.r(0.36, 0.62), r.r(0.083, 0.22));
        let stalk = |t: f32| {
            d * (h * spread * (0.31 * t + 0.69 * t * t))
                + Vec3::Y * (h * (t * 1.56 - t * t * sag) - 0.21)
        };
        g.grid([6, 4, 2][lo], [18, 7, 4][lo], 33, |u, t| {
            let b = u * 2. - 1.;
            let rad = w
                * smooth(0.166, 0.42, t)
                * smooth(1.016, 0.792, t)
                * (0.93 + 0.084 * (31. * t + a).sin());
            let tangent = (stalk(t + 0.003) - stalk(t - 0.003)).normalize();
            let n = side.cross(tangent).normalize();
            (
                stalk(t)
                    + side * b * rad
                    + n * (rad * (0.276 * b.abs() + b * (0.07 + (t * 7. + a).cos() * 0.45))),
                (n - side * (b * 0.57 + (t * 7. + a).cos() * 0.45)).normalize(),
                c * (0.34 + 0.76 * t),
            )
        });
        if lo == 0 {
            for k in 0..11 {
                let t = k as f32 / 11.;
                g.twig(
                    stalk(t),
                    stalk(t + 0.091),
                    0.03 * (1. - t),
                    0.028 * (1. - t),
                    vec3(0.49, 0.612, 0.202),
                    12,
                    6,
                )
            }
        }
    }
    g
}
pub fn populate(w: &mut World) {
    let fan_id = w.group((0..3).map(fan).collect(), 3.7, 79., 12);
    let mut r = Dice(86366);
    for (cx, cz, rad, _) in ISLES {
        let center = vec3(cx, 0., cz);
        for _ in 0..(rad * 10.) as usize {
            let p = level(center + r.dir() * rad * r.unit().sqrt() * 1.14);
            if p.y < 0.59 {
                continue;
            }
            let a = r.r(-PI, PI);
            if r.unit() < 0.77 {
                let s = r.r(0.59, 1.5);
                w.add(
                    (r.unit() * 5.) as usize,
                    Ins::new(
                        p,
                        a,
                        Vec3::splat(s),
                        vec3(0.85, 0.97, 0.86) * r.r(0.73, 1.21),
                    ),
                )
            } else {
                let h = r.r(0.87, 4.);
                w.add(
                    if r.unit() < 0.63 { 5 } else { 9 },
                    Ins::new(
                        p - Vec3::Y * (h * 0.27),
                        a,
                        vec3(h, h * r.r(0.66, 1.48), h),
                        vec3(0.64, 0.714, 0.73),
                    ),
                )
            }
            for _ in 0..7 {
                let q = level(p + r.dir() * r.r(0.3, 4.6));
                if q.y < 0.44 {
                    continue;
                }
                let i = [fan_id, 6, 6, 7, 10, 11, 11][(r.unit() * 7.) as usize];
                let s = r.r(0.66, if i == fan_id { 1.33 } else { 2.1 });
                w.add(
                    i,
                    Ins::new(
                        q,
                        r.r(-PI, PI),
                        Vec3::splat(s),
                        Vec3::splat(r.r(0.62, 1.12)),
                    ),
                )
            }
        }
        for _ in 0..320 {
            let p = level(center + r.dir() * rad * r.r(0.74, 1.24));
            if (-3.6..1.3).contains(&p.y) {
                let s = r.r(0.4, 2.36);
                w.add(
                    5,
                    Ins::new(
                        p - Vec3::Y * 0.29 * s,
                        r.r(-PI, PI),
                        Vec3::splat(s),
                        vec3(0.69, 0.742, 0.82),
                    ),
                )
            }
        }
    }
    for _ in 0..3330 {
        let p = level(vec3(r.r(-314., 6.), 0., r.r(-191., 196.)));
        if p.y > 1.46 && noise(p.x * 0.061, p.z * 0.061) > -0.16 {
            w.add(
                fan_id,
                Ins::new(
                    p,
                    r.r(-PI, PI),
                    Vec3::splat(r.r(0.61, 1.53)),
                    Vec3::splat(r.r(0.66, 1.19)),
                ),
            )
        }
    }
    for (x, z) in [
        (-6., -3.),
        (-8., -9.),
        (-9., -11.),
        (-8., 2.),
        (-12., -18.),
        (-12., 5.),
        (-16., -14.),
        (-5., 10.),
        (-8., -25.),
        (-5., -30.),
    ] {
        let p = level(vec3(x, 0., z));
        w.add(
            fan_id,
            Ins::new(
                p,
                r.r(-PI, PI),
                Vec3::splat(r.r(0.43, 1.11)),
                Vec3::splat(0.893),
            ),
        )
    }
}
