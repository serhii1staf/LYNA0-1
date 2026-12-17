use super::*;
use gpu::*;
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Globals {
    vp: Mat4,
    light: Mat4,
    inv: Mat4,
    mirror: Mat4,
    eye: Vec4,
    sun: Vec4,
    screen: Vec4,
    ship: Vec4,
    travel: Vec4,
    settings: Vec4,
    grade: Vec4,
    tracks: [Vec4; 24],
    trail: [Vec4; 24],
    fleet: [Vec4; 3],
}
struct Batch {
    lod: Vec<Gpu>,
    data: Group,
    lists: [Vec<Ins>; 4],
    cells: Vec<(Vec3, f32, usize, usize)>,
}
pub struct Renderer {
    streets: city::Streets,
    district_map: u32,
    solid: u32,
    shadow: u32,
    sea: u32,
    post: u32,
    sky: u32,
    atmos: u32,
    ubo: u32,
    vao: u32,
    stream: stream::Stream,
    terrain: Vec<(Vec3, Gpu)>,
    groups: Vec<Batch>,
    ocean: [Gpu; 2],
    smap: Target,
    mirror: Target,
    skymap: Target,
    opaque: Target,
    frame: Target,
    fence: gl::types::GLsync,
    cached_light: Mat4,
    last_sun: Vec3,
    pub menu: u32,
    pub blocks: collision::Field,
    pub dynamic: Gpu,
    pub items: Gpu,
    pub glass: Gpu,
    steering: Gpu,
    pier: Gpu,
    boats: usize,
    extras: gpu::Gpu,
    near_boats: usize,
    pub actor: Gpu,
    pub peers: [net::Actor; 14],
    pub parts: [Gpu; 3],
}
pub fn in_view(vp: Mat4, p: Vec3, r: f32) -> bool {
    let c = vp * p.extend(1.);
    c.w >= -r && c.x.abs() <= c.w + r * 2.3 && c.y.abs() <= c.w + r * 3.
}
impl Renderer {
    pub unsafe fn new() -> Self {
        init();
        let worker = std::thread::spawn(World::make);
        let mut vao = 0;
        gl::GenVertexArrays(1, &mut vao);
        gl::BindVertexArray(vao);
        let mut ubo = 0;
        gl::GenBuffers(1, &mut ubo);
        gl::BindBuffer(gl::UNIFORM_BUFFER, ubo);
        gl::BindBufferBase(gl::UNIFORM_BUFFER, 0, ubo);
        let v = include_str!("../glsl/vert.glsl");
        let q = include_str!("../glsl/quad.glsl");
        let solid = program(v, include_str!("../glsl/solid.glsl"));
        let shadow = program(v, include_str!("../glsl/shadow.glsl"));
        let sky = program(q, include_str!("../glsl/sky.glsl"));
        let atmos = program(q, include_str!("../glsl/atmos.glsl"));
        let sea = program(
            include_str!("../glsl/seaV.glsl"),
            include_str!("../glsl/sea.glsl"),
        );
        let post = program(q, include_str!("../glsl/post.glsl"));
        materials();
        let menu = texture(11, gl::TEXTURE_2D, false, false);
        let mut terrainlist = vec![];
        for i in -25i32..=24 {
            for j in -25i32..=24 {
                let x = i as f32 * 32.;
                let z = j as f32 * 32.;
                let p = level(vec3(x + 16., 0., z + 16.));
                let ct = if (p - city::O).xz().abs().max_element() < 190. {
                    32
                } else if p.y < -37. {
                    3
                } else if p.distance(vec3(-118., 0., 0.)) < 227. {
                    48
                } else {
                    16
                };
                let m = terrain(x, z, 32. / ct as f32, ct);
                terrainlist.push((p, Gpu::new(&m)));
            }
        }
        let w = worker.join().unwrap();
        let neighborhood = riviera::district_map(&w);
        let district_map = texture(15, gl::TEXTURE_2D, true, false);
        gl::TexImage2D(
            gl::TEXTURE_2D,
            0,
            gl::RG8 as _,
            768,
            768,
            0,
            gl::RG,
            gl::UNSIGNED_BYTE,
            neighborhood.as_ptr() as _,
        );
        gl::GenerateMipmap(gl::TEXTURE_2D);
        let ao = details::occlusion(&w);
        texture(13, gl::TEXTURE_2D, true, false);
        gl::TexImage2D(
            gl::TEXTURE_2D,
            0,
            gl::R8 as _,
            2048,
            2048,
            0,
            gl::RED,
            gl::UNSIGNED_BYTE,
            ao.as_ptr() as _,
        );
        gl::GenerateMipmap(gl::TEXTURE_2D);
        let mut groups: Vec<Batch> = w
            .groups
            .into_iter()
            .map(|mut data| {
                log(&format!("group {} count {}", data.kind, data.items.len()));
                let lod = data.lod.iter().map(|m| Gpu::new(m)).collect();
                data.lod.clear();
                let key = |a: &Ins| {
                    (
                        (a.pos().x / 36.).floor() as i32,
                        (a.pos().z / 36.).floor() as i32,
                    )
                };
                data.items.sort_unstable_by_key(key);
                let mut cells = vec![];
                let mut start = 0;
                while start < data.items.len() {
                    let first = &data.items[start];
                    let mut j = start;
                    let mut radius: f32 = 0.;
                    while j < data.items.len() && key(&data.items[j]) == key(first) {
                        radius = radius.max(data.items[j].pos().distance(first.pos()));
                        j += 1;
                    }
                    cells.push((first.pos(), radius, start, j));
                    start = j;
                }
                Batch {
                    lod,
                    data,
                    lists: Default::default(),
                    cells,
                }
            })
            .collect();
        // Opaque facades and roads hide much of the more costly foliage and terrain.
        groups.sort_by_key(|b| b.data.kind != 19);
        gl::ClearColor(0., 0., 0., 0.);
        Self {
            district_map,
            streets: city::Streets::new(),
            fence: std::ptr::null_mut(),
            cached_light: Mat4::ZERO,
            last_sun: Vec3::ZERO,
            solid,
            shadow,
            sky,
            atmos,
            sea,
            post,
            vao,
            ubo,
            menu,
            blocks: w.blocks,
            groups,
            stream: stream::Stream::new(),
            terrain: terrainlist,
            ocean: [Gpu::new(&ocean(160)), Gpu::new(&ocean(368))],
            smap: Target::new(2048, 2048, true),
            skymap: Target::new(1024, 256, false),
            mirror: Target::new(640, 360, false),
            opaque: Target::new(1280, 720, false),
            frame: Target::new(1280, 720, false),
            items: Gpu::new(&Mesh::default()),
            dynamic: Gpu::new(&Mesh::default()),
            glass: Gpu::new(&glass()),
            steering: Gpu::new(&steering_wheel()),
            pier: Gpu::new(&mesh::with_lod(true, harbor::pier_model)),
            boats: 0,
            extras: Gpu::new(&mesh::with_lod(true, || hull(true))),
            near_boats: 0,
            actor: Gpu::new(&Mesh::default()),
            peers: std::array::from_fn(|_| net::Actor::new()),
            parts: [
                Gpu::new(&hull(true)),
                Gpu::new(&hull(false)),
                Gpu::new(&Mesh::default()),
            ],
        }
    }
    unsafe fn globals(&self, g: &Globals) {
        gl::BindBuffer(gl::UNIFORM_BUFFER, self.ubo);
        gl::BufferData(
            gl::UNIFORM_BUFFER,
            std::mem::size_of::<Globals>() as _,
            g as *const _ as _,
            gl::STREAM_DRAW,
        );
    }
    unsafe fn quad(&self, prog: u32) {
        gl::BindVertexArray(self.vao);
        gl::UseProgram(prog);
        gl::DrawArrays(gl::TRIANGLES, 0, 3)
    }
    unsafe fn draw_world(&mut self, g: &Globals, pass: i32, eye: Vec3) {
        self.globals(g);
        gl::UseProgram(if pass == 2 { self.shadow } else { self.solid });
        let urban = city::here(eye);
        if urban {
            self.streets.draw();
        } else {
            self.draw_ground(g, pass, eye);
        }
        self.draw_batches(g, pass, eye);
        if urban {
            self.draw_ground(g, pass, eye);
        }
    }
    unsafe fn draw_ground(&self, g: &Globals, pass: i32, eye: Vec3) {
        for (index, (p, m)) in self.terrain.iter().enumerate() {
            if pass == 0 && self.stream.hidden.contains(&index) {
                continue;
            }
            let m = if pass == 0 {
                self.stream.cache.get(&index).unwrap_or(m)
            } else {
                m
            };
            if g.settings.x < 0.5 && p.y < -8. && p.distance_squared(eye) > 100. * 100. {
                continue;
            }
            if p.y < -34. && p.distance_squared(eye) > 135. * 135. {
                continue;
            }
            if pass == 1 && p.y < -11. {
                continue;
            }
            if if pass == 2 {
                p.distance_squared(eye) < 82. * 82.
            } else {
                in_view(g.vp, *p, 30.)
            } {
                m.draw(1)
            }
        }
    }
    unsafe fn draw_batches(&mut self, g: &Globals, pass: i32, eye: Vec3) {
        let q = g.settings.x;
        for b in &mut self.groups {
            let kind = b.data.kind;
            if q < 0.5 && pass == 2 && (3..=7).contains(&kind) {
                continue;
            }
            if pass == 1 && (kind >= 3 && kind <= 7) {
                continue;
            }
            let range = (b.data.cutoff * g.travel.z.abs() * (0.76 + q * 0.15)).min(if pass == 2 {
                if eye.x > 267. && q > 0. {
                    91.
                } else {
                    59.
                }
            } else if pass == 1 {
                155.
            } else {
                700.
            });
            let threshold = if kind == -4 {
                [16., 44.]
            } else if kind == 19 {
                [42., 102.]
            } else if kind == 12 {
                [12., 28.]
            } else if (13..=15).contains(&kind) {
                [38., 79.]
            } else if kind == 1 {
                [34., 84.]
            } else if kind == 2 {
                [14., 55.]
            } else if kind == 6 {
                [6., 50.]
            } else {
                [9., 30.]
            };
            for v in &mut b.lists {
                v.clear()
            }
            for &(center, radius, i, j) in &b.cells {
                if center.distance_squared(eye) > (range + radius + 9.).powi(2) {
                    continue;
                }
                for &item in &b.data.items[i..j] {
                    let mut item = item;
                    if kind == 9 || kind == 11 || kind >= 20 {
                        if pass == 1 || eye.y > 9. || item.pos().distance_squared(eye) > 5200. {
                            continue;
                        }
                    }
                    if (kind == 10 || kind >= 20) && item.pos().distance_squared(eye) < 5200. {
                        item = reef::animate(kind, item, eye, g.eye.w)
                    }
                    let p = item.pos();
                    if (16..=18).contains(&kind) && eye.distance_squared(p) < 36. {
                        let a = eye - p;
                        item.tr = Mat4::from_rotation_translation(
                            Quat::from_rotation_y((-a.x).atan2(-a.z)),
                            p,
                        );
                    }
                    let d = p.distance_squared(eye);
                    if pass != 0 && kind == -4 && d > 36. * 36. {
                        continue;
                    }
                    if d > range * range {
                        continue;
                    }
                    let size = b.data.size * item.tr.y_axis.truncate().length();
                    if d > sqf(size * if pass == 0 { 102. } else { 36. })
                        || pass == 1 && p.y < -size
                    {
                        continue;
                    }
                    if pass != 2 && !in_view(g.vp, p, size) {
                        continue;
                    }
                    let df = d.sqrt() / (if q < 0.5 { 0.54 } else { 0.68 } + q * 0.175);
                    let mut l = if df < threshold[0] {
                        0
                    } else if df < threshold[1] {
                        1
                    } else {
                        2
                    };
                    if pass != 0 {
                        l += if kind == 19 && d > 22. * 22. { 2 } else { 1 }
                    }
                    if kind == 1 && df > 145. {
                        l = 3;
                    }
                    l = l.min(b.lod.len() - 1);
                    b.lists[l].push(item);
                }
            }
            for (l, m) in b.lod.iter().enumerate() {
                let items = &b.lists[l];
                if !items.is_empty() {
                    m.set(items);
                    m.draw(items.len())
                }
            }
        }
        if pass == 0 {
            self.dynamic.draw(1);
        }
        self.items.draw(1);
        if !city::here(eye) {
            self.streets.draw();
        }
        if in_view(g.vp, vec3(2., 0., -12.), 12.) {
            self.pier.draw(1)
        }
        if pass == 0 {
            self.parts[0].draw(self.near_boats);
            self.extras.draw(self.boats - self.near_boats)
        } else {
            self.extras.draw(self.boats)
        }
        self.steering.draw(self.boats);
        self.parts[1].draw(1);
        for a in &self.peers {
            a.draw(g.vp)
        }
        if pass == 0 && g.travel.z > 0. {
            self.actor.draw(1)
        } else {
            self.parts[2].draw(1)
        }
    }
    pub unsafe fn paint(&mut self, s: &Game, w: i32, h: i32, frame: u32) {
        let (rw, rh) = ((w as f32 * s.scale) as i32, (h as f32 * s.scale) as i32);
        let mut model;
        let preview = s.pause && s.page == 3;
        let s = if preview {
            model = Game::new();
            model.quality = s.quality;
            model.scale = s.scale;
            model.time = s.time;
            model.avatar = s.avatar;
            model.hour = 16.3;
            model.cine = s.cine;
            model.heat = s.heat;
            model.color = s.color;
            model.yaw = PI * 0.5
                + if s.avatar == 10 {
                    1.14
                } else {
                    0.396 + 0.165 * (s.time * 0.62).sin()
                };
            model.chase = true;
            model.zoom = 1.;
            model.pause = true;
            model.page = 3;
            model.blend = s.blend;
            &model
        } else {
            s
        };
        let q = s.quality;
        if !self.fence.is_null() {
            gl::ClientWaitSync(self.fence, gl::SYNC_FLUSH_COMMANDS_BIT, 22_000_000);
            gl::DeleteSync(self.fence);
            self.fence = std::ptr::null_mut();
        }
        self.stream.update(&self.terrain, s.eye, q);
        if (self.frame.w, self.frame.h) != (rw, rh) {
            self.frame = Target::new(rw, rh, false);
            self.opaque = Target::new(rw, rh, false);
        }
        let size = [768, 1536, 2048, 3072, 3584][q];
        if self.smap.w != size {
            self.cached_light = Mat4::ZERO;
            self.smap = Target::new(size, size, true)
        }
        let mw = [384, 512, 800, 1024, 1280][q];
        if self.mirror.w != mw {
            self.mirror = Target::new(mw, mw * 9 / 16, false)
        }
        self.items.upload(&play::objects(s));
        bind(15, self.district_map);
        self.streets.update(s);
        self.dynamic.upload(&details::activity(s));
        let mut boats = [Ins::at(Vec3::ZERO); 3];
        self.boats = 0;
        for i in 0..3 {
            let mut b = s.vessel_at(i);
            if i != s.net.slot && b.pos().distance_squared(s.eye) > 245. * 245. {
                continue;
            }
            b.color.w = 1. + i as f32;
            boats[self.boats] = b;
            self.boats += 1;
        }
        self.glass.set(&boats[..self.boats]);
        let wheels = boats.map(|mut b| {
            let slot = (b.color.w as usize).saturating_sub(1);
            b.tr *= helm_frame(s.steering(slot));
            b
        });
        self.steering.set(&wheels[..self.boats]);
        boats[..self.boats].sort_by(|a, b| {
            a.pos()
                .distance_squared(s.eye)
                .total_cmp(&b.pos().distance_squared(s.eye))
        });
        self.near_boats = boats[..self.boats]
            .iter()
            .take_while(|o| o.pos().distance_squared(s.eye) < 12. * 12.)
            .count()
            .min(1);
        self.parts[0].set(&boats[..self.near_boats]);
        self.extras.set(&boats[..self.boats]);
        self.parts[1].set(&[skiff(s)]);
        for (idx, a) in self.peers.iter_mut().enumerate() {
            a.update(s, s.net.others.get(idx))
        }
        let outside = s.zoom > if s.riding { 0.11 } else { 0.17 };
        if !outside || s.transit > 0. {
            self.actor.upload(&if s.transit > 0.0 {
                Mesh::default()
            } else {
                body(s, false)
            });
        }
        self.parts[2].upload(&mesh::with_lod(!outside && !preview, || body(s, true)));
        let mut dir = if preview {
            vec3(-1., -0.048, 0.).normalize()
        } else {
            s.dir()
        };
        let eye = if preview {
            s.eye + vec3(2.38, -0.423, 1.09)
        } else if let Some(i) = s.city.driver {
            let center = s.city.cars[i].pos + Vec3::Y * 1.45;
            let chase = self
                .blocks
                .camera(center, center - dir * 6.8 + Vec3::Y * 1.81);
            s.eye.lerp(chase, s.zoom.min(1.))
        } else if s.city.gun > 0 && s.zoom > 0. {
            self.blocks.camera(
                s.eye,
                s.eye
                    + (-dir * 2.83 + forward(s.yaw).cross(Vec3::Y) * 0.657 + Vec3::Y * 0.22)
                        * s.zoom,
            )
        } else if s.zoom > 0. && !s.riding {
            self.blocks.camera(
                s.eye,
                s.eye + (-dir * 3.64 + Vec3::Y * (if s.swim { 0. } else { 0.36 })) * s.zoom,
            )
        } else {
            s.eye
        };
        if s.city.driver.is_some() {
            dir = (dir - Vec3::Y * 0.174 * s.zoom).normalize();
        } else if s.city.gun > 0 && s.zoom > 0. {
            dir = (s.eye + dir * 14. - eye).normalize();
        } else if s.zoom > 0. && !s.riding && !preview {
            dir = (dir - Vec3::Y * smooth(0., 0.72, s.zoom) * if s.swim { 0.092 } else { 0.27 })
                .normalize()
        }
        let proj = Mat4::perspective_rh_gl(
            if s.city.aim && s.city.gun > 0 {
                s.fov * 0.715
            } else {
                s.fov
            },
            w as f32 / h as f32,
            0.055,
            1000.,
        );
        let vp = proj * Mat4::look_to_rh(eye, dir, Vec3::Y);
        let flip = vec3(1., -1., 1.);
        let mirror = proj * Mat4::look_to_rh(eye * flip, dir * flip, Vec3::Y);
        let (sun, day) = s.sun();
        let radius = if eye.x > 267. && q > 0 {
            if q >= 2 {
                67.
            } else {
                52.
            }
        } else {
            41.
        };
        let sm = Mat4::orthographic_rh_gl(-radius, radius, -radius, radius, 0.1, 205.);
        let lm = sm * Mat4::look_to_rh(sun * 101., -sun, Vec3::Y);
        let off = lm.transform_point3(eye);
        let steps = size as f32 * 0.5;
        let refresh = q >= 2
            || frame % (if q == 0 { 3 } else { 2 }) == 0
            || self.cached_light == Mat4::ZERO
            || self.cached_light.transform_point3(eye).abs().max_element() > 0.95;
        if refresh {
            self.cached_light = Mat4::from_translation(vec3(
                -(off.x * steps).round() / steps,
                -(off.y * steps).round() / steps,
                0.5 - off.z,
            )) * lm;
        }
        let light = self.cached_light;
        let mut g = Globals {
            grade: vec4(if s.cine { 1. } else { 0. }, s.color, s.heat, 0.),
            tracks: s.tracks,
            trail: s.trail,
            fleet: std::array::from_fn(|i| s.ship_at(i)),
            vp,
            inv: vp.inverse(),
            mirror,
            light,
            eye: eye.extend(s.time),
            sun: sun.extend(day),
            screen: vec4(
                rw as f32,
                rh as f32,
                0.,
                if eye.y < wave(eye, s.time) { 1. } else { 0. },
            ),
            ship: s.ship,
            travel: vec4(
                s.eye.x,
                s.eye.z,
                if outside && s.transit <= 0. {
                    -s.distance
                } else {
                    s.distance
                },
                s.stir,
            ),
            settings: vec4(
                q as f32,
                s.exposure,
                s.blend,
                if preview {
                    2.
                } else if !s.pause && s.has_overlay() {
                    1.
                } else {
                    0.
                },
            ),
        };
        gl::Enable(gl::DEPTH_TEST);
        gl::DepthMask(1);
        if frame == 0
            || (frame % 9 == 0 && !s.pause)
            || sun.distance_squared(self.last_sun) > 0.00001
        {
            self.last_sun = sun;
            self.skymap.start();
            self.globals(&g);
            self.quad(self.atmos);
            bind(12, self.skymap.c);
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_S, gl::REPEAT as _);
        }
        bind(12, self.skymap.c);
        bind(11, self.menu);
        if refresh {
            self.smap.start();
            let mut sh = g;
            sh.vp = light;
            sh.screen.z = 2.;
            gl::Enable(gl::POLYGON_OFFSET_FILL);
            gl::PolygonOffset(1.7, 1.6);
            self.draw_world(&sh, 2, eye);
            gl::Disable(gl::POLYGON_OFFSET_FILL);
        }
        bind(5, self.smap.z);
        if g.screen.w < 0.5 && q > 0 {
            self.mirror.start();
            let mut r = g;
            r.vp = mirror;
            r.inv = mirror.inverse();
            r.eye = (eye * flip).extend(s.time);
            r.screen.z = 1.;
            self.draw_world(&r, 1, eye);
        }
        bind(6, self.mirror.c);
        self.opaque.start();
        if self.near_boats > 0 && self.boats > 1 {
            self.extras.set(&boats[self.near_boats..self.boats]);
        }
        self.draw_world(&g, 0, eye);
        self.quad(self.sky);
        self.frame.start();
        gl::BindFramebuffer(gl::READ_FRAMEBUFFER, self.opaque.id);
        gl::BlitFramebuffer(
            0,
            0,
            rw,
            rh,
            0,
            0,
            rw,
            rh,
            gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT,
            gl::NEAREST,
        );
        bind(7, self.opaque.c);
        bind(8, self.opaque.z);
        gl::UseProgram(self.sea);
        self.ocean[if q >= 2 { 1 } else { 0 }].draw(1);
        gl::UseProgram(self.solid);
        gl::Enable(gl::BLEND);
        gl::BlendFunc(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA);
        gl::DepthMask(gl::FALSE);
        self.glass.draw(self.boats);
        gl::DepthMask(gl::TRUE);
        gl::Disable(gl::BLEND);
        gl::BindFramebuffer(gl::FRAMEBUFFER, 0);
        gl::Viewport(0, 0, w, h);
        gl::Disable(gl::DEPTH_TEST);
        bind(9, self.frame.c);
        bind(10, self.frame.z);
        g.screen.z = 3.;
        self.globals(&g);
        self.quad(self.post);
        if q == 0 {
            self.fence = gl::FenceSync(gl::SYNC_GPU_COMMANDS_COMPLETE, 0);
        }
        let err = gl::GetError();
        if err != 0 && frame < 8 {
            log(&format!("GL error {}", err))
        }
    }
}
fn sqf(x: f32) -> f32 {
    x * x
}
