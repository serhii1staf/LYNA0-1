//! A non-exportable ECDSA key is provisioned once for the Windows owner account.
//! This client only ever opens a matching key. Installing the game grants no rights.
use std::ptr::{null, null_mut};
const PUBLIC: [u8; 64] = [
    195, 102, 0, 31, 167, 171, 242, 3, 88, 107, 39, 188, 145, 229, 72, 63, 113, 146, 91, 95, 1,
    137, 96, 109, 69, 11, 52, 149, 156, 166, 68, 255, 201, 32, 170, 166, 5, 22, 30, 89, 166, 241,
    123, 151, 165, 76, 88, 126, 98, 149, 156, 88, 114, 6, 57, 167, 90, 153, 16, 104, 61, 193, 184,
    120,
];
#[link(name = "ncrypt")]
extern "system" {
    fn NCryptOpenStorageProvider(out: *mut usize, n: *const u16, flags: u32) -> i32;
    fn NCryptOpenKey(p: usize, out: *mut usize, n: *const u16, legacy: u32, flags: u32) -> i32;
    fn NCryptExportKey(
        k: usize,
        e: usize,
        n: *const u16,
        param: *const u8,
        out: *mut u8,
        len: u32,
        used: *mut u32,
        flags: u32,
    ) -> i32;
    fn NCryptSignHash(
        k: usize,
        p: *mut u8,
        digest: *const u8,
        size: u32,
        out: *mut u8,
        len: u32,
        used: *mut u32,
        flags: u32,
    ) -> i32;
    fn NCryptFreeObject(k: usize) -> i32;
}
#[link(name = "crypt32")]
extern "system" {
    fn CryptHashCertificate2(
        name: *const u16,
        flags: u32,
        p: *mut u8,
        b: *const u8,
        n: u32,
        hash: *mut u8,
        len: *mut u32,
    ) -> i32;
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
struct Guard(usize);
impl Drop for Guard {
    fn drop(&mut self) {
        if self.0 != 0 {
            unsafe {
                NCryptFreeObject(self.0);
            }
        }
    }
}
fn open() -> Option<(Guard, Guard)> {
    let (mut p, mut k) = (Guard(0), Guard(0));
    let mut data = [0u8; 72];
    let mut used = 0;
    unsafe {
        if NCryptOpenStorageProvider(
            &mut p.0,
            wide("Microsoft Software Key Storage Provider").as_ptr(),
            0,
        ) != 0
            || NCryptOpenKey(
                p.0,
                &mut k.0,
                wide("Laguna-Owner-LYNA01-v1").as_ptr(),
                0,
                64,
            ) != 0
            || NCryptExportKey(
                k.0,
                0,
                wide("ECCPUBLICBLOB").as_ptr(),
                null(),
                data.as_mut_ptr(),
                72,
                &mut used,
                64,
            ) != 0
            || used != 72
            || data[8..] != PUBLIC
        {
            return None;
        }
    }
    Some((k, p))
}
pub fn local() -> bool {
    static FOUND: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *FOUND.get_or_init(|| open().is_some())
}
pub fn proof(nonce: &str) -> Option<String> {
    if nonce.len() != 36 || !nonce.bytes().all(|b| b == b'-' || b.is_ascii_hexdigit()) {
        return None;
    }
    let (key, _provider) = open()?;
    let msg = format!("Laguna/owner/v5/{nonce}");
    let mut hash = [0u8; 32];
    let mut len = 32;
    let mut raw = [0u8; 64];
    unsafe {
        if CryptHashCertificate2(
            wide("SHA256").as_ptr(),
            0,
            null_mut(),
            msg.as_ptr(),
            msg.len() as u32,
            hash.as_mut_ptr(),
            &mut len,
        ) == 0
            || len != 32
        {
            return None;
        }
        if NCryptSignHash(
            key.0,
            null_mut(),
            hash.as_ptr(),
            32,
            raw.as_mut_ptr(),
            64,
            &mut len,
            64,
        ) != 0
            || len != 64
        {
            return None;
        }
    }
    Some(raw.iter().map(|v| format!("{v:02x}")).collect())
}
