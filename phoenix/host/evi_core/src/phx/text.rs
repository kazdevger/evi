//! GPUI's text.
use super::{Anchor, AnyElement, Scanned};
use crate::hook::Detour;
use std::ffi::c_void;

/// `(out, text, its length)`
pub(crate) const SHARED_STRING_NEW: Anchor<unsafe extern "C" fn(*mut u8, *const u8, usize) -> *mut u8> = Anchor::new(0x0dce_5663);
/// `SHARED_STRING_NEW` again, found by what it is: menus work where Evi knows no places
pub(crate) static SHARED_STRING_NEW_FOUND: Scanned<unsafe extern "C" fn(*mut u8, *const u8, usize) -> *mut u8> = Scanned::new();
/// Moves it into the arena
pub(crate) const SHARED_STRING_INTO_ANY: Anchor<unsafe extern "C" fn(*mut AnyElement, *mut SharedString) -> *mut AnyElement> = Anchor::new(0x0ce9_dfe0);

/// Reading one: `abi::read_smol`
#[repr(transparent)]
pub(crate) struct SharedString([u64; 3]);

impl SharedString {
    pub(crate) unsafe fn new(text: &str) -> Self {
        let mut string = Self([0; 3]);
        Self::write((&raw mut string).cast(), text);
        string
    }

    /// `out` has room for one, with nothing in it to drop
    pub(crate) unsafe fn write(out: *mut u8, text: &str) {
        SHARED_STRING_NEW.get()(out, text.as_ptr(), text.len());
    }

    pub(crate) unsafe fn into_any(mut self) -> AnyElement {
        let mut element = [0; 4];
        SHARED_STRING_INTO_ANY.get()(&mut element, &mut self);
        element
    }
}

/// shape_text(out, self, text: &SharedString, font_size, runs, runs_len, wrap_width: Option<Pixels>
/// (tag, value), line_clamp: Option<usize> (two words), a flag): Rust's ABI on x64 Windows, the same
/// slots as C's
pub(crate) type ShapeTextFn = unsafe extern "C" fn(*mut c_void, *mut c_void, *const u8, f32, *const u8, usize, usize, usize, usize, usize, usize) -> *mut c_void;
pub(crate) static TEXT_SYSTEM_SHAPE_TEXT: Detour<ShapeTextFn> = Detour::new();
/// `(window, args)`, args a block the callers fill
pub(crate) type PaintLineFn = unsafe extern "C" fn(*mut c_void, *mut u8) -> *mut c_void;
pub(crate) static TEXT_SYSTEM_PAINT_LINE: Detour<PaintLineFn> = Detour::new();
/// `(text system, font)`
pub(crate) type ResolveFontFn = unsafe extern "C" fn(*mut u8, *const u8) -> usize;
pub(crate) static TEXT_SYSTEM_RESOLVE_FONT_LOCAL: Detour<ResolveFontFn> = Detour::new();
pub(crate) static TEXT_SYSTEM_RESOLVE_FONT_SHARED: Detour<ResolveFontFn> = Detour::new();

/// `(out, element id, text)`: text with an id of its own, from a `SharedString`
pub(crate) const LABEL_NEW: Anchor<unsafe extern "C" fn(*mut u8, *const u8, *const u8) -> *mut u8> = Anchor::new(0x0158_df72);
/// The same from an `Arc<str>`, `(.., arc, its length)`
pub(crate) const LABEL_NEW_ARC: Anchor<unsafe extern "C" fn(*mut u8, *const u8, *const u8, usize) -> *mut u8> = Anchor::new(0x03be_676b);
