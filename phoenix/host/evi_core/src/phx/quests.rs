//! Phoenix's quests: its list, and the requests about one.
use super::{Anchor, Checked, ClientRef, PhxFuture};

pub(crate) const QUESTS_REFRESH: Anchor<unsafe extern "C" fn(ClientRef)> = Anchor::new(0x10bd_cf22);
pub(crate) const QUESTS_BAR_STATE: Anchor<unsafe extern "C" fn(ClientRef) -> u8> = Anchor::new(0x10c0_2713);
pub(crate) const QUESTS_HEARTBEAT: Anchor<unsafe extern "C" fn(ClientRef, u64)> = Anchor::new(0x10c0_3630);
/// `(what its task keeps, seconds)`
pub(crate) const QUESTS_REPORT_VIDEO: Anchor<unsafe extern "C" fn(*const u64, f64)> = Anchor::new(0x112f_26b9);
pub(crate) const QUESTS_GET: Anchor<Checked> = Anchor::new(0x10fd_09e0);

/// Makes a request's future: called with `call_route` only
type Route = usize;
pub(crate) const QUESTS_ENROLL_ROUTE: Anchor<Route> = Anchor::new(0x0d66_6f1a);
pub(crate) const QUESTS_CLAIM_ROUTE: Anchor<Route> = Anchor::new(0x0d66_7f1a);
pub(crate) const QUESTS_HEARTBEAT_ROUTE: Anchor<Route> = Anchor::new(0x0d66_7bb9);
pub(crate) const QUESTS_VIDEO_ROUTE: Anchor<Route> = Anchor::new(0x0d66_9059);
pub(crate) const QUESTS_SERIALIZE_HEARTBEAT: Anchor<Checked> = Anchor::new(0x0d55_4728);
pub(crate) const QUESTS_SERIALIZE_AD_DECISION: Anchor<Checked> = Anchor::new(0x0d54_61ad);

pub(crate) const QUEST_MESSAGES: Anchor<Checked> = Anchor::new(0x0d9c_f1cf);
pub(crate) const QUEST_PROGRESS: Anchor<Checked> = Anchor::new(0x0d9d_00c1);
pub(crate) const QUEST_TASK: Anchor<Checked> = Anchor::new(0x0d9d_694d);
pub(crate) const QUEST_TASK_PROGRESS: Anchor<Checked> = Anchor::new(0x0d9d_68da);

pub(crate) struct Quests;

impl Quests {
    pub(crate) unsafe fn refresh(client: ClientRef) {
        QUESTS_REFRESH.get()(client);
    }

    pub(crate) unsafe fn heartbeat(client: ClientRef, quest: u64) {
        QUESTS_HEARTBEAT.get()(client, quest);
    }

    pub(crate) unsafe fn report_video(task: &[u64], secs: f64) {
        QUESTS_REPORT_VIDEO.get()(task.as_ptr(), secs);
    }

    /// `http`: the client's `HttpClient`, which the future borrows, as it does `ad`
    pub(crate) unsafe fn enroll_route(http: *const u8, quest: u64, location: u16, ad: &AdDecisionData) -> PhxBoxFuture {
        // (http, quest id, location twice, ad, two texts that aren't there)
        call_route(QUESTS_ENROLL_ROUTE.get(), [http as u64, quest, location.into(), location.into(), &raw const *ad as u64, 0, 0, 0, 0])
    }

    /// As `enroll_route`
    pub(crate) unsafe fn claim_route(http: *const u8, quest: u64, platform: u8, location: u16, ad: &AdDecisionData) -> PhxBoxFuture {
        // (http, quest id, platform twice, location twice, ad, two texts that aren't there)
        call_route(QUESTS_CLAIM_ROUTE.get(), [http as u64, quest, platform.into(), platform.into(), location.into(), location.into(), &raw const *ad as u64, 0, 0, 0, 0])
    }

    /// As `enroll_route`, with `body`
    pub(crate) unsafe fn heartbeat_route(http: *const u8, quest: u64, body: &HeartbeatBody) -> PhxBoxFuture {
        call_route(QUESTS_HEARTBEAT_ROUTE.get(), [http as u64, quest, &raw const *body as u64])
    }

