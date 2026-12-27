//! Phoenix's gateway, for plugins (plugins.rs).
//!
//! Phoenix unpacks each gateway message (zstd-stream, with Discord's bundled ruzstd; zlib-stream as a
//! fallback) in one function, `inflate(&mut self, wire: &[u8]) -> Result<Option<Vec<u8>>, _>`, whose
//! only caller is the gateway session. Evi hooks it: every whole unpacked message (JSON) goes to the
//! plugins that asked for its event, in place, before Phoenix reads it.

use std::ffi::c_void;
use std::sync::{Condvar, Mutex};
use std::time::Duration;

use crate::log;
use crate::phx::{Inflated, PhxString, GATEWAY_INFLATE, PHX_STRING_CLONE};
use crate::scan::Image;

/// The first 48 bytes of Phoenix 2.0.101321's gateway inflater (RVA 0xd4de710). Its only caller is
/// the gateway session (it logs "gateway: zstd-stream failed; reconnecting with zlib-stream" on Err).
const INFLATE: [u8; 48] = [
    0x55, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0xc8, 0x00, 0x00, 0x00, 0x48, 0x8d, 0xac, 0x24, 0x80, 0x00, 0x00, 0x00, 0x48, 0xc7, 0x45, 0x40, 0xfe,
    0xff, 0xff, 0xff, 0x48, 0x89, 0xce, 0x0f, 0x10, 0x02, 0x0f, 0x29, 0x45, 0xf0, 0x48, 0xc7, 0x02, 0x00, 0x00, 0x00, 0x00, 0x48, 0xc7, 0x42, 0x08,
];

/// `push rbp; push r14; push rsi; push rdi; push rbx; sub rsp,0x20; lea rbp,[rsp+0x20]; mov rdi,rcx;
/// mov rsi,[rdx+0x10]; test rsi,rsi; je ..; mov r14,[rdx+8]; call ..; mov edx,1; mov rcx,rsi; call
/// <alloc>`: String::clone (its source's len, its ptr, then the allocation, align 1)
const STRING_CLONE: &str = "55 41 56 56 57 53 48 83 ec 20 48 8d 6c 24 20 48 89 cf 48 8b 72 10 48 85 f6 74 ?? 4c 8b 72 08 e8 ?? ?? ?? ?? ba 01 00 00 00 48 89 f1 e8";

/// String::clone, for replacing gateway messages (exactly one in Phoenix)
pub fn string_clone(img: &Image) -> Result<usize, String> {
    match img.find_text_hex(STRING_CLONE).as_slice() {
        [one] => Ok(*one),
        [] => Err("Phoenix's String::clone wasn't found".into()),
        many => Err(format!("{} places look like Phoenix's String::clone", many.len())),
    }
}

/// Phoenix gets `v` as the message: in place when it fits, else in a buffer of Phoenix's own, which
/// it frees as it frees any message. (The one it replaces, also Phoenix's, is left alone: a few KB
/// for each message a plugin changed.)
unsafe fn put(o: &mut Inflated, v: &[u8]) {
    if v.len() <= o.cap {
        std::ptr::copy_nonoverlapping(v.as_ptr(), o.ptr, v.len());
        o.len = v.len();
        return;
    }
    if let Some(out) = PhxString::clone(v) {
        (o.cap, o.ptr, o.len) = (out[0], out[1] as *mut u8, out[2]);
    }
}

/// Closed until Evi's plugins have started. Discord can sign in before they have, and READY isn't
/// sent twice, so its events wait here.
struct StartGate(Mutex<bool>, Condvar);

static PLUGINS_STARTED: StartGate = StartGate::new();
const LONGEST_HOLD: Duration = Duration::from_secs(5);

impl StartGate {
    const fn new() -> Self {
        Self(Mutex::new(false), Condvar::new())
    }

    fn open(&self) {
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = true;
        self.1.notify_all();
    }

    /// Opens by itself after `limit`: Discord must sign in even when a plugin hangs while starting.
    fn pass(&self, limit: Duration) {
        let open = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if !*open {
            let (mut open, _) = self.1.wait_timeout_while(open, limit, |open| !*open).unwrap_or_else(|e| e.into_inner());
            *open = true;
        }
    }
}

pub fn plugins_started() {
    PLUGINS_STARTED.open();
}

/// Finds everything `install` patches, changing nothing (for checking a Phoenix build)
pub unsafe fn check(img: &Image) -> Result<usize, String> {
    img.find_text_pattern(&INFLATE).ok_or_else(|| "Phoenix's gateway inflater wasn't found".to_string())
}

pub unsafe fn install(img: &Image) -> Result<(), String> {
    let f = check(img)?;
    GATEWAY_INFLATE.install(f, gateway_inflate_hook)?;
    log(&format!("plugins: reading the gateway at {:#x}", f - img.base));
    match string_clone(img) {
        Ok(c) => {
            PHX_STRING_CLONE.found(c);
            crate::host::able("rewrite", true);
        }
        Err(e) => log(&format!("plugins: gateway messages can't be replaced: {e}")),
    }
    Ok(())
}

unsafe extern "C" fn gateway_inflate_hook(out: *mut Inflated, this: *mut c_void, wire: *const u8, len: usize) -> *mut Inflated {
    let r = GATEWAY_INFLATE.original().call(out, this, wire, len);
    if !r.is_null() {
        let o = &*r;
        if o.tag == 0 && (o.cap as isize) >= 0 && !o.ptr.is_null() && o.len > 0 && o.len <= o.cap {
            PLUGINS_STARTED.pass(LONGEST_HOLD);
            if let Some(v) = crate::plugins::gateway_on(this as usize, std::slice::from_raw_parts_mut(o.ptr, o.len)) {
                put(&mut *r, &v);
            }
        }
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn events_wait_for_plugins_but_not_forever() {
        let gate = StartGate::new();
        std::thread::scope(|s| {
            let event = s.spawn(|| gate.pass(Duration::from_secs(30)));
            std::thread::sleep(Duration::from_millis(50));
            assert!(!event.is_finished());
            gate.open();
        });
        gate.pass(Duration::from_secs(30));

        let hung = StartGate::new();
        hung.pass(Duration::from_millis(20));
        let after = Instant::now();
        hung.pass(Duration::from_secs(30));
        assert!(after.elapsed() < Duration::from_secs(5), "one timeout opens it for every later event");
    }
}
