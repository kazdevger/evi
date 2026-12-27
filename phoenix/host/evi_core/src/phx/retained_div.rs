//! The other kind of box Phoenix builds, in the chat, profiles and the member list: one pointer that
//! each step takes and gives back, `(div, ..) -> div`.
use super::Anchor;
use std::ffi::c_void;

type StepFn = unsafe extern "C" fn(RetainedDiv) -> RetainedDiv;
type ChildFn = unsafe extern "C" fn(RetainedDiv, RetainedDiv) -> RetainedDiv;
type PxFn = unsafe extern "C" fn(RetainedDiv, f32) -> RetainedDiv;

pub(crate) const RETAINED_DIV_NEW: Anchor<unsafe extern "C" fn() -> RetainedDiv> = Anchor::new(0x06c3_f7f0);
pub(crate) const RETAINED_DIV_SIZE: Anchor<PxFn> = Anchor::new(0x1253_13ea);
pub(crate) const RETAINED_DIV_MIN_WIDTH: Anchor<PxFn> = Anchor::new(0x1253_46fd);
pub(crate) const RETAINED_DIV_GAP: Anchor<PxFn> = Anchor::new(0x0824_36d5);
pub(crate) const RETAINED_DIV_BACKGROUND: Anchor<unsafe extern "C" fn(RetainedDiv, *const [f32; 4]) -> RetainedDiv> = Anchor::new(0x1253_0e8b);
pub(crate) const RETAINED_DIV_FLEX: Anchor<StepFn> = Anchor::new(0x1254_dda2);
pub(crate) const RETAINED_DIV_ITEMS_CENTER: Anchor<StepFn> = Anchor::new(0x1254_e0cb);
pub(crate) const RETAINED_DIV_CHILD: Anchor<ChildFn> = Anchor::new(0x1250_c5e7);
/// The same code, in Phoenix three times: a full profile's and the voice list's
pub(crate) const RETAINED_DIV_CHILD_PROFILE: Anchor<ChildFn> = Anchor::new(0x08dd_7090);
pub(crate) const RETAINED_DIV_CHILD_VOICE: Anchor<ChildFn> = Anchor::new(0x06c8_3d3c);
/// `child` of an element of 0x168 bytes
pub(crate) const RETAINED_DIV_CHILD_HOSTED: Anchor<unsafe extern "C" fn(RetainedDiv, *mut c_void) -> RetainedDiv> = Anchor::new(0x0ab5_59e0);
/// `(div, text)`: what a screen reader says
pub(crate) const RETAINED_DIV_ARIA_LABEL: Anchor<unsafe extern "C" fn(RetainedDiv, *const u8) -> RetainedDiv> = Anchor::new(0x0004_3eb7);
/// What its children are pushed on
pub(crate) const RETAINED_DIV_INNER_MUT: Anchor<unsafe extern "C" fn(*mut RetainedDiv) -> *mut c_void> = Anchor::new(0x0b01_ece0);
/// `(inner_mut's, element)`
pub(crate) const RETAINED_DIV_PUSH: Anchor<unsafe extern "C" fn(*mut c_void, *const [u8; 32])> = Anchor::new(0x0ae2_e1a0);
/// `(div, name, its length, number)`: an element id of both
pub(crate) const RETAINED_DIV_ID_NUMBER: Anchor<unsafe extern "C" fn(RetainedDiv, *const u8, usize, u64) -> RetainedDiv> = Anchor::new(0x06c5_4879);

#[repr(transparent)]
#[derive(Clone, Copy)]
pub(crate) struct RetainedDiv(*mut c_void);

impl RetainedDiv {
    pub(crate) const NULL: Self = Self(std::ptr::null_mut());

    pub(crate) fn is_null(self) -> bool {
        self.0.is_null()
    }

    pub(crate) unsafe fn new() -> Self {
        RETAINED_DIV_NEW.get()()
    }

    /// As wide as high
    pub(crate) unsafe fn size(self, px: f32) -> Self {
        RETAINED_DIV_SIZE.get()(self, px)
    }

    pub(crate) unsafe fn min_width(self, px: f32) -> Self {
        RETAINED_DIV_MIN_WIDTH.get()(self, px)
    }

    pub(crate) unsafe fn gap(self, px: f32) -> Self {
        RETAINED_DIV_GAP.get()(self, px)
    }

    /// Hsla
    pub(crate) unsafe fn background(self, colour: &[f32; 4]) -> Self {
        RETAINED_DIV_BACKGROUND.get()(self, colour)
    }

    pub(crate) unsafe fn flex(self) -> Self {
        RETAINED_DIV_FLEX.get()(self)
    }

    pub(crate) unsafe fn items_center(self) -> Self {
        RETAINED_DIV_ITEMS_CENTER.get()(self)
    }

    pub(crate) unsafe fn child(self, child: Self) -> Self {
        RETAINED_DIV_CHILD.get()(self, child)
    }

    pub(crate) unsafe fn push(&mut self, element: &[u8; 32]) {
        let inner = RETAINED_DIV_INNER_MUT.get()(self);
        RETAINED_DIV_PUSH.get()(inner, element);
    }
}