    pub(crate) unsafe fn video_route(http: *const u8, quest: u64, secs: f64) -> PhxBoxFuture {
        call_route(QUESTS_VIDEO_ROUTE.get(), [http as u64, quest, secs.to_bits()])
    }
}

// `#[repr(C)]` `Option<String>` niche layout verified in Phoenix 2.0.101989 (`cap == usize::MAX` => `None`).
#[repr(C)]
#[derive(Clone, Copy)]
struct PhxOptString {
    cap: usize,
    ptr: *const u8,
    len: usize,
}

impl PhxOptString {
    const fn none() -> Self {
        Self { cap: usize::MAX, ptr: std::ptr::null(), len: 0 }
    }

    fn from_opt(s: Option<&str>) -> Self {
        match s {
            Some(v) => Self { cap: v.len(), ptr: v.as_ptr(), len: v.len() },
            None => Self::none(),
        }
    }
}

// Verified 96-byte (`0x60`) `HeartbeatBody`.
#[repr(C)]
pub(crate) struct HeartbeatBody {
    application_id_tag: u64, // 0 = None, 1 = Some
    application_id: u64,
    stream_key: PhxOptString,
    executable_path: PhxOptString,
    executable_fingerprint: PhxOptString,
    terminal: u8,
    _pad: [u8; 7],
}

impl HeartbeatBody {
    pub(crate) fn new(application: Option<u64>, stream_key: Option<&str>, terminal: bool, executable_path: Option<&str>) -> Self {
        Self {
            application_id_tag: application.is_some().into(),
            application_id: application.unwrap_or(0),
            stream_key: PhxOptString::from_opt(stream_key),
            executable_path: PhxOptString::from_opt(executable_path),
            executable_fingerprint: PhxOptString::none(),
            terminal: terminal.into(),
            _pad: [0; 7],
        }
    }
}

// Verified empty `AdDecisionData`: 7 optional `PhxOptString`/Option slots at
// `+0x00, +0x18, +0x30, +0x48, +0x60, +0x78, +0x90` set to `usize::MAX`, `is_targeted` (`+0xd8`) = 0.
#[repr(C, align(8))]
pub(crate) struct AdDecisionData([u64; 32]);

impl AdDecisionData {
    pub(crate) const fn empty() -> Self {
        let mut raw = [0u64; 32];
        raw[0] = u64::MAX; // +0x00 ad_id
        raw[3] = u64::MAX; // +0x18 adset_id
        raw[6] = u64::MAX; // +0x30 ad_set_id
        raw[9] = u64::MAX; // +0x48 campaign_id
        raw[12] = u64::MAX; // +0x60 creative_id
        raw[15] = u64::MAX; // +0x78 decision_id
        raw[18] = u64::MAX; // +0x90 creative_type
        Self(raw)
    }
}

