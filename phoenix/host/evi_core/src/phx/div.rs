//! GPUI's `Div` as Phoenix's lists and bars build it: 0x88 bytes that move from one step to the
//! next, `(out, div, ..)`, and into the arena at the end.
use super::{Anchor, Img, SharedString};
use std::{ffi::c_void, mem::MaybeUninit};

pub(crate) const DIV_NEW: Anchor<unsafe extern "C" fn(*mut Div) -> *mut Div> = Anchor::new(0x0cfd_50a0);
pub(crate) const DIV_STYLE_MUT: Anchor<unsafe extern "C" fn(*mut Div) -> *mut u8> = Anchor::new(0x0cfe_9580);
pub(crate) const DIV_PUSH: Anchor<unsafe extern "C" fn(*mut Div, *mut AnyElement)> = Anchor::new(0x0cf3_5b10);
pub(crate) const DIV_INTO_ANY: Anchor<IntoAnyFn> = Anchor::new(0x0cff_dc80);
/// What's in the `Vec<AnyElement>` goes after the div's own children, at +0x40
pub(crate) const DIV_CHILDREN: Anchor<unsafe extern "C" fn(*mut Div, *mut Div, *mut u8) -> *mut Div> = Anchor::new(0x0b1e_5170);
pub(crate) const DIV_CHILD_DIV: Anchor<unsafe extern "C" fn(*mut Div, *mut Div, *mut Div) -> *mut Div> = Anchor::new(0x0b1e_4570);
pub(crate) const DIV_CHILD_ANY: Anchor<ChildAnyFn> = Anchor::new(0x0dcb_cd50);
/// The same code, in Phoenix a second time: the message box's
pub(crate) const DIV_CHILD_ANY_COMPOSER: Anchor<ChildAnyFn> = Anchor::new(0x0b7e_b190);
/// `children` of an `Option<AnyElement>`
pub(crate) const DIV_CHILDREN_OPTION_ANY: Anchor<ChildAnyFn> = Anchor::new(0x0b1e_50f0);
/// `children` of an `Option<Div>`, two times over: the friends' and the DMs'
pub(crate) const DIV_CHILDREN_OPTION_DIV_FRIEND: Anchor<ChildrenOptionDivFn> = Anchor::new(0x0cf3_ea70);
pub(crate) const DIV_CHILDREN_OPTION_DIV_DM: Anchor<ChildrenOptionDivFn> = Anchor::new(0x0b1e_4ec0);
/// A `Stateful<Div>`'s: a div with an id, laid out as any other
pub(crate) const STATEFUL_DIV_INTO_ANY: Anchor<IntoAnyFn> = Anchor::new(0x0cff_cad0);
/// `(out, div)`: into a larger element that Phoenix scales and fades, not an `AnyElement`
pub(crate) const DIV_INTO_ANIMATED: Anchor<unsafe extern "C" fn(*mut c_void, *mut Div) -> *mut c_void> = Anchor::new(0x0b61_2f00);
/// `(&mut self) -> &mut Interactivity`
pub(crate) const DIV_INTERACTIVITY: Anchor<unsafe extern "C" fn(*mut Div) -> *mut u8> = Anchor::new(0x0cfe_a780);
pub(crate) const DIV_CURSOR_POINTER: Anchor<unsafe extern "C" fn(*mut Div, *mut Div) -> *mut Div> = Anchor::new(0x0b52_25a0);
pub(crate) const DIV_TEXT_VARIANT: Anchor<unsafe extern "C" fn(*mut Div, *mut Div, u16) -> *mut Div> = Anchor::new(0x0b52_5730);
/// Overflow hidden, one line, an ellipsis
pub(crate) const DIV_TRUNCATE: Anchor<unsafe extern "C" fn(*mut Div, *mut Div) -> *mut Div> = Anchor::new(0x0b52_53a0);
/// `(out, div, name, its length, RGBA)`: copies the name, boxes a style with that background
pub(crate) const DIV_GROUP_HOVER_BACKGROUND: Anchor<unsafe extern "C" fn(*mut Div, *mut Div, *const u8, usize, u32) -> *mut Div> = Anchor::new(0x0379_b221);

