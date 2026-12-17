use super::*;
// Local +Z points aft. These sections are also used by the hull mesh.
pub const PLANKS: [(f32, f32, f32, f32); 7] = [
    (-1.055, -0.806, 0.766, 0.415),
    (-0.806, -0.56, 0.611, 0.406),
    (-0.56, -0.34, 0.455, 0.396),
    (-0.34, 2.41, 0.302, 0.402),
    (2.41, 2.62, 0.441, 0.93),
    (2.62, 2.83, 0.581, 0.94),
    (2.83, 3.389, 0.722, 1.038),
];
#[derive(Clone, Copy, Debug)]
pub struct Deck {
    pub slot: usize,
    pub local: Vec3,
    yaw: f32,
}
fn station(z: f32) -> f32 {
    ((3.4 - z) / 7.24).clamp(0., 1.)
}
fn rim(z: f32) -> f32 {
    beam(station(z))
}
pub fn floor(x: f32, z: f32) -> f32 {
    let t = station(z);
    if z < -0.965 {
        return sheer(t)
            + if x.abs() < 0.72 * beam(t) && t > 0.64 {
                0.023
            } else {
                0.012
            };
    }
    if x.abs() > 0.8 * beam(t) {
        return sheer(t) + 0.015;
    }
    for (start, end, y, _) in PLANKS {
        if z >= start && z < end {
            return y;
        }
    }
    0.722
}
fn limit(mut p: Vec3) -> Vec3 {
    p.z = p.z.clamp(-3.48, 3.31);
    let w = rim(p.z);
    let bound = (w - 0.087).max(0.07);
    p.x = p.x.clamp(-bound, bound);
    // Three clear passages between bow and stern, along the rub rails and between the seats.
    if (-1.08..2.385).contains(&p.z) {
        if p.x.abs() > 0.675 {
            p.x = p.x.signum() * p.x.abs().max(0.868 * w).min(bound)
        } else {
            p.x = p.x.clamp(-0.113, 0.113)
        }
    }
    p
}
impl Game {
    pub fn deck_pose(&self) -> Option<[f32; 5]> {
        let d = self.deck?;
        Some([
            d.slot as f32,
            d.local.x,
            d.local.y,
            d.local.z,
            play::face(self) - d.yaw,
        ])
    }
    // Never infer a passenger's motion from ship velocity. The relative position
    // survives both physics substeps and incoming network corrections.
    pub fn carry(&mut self) {
        let Some(mut d) = self.deck else { return };
        let yaw = self.ship_at(d.slot).z;
        let delta = (yaw - d.yaw + PI).rem_euclid(TAU) - PI;
        self.yaw += delta;
        self.play.heading += delta;
        d.yaw = yaw;
        let p = self.vessel_at(d.slot).tr.transform_point3(d.local);
        self.eye += p - self.feet;
        self.feet = p;
        self.deck = Some(d);
    }
    pub fn stand_here(&mut self, slot: usize, at: Vec3) {
        let mut local = limit(at);
        local.y = floor(local.x, local.z);
        if self.riding && self.net.joined {
            self.net.leaving = true;
            self.net.seat_cmd(false);
            self.net.seat = -1;
        }
        self.riding = false;
        self.helm.fly = false;
        self.stop_gesture();
        self.helm.gate = 0;
        self.swim = false;
        self.wet = 0.;
        self.stir = 0.;
        self.transit = 0.;
        self.play.latch = self.input(K::Space) > 0.;
        self.play.buffer = 0.;
        self.play.grace = 0.;
        self.stride = 0.;
        self.vel = Vec3::ZERO;
        self.play.planted = true;
        self.play.heading = self.yaw;
        self.grounded = true;
        self.duck = 0.;
        self.deck = Some(Deck {
            slot,
            local,
            yaw: self.ship_at(slot).z,
        });
        self.feet = self.vessel_at(slot).tr.transform_point3(local);
        self.eye = self.feet + Vec3::Y * 1.685;
        self.menu_dirty = true;
    }
    pub fn open_deck(&mut self, slot: usize) {
        if self.riding && self.net.slot != slot {
            self.toast("Сначала выйдите из катера на E".into());
            return;
        }
        let from_seat = self.riding;
        let mut at = if from_seat {
            vec3(0., 0., net::seat_position(self.net.seat).z)
        } else {
            vec3(0., 0., 3.05)
        };
        for (x, z) in [
            (at.x, at.z),
            (-0.63, 3.05),
            (0.63, 3.05),
            (-0.51, -1.61),
            (0.51, -1.61),
            (0., -2.7),
            (0., 1.15),
            (0., 0.17),
            (0., 2.03),
            (-1.16, 1.93),
            (1.16, 1.93),
            (-1.20, 0.77),
            (1.20, 0.77),
            (-1.13, -0.42),
            (1.13, -0.42),
            (0., -0.73),
        ] {
            if self
                .net
                .others
                .iter()
                .filter_map(|q| q.p.deck)
                .all(|d| d[0] != slot as f32 || vec2(d[1] - x, d[3] - z).length_squared() > 0.36)
            {
                at = vec3(x, 0., z);
                break;
            }
        }
        self.yaw = self.ship_at(slot).z;
        self.pitch = -0.195;
        self.stand_here(slot, at);
        self.chase = true;
        self.zoom = 0.85;
        self.aim_zoom = 0.85;
        self.toast("На палубе    ·    E  Сесть    ·    Пробел + движение  Спрыгнуть".into());
    }
    pub fn climb(&mut self) {
        if self.riding {
            self.open_deck(self.net.slot);
            return;
        }
        if self.deck.is_some() {
            self.toast("E  Сесть    ·    Пробел + движение  Спрыгнуть за борт".into());
            return;
        }
        if let Some(i) = (0..3).min_by(|&a, &b| {
            self.eye
                .distance_squared(self.vessel_at(a).pos())
                .total_cmp(&self.eye.distance_squared(self.vessel_at(b).pos()))
        }) {
            let q = self.vessel_at(i).tr.inverse().transform_point3(self.feet);
            if q.y > -2.94 && q.y < 2.1 && q.z.abs() < 5.64 && q.x.abs() < 2.91 {
                let mut p = q;
                if q.z > 2.03 {
                    p.z = 3.05;
                    p.x = p.x.clamp(-0.86, 0.86)
                } else if q.z < -0.96 {
                    p.z = p.z.max(-3.02)
                } else {
                    p.x = q.x.signum() * 1.13
                }
                self.stand_here(i, p);
                self.toast("Палуба    ·    E  Занять кресло".into());
                return;
            }
        }
        self.toast("Подойдите ближе к катеру или выберите его на F8".into())
    }
    // Catch a downward crossing of the actual deck, including its pitched bow.
    pub fn try_land(&mut self, p: Vec3) -> bool {
        if self.swim || self.vel.y > 0. {
            return false;
        }
        for slot in 0..3 {
            if p.xz().distance_squared(self.ship_at(slot).xy()) > 17. {
                continue;
            }
            let inv = self.vessel_at(slot).tr.inverse();
            let q = inv.transform_point3(p);
            if !(-3.73..=3.44).contains(&q.z) || q.x.abs() > rim(q.z) + 0.035 {
                continue;
            }
            let land = limit(q);
            let y = floor(land.x, land.z);
            if q.y <= y + 0.034 && q.y >= y - 0.26 && inv.transform_point3(self.feet).y >= y - 0.18
            {
                self.stand_here(slot, land);
                self.fx = audio::WOOD;
                return true;
            }
        }
        false
    }
    pub fn deck_step(&mut self, dt: f32) -> Vec3 {
        self.carry();
        let mut d = self.deck.unwrap();
        let right = self.input(K::D) - self.input(K::A);
        let front = self.input(K::W) - self.input(K::S);
        let boost = self.input(K::LeftShift);
        let jump = self.input(K::Space) > 0.;
        self.duck += (self.input(K::LeftControl).max(self.input(K::C)) - self.duck)
            * (1. - (-dt * 12.).exp());
        let f = forward(self.yaw - d.yaw);
        let pace = (2.21 + 1.52 * boost) * (1. - 0.58 * self.duck);
        let wish = (f * front + f.cross(Vec3::Y) * right).normalize_or_zero() * pace;
        let accel = if self.grounded { 18. } else { 5. };
        self.vel = self
            .vel
            .lerp(wish + Vec3::Y * self.vel.y, 1. - (-dt * accel).exp());
        if self.grounded && jump && !self.play.latch {
            self.vel.y = 5.3 * self.jump.sqrt();
            self.grounded = false;
        }
        self.play.latch = jump;
        self.vel.y -= dt * 14.7;
        let old = d.local;
        let q = old + self.vel * dt;
        let outside = q.x.abs() > rim(q.z) - 0.04 || q.z > 3.375 || q.z < -3.58;
        if !self.grounded && outside {
            let tr = self.vessel_at(d.slot).tr;
            self.deck = None;
            self.feet = tr.transform_point3(q);
            let speed = self.ship_at(d.slot).w;
            self.vel = tr.transform_vector3(self.vel) + forward(d.yaw) * speed;
            self.menu_dirty = true;
            return self.feet + Vec3::Y * (1.685 - 0.55 * self.duck);
        }
        let mut local = if self.grounded { limit(q) } else { q };
        let contact = limit(q);
        let ground = floor(contact.x, contact.z);
        if self.grounded || (self.vel.y <= 0. && local.y <= ground) {
            if !self.grounded {
                self.fx = audio::WOOD;
            }
            self.grounded = true;
            self.vel.y = 0.;
            local = contact;
            local.y = ground;
        }
        d.local = local;
        self.deck = Some(d);
        let step = (local - old).xz();
        let speed = (step.length() / dt.max(0.0001)).min(pace);
        let facing = if self.chase && speed > 0.17 && self.play.act == 0 {
            d.yaw + step.x.atan2(-step.y)
        } else {
            self.yaw
        };
        self.play.heading +=
            ((facing - self.play.heading + PI).rem_euclid(TAU) - PI) * (1. - (-dt * 14.).exp());
        self.stride += ((if self.grounded { speed / pace } else { 0. }) - self.stride)
            * (1. - (-dt * 13.).exp());
        let prev = self.step;
        if self.grounded {
            self.step += dt * speed * (3.8 - boost * 0.6);
            if (self.step / PI).floor() > (prev / PI).floor() {
                self.fx = audio::WOOD
            }
        }
        self.feet = self.vessel_at(d.slot).tr.transform_point3(local);
        let bob = self.bob * self.stride * (self.step * 2.).sin() * 0.024;
        let mut eye = self.feet + Vec3::Y * (1.685 - 0.55 * self.duck + bob);
        eye.y = self.eye.y + (eye.y - self.eye.y) * (1. - (-dt * 26.).exp());
        eye
    }
}
