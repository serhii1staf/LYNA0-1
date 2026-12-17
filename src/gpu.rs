use super::*;
use std::{
    ffi::{c_void, CStr, CString},
    mem::size_of_val,
    ptr::null,
};
#[link(name = "opengl32")]
extern "system" {
    fn wglGetProcAddress(s: *const i8) -> *const c_void;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleA(s: *const i8) -> isize;
    fn GetProcAddress(m: isize, p: *const i8) -> *const c_void;
}
pub unsafe fn init() {
    gl::load_with(|s| {
        let name = CString::new(s).unwrap();
        let mut p = wglGetProcAddress(name.as_ptr());
        if p.is_null() {
            p = GetProcAddress(GetModuleHandleA(c"opengl32.dll".as_ptr()), name.as_ptr())
        }
        p
    });
    for k in [gl::VERSION, gl::RENDERER] {
        log(&CStr::from_ptr(gl::GetString(k) as _).to_string_lossy())
    }
    gl::PixelStorei(gl::UNPACK_ALIGNMENT, 1);
    gl::PixelStorei(gl::PACK_ALIGNMENT, 1);
    gl::Enable(gl::DEPTH_TEST);
    gl::DepthFunc(gl::LEQUAL);
}
pub unsafe fn program(vert: &str, frag: &str) -> u32 {
    let p = gl::CreateProgram();
    let mut buf = [0i8; 4096];
    for (stage, src) in [(gl::VERTEX_SHADER, vert), (gl::FRAGMENT_SHADER, frag)] {
        let sh = gl::CreateShader(stage);
        let s = CString::new(format!(
            "#version 430 core\n{}\n{}",
            include_str!("../glsl/common.glsl"),
            src
        ))
        .unwrap();
        gl::ShaderSource(sh, 1, &s.as_ptr(), null());
        gl::CompileShader(sh);
        let mut ok = 0;
        gl::GetShaderiv(sh, gl::COMPILE_STATUS, &mut ok);
        if ok == 0 {
            gl::GetShaderInfoLog(sh, 4096, std::ptr::null_mut(), buf.as_mut_ptr());
            panic!(
                "GLSL {} {:?}",
                &src[..32.min(src.len())],
                CStr::from_ptr(buf.as_ptr())
            )
        }
        gl::AttachShader(p, sh);
        gl::DeleteShader(sh)
    }
    gl::LinkProgram(p);
    let mut ok = 0;
    gl::GetProgramiv(p, gl::LINK_STATUS, &mut ok);
    if ok == 0 {
        gl::GetProgramInfoLog(p, 4096, std::ptr::null_mut(), buf.as_mut_ptr());
        panic!("link {:?}", CStr::from_ptr(buf.as_ptr()))
    }
    p
}
pub unsafe fn bind(i: u32, t: u32) {
    gl::ActiveTexture(gl::TEXTURE0 + i);
    gl::BindTexture(gl::TEXTURE_2D, t)
}
pub unsafe fn texture(unit: u32, target: u32, mip: bool, repeat: bool) -> u32 {
    let mut t = 0;
    gl::GenTextures(1, &mut t);
    gl::ActiveTexture(gl::TEXTURE0 + unit);
    gl::BindTexture(target, t);
    for p in [gl::TEXTURE_WRAP_S, gl::TEXTURE_WRAP_T, gl::TEXTURE_WRAP_R] {
        gl::TexParameteri(
            target,
            p,
            if repeat {
                gl::REPEAT
            } else {
                gl::CLAMP_TO_EDGE
            } as i32,
        )
    }
    gl::TexParameteri(
        target,
        gl::TEXTURE_MIN_FILTER,
        if mip {
            gl::LINEAR_MIPMAP_LINEAR
        } else {
            gl::LINEAR
        } as i32,
    );
    gl::TexParameteri(target, gl::TEXTURE_MAG_FILTER, gl::LINEAR as i32);
    t
}
pub unsafe fn materials() {
    for (u, n) in [(0, "albedo.bc"), (1, "surface.bc")] {
        let bytes = read(n);
        let t = gl::TEXTURE_2D_ARRAY;
        texture(u, t, true, true);
        gl::TexParameterf(t, 0x84FE, 4.);
        gl::TexStorage3D(t, 10, 0x8e8c, 2048, 2048, 12);
        let mut off = 0;
        for layer in 0..12 {
            for l in 0..10 {
                let h = 2048 >> l;
                let size = h * h;
                gl::CompressedTexSubImage3D(
                    t,
                    l,
                    0,
                    0,
                    layer,
                    h,
                    h,
                    1,
                    0x8e8c,
                    size,
                    bytes[off..].as_ptr() as _,
                );
                off += size as usize;
            }
        }
        assert_eq!(off, bytes.len());
    }
    let t = gl::TEXTURE_2D;
    texture(2, t, true, true);
    gl::TexImage2D(
        t,
        0,
        gl::RGBA8 as _,
        1024,
        1024,
        0,
        gl::RGBA,
        gl::UNSIGNED_BYTE,
        read("ripple.rgba").as_ptr() as _,
    );
    gl::GenerateMipmap(t);
    texture(3, t, true, true);
    gl::TexParameteri(t, gl::TEXTURE_WRAP_T, gl::CLAMP_TO_EDGE as _);
    gl::TexImage2D(
        t,
        0,
        gl::RGBA16F as _,
        4096,
        1024,
        0,
        gl::RGB,
        gl::HALF_FLOAT,
        read("sky.rgb").as_ptr() as _,
    );
    gl::GenerateMipmap(t);
    texture(14, t, true, true);
    gl::TexParameteri(t, gl::TEXTURE_WRAP_T, gl::CLAMP_TO_EDGE as _);
    gl::TexImage2D(
        t,
        0,
        gl::RGBA16F as _,
        4096,
        1024,
        0,
        gl::RGB,
        gl::HALF_FLOAT,
        read("dusk.rgb").as_ptr() as _,
    );
    gl::GenerateMipmap(t);
    texture(4, gl::TEXTURE_3D, true, true);
    gl::TexImage3D(
        gl::TEXTURE_3D,
        0,
        gl::R8 as _,
        96,
        96,
        96,
        0,
        gl::RED,
        gl::UNSIGNED_BYTE,
        read("noise.r").as_ptr() as _,
    );
    gl::GenerateMipmap(gl::TEXTURE_3D);
}
pub struct Gpu {
    vao: u32,
    vbo: u32,
    ibo: u32,
    ins: u32,
    len: i32,
}
impl Gpu {
    pub unsafe fn new(m: &Mesh) -> Self {
        let (mut vao, mut vbo, mut ibo, mut ins) = (0, 0, 0, 0);
        gl::GenVertexArrays(1, &mut vao);
        gl::BindVertexArray(vao);
        gl::GenBuffers(1, &mut vbo);
        gl::GenBuffers(1, &mut ibo);
        gl::GenBuffers(1, &mut ins);
        gl::BindBuffer(gl::ARRAY_BUFFER, vbo);
        for (i, n, o) in [(0, 3, 0), (1, 3, 12), (2, 2, 24), (3, 4, 32)] {
            gl::EnableVertexAttribArray(i);
            gl::VertexAttribPointer(i, n, gl::FLOAT, 0, 48, o as _)
        }
        gl::BindBuffer(gl::ARRAY_BUFFER, ins);
        for i in 4..9 {
            gl::EnableVertexAttribArray(i);
            gl::VertexAttribPointer(i, 4, gl::FLOAT, 0, 80, ((i - 4) * 16) as _);
            gl::VertexAttribDivisor(i, 1)
        }
        let mut r = Self {
            vao,
            vbo,
            ibo,
            ins,
            len: 0,
        };
        r.upload(m);
        r.set(&[Ins::at(Vec3::ZERO)]);
        r
    }
    pub unsafe fn upload(&mut self, m: &Mesh) {
        gl::BindVertexArray(self.vao);
        gl::BindBuffer(gl::ARRAY_BUFFER, self.vbo);
        gl::BufferData(
            gl::ARRAY_BUFFER,
            size_of_val(&m.v[..]) as _,
            m.v.as_ptr() as _,
            gl::STATIC_DRAW,
        );
        gl::BindBuffer(gl::ELEMENT_ARRAY_BUFFER, self.ibo);
        gl::BufferData(
            gl::ELEMENT_ARRAY_BUFFER,
            size_of_val(&m.i[..]) as _,
            m.i.as_ptr() as _,
            gl::STATIC_DRAW,
        );
        self.len = m.i.len() as _;
    }
    pub unsafe fn set(&self, list: &[Ins]) {
        gl::BindBuffer(gl::ARRAY_BUFFER, self.ins);
        gl::BufferData(
            gl::ARRAY_BUFFER,
            size_of_val(list) as _,
            list.as_ptr() as _,
            gl::STREAM_DRAW,
        )
    }
    pub unsafe fn draw(&self, count: usize) {
        if count == 0 || self.len == 0 {
            return;
        }
        gl::BindVertexArray(self.vao);
        gl::DrawElementsInstanced(
            gl::TRIANGLES,
            self.len,
            gl::UNSIGNED_INT,
            null(),
            count as _,
        )
    }
}
impl Drop for Gpu {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteVertexArrays(1, &self.vao);
            gl::DeleteBuffers(3, [self.vbo, self.ibo, self.ins].as_ptr())
        }
    }
}
pub struct Target {
    pub id: u32,
    pub c: u32,
    pub z: u32,
    pub w: i32,
    pub h: i32,
}
impl Target {
    pub unsafe fn new(w: i32, h: i32, shadow: bool) -> Self {
        let mut id = 0;
        gl::GenFramebuffers(1, &mut id);
        gl::BindFramebuffer(gl::FRAMEBUFFER, id);
        let t = gl::TEXTURE_2D;
        let c = if shadow {
            gl::DrawBuffer(gl::NONE);
            gl::ReadBuffer(gl::NONE);
            0
        } else {
            let c = texture(15, t, false, false);
            gl::TexStorage2D(t, 1, gl::RGBA16F, w, h);
            gl::FramebufferTexture2D(gl::FRAMEBUFFER, gl::COLOR_ATTACHMENT0, t, c, 0);
            c
        };
        let z = texture(15, t, false, false);
        gl::TexStorage2D(t, 1, gl::DEPTH_COMPONENT24, w, h);
        if shadow {
            gl::TexParameteri(t, gl::TEXTURE_COMPARE_MODE, gl::COMPARE_REF_TO_TEXTURE as _)
        } else {
            for p in [gl::TEXTURE_MIN_FILTER, gl::TEXTURE_MAG_FILTER] {
                gl::TexParameteri(t, p, gl::NEAREST as _)
            }
        }
        gl::FramebufferTexture2D(gl::FRAMEBUFFER, gl::DEPTH_ATTACHMENT, t, z, 0);
        assert_eq!(
            gl::CheckFramebufferStatus(gl::FRAMEBUFFER),
            gl::FRAMEBUFFER_COMPLETE
        );
        Self { id, c, z, w, h }
    }
    pub unsafe fn start(&self) {
        gl::BindFramebuffer(gl::FRAMEBUFFER, self.id);
        gl::Viewport(0, 0, self.w, self.h);
        gl::Clear(gl::DEPTH_BUFFER_BIT | gl::COLOR_BUFFER_BIT)
    }
}
impl Drop for Target {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteFramebuffers(1, &self.id);
            gl::DeleteTextures(2, [self.c, self.z].as_ptr())
        }
    }
}

pub unsafe fn screenshot(w: i32, h: i32, path: &str) {
    let mut data = vec![0u8; (w * h * 3) as usize];
    gl::ReadPixels(
        0,
        0,
        w,
        h,
        gl::RGB,
        gl::UNSIGNED_BYTE,
        data.as_mut_ptr() as _,
    );
    let mut im = image::RgbImage::from_raw(w as _, h as _, data).unwrap();
    image::imageops::flip_vertical_in_place(&mut im);
    im.save(path).unwrap();
}
