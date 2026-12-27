//! The lists beside the chat: direct messages, members and the user panel under them.
use super::{Anchor, AnyElement, Checked, ClientRef, PhxVec, RetainedDiv};
use crate::hook::Detour;
use std::{ffi::c_void, mem::MaybeUninit};

/// The channels on show. Answers in rax and rdx, which only a stub can take (native_ui/sidebar.rs)
pub(crate) const DM_LIST_VISIBLE_IDS: Anchor<Checked> = Anchor::new(0x08a2_5fab);
/// `(keys, first, end)`: a row's key for each channel
pub(crate) const DM_LIST_APPEND_KEYS: Anchor<unsafe extern "C" fn(*mut u8, *const u64, *const u64)> = Anchor::new(0x0159_522b);
/// `(out, is a group, member count, system DM kind)`: the line under a name
pub(crate) type DmListSubtitleFn = unsafe extern "win64" fn(*mut u8, usize, usize, usize) -> *mut u8;
pub(crate) static DM_LIST_SUBTITLE: Detour<DmListSubtitleFn> = Detour::new();

/// `(name, tags)`: a bot's, the owner's
pub(crate) const MEMBER_LIST_ADD_TAGS: Anchor<unsafe extern "C" fn(RetainedDiv, *mut c_void) -> RetainedDiv> = Anchor::new(0x0dde_0c5d);

/// Of `selectors.rs`: reads something of the account the panel is drawn for
pub(crate) const USER_PANEL_SELECT: Anchor<unsafe extern "C" fn(ClientRef) -> usize> = Anchor::new(0x08b9_7934);
/// `(out, an iterator)`
pub(crate) const USER_PANEL_COLLECT_PARTS: Anchor<unsafe extern "C" fn(*mut PhxVec<UserPanelPart>, *mut c_void) -> *mut PhxVec<UserPanelPart>> = Anchor::new(0x08d8_5fb2);
/// `(out, name, its length, element)`
pub(crate) const USER_PANEL_NEW_PART: Anchor<unsafe extern "C" fn(*mut UserPanelPart, *const u8, usize, *mut AnyElement)> = Anchor::new(0x08bf_49c8);

/// One of the boxes above your name
#[repr(transparent)]
pub(crate) struct UserPanelPart([u64; 0x168 / 8]);

impl UserPanelPart {
    /// `element` is the part's from then on
    pub(crate) unsafe fn new(name: &'static str, mut element: AnyElement) -> Self {
        let mut part = MaybeUninit::uninit();
        USER_PANEL_NEW_PART.get()(part.as_mut_ptr(), name.as_ptr(), name.len(), &mut element);
        part.assume_init()
    }
}
