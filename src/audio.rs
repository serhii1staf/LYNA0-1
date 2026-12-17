use super::*;
use std::{
    ffi::c_void,
    ptr::null_mut,
    sync::mpsc::{sync_channel, SyncSender, TryRecvError},
    time::Duration,
};
#[repr(C)]
struct Format {
    tag: u16,
    ch: u16,
    hz: u32,
    bytes: u32,
    align: u16,
    bits: u16,
    extra: u16,
}
#[repr(C)]
#[derive(Default)]
struct Header {
    data: *mut i16,
    len: u32,
    recorded: u32,
    user: usize,
    flags: u32,
    loops: u32,
    next: *mut c_void,
    res: usize,
}
#[link(name = "winmm")]
extern "system" {
    fn waveOutOpen(
        h: *mut usize,
        id: u32,
        f: *const Format,
        cb: usize,
        ctx: usize,
        flags: u32,
    ) -> u32;
    fn waveOutPrepareHeader(h: usize, p: *mut Header, n: u32) -> u32;
    fn waveOutWrite(h: usize, p: *mut Header, n: u32) -> u32;
    fn waveOutReset(h: usize) -> u32;
    fn waveOutUnprepareHeader(h: usize, p: *mut Header, n: u32) -> u32;
    fn waveOutClose(h: usize) -> u32;
}
#[derive(Default, Clone, Copy)]
pub struct State {
    surf: f32,
    wind: f32,
    depth: f32,
    pan: f32,
    volume: f32,
    motor: f32,
    rpm: f32,
    pub(crate) step: usize,
    thrust: f32,
}
pub fn listener(g: &Game) -> State {
    let h = ground(g.eye);
    let d = if g.riding {
        0.
    } else {
        g.eye.distance(vessel(g).pos())
    };
    let mut nearby = 0.;
    for i in 0..3 {
        if i != g.net.slot {
            let b = g.ship_at(i);
            nearby += smooth(0.24, 8., b.w.abs())
                * (1. - smooth(4., 56., b.xy().distance(g.eye.xz())))
                * 0.38;
        }
    }
    let shore = vec3(
        height(g.eye.x - 3., g.eye.z) - height(g.eye.x + 3., g.eye.z),
        0.,
        height(g.eye.x, g.eye.z - 3.) - height(g.eye.x, g.eye.z + 3.),
    )
    .normalize_or_zero();
    State {
        surf: (-0.156 * h.abs()).exp(),
        wind: smooth(0.24, 3., h),
        depth: g.wet,
        pan: shore.dot(forward(g.yaw).cross(Vec3::Y)) * 0.54,
        volume: g.volume
            * if !g.focus {
                0.
            } else if g.pause {
                0.23
            } else {
                1.
            },
        motor: (if g.riding {
            1.
        } else {
            smooth(0.5, 5., g.ship.w.abs())
        }) / (1. + 0.07 * d)
            + nearby,
        rpm: g.ship.w.abs(),
        step: if g.under() || ((g.swim || g.riding || g.helm.fly) && g.fx < 9) {
            0
        } else {
            g.fx
        },
        thrust: if g.swim { g.stride } else { 0. },
    }
}
pub fn start() -> SyncSender<State> {
    let (tx, rx) = sync_channel::<State>(8);
    std::thread::spawn(move || unsafe {
        let bytes = read("tide.pcm");
        let tide: Vec<f32> = bytes
            .chunks_exact(2)
            .map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.)
            .collect();
        let mut h = 0usize;
        let fmt = Format {
            tag: 1,
            ch: 2,
            hz: 48000,
            bytes: 192000,
            align: 4,
            bits: 16,
            extra: 0,
        };
        let result = waveOutOpen(&mut h, u32::MAX, &fmt, 0, 0, 0);
        if result != 0 {
            log(&format!("waveOut unavailable {result}"));
            return;
        }
        log("Stereo PCM 48000 Hz");
        let mut blocks = [[0i16; 1536]; 4];
        let mut headers: [Header; 4] = Default::default();
        let sz = std::mem::size_of::<Header>() as u32;
        for j in 0..4 {
            headers[j].data = blocks[j].as_mut_ptr();
            headers[j].len = 3072;
            headers[j].next = null_mut();
            waveOutPrepareHeader(h, &mut headers[j], sz);
        }
        let mut s = State::default();
        let mut r = Dice(167);
        let mut i = 0usize;
        let mut j = 0usize;
        let mut noise = 0.;
        let mut low = 0.;
        let mut bass = 0.;
        let mut vol = 0.;
        let mut phase = 0f32;
        let mut click = 0f32;
        let mut typ = 0usize;
        let mut motor = 0.;
        let mut rev = 0.;
        let mut bird = 0f32;
        'outer: loop {
            if i >= 3072 && std::ptr::read_volatile(&headers[j].flags) & 1 == 0 {
                std::thread::sleep(Duration::from_millis(3));
                continue;
            }
            loop {
                match rx.try_recv() {
                    Ok(st) => {
                        s = st;
                        if st.depth > 0.08 || st.thrust > 0.01 {
                            click = 0.;
                            typ = 0;
                        } else if st.step != 0 {
                            typ = st.step;
                            click = 1.
                        }
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(_) => break 'outer,
                }
            }
            for pair in blocks[j].chunks_exact_mut(2) {
                let t = i as f32 / 48000.;
                let w = r.unit() - 0.5;
                noise += 0.236 * (w - noise);
                low += 0.019 * (w - low);
                bass += 0.0033 * (w - bass);
                vol += (s.volume - vol) * 0.0013;
                motor += (s.motor - motor) * 0.001;
                rev += (s.rpm - rev) * 0.001;
                phase = (phase + TAU * (44. + rev * 5.6) / 48000.) % TAU;
                let engine = motor
                    * (phase.sin() * 0.067
                        + (0.18 * phase.sin() + phase * 2.).sin() * 0.029
                        + (phase * 4.).cos() * 0.012
                        + (low * 0.56 + noise * 0.23) * (0.086 + 0.015 * rev)
                        + bass * (0.95 + rev * 0.039));
                let mut surface = (noise * 0.11 + low * 0.67)
                    * (0.61 + s.wind * 0.52)
                    * (0.88 + 0.19 * (t * 1.47).sin())
                    + engine;
                let chirp = t % 18.71;
                let birdt = chirp % 0.36;
                bird = (bird + TAU / 48000. * (1720. + 1145. * (birdt * 14.).sin() + chirp * 130.))
                    % TAU;
                if chirp < 1.03 {
                    surface += bird.sin()
                        * (1. - smooth(0.03, 0.24, birdt))
                        * smooth(0., 0.046, birdt)
                        * (0.006 + s.wind * 0.018)
                }
                let gull = (t + 5.) % 27.32;
                if gull < 1.48 {
                    surface += ((gull * 1010. + (gull * 6.).sin() * 29.) * TAU).sin()
                        * 0.018
                        * (gull * 2.13).sin()
                        * s.surf
                }
                let foot = match typ {
                    1 => noise * 0.55 + low * 2.,
                    2 => noise * 0.28 + low * 2.6,
                    3 => noise * 0.9 + low,
                    4 => w * 0.26 + noise * 0.9,
                    9 => low * 1.71 * (1. - click) + noise * 0.215,
                    10 => (t * TAU * 659.).sin() * 0.137 + (t * TAU * 988.).sin() * 0.074,
                    11 => bass * 2.18 + low * 2.3 + noise * 0.44 * click,
                    _ => noise * 0.56 + low * 3.2,
                };
                let under = (bass * 3.24 + low * 0.26 + engine * 0.33 + s.thrust * low * 1.52)
                    * (1. + 0.16 * (t * 2.28).sin());
                for c in 0..2 {
                    let surf = tide[(i * 2 + c) % tide.len()]
                        * s.surf
                        * (if c == 0 { 1. - s.pan } else { 1. + s.pan });
                    let signal = (surface + surf) * (1. - s.depth)
                        + under * s.depth
                        + foot * click * (1. - click) * 2.93 * (1. - s.depth).powi(3)
                        + s.thrust * (0.18 + 0.13 * (t * 3.26).cos()) * (low * 2.4 + bass * 1.9);
                    pair[c] = (signal * vol * 25000.).clamp(-32760., 32760.) as i16;
                }
                click *= if typ > 4 { 0.99982 } else { 0.99958 };
                i += 1;
            }
            if waveOutWrite(h, &mut headers[j], sz) != 0 {
                break;
            }
            j = (j + 1) % 4;
        }
        waveOutReset(h);
        for header in &mut headers {
            waveOutUnprepareHeader(h, header, sz);
        }
        waveOutClose(h);
    });
    tx
}
