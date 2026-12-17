use super::*;
use gpu::Gpu;
use std::{
    collections::{HashMap, HashSet},
    sync::mpsc::*,
};
// The coarse mesh stays resident. Generate nearby 25 cm patches on one worker,
// then limit main-thread GPU transfers to a single patch per rendered frame.
pub struct Stream {
    queue: SyncSender<(usize, Vec3)>,
    ready: Receiver<(usize, Mesh)>,
    pending: HashSet<usize>,
    pub cache: HashMap<usize, Gpu>,
    pub hidden: HashSet<usize>,
    last: Vec3,
}
impl Stream {
    pub fn new() -> Self {
        let (tx, requests) = sync_channel::<(usize, Vec3)>(16);
        let (loaded, rx) = sync_channel(3);
        std::thread::spawn(move || {
            while let Ok((id, p)) = requests.recv() {
                let m = terrain(p.x - 16., p.z - 16., 0.25, 128);
                if loaded.send((id, m)).is_err() {
                    break;
                }
            }
        });
        Self {
            queue: tx,
            ready: rx,
            pending: HashSet::new(),
            cache: HashMap::new(),
            hidden: HashSet::new(),
            last: Vec3::splat(9999.),
        }
    }
    pub unsafe fn update(&mut self, tiles: &[(Vec3, Gpu)], cam: Vec3, q: usize) {
        let rad = [23., 34., 52., 73., 92.][q];
        let r2 = (rad + 24.) * (rad + 24.);
        self.cache
            .retain(|id, _| tiles[*id].0.distance_squared(cam) < r2);
        if let Ok((i, m)) = self.ready.try_recv() {
            self.pending.remove(&i);
            if tiles[i].0.distance_squared(cam) < r2 {
                self.cache.insert(i, Gpu::new(&m));
            }
        }
        let mut next = Vec::with_capacity(28);
        for (i, (p, _)) in tiles.iter().enumerate() {
            let d = cam.distance_squared(*p);
            if d < rad * rad && !self.cache.contains_key(&i) && !self.pending.contains(&i) {
                next.push((d, i, *p))
            }
        }
        next.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        for (_, i, p) in next {
            if self.queue.try_send((i, p)).is_err() {
                break;
            }
            self.pending.insert(i);
        }
        if self.last.distance_squared(cam) > 2.25 {
            self.last = cam;
            self.hidden.clear();
            // Cull distant ground tiles behind a ridge only when the whole angular
            // footprint lies below the sampled horizon with a vertical safety margin.
            for (i, (p, _)) in tiles.iter().enumerate() {
                let ray = p.xz() - cam.xz();
                let d = ray.length();
                if d < 110. || p.y < -34. {
                    continue;
                }
                let ceil = p.y + 36.;
                let mut hidden = false;
                for len in [29., 47., 71., 99.] {
                    if len + 26. >= d {
                        break;
                    }
                    let k = len / d;
                    let h = cam.y + (ceil - cam.y) * k + 6.;
                    let mid = cam.xz() + ray * k;
                    if height(mid.x, mid.y) <= h {
                        continue;
                    }
                    let side = vec2(-ray.y, ray.x) / d;
                    if [-1., -0.5, 0.5, 1.].iter().all(|&u| {
                        let t = mid + side * (u * (k * 28. + 2.));
                        height(t.x, t.y) > h
                    }) {
                        hidden = true;
                        break;
                    }
                }
                if hidden {
                    self.hidden.insert(i);
                }
            }
        }
    }
}
