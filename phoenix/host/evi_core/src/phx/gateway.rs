//! The connection to Discord's gateway.
use crate::hook::Detour;
use std::ffi::c_void;

/// What the inflater returns through its hidden return pointer (Rust's ABI on x64 Windows: rcx =
/// return slot, rdx = self, r8/r9 = the wire bytes). `tag` 0 is Ok, 1 is Err; for Ok, a `cap` past
/// isize::MAX is None (a message still incomplete), otherwise the message's Vec<u8> is (cap, ptr, len).
#[repr(C)]
pub(crate) struct Inflated {
    pub(crate) tag: usize,
    pub(crate) cap: usize,
    pub(crate) ptr: *mut u8,
    pub(crate) len: usize,
}

/// `(out, self, wire bytes, their length)`: each message as it arrives
pub(crate) type InflateFn = unsafe extern "C" fn(*mut Inflated, *mut c_void, *const u8, usize) -> *mut Inflated;
pub(crate) static GATEWAY_INFLATE: Detour<InflateFn> = Detour::new();

/// `UnboundedSender::<GatewayEvent>::send(out, sender, event)`: from the gateway to the client
pub(crate) type SendEventFn = unsafe extern "C" fn(*mut u8, *const usize, *const u8) -> *mut u8;
pub(crate) static GATEWAY_SEND_EVENT: Detour<SendEventFn> = Detour::new();

/// Return slot of `serialize_identify_frame(out, op, payload) -> out`:
/// Rust `Vec<u8>` (`cap`, `ptr`, `len`) plus the 1-byte opcode class (`2` for `IDENTIFY`, `0xff` on error).
#[repr(C)]
pub(crate) struct OutboundFrame {
    pub(crate) cap: usize,
    pub(crate) ptr: *mut u8,
    pub(crate) len: usize,
    pub(crate) op_class: u8,
    _pad: [u8; 7],
}
const _: () = assert!(size_of::<OutboundFrame>() == 32);

pub(crate) type SerializeIdentifyFn = unsafe extern "C" fn(*mut OutboundFrame, u8, *const c_void) -> *mut OutboundFrame;
pub(crate) static GATEWAY_SERIALIZE_IDENTIFY: Detour<SerializeIdentifyFn> = Detour::new();

/// `(&VoiceStateUpdate, &mut Serializer) -> error or null`
pub(crate) type SerializeVoiceStateFn = unsafe extern "C" fn(*const u8, *mut c_void) -> *mut c_void;
pub(crate) static GATEWAY_SERIALIZE_VOICE_STATE: Detour<SerializeVoiceStateFn> = Detour::new();