pub(crate) type ChildAnyFn = unsafe extern "C" fn(*mut Div, *mut Div, *mut AnyElement) -> *mut Div;
/// The last is 1 and a div, or 0
pub(crate) type ChildrenOptionDivFn = unsafe extern "C" fn(*mut Div, *mut Div, *mut c_void) -> *mut Div;
pub(crate) type IntoAnyFn = unsafe extern "C" fn(*mut AnyElement, *mut Div) -> *mut AnyElement;

/// An `AnyElement`: its arena's mark, itself, its table, and an arena of its own (none)
pub(crate) type AnyElement = [u64; 4];

#[repr(C, align(8))]
pub(crate) struct Div([MaybeUninit<u8>; 0x88]);
const _: () = assert!(size_of::<Div>() == 0x88);

impl Div {
    pub(crate) unsafe fn new() -> Self {
        let mut div = Self([MaybeUninit::uninit(); 0x88]);
        DIV_NEW.get()(&mut div);
        div
    }

    pub(crate) unsafe fn style_mut(&mut self) -> Style {
        Style(DIV_STYLE_MUT.get()(self))
    }

    /// The arena has it from then on
    pub(crate) unsafe fn into_any(&mut self) -> AnyElement {
        let mut element = [0; 4];
        DIV_INTO_ANY.get()(&mut element, self);
        element
    }

    /// `element` is this div's from then on
    pub(crate) unsafe fn push(&mut self, element: *mut AnyElement) {
        DIV_PUSH.get()(self, element);
    }

    pub(crate) unsafe fn interactivity(&mut self) -> *mut u8 {
        DIV_INTERACTIVITY.get()(self)
    }

    pub(crate) unsafe fn text_variant(mut self, variant: u16) -> Self {
        let mut out = MaybeUninit::uninit();
        DIV_TEXT_VARIANT.get()(out.as_mut_ptr(), &mut self, variant);
        out.assume_init()
    }

    pub(crate) unsafe fn truncate(mut self) -> Self {
        let mut out = MaybeUninit::uninit();
        DIV_TRUNCATE.get()(out.as_mut_ptr(), &mut self);
        out.assume_init()
    }

    /// While the mouse is on the group `name`
    pub(crate) unsafe fn group_hover_background(mut self, name: &[u8], rgba: u32) -> Self {
        let mut out = MaybeUninit::uninit();
        DIV_GROUP_HOVER_BACKGROUND.get()(out.as_mut_ptr(), &mut self, name.as_ptr(), name.len(), rgba);
        out.assume_init()
    }
}

/// Of the above
impl Div {
    /// Its children stand in a row, centred
    pub(crate) unsafe fn row() -> Self {
        let mut div = Self::new();
        div.style_mut().flex().items_center();
        div
    }

    pub(crate) unsafe fn sized(width: f32, height: f32) -> Self {
        let mut div = Self::new();
        div.style_mut().width(width).height(height);
        div
    }

    pub(crate) unsafe fn push_div(&mut self, mut div: Self) {
        self.push(&mut div.into_any());
    }

    /// `uri`, as large as the div with its shape kept
    pub(crate) unsafe fn push_image(&mut self, uri: &str) {
        self.push(&mut Img::new(uri).size_full().into_any());
    }

    pub(crate) unsafe fn push_text(&mut self, text: &str) {
        self.push(&mut SharedString::new(text).into_any());
    }
}

/// A div's `StyleRefinement`, where GPUI's own setters write
#[derive(Clone, Copy)]
pub(crate) struct Style(*mut u8);

const COLOUR: usize = 0x88;
const GROW: usize = 0xf0;
const SHRINK: usize = 0xf8;
/// The border widths are the four before them
const CORNER_RADII: usize = 0x130;
const BACKGROUND: usize = 0x150;
/// Top, right, bottom, left
const PADDING: usize = 0x198;
const GAP: [usize; 2] = [0x1b8, 0x1c0];
/// Top, right, bottom, left
const INSET: usize = 0x1c8;
const WIDTH: usize = 0x1e8;
const HEIGHT: usize = 0x1f0;
const MIN_WIDTH: usize = 0x1f8;
const MARGIN_LEFT: usize = 0x230;
const BASIS: usize = 0x238;
const POSITION: usize = 0x275;
const DISPLAY: usize = 0x277;
const FLEX_DIRECTION: usize = 0x278;
const ALIGN_ITEMS: usize = 0x279;
const JUSTIFY_CONTENT: usize = 0x27c;
const CURSOR: usize = 0x27d;

