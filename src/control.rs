use super::*;
use std::collections::HashSet;
pub struct Game {
    pub city: city::District,
    pub deck: Option<deck::Deck>,
    pub helm: harbor::Helm,
    pub net: net::Session,
    pub play: play::Play,
    pub cine: bool,
    pub color: f32,
    pub heat: f32,
    pub zoom: f32,
    pub aim_zoom: f32,
    pub eye: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub time: f32,
    pub hour: f32,
    pub quality: usize,
    pub scale: f32,
    pub exposure: f32,
    pub pause: bool,
    pub ship: Vec4,
    pub stir: f32,
    pub riding: bool,
    pub stride: f32,
    pub step: f32,
    pub duck: f32,
    pub swim: bool,
    pub keys: HashSet<K>,
    pub feet: Vec3,
    pub vel: Vec3,
    pub grounded: bool,
    pub full: bool,
    pub auto: bool,
    pub speed: f32,
    pub volume: f32,
    pub mouse: f32,
    pub selected: usize,
    pub menu_dirty: bool,
    pub chase: bool,
    pub tracks: [Vec4; 24],
    pub trail: [Vec4; 24],
    pub count: usize,
    pub transit: f32,
    pub from: Vec3,
    pub fx: usize,
    pub wet: f32,
    pub fov: f32,
    pub focus: bool,
    pub gamma: f32,
    pub bob: f32,
    pub jump: f32,
    pub rudder: f32,
    pub avatar: usize,
    pub page: usize,
    pub blend: f32,
    pub talk: i32,
    pub quest: u8,
    pub nearby: i32,
    pub distance: f32,
}
pub fn forward(y: f32) -> Vec3 {
    vec3(y.sin(), 0., -y.cos())
}
pub fn wave(p: Vec3, t: f32) -> f32 {
    [
        (0.54, 0.223, 0.114, 2.39),
        (0.891, -0.367, 0.068, 3.075),
        (0.338, 1.14, 0.040, 3.41),
        (1.78, -1.34, 0.022, 4.67),
        (0.21, -0.303, 0.084, 1.901),
        (2.44, 0.727, 0.013, 5.0),
    ]
    .into_iter()
    .map(|(x, z, a, w)| a * (p.x * x + p.z * z + t * w).sin())
    .sum()
}
impl Game {
    pub fn new() -> Self {
        let feet = level(vec3(-1.83, 0., 2.));
        Self {
            net: Default::default(),
            city: city::District::new(),
            deck: None,
            helm: Default::default(),
            play: play::Play::new(),
            cine: true,
            color: 1.045,
            heat: 0.36,
            zoom: 0.,
            aim_zoom: 1.,
            eye: feet + Vec3::Y * 1.687,
            yaw: 0.295,
            pitch: -0.062,
            time: 3.,
            hour: 16.,
            quality: 2,
            scale: 1.08,
            exposure: 0.71,
            pause: false,
            ship: vec4(9., -11., 2.36, 0.),
            stir: 0.,
            riding: false,
            stride: 0.,
            step: 0.,
            duck: 0.,
            swim: false,
            keys: Default::default(),
            feet,
            vel: Vec3::ZERO,
            grounded: true,
            full: false,
            auto: true,
            speed: 0.,
            volume: 0.52,
            mouse: 1.,
            selected: 0,
            menu_dirty: true,
            chase: false,
            tracks: [Vec4::ZERO; 24],
            trail: [Vec4::ZERO; 24],
            count: 0,
            transit: 0.,
            from: Vec3::ZERO,
            fx: 0,
            wet: 0.,
            fov: 1.065,
            focus: true,
            gamma: 1.,
            bob: 0.55,
            jump: 1.,
            rudder: 0.,
            avatar: 5,
            page: 0,
            blend: 0.,
            talk: -1,
            nearby: -1,
            quest: 0,
            distance: 1.,
        }
    }
    pub fn dir(&self) -> Vec3 {
        forward(self.yaw) * self.pitch.cos() + Vec3::Y * self.pitch.sin()
    }
    pub fn sun(&self) -> (Vec3, f32) {
        let a = (self.hour - 6.) * PI / 12.;
        let l = vec3(-a.cos() * 0.78, a.sin().abs().max(0.052), -0.68).normalize();
        (l, smooth(-0.18, 0.086, a.sin()))
    }
    pub fn under(&self) -> bool {
        self.eye.y < wave(self.eye, self.time)
    }
    pub fn pose(&mut self, n: u32) {
        let (x, y, z, yaw, pitch, h) = match n {
            1 => (6.6, 1.71, -3.6, 0.28, -0.091, 15.),
            2 => (-8.65, 2.62, 7., 0.78, -0.017, 17.78),
            3 => (27., -2.15, -12., 0.4, -0.12, 13.),
            4 => (-4., 2.4, -1., -1.34, 0.05, 14.),
            5 => (-10., 8., 23., 0.2, -0.31, 15.),
            6 => (-2., 1.987, 2., 0.2, -1.349, 15.),
            7 => (29., -2.65, -14., 0.39, 0.29, 13.),
            8 => (0., 0., 0., 2.36, -0.245, 16.),
            9 => (0., 0., 0., 2.36, -0.234, 17.62),
            11 => (-12., 3.52, 27., -1.26, -0.112, 14.8),
            12 => (-15.81, 3.38, 25., -PI * 0.5, -0.123, 15.),
            13 | 14 => (-1.83, 1.926, 2., 0.295, -0.062, 16.),
            15 => (6.6, 2., -3.6, 0.03, 0.814, 14.7),
            16 => (116., 29., 166., -0.66, -0.27, 15.5),
            18 => (8.86, 2.21, -16.91, -0.196, -0.109, 15.34),
            19 => (28.39, -2.041, -15.73, 0.325, 0.145, 13.6),
            20 => (58., -3.22, -36., -0.65, 0.012, 14.),
            21 => (-3., 2.21, 1., 0.32, -0.157, 15.),
            22 => (114., 9., 222., -0.966, -0.228, 14.),
            17 => (0., 0., 0., 2.36, -0.418, 14.),
            10 => (-2., 1.92, 2., 0.36, -0.051, 16.),
            _ => (-1.83, 1.926, 2., 0.295, -0.062, 16.),
        };
        self.deck = None;
        self.eye = vec3(x, y, z);
        self.yaw = yaw;
        self.pitch = pitch;
        self.hour = h;
        self.swim = y < 0.;
        self.riding = matches!(n, 8 | 9 | 17);
        self.chase = matches!(n, 9 | 17 | 21);
        self.pause = matches!(n, 10 | 13 | 14);
        self.blend = if self.pause { 1. } else { 0. };
        let old_talk = self.talk;
        self.talk = if n == 12 { 0 } else { -1 };
        self.nearby = self.talk;
        let prev = self.page;
        self.page = match n {
            13 => 3,
            14 => 1,
            _ => 0,
        };
        if n == 13 {
            self.avatar = 6;
            self.selected = 1
        } else {
            self.selected = 0
        }
        if prev != self.page || old_talk != self.talk {
            self.menu_dirty = true
        }
        if n == 17 {
            self.avatar = 0
        }
        if n == 21 {
            self.avatar = 5
        }
        if n == 19 || n == 20 {
            self.time = 4.7
        }
        if n == 20 {
            self.yaw = -2.31;
            self.eye = vec3(62., -3.67, -49.)
        }
        if n == 21 {
            self.eye = level(self.eye) + Vec3::Y * 1.685
        }
        if n == 3 {
            self.eye = vec3(28.39, -2.041, -15.73);
            self.yaw = 0.325;
            self.pitch = 0.145;
            self.time = 4.7;
            self.exposure = 1.064 * self.gamma;
            self.wet = 1.;
        }
        if n == 19 {
            self.eye = vec3(27., -2.15, -12.);
            self.yaw = 0.41;
            self.pitch = -0.147;
        }
        if matches!(n, 1 | 2 | 4 | 10 | 11 | 15) {
            self.exposure = 0.726 * self.gamma;
        }
        if n == 31 {
            self.eye = level(vec3(-24., 0., 25.)) + vec3(1.694, 2.149, 0.);
            self.yaw = -PI * 0.5;
            self.pitch = -0.204;
            self.hour = 14.;
        }
        if (23..=30).contains(&n) {
            self.pause = true;
            self.page = if n == 30 { 4 } else { 3 };
            self.selected = if n == 30 { 0 } else { (n - 23) as usize };
            self.avatar = self.selected + 5;
            self.menu_dirty = true;
            self.blend = 1.;
        }
        self.zoom = if self.chase { 1. } else { 0. };
        if self.riding {
            self.ship = vec4(43., -11., 2.36, 13.);
            if n == 9 {
                self.yaw = 0.817;
                self.pitch = -0.211;
            }
            self.eye = self.seat()
        }
    }
    pub fn seat(&self) -> Vec3 {
        let offset = if self.net.seat <= 0 {
            vec3(0., -0.078, 0.081)
        } else {
            Vec3::ZERO
        };
        let first = vessel(self)
            .tr
            .transform_point3(net::seat_position(self.net.seat) + offset);
        if self.zoom > 0.001 {
            let p = first.lerp(
                vessel(self).pos() - forward(self.yaw) * 10.6 + Vec3::Y * 3.65,
                self.zoom,
            );
            return p.max(Vec3::Y * (ground(p) + 1.4) + p * vec3(1., 0., 1.));
        }
        first
    }
    pub fn input(&self, key: K) -> f32 {
        if self.keys.contains(&key) {
            1.
        } else {
            0.
        }
    }
    pub fn wheel(&mut self, y: f32) {
        if y == 0. {
            return;
        }
        let next = if y < 0. {
            if !self.chase {
                0.77
            } else {
                self.aim_zoom + 0.116
            }
        } else if self.chase && self.aim_zoom > 0.66 {
            self.aim_zoom - 0.116
        } else {
            0.
        };
        self.chase = next > 0.56;
        self.aim_zoom = if self.chase {
            next.clamp(0.59, 1.49)
        } else {
            1.
        };
        if self.riding {
            self.pitch = if self.chase { -0.224 } else { -0.231 }
        }
    }
    pub fn board(&mut self) {
        if !self.riding {
            let near = self.deck.map(|d| d.slot).unwrap_or_else(|| {
                (0..3)
                    .min_by(|&i, &j| {
                        self.vessel_at(i)
                            .pos()
                            .distance(self.eye)
                            .total_cmp(&self.vessel_at(j).pos().distance(self.eye))
                    })
                    .unwrap()
            });
            if self.vessel_at(near).pos().distance(self.eye) < 6.48 {
                self.helm.fly = false;
                if self.net.joined {
                    self.net.seat_at(true, near);
                    return;
                }
                self.locate_ship(near);
            }
        }
        if self.net.joined {
            if self.riding || vessel(self).pos().distance(self.eye) < 5.22 {
                self.net.seat_cmd(!self.riding)
            }
            return;
        }
        self.local_board()
    }
    pub fn local_board(&mut self) {
        if self.transit > 0. {
            return;
        }
        let o = vessel(self).pos();
        if !self.riding && o.distance(self.eye) > 6.48 {
            return;
        }
        self.from = self.eye;
        self.transit = 1.;
        self.vel = Vec3::ZERO;
        self.chase = false;
        if self.riding {
            self.feet = o + forward(self.ship.z).cross(Vec3::Y) * 2.57 - Vec3::Y * 1.27;
            self.feet.y = self.feet.y.max(ground(self.feet));
            self.swim = self.feet.y < -1.;
            if let Some(p) = riviera::mooring(o) {
                self.feet = p;
                self.swim = false;
            }
            if (o.x - 8.92).abs() < 1.5 && (-21.4..-2.4).contains(&o.z) {
                self.feet = vec3(4.18, 0.73, o.z);
                self.swim = false
            }
            self.ship.w *= 0.12;
        } else {
            self.yaw = self.ship.z;
            self.pitch = -0.231;
            self.duck = 0.;
            self.swim = false;
        }
        self.deck = None;
        self.riding = !self.riding;
    }
    pub fn tick(&mut self, dt: f32, blocks: &collision::Field) {
        self.play_tick(dt);
        self.city_tick(dt, blocks);
        self.navigate(dt);
        self.zoom +=
            ((if self.chase { self.aim_zoom } else { 0. }) - self.zoom) * (1. - (-dt * 10.).exp());
        if self.zoom < 0.001 {
            self.zoom = 0.
        }
        self.time += dt;
        self.hour = (self.hour + dt * self.speed / 60.).rem_euclid(24.);
        self.transit = (self.transit - dt * 1.8).max(0.);
        let a = self.input(K::W) - self.input(K::S);
        let b = self.input(K::D) - self.input(K::A);
        let jump = self.input(K::Space);
        let down = self.input(K::LeftControl).max(self.input(K::C));
        let sprint = self.input(K::LeftShift);
        let f = forward(self.yaw);
        let side = f.cross(Vec3::Y);
        let mut target;
        let sea = wave(self.feet, self.time);
        let und = self.under();
        self.wet += ((if und { 1. } else { 0. }) - self.wet) * (1. - (-dt * 7.).exp());
        let sun = self.sun();
        let lumen = if und {
            1.064
        } else {
            0.72 + 0.054 * (-self.pitch).max(0.) + 0.98 * (1. - sun.1)
        };
        self.exposure += (lumen * self.gamma - self.exposure) * (1. - (-dt * 1.8).exp());
        for m in &mut self.tracks {
            if m.w > 0. {
                m.w -= dt
                    * (if wave(vec3(m.x, 0., m.y), self.time) > height(m.x, m.y) {
                        1.2
                    } else {
                        0.025
                    })
            }
        }
        for m in &mut self.trail {
            if m.w > 0. {
                m.w -= dt * 0.184;
            }
        }
        let pilot = !self.net.joined || self.net.seat == 0;
        if !self.riding || !pilot {
            self.rudder *= (-dt * 6.4).exp();
        }
        if self.riding && pilot {
            let dir = if self.ship.w < -0.2 { -1. } else { 1. };
            self.rudder += (b - self.rudder) * (1. - (-dt * 6.4).exp());
            let turn = self.rudder * dt * (0.21 + 0.98 * smooth(0.1, 6., self.ship.w.abs())) * dir;
            self.ship.z += turn;
            if self.chase == self.helm.orbit {
                self.yaw += turn;
            }
            let throttle = if a > 0. { 8.9 } else { 5.2 };
            self.ship.w += (a * throttle
                - self.ship.w * (0.34 + 0.016 * self.ship.w.abs() + jump * 2.95))
                * dt;
            self.ship.w = self.ship.w.clamp(-5., 19.);
            self.stride = 0.;
            self.stir = 0.;
        } else if pilot {
            self.ship.w *= (-dt * 1.48).exp()
        }
        if pilot && self.ship.w.abs() > 0.005 {
            let dir = forward(self.ship.z);
            self.helm.drift +=
                (-self.rudder * self.ship.w * 0.112 - self.helm.drift) * (1. - (-dt * 4.8).exp());
            let p = vessel(self).pos()
                + (dir * self.ship.w + dir.cross(Vec3::Y) * self.helm.drift) * dt;
            let hit = p.x.abs() > 780.
                || p.z.abs() > 780.
                || blocks.hull_hits(p, dir, skiff(self).pos())
                || self.contacts(p, dir);
            if !hit {
                self.ship.x = p.x;
                self.ship.y = p.z;
            } else {
                self.ship.w *= -0.16;
            }
            let back = p - dir * 3.11;
            let prev = self.trail[0];
            if self.ship.w > 1.6
                && (prev.w <= 0. || vec2(prev.x - back.x, prev.y - back.z).length() > 1.26)
            {
                self.trail.rotate_right(1);
                self.trail[0] = vec4(back.x, back.z, self.ship.z, 1.);
            }
        }
        if self.riding {
            target = self.seat();
            if self.zoom > 0.3 {
                let center = vessel(self).pos() + Vec3::Y * 1.48;
                let good = blocks.camera(center, target);
                target = good + Vec3::Y * (0.233 * (target - good).length())
            }
        } else if self.city.driver.is_some() {
            target = self.drive_city(dt, blocks);
        } else if self.helm.fly && self.is_owner() {
            self.deck = None;
            self.swim = false;
            self.grounded = false;
            self.duck = 0.;
            self.stir = 0.;
            self.stride = 0.;
            let speed = (6.8 + 7.2 * sprint) * [1., 1.5, 2., 3.][self.helm.speed];
            let wish =
                (a * self.dir() + side * b + Vec3::Y * (jump - down)).clamp_length_max(1.) * speed;
            self.vel = self.vel.lerp(wish, 1. - (-dt * 9.).exp());
            self.feet =
                (self.feet + dt * self.vel).clamp(vec3(-780., -4., -780.), vec3(780., 116., 780.));
            self.feet.y = self
                .feet
                .y
                .max(blocks.surface(self.feet, 0.21, 1.78))
                .max(0.15);
            target = self.feet + Vec3::Y * 1.685;
        } else if self.deck.is_some() {
            target = self.deck_step(dt);
        } else {
            let g = blocks.surface(self.feet, 0.205, 1.79 - self.duck * 0.55);
            let was_swimming = self.swim;
            self.swim = g < -1.16 && self.feet.y < -0.84;
            if was_swimming && !self.swim {
                self.feet.y = self.feet.y.max(g);
            }
            if self.swim && !was_swimming {
                self.fx = 5
            }
            self.duck +=
                ((if self.swim { 0. } else { down }) - self.duck) * (1. - (-dt * 12.).exp());
            let speed = if self.swim {
                2.64 + 1.52 * sprint
            } else {
                (3.36 + 3.21 * sprint) * (1. - self.duck * 0.57)
            };
            let speed = if self.helm.speed > 0 && self.is_owner() {
                speed * [1., 1.5, 2., 3.][self.helm.speed]
            } else {
                speed
            };
            let mut wish = (f * a + side * b).normalize_or_zero() * speed;
            if self.swim {
                let steer = if down + jump > 0. {
                    jump - down
                } else if self.pitch < -0.35 || und {
                    a * self.pitch.sin()
                } else {
                    0.
                };
                wish.y = (steer * speed).min((sea - 1.29 - self.feet.y) * 5.);
                if !und && steer.abs() < 0.01 {
                    wish.y = (sea * 0.6 - 1.284 - self.feet.y) * 6.
                }
                self.vel = self.vel.lerp(wish, 1. - (-dt * 5.1).exp());
            } else {
                wish.y = self.vel.y;
                let rate = if a == 0. && b == 0. {
                    17.2
                } else if self.grounded {
                    13.8
                } else {
                    6.4
                };
                self.vel = self.vel.lerp(wish, 1. - (-dt * rate).exp());
                if self.grounded {
                    self.play.grace = 0.095
                } else {
                    self.play.grace = (self.play.grace - dt).max(0.)
                }
                if jump > 0. && !self.play.latch {
                    self.play.buffer = 0.128
                } else {
                    self.play.buffer = (self.play.buffer - dt).max(0.)
                }
                self.play.latch = jump > 0.;
                if self.play.buffer > 0. && self.play.grace > 0. {
                    self.play.buffer = 0.;
                    self.play.grace = 0.;
                    self.vel.y = 5.3 * self.jump.sqrt();
                    self.grounded = false;
                }
                self.vel.y -= dt * 14.7;
            }
            let mut p = self.feet + self.vel * dt;
            p.x = p.x.clamp(-790., 790.);
            p.z = p.z.clamp(-790., 790.);
            if self.try_land(p) {
                return;
            }
            for (ins, rad, half) in [
                (self.vessel_at(0), 1.27, 2.28),
                (self.vessel_at(1), 1.27, 2.28),
                (self.vessel_at(2), 1.27, 2.28),
                (skiff(self), 0.88, 1.37),
            ] {
                let o = ins.pos();
                if p.y < o.y - 2.12
                    || p.y > o.y + 0.65
                    || (rad > 1. && p.y > o.y + 0.05 && !self.swim)
                {
                    continue;
                }
                let f = ins.tr.z_axis.truncate().normalize();
                let delta = p - o;
                let v = (delta - f * delta.dot(f).clamp(-half, half)) * vec3(1., 0., 1.);
                if v.length_squared() < rad * rad {
                    p += v.normalize_or_zero() * (rad - v.length())
                }
            }
            if city::here(p)
                && self.city.obstruct(p, None, 0.208)
                && !self.city.obstruct(self.feet, None, 0.208)
            {
                p.x = self.feet.x;
                p.z = self.feet.z;
            }
            let y = blocks.walk(self.feet, &mut p, &mut self.vel, self.swim, self.duck);
            self.grounded = !self.swim
                && (p.y <= y + 0.015 || self.grounded && p.y < y + 0.19 && self.vel.y <= 0.);
            if self.grounded {
                p.y = y;
                self.vel.y = 0.;
            }
            if self.swim && p.y < y - 0.97 {
                p.y = y - 0.97;
                self.vel.y = self.vel.y.max(0.)
            }
            let actual = (p - self.feet).xz() / dt.max(0.0001);
            self.feet = p;
            let movement = actual.length().min(speed);
            let initial_pose = !self.play.planted;
            self.play.planted = true;
            let heading = if movement > 0.205 && self.chase && !self.swim && self.play.act == 0 {
                actual.x.atan2(-actual.y)
            } else {
                self.yaw
            };
            if initial_pose {
                self.play.heading = heading;
            }
            let turn = (heading - self.play.heading + PI).rem_euclid(TAU) - PI;
            self.play.heading += turn * (1. - (-dt * 14.).exp());
            self.stride += ((movement / speed).min(1.) - self.stride) * (1. - (-dt * 9.).exp());
            let old = self.step;
            self.step += dt
                * if self.swim {
                    self.stride * 3.76
                } else {
                    movement * (3.26 - 0.79 * sprint)
                };
            if (self.step / PI).floor() > (old / PI).floor()
                && (self.grounded && !self.swim && !und)
            {
                let pos = p + side * 0.105 * self.step.cos().signum();
                self.fx = blocks.footstep(p, sea);
                if matches!(self.fx, audio::SAND | audio::DAMP) {
                    self.tracks[self.count % 24] = vec4(pos.x, pos.z, self.yaw, 1.);
                    self.count += 1
                }
            }
            self.stir = if p.y < 0.24 { self.stride } else { 0. };
            let bob = if self.swim {
                0.
            } else {
                self.bob * self.stride * (2. * self.step).sin() * 0.024
            };
            target = p
                + Vec3::Y * (1.685 - 0.55 * self.duck + bob)
                + side * (self.step.sin() * 0.014 * self.stride);
            if self.transit <= 0. {
                target.y = self.eye.y + (target.y - self.eye.y) * (1. - (-dt * 23.).exp());
            }
            target.y = target.y.max(y + 0.57);
        }
        self.eye = target.lerp(self.from, smooth(0., 1., self.transit))
            + Vec3::Y * (self.transit * PI).sin() * 0.48;
    }
}
