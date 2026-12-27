//! Requests to Discord's API and to the web, and how their answers are read.
use super::{Anchor, Checked, Pair, PhxBytes, PhxString};
use crate::hook::Detour;
use std::{ffi::c_void, sync::atomic::AtomicUsize};

/// `(its future before the first poll)`: boxed, with `HttpClient::execute`'s table
pub(crate) const HTTP_EXECUTE: Anchor<unsafe fn(*const usize) -> Pair> = Anchor::new(0x0d4f_4818);
pub(crate) const HTTP_DROP_RESPONSE: Anchor<unsafe fn(*mut u8)> = Anchor::new(0x0d52_5a0f);
pub(crate) const HTTP_DROP_ERROR: Anchor<unsafe fn(*mut u8)> = Anchor::new(0x0d51_fa9f);
pub(crate) const HTTP_MATCH_ERROR: Anchor<Checked> = Anchor::new(0x0f00_b0f0);

/// `(&HttpClient, &Arc<dyn Transport>, request)`: every request, as it leaves
pub(crate) type DispatchFn = unsafe fn(usize, usize, *mut HttpRequest) -> Pair;
pub(crate) static HTTP_DISPATCH: Detour<DispatchFn> = Detour::new();

/// The parts of Phoenix's request that Evi reads. Never its headers: your token is in them
#[repr(C)]
pub(crate) struct HttpRequest {
    _headers: [u8; 0x60],
    /// 1 and 3 are bytes, 3 with someone watching their progress
    pub(crate) body: usize,
    pub(crate) bytes: PhxBytes,
    _progress: [usize; 2],
    pub(crate) url: PhxString,
    _timeouts: [usize; 4],
    pub(crate) method: u8,
}

pub(crate) struct Http;

impl Http {
    /// The box takes `future`; what it points to has to outlive it
    pub(crate) unsafe fn execute<const N: usize>(future: &[usize; N]) -> Pair {
        HTTP_EXECUTE.get()(future.as_ptr())
    }

    pub(crate) unsafe fn drop_response(response: *mut u8) {
        HTTP_DROP_RESPONSE.get()(response);
    }

    pub(crate) unsafe fn drop_error(error: *mut u8) {
        HTTP_DROP_ERROR.get()(error);
    }
}

/// `HeaderMap::get(&self, &str) -> Option<&HeaderValue>`
pub(crate) const HEADERS_GET: Anchor<unsafe fn(*const u8, *const u8, usize) -> *const u8> = Anchor::new(0x12da_5a2c);
/// `HeaderValue::to_str`. The finder compares this one and the join handle's whole, they're that small
pub(crate) const HEADERS_TO_STR: Anchor<unsafe fn(*const u8) -> Pair> = Anchor::new(0x1034_48ff);

pub(crate) struct Headers;

impl Headers {
    /// Its value, for `to_str`
    pub(crate) unsafe fn get(headers: *const u8, name: &str) -> Option<*const u8> {
        let value = HEADERS_GET.get()(headers, name.as_ptr(), name.len());
        (!value.is_null()).then_some(value)
    }

    /// None when it isn't plain text. It lives as long as the headers
    pub(crate) unsafe fn to_str<'a>(value: *const u8) -> Option<&'a [u8]> {
        let (at, len) = HEADERS_TO_STR.get()(value);
        (at != 0).then(|| std::slice::from_raw_parts(at as *const u8, len))
    }
}

/// `Request::new(out, &method, 1, url, its length)`: copies the URL
pub(crate) type NewWebRequestFn = unsafe extern "C" fn(*mut u8, *const u8, u8, *const u8, usize) -> *mut u8;
pub(crate) static WEB_REQUEST_NEW: Detour<NewWebRequestFn> = Detour::new();

/// `(out, json, its length)`: of one type
pub(crate) type ReadAnswerFn = unsafe extern "C" fn(*mut c_void, *const u8, usize) -> *mut c_void;
pub(crate) static ANSWERS_READ_PROFILE: Detour<ReadAnswerFn> = Detour::new();
/// Phoenix has one for each type that holds them
pub(crate) static ANSWERS_READ_BADGES: [Detour<ReadAnswerFn>; 4] = [const { Detour::new() }; 4];
pub(crate) static ANSWERS_READ_MESSAGES: [Detour<ReadAnswerFn>; 4] = [const { Detour::new() }; 4];

/// `(json, its length, slot, the type's table) -> error or null`: every type's, from 2.0.102203 on
pub(crate) type ReadAnyFn = unsafe extern "C" fn(*const u8, usize, *mut c_void, *const [usize; 4]) -> *mut c_void;
/// Its original, for the stub in front of it (badges/seeds.rs); 0 until the hook is in
pub(crate) static ANSWERS_READ_ANY: AtomicUsize = AtomicUsize::new(0);