impl Style {
    #[cfg(test)]
    pub(crate) fn of(style: &mut [u8; 0x280]) -> Self {
        Self(style.as_mut_ptr())
    }

    unsafe fn byte(self, at: usize, value: u8) -> Self {
        self.0.add(at).write(value);
        self
    }

    unsafe fn length(self, at: usize, unit: u32, value: f32) -> Self {
        self.0.add(at).cast::<[u32; 2]>().write([unit, value.to_bits()]);
        self
    }

    unsafe fn px(self, at: usize, value: f32) -> Self {
        self.length(at, 0, value)
    }

    pub(crate) unsafe fn width(self, px: f32) -> Self {
        self.px(WIDTH, px)
    }

    pub(crate) unsafe fn height(self, px: f32) -> Self {
        self.px(HEIGHT, px)
    }

    pub(crate) unsafe fn min_width(self, px: f32) -> Self {
        self.px(MIN_WIDTH, px)
    }

    /// All of its parent's
    pub(crate) unsafe fn width_full(self) -> Self {
        self.length(WIDTH, 2, 1.0)
    }

    /// All of its parent's
    pub(crate) unsafe fn height_full(self) -> Self {
        self.length(HEIGHT, 2, 1.0)
    }

    pub(crate) unsafe fn margin_left(self, px: f32) -> Self {
        self.px(MARGIN_LEFT, px)
    }

    pub(crate) unsafe fn padding(self, sides: [f32; 4]) -> Self {
        for (i, px) in sides.into_iter().enumerate() {
            self.px(PADDING + 8 * i, px);
        }
        self
    }

    pub(crate) unsafe fn padding_x(self, px: f32) -> Self {
        self.px(PADDING + 8, px).px(PADDING + 24, px)
    }

    pub(crate) unsafe fn gap(self, px: f32) -> Self {
        self.px(GAP[0], px).px(GAP[1], px)
    }

    pub(crate) unsafe fn corner_radius(self, px: f32) -> Self {
        for corner in 0..4 {
            self.px(CORNER_RADII + 8 * corner, px);
        }
        self
    }

    /// Hsla. As GPUI's own setter writes one: solid (0) in sRGB (0), the colour, no gradient.
    /// (+0x250 is the border's colour, which shows nothing without a border's width.)
    pub(crate) unsafe fn background(self, colour: [f32; 4]) -> Self {
        self.0.add(BACKGROUND).cast::<[u32; 2]>().write([0, 0]);
        self.0.add(BACKGROUND + 8).cast::<[f32; 4]>().write(colour);
        self.0.add(BACKGROUND + 0x18).write_bytes(0, 0x30);
        self
    }

    /// Hsla, of its text
    pub(crate) unsafe fn colour(self, colour: [f32; 4]) -> Self {
        self.0.add(COLOUR).cast::<u32>().write(1);
        self.0.add(COLOUR + 4).cast::<[f32; 4]>().write(colour);
        self
    }

    /// Out of its parent's layout, `top` and `left` from its corner
    pub(crate) unsafe fn absolute(self, top: f32, left: f32) -> Self {
        self.byte(POSITION, 1).px(INSET, top).px(INSET + 24, left)
    }

    /// Out of its parent's layout, all over it
    pub(crate) unsafe fn cover(self) -> Self {
        self.byte(POSITION, 1);
        for edge in 0..4 {
            self.px(INSET + 8 * edge, 0.0);
        }
        self
    }

    pub(crate) unsafe fn relative(self) -> Self {
        self.byte(POSITION, 0)
    }

    pub(crate) unsafe fn flex(self) -> Self {
        self.byte(DISPLAY, 1)
    }

