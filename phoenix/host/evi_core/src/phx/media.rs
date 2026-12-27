//! Pictures and sounds: the GIF picker, the media viewer, previews and the notification sound.
use super::{Anchor, PhxString};
use crate::hook::Detour;
use std::ffi::c_void;

/// `(favourites, link)`
pub(crate) const GIF_PICKER_IS_FAVORITE: Anchor<unsafe extern "C" fn(usize, *const PhxString) -> u8> = Anchor::new(0x0e34_5508);
/// `(out, link)`: the menu of a GIF among the search's, and among a category's
pub(crate) type GifMenuFn = unsafe extern "C" fn(*mut u8, *const PhxString) -> *mut u8;
pub(crate) const GIF_PICKER_SEARCH_MENU: Anchor<GifMenuFn> = Anchor::new(0x02f8_3f19);
pub(crate) const GIF_PICKER_RESULTS_MENU: Anchor<GifMenuFn> = Anchor::new(0x02f8_40e0);
/// `(out, id, its length, label)`
pub(crate) const GIF_PICKER_NEW_ROW: Anchor<unsafe extern "C" fn(*mut u8, *const u8, usize, *mut u64) -> *mut u8> = Anchor::new(0x0da7_fca0);
/// `(out, handler, an Rc, its closure's table)`
pub(crate) const GIF_PICKER_BIND_ROW: Anchor<unsafe extern "C" fn(*mut u64, *mut u8, *mut c_void, *const usize) -> *mut u8> = Anchor::new(0x02fb_b5ac);
/// `(out, menu, row)`
pub(crate) const GIF_PICKER_PUSH_ROW: Anchor<unsafe extern "C" fn(*mut u64, *mut u8, *mut u8) -> *mut u8> = Anchor::new(0x0da8_04f2);

/// Each step's `out` is a changed copy of what it was given: the caller puts it back
pub(crate) struct GifPicker;

impl GifPicker {
    pub(crate) unsafe fn new_row(row: *mut u8, id: &str, label: &mut [u64; 3]) {
        GIF_PICKER_NEW_ROW.get()(row, id.as_ptr(), id.len(), label.as_mut_ptr());
    }

    /// `rc` is the handler's from then on
    pub(crate) unsafe fn bind_row(out: &mut [u64; 7], handler: *mut u8, rc: *mut c_void, table: *const usize) {
        GIF_PICKER_BIND_ROW.get()(out.as_mut_ptr(), handler, rc, table);
    }

    pub(crate) unsafe fn push_row(out: &mut [u64; 0xb0 / 8], menu: *mut u8, row: *mut u8) {
        GIF_PICKER_PUSH_ROW.get()(out.as_mut_ptr(), menu, row);
    }
}

/// `(viewer, factor, cursor: &Option<Point>, app)`
pub(crate) const VIEWER_SET_ZOOM: Anchor<unsafe extern "C" fn(*mut u8, f32, *const u8, *mut u8)> = Anchor::new(0x0549_74f0);
pub(crate) const VIEWER_TOGGLE_ZOOM: Anchor<unsafe extern "C" fn(*mut u8, *const u8, *mut u8)> = Anchor::new(0x0548_7db6);
/// `(factor, the wheel's movement) -> factor`
pub(crate) const VIEWER_WHEEL_ZOOM: Anchor<unsafe extern "C" fn(f32, f32) -> f32> = Anchor::new(0x0f3e_e776);
/// `(factor) -> factor`
pub(crate) const VIEWER_ZOOM_OUT: Anchor<unsafe extern "C" fn(f32) -> f32> = Anchor::new(0x0f3e_ecc0);

pub(crate) struct Viewer;

impl Viewer {
    pub(crate) unsafe fn set_zoom(viewer: *mut u8, factor: f32, cursor: *const u8, app: *mut u8) {
        VIEWER_SET_ZOOM.get()(viewer, factor, cursor, app);
    }
}

/// `(out: *mut Vec<u8>, rgba, len, width, height, to width, to height)`, returns `out`
pub(crate) const PLACEHOLDER_SCALE: Anchor<unsafe extern "C" fn(*mut [usize; 3], *const u8, usize, u32, u32, u32, u32) -> *mut [usize; 3]> = Anchor::new(0x0d2b_9158);

/// `(sound, app)`
pub(crate) type NotificationSoundPlayFn = unsafe extern "C" fn(*const u8, *mut u8);
pub(crate) static NOTIFICATION_SOUND_PLAY: Detour<NotificationSoundPlayFn> = Detour::new();
