//! GPUI's pictures: `Img` for a `Div`, `SvgIcon` for a `RetainedDiv`.
use super::{Anchor, AnyElement, PhxString, SharedString};
use std::mem::MaybeUninit;

pub(crate) const IMG_NEW: Anchor<unsafe extern "C" fn(*mut Img, *const ImageSource) -> *mut Img> = Anchor::new(0x0dcb_37a0);
/// Width and height all of the parent's, its shape kept
pub(crate) const IMG_SIZE_FULL: Anchor<unsafe extern "C" fn(*mut Img, *const Img) -> *mut Img> = Anchor::new(0x0b52_4090);
pub(crate) const IMG_INTO_ANY: Anchor<unsafe extern "C" fn(*mut AnyElement, *mut Img) -> *mut AnyElement> = Anchor::new(0x0d26_0f52);

#[repr(C, align(8))]
pub(crate) struct ImageSource {
    tag: u64,
    uri: SharedString,
}
const _: () = assert!(size_of::<ImageSource>() == 0x20);

#[repr(C, align(8))]
pub(crate) struct Img([MaybeUninit<u8>; 0x568]);
const _: () = assert!(size_of::<Img>() == 0x568);

impl Img {
    /// A data: or file: address
    pub(crate) unsafe fn new(uri: &str) -> Self {
        let source = ImageSource { tag: 0, uri: SharedString::new(uri) };
        let mut img = Self([MaybeUninit::uninit(); 0x568]);
        IMG_NEW.get()(&mut img, &source);
        img
    }

    pub(crate) unsafe fn size_full(self) -> Self {
        let mut full = Self([MaybeUninit::uninit(); 0x568]);
        IMG_SIZE_FULL.get()(&mut full, &self);
        full
    }

    /// The arena has it from then on
    pub(crate) unsafe fn into_any(mut self) -> AnyElement {
        let mut element = [0; 4];
        IMG_INTO_ANY.get()(&mut element, &mut self);
        element
    }
}

/// `(out, address, size in px, 0)`
pub(crate) const SVG_ICON_NEW: Anchor<unsafe extern "C" fn(*mut SvgIcon, *const PhxString, f32, u8) -> *mut SvgIcon> = Anchor::new(0x0a04_54ca);
pub(crate) const SVG_ICON_INTO_ANY: Anchor<unsafe extern "C" fn(*mut [u8; 32], *mut SvgIcon) -> *mut [u8; 32]> = Anchor::new(0x0062_1a1a);

#[repr(transparent)]
pub(crate) struct SvgIcon([u8; 0xa8]);

impl SvgIcon {
    /// Phoenix has `src` from then on
    pub(crate) unsafe fn new(src: &PhxString, px: f32) -> Self {
        let mut icon = Self([0; 0xa8]);
        SVG_ICON_NEW.get()(&mut icon, src, px, 0);
        icon.0[0x9d] = 1; // Matches Phoenix's SVG icon builder at 0x906c55a.
        icon
    }

    pub(crate) unsafe fn into_any(mut self) -> [u8; 32] {
        let mut element = [0; 32];
        SVG_ICON_INTO_ANY.get()(&mut element, &mut self);
        element
    }
}