    pub(crate) unsafe fn flex_column(self) -> Self {
        self.flex().byte(FLEX_DIRECTION, 1)
    }

    /// No growing, no shrinking, basis auto
    pub(crate) unsafe fn flex_none(self) -> Self {
        self.length(GROW, 1, 0.0).length(SHRINK, 1, 0.0);
        self.0.add(BASIS).cast::<u64>().write(0xffff_ffff);
        self
    }

    pub(crate) unsafe fn items_center(self) -> Self {
        self.byte(ALIGN_ITEMS, 4)
    }

    pub(crate) unsafe fn justify_center(self) -> Self {
        self.byte(JUSTIFY_CONTENT, 4)
    }

    pub(crate) unsafe fn pointing_hand(self) -> Self {
        self.byte(CURSOR, 5)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where GPUI's own setters write in 2.0.101989 (the groups' evidence)
    #[test]
    fn a_style_is_written_as_gpui_writes_it() {
        fn written(set: impl FnOnce(Style) -> Style) -> Vec<(usize, u8)> {
            let mut bytes = [0u8; 0x280];
            set(Style::of(&mut bytes));
            bytes.iter().enumerate().filter(|b| *b.1 != 0).map(|(i, b)| (i, *b)).collect()
        }
        let px = |at: usize, v: f32| (0..4).map(move |i| (at + 4 + i, v.to_bits().to_le_bytes()[i])).filter(|b| b.1 != 0).collect::<Vec<_>>();
        unsafe {
            assert_eq!(written(|s| s.width(12.0)), px(0x1e8, 12.0));
            assert_eq!(written(|s| s.height(12.0)), px(0x1f0, 12.0));
            assert_eq!(written(|s| s.min_width(12.0)), px(0x1f8, 12.0));
            assert_eq!(written(|s| s.margin_left(12.0)), px(0x230, 12.0));
            assert_eq!(written(|s| s.width_full()), [vec![(0x1e8, 2)], px(0x1e8, 1.0)].concat());
            assert_eq!(written(|s| s.padding([1.0, 2.0, 3.0, 4.0])), [px(0x198, 1.0), px(0x1a0, 2.0), px(0x1a8, 3.0), px(0x1b0, 4.0)].concat());
            assert_eq!(written(|s| s.padding_x(10.0)), [px(0x1a0, 10.0), px(0x1b0, 10.0)].concat());
            assert_eq!(written(|s| s.absolute(5.0, 7.0)), [px(0x1c8, 5.0), px(0x1e0, 7.0), vec![(0x275, 1)]].concat());
            assert_eq!(written(|s| s.height_full()), [vec![(0x1f0, 2)], px(0x1f0, 1.0)].concat());
            assert_eq!(written(|s| s.gap(6.0)), [px(0x1b8, 6.0), px(0x1c0, 6.0)].concat());
            assert_eq!(written(|s| s.corner_radius(4.0)), [0x130, 0x138, 0x140, 0x148].map(|at| px(at, 4.0)).concat());
            // An Hsla has no unit in front
            let hsla = |at: usize| [0.25, 0.5, 0.75, 1.0].iter().enumerate().flat_map(|(i, &v)| px(at - 4 + 4 * i, v)).collect::<Vec<_>>();
            assert_eq!(written(|s| s.background([0.25, 0.5, 0.75, 1.0])), hsla(0x158));
            assert_eq!(written(|s| s.colour([0.25, 0.5, 0.75, 1.0])), [vec![(0x88, 1)], hsla(0x8c)].concat());
            let mut old = [0xffu8; 0x280];
            Style::of(&mut old).cover().background([0.0; 4]);
            assert!(old[0x1c8..0x1e8].iter().all(|b| *b == 0) && old[0x150..0x198].iter().all(|b| *b == 0));
            assert_eq!([old[0x14f], old[0x198], old[0x1c7], old[0x1e8], old[0x275]], [0xff, 0xff, 0xff, 0xff, 1]);
            assert_eq!(written(|s| s.flex_column().items_center().justify_center().pointing_hand()), [(0x277, 1), (0x278, 1), (0x279, 4), (0x27c, 4), (0x27d, 5)]);
        }
    }
}
