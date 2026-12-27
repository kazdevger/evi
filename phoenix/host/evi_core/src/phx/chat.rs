//! A chat: opening it, its messages, what's read and what you type in it.
use super::{Anchor, Checked, ClientRef, Div, Entity, PhxString, RetainedDiv, Scanned};
use crate::{
    hook::Detour,
    native_ui::{compose, offset},
};
use std::ffi::c_void;

/// `(client, channel, _, _, jump, to)`: not called for a thread beside the chat, nor after a reconnect
pub(crate) type OpenFn = unsafe extern "C" fn(ClientRef, u64, u8, u8, u64, u64) -> u64;
pub(crate) static CHANNEL_OPEN: Detour<OpenFn> = Detour::new();

/// `(client, key, its length, record: Option<String>)`
pub(crate) type StoreFn = unsafe extern "C" fn(ClientRef, *const u8, usize, *const PhxString);
pub(crate) static DRAFTS_STORE: Detour<StoreFn> = Detour::new();

/// `(out, pane, channel, context)`: the first thing the composer's builder does, for the chat it's under
pub(crate) const COMPOSER_PREPARE: Anchor<unsafe extern "C" fn(*mut c_void, *mut u8, u64, *const *mut u8) -> *mut c_void> = Anchor::new(0x0613_e4ce);

pub(crate) struct Composer;

impl Composer {
    /// The message box of a chat's pane: a `RichText`. There while the pane is
    pub(crate) unsafe fn text(pane: *mut u8) -> Entity {
        pane.add(offset(compose::PANE_BOX, 0x1aa8) as usize).cast::<Entity>().read()
    }
}

/// `(link, its length, app)`
pub(crate) static NAVIGATION_OPEN_LINK: Scanned<unsafe extern "C" fn(*const u8, usize, usize)> = Scanned::new();

pub(crate) struct Navigation;

impl Navigation {
    /// A `discord://` link. Only on Phoenix's UI thread
    pub(crate) unsafe fn open_link(app: usize, link: &str) {
        if let Some(open) = NAVIGATION_OPEN_LINK.get() {
            open(link.as_ptr(), link.len(), app);
        }
    }
}

/// `ops::history::ensure_window(client, channel, flag)`
pub(crate) const HISTORY_ENSURE_WINDOW: Anchor<unsafe extern "C" fn(ClientRef, u64, u8) -> u8> = Anchor::new(0x0c8d_f570);
/// `ops::history::preload_channel(client, channel, guild hint: Option<u64>)`
pub(crate) const HISTORY_PRELOAD_CHANNEL: Anchor<unsafe extern "C" fn(ClientRef, u64, u64, u64) -> u8> = Anchor::new(0x0c8e_2330);
/// `ops::history::fetch_channel_messages`
pub(crate) const HISTORY_FETCH_MESSAGES: Anchor<Checked> = Anchor::new(0x0c8d_ee70);

pub(crate) struct History;

impl History {
    /// Its newest messages. They come later, as any page Phoenix loads
    pub(crate) unsafe fn preload_channel(client: ClientRef, channel: u64) -> bool {
        HISTORY_PRELOAD_CHANNEL.get()(client, channel, 0, 0) != 0
    }
}

/// Of `ops::read_ack`: the pending debounce timer
pub(crate) const READ_STATE_CANCEL_ACK_TIMER: Anchor<unsafe extern "C" fn(ClientRef, u64) -> u64> = Anchor::new(0x0c92_5c80);
/// `ops::read_ack::apply_and_dispatch_ack(out, client, channel, message: Option<u64>)`
pub(crate) const READ_STATE_ACK: Anchor<unsafe extern "C" fn(*mut AckResult, ClientRef, u64, u64, u64)> = Anchor::new(0x0c92_4ce0);
/// Phoenix's own, which runs the two above
pub(crate) const READ_STATE_MARK_READ: Anchor<Checked> = Anchor::new(0x0c92_5e20);
pub(crate) const READ_STATE_CAN_ACK: Anchor<Checked> = Anchor::new(0x0feb_bfa0);

/// - `tag == 2`: channel not ackable or nothing changed
/// - `tag == 0`: acked with no specific message ID
/// - `tag == 1`: acked up to `message_id`
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(crate) struct AckResult {
    pub(crate) tag: u64,
    pub(crate) message_id: u64,
    flags: u8,
    _pad: [u8; 7],
}
const _: () = assert!(size_of::<AckResult>() == 24);

pub(crate) struct ReadState;

impl ReadState {
    pub(crate) unsafe fn cancel_ack_timer(client: ClientRef, channel: u64) {
        READ_STATE_CANCEL_ACK_TIMER.get()(client, channel);
    }

    /// Up to `message`, or the newest one Phoenix has
    pub(crate) unsafe fn ack(client: ClientRef, channel: u64, message: Option<u64>) -> AckResult {
        let mut result = AckResult { tag: 2, ..Default::default() };
        READ_STATE_ACK.get()(&mut result, client, channel, message.is_some().into(), message.unwrap_or(0));
        result
    }
}

/// `(out, bar, _)`: the button for pinned messages
pub(crate) const CHAT_HEADER_ADD_PINS: Anchor<unsafe extern "C" fn(*mut Div, *mut Div, *const c_void) -> *mut Div> = Anchor::new(0x0891_b9c0);

/// `(style, name, prefix, children)`: lays out the line with who wrote a message and when
pub(crate) const MESSAGE_HEADER: Anchor<unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void, *mut RetainedDiv) -> *mut c_void> = Anchor::new(0x05f0_b874);
/// `(document, message, context, style, _, _, _, _) -> element`
pub(crate) type MessageRenderTextFn = unsafe extern "win64" fn(usize, u64, usize, usize, usize, usize, usize, usize) -> usize;
pub(crate) static MESSAGE_RENDER_TEXT: Detour<MessageRenderTextFn> = Detour::new();
