//! A signed-in account: its client, and what you do as it.
use super::{Anchor, PhxJoinHandle, Scanned};
use crate::hook::Detour;
use std::ffi::c_void;

/// `&Arc<ClientInner>`, for as long as a call to Phoenix lasts (`history_ops::with_pinned_client`)
pub(crate) type ClientRef = *const *const u8;

/// `(client, 0, future, its table, 0, where from)`
pub(crate) const CLIENT_SPAWN: Anchor<unsafe extern "C" fn(ClientRef, u64, *mut u8, *const c_void, u64, *const PhxLocation) -> usize> = Anchor::new(0x0c29_25e0);

pub(crate) struct Client;

impl Client {
    /// Runs a boxed future on Phoenix's runtime
    pub(crate) unsafe fn spawn<T>(client: ClientRef, future: *mut u8, table: &'static T) -> PhxJoinHandle {
        PhxJoinHandle(CLIENT_SPAWN.get()(client, 0, future, (table as *const T).cast(), 0, &EVI_LOCATION))
    }
}

/// `(window, app)`: one kind of state Phoenix keeps for each account, of the one `window` shows
pub(crate) const ACCOUNT_STATE_OF_WINDOW: Anchor<unsafe extern "C" fn(*mut u8, *const u8) -> *mut u8> = Anchor::new(0x0a41_b46e);

/// `core::panic::Location`
#[repr(C)]
pub(crate) struct PhxLocation {
    file_ptr: *const u8,
    file_len: usize,
    line: u32,
    col: u32,
}
unsafe impl Sync for PhxLocation {}

const EVI_LOC_FILE: &[u8] = b"evi/quests.rs";
static EVI_LOCATION: PhxLocation = PhxLocation { file_ptr: EVI_LOC_FILE.as_ptr(), file_len: EVI_LOC_FILE.len(), line: 1, col: 1 };

/// Phoenix's `Result<(), Error>`. An error's text isn't freed: a few bytes, for a refused request.
#[repr(C, align(16))]
pub(crate) struct Outcome([u32; 32]);

impl Outcome {
    const fn new() -> Self {
        Self([0; 32])
    }

    fn result(&self) -> Result<(), String> {
        match self.0[0] {
            u32::MAX => Ok(()),
            kind => Err(format!("Phoenix refused (error {kind})")),
        }
    }
}

const NOT_FOUND: &str = "this Phoenix's operation wasn't found";

/// `(out, client, channel, mute, deafen)`; the last two are added to what you chose in Phoenix
pub(crate) static VOICE_JOIN: Scanned<unsafe extern "C" fn(*mut Outcome, ClientRef, u64, bool, bool) -> *mut Outcome> = Scanned::new();
pub(crate) static VOICE_LEAVE: Scanned<unsafe extern "C" fn(*mut Outcome, ClientRef) -> *mut Outcome> = Scanned::new();

pub(crate) struct Voice;

impl Voice {
    pub(crate) unsafe fn join(client: ClientRef, channel: u64) -> Result<(), String> {
        let mut out = Outcome::new();
        VOICE_JOIN.get().ok_or(NOT_FOUND)?(&mut out, client, channel, false, false);
        out.result()
    }

    pub(crate) unsafe fn leave(client: ClientRef) -> Result<(), String> {
        let mut out = Outcome::new();
        VOICE_LEAVE.get().ok_or(NOT_FOUND)?(&mut out, client);
        out.result()
    }
}

/// `(out, source, ..)`, as a stream starts or changes to another source
pub(crate) type FindSourceFn = unsafe extern "win64" fn(*mut u8, *const u8, u32, *const u8, usize, *const u8, u32, u32) -> *mut u8;
pub(crate) static GO_LIVE_FIND_SOURCE: Detour<FindSourceFn> = Detour::new();

/// `(out, client, status, ends in: Option<ms>, who asked: Option<&str>)`
pub(crate) static STATUS_SET: Scanned<unsafe extern "C" fn(*mut Outcome, ClientRef, u8, u64, u64, *const u8, usize) -> *mut Outcome> = Scanned::new();

pub(crate) struct Status;

impl Status {
    /// `status`: online, idle, do not disturb, invisible, counted from 0
    pub(crate) unsafe fn set(client: ClientRef, status: u8, ends_in_ms: Option<u64>) -> Result<(), String> {
        let mut out = Outcome::new();
        STATUS_SET.get().ok_or(NOT_FOUND)?(&mut out, client, status, ends_in_ms.is_some().into(), ends_in_ms.unwrap_or(0), std::ptr::null(), 0);
        out.result()
    }
}

/// `(client, kind, channel, draft ptr, draft len, bool)`. Two stack slots more than it takes are
/// passed along, so an argument added by a Phoenix update still arrives.
pub(crate) type NoteFn = unsafe extern "C" fn(usize, usize, usize, usize, usize, usize, usize, usize);
pub(crate) static TYPING_NOTE: Detour<NoteFn> = Detour::new();

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_are_as_large_as_phoenix_writes() {
        assert_eq!(size_of::<Outcome>(), 0x80);
        let mut out = Outcome::new();
        assert!(out.result().is_err(), "an answer never written is no success");
        out.0[0] = u32::MAX;
        assert_eq!(out.result(), Ok(()));
    }
}