#[repr(C)]
pub(crate) struct PhxRouteVtable {
    drop_in_place: Option<unsafe extern "C" fn(*mut u8)>,
    size: usize,
    align: usize,
    pub(crate) poll: unsafe extern "C" fn(*mut u8, *mut u8, *mut u8),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct PhxBoxFuture {
    pub(crate) ptr: *mut u8,
    pub(crate) vtable: *const PhxRouteVtable,
}
unsafe impl Send for PhxBoxFuture {}

impl PhxBoxFuture {
    pub(crate) unsafe fn drop(self) {
        PhxFuture { data: self.ptr as usize, table: self.vtable as usize }.drop();
    }
}

/// As many arguments as a route takes (claim)
const ROUTE_ARGS: usize = 11;

/// Calls one of Phoenix's routes with `args`, a word each (a number that isn't whole by its bits).
/// Phoenix returns the future's two words in rax and rdx. Declared `extern "C"`, a function returning
/// both would get a place for them as its first argument and every other argument one further on.
unsafe fn call_route<const N: usize>(route: usize, args: [u64; N]) -> PhxBoxFuture {
    let mut all = [0u64; ROUTE_ARGS];
    all[..N].copy_from_slice(&args);
    let mut future = PhxBoxFuture { ptr: std::ptr::null_mut(), vtable: std::ptr::null() };
    route_entry(route, &all, &mut future);
    future
}

/// The first four arguments go in rcx, rdx, r8 (and xmm2, where a route takes a number that isn't
/// whole) and r9, the others on the stack after the 32 bytes that are the function's own.
#[unsafe(naked)]
unsafe extern "C" fn route_entry(_route: usize, _args: *const [u64; ROUTE_ARGS], _future: *mut PhxBoxFuture) {
    std::arch::naked_asm!(
        ".seh_proc {me}",
        "push rbx",
        ".seh_pushreg rbx",
        "sub rsp, 96",
        ".seh_stackalloc 96",
        ".seh_endprologue",
        "mov rbx, r8",
        "mov rax, rcx",
        "mov r10, rdx",
        "movups xmm0, [r10 + 32]",
        "movups [rsp + 32], xmm0",
        "movups xmm0, [r10 + 48]",
        "movups [rsp + 48], xmm0",
        "movups xmm0, [r10 + 64]",
        "movups [rsp + 64], xmm0",
        "mov rcx, [r10 + 80]",
        "mov [rsp + 80], rcx",
        "mov rcx, [r10]",
        "mov rdx, [r10 + 8]",
        "mov r8, [r10 + 16]",
        "movsd xmm2, [r10 + 16]",
        "mov r9, [r10 + 24]",
        "call rax",
        "mov [rbx], rax",
        "mov [rbx + 8], rdx",
        "add rsp, 96",
        "pop rbx",
        "ret",
        ".seh_endproc",
        me = sym route_entry,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    #[test]
    fn layouts_are_phoenixs() {
        assert_eq!(size_of::<HeartbeatBody>(), 0x60);
        assert_eq!(size_of::<PhxOptString>(), 0x18);
        assert_eq!(size_of::<AdDecisionData>(), 0x100);
        assert_eq!(size_of::<PhxBoxFuture>(), 0x10);
    }

    /// What `like_a_route` was called with: rcx, rdx, r8, r9, xmm2, then seven words from the stack
    static SEEN: [AtomicU64; 12] = [const { AtomicU64::new(0) }; 12];

    /// Takes its arguments and returns two words where Phoenix's routes do
    #[unsafe(naked)]
    unsafe extern "C" fn like_a_route() {
        std::arch::naked_asm!(
            "lea rax, [rip + {seen}]",
            "mov [rax], rcx",
            "mov [rax + 8], rdx",
            "mov [rax + 16], r8",
            "mov [rax + 24], r9",
            "movsd [rax + 32], xmm2",
            "movups xmm0, [rsp + 40]",
            "movups [rax + 40], xmm0",
            "movups xmm0, [rsp + 56]",
            "movups [rax + 56], xmm0",
            "movups xmm0, [rsp + 72]",
            "movups [rax + 72], xmm0",
            "mov rcx, [rsp + 88]",
            "mov [rax + 88], rcx",
            "mov eax, 0x1110",
            "mov edx, 0x2220",
            "ret",
            seen = sym SEEN,
        )
    }

    #[test]
    fn routes_get_their_arguments_where_phoenix_reads_them() {
        let route = like_a_route as *const () as usize;
        let seen = || SEEN.each_ref().map(|s| s.load(Ordering::Relaxed));
        unsafe {
            let f = call_route(route, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]);
            assert_eq!((f.ptr as usize, f.vtable as usize), (0x1110, 0x2220));
            assert_eq!(seen(), [1, 2, 3, 4, 3, 5, 6, 7, 8, 9, 10, 11]);

            let f = call_route(route, [21, 22, 12.5f64.to_bits()]);
            assert_eq!((f.ptr as usize, f.vtable as usize), (0x1110, 0x2220));
            assert_eq!(seen(), [21, 22, 12.5f64.to_bits(), 0, 12.5f64.to_bits(), 0, 0, 0, 0, 0, 0, 0]);

            // Why they aren't called as `extern "C"` functions returning the future: rcx has where Rust
            // wants it, and the client and the quest id are in the registers after theirs
            let direct: unsafe extern "C" fn(u64, u64, u64) -> std::mem::MaybeUninit<PhxBoxFuture> = std::mem::transmute(route);
            let _ = direct(31, 32, 33);
            assert_ne!(seen()[0], 31);
            assert_eq!(seen()[1..4], [31, 32, 33]);
        }
    }
}
