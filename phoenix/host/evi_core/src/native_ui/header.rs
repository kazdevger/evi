//! Native GPUI toolbar icon-button injection (2.0.101989).
//! Appends plugin `Mount::HeaderActions` buttons directly into Phoenix's channel
//! header `Div` before `tb-pins` is attached, and exposes the shared GPUI `Div` + `Img` +
//! `Interactivity` `mouse_up_listeners` builder reused by `composer_actions`.
use super::*;
use crate::{
    native_rows::glyph_url,
    phx::{self, abi::DynVt, Div, Hitbox, PhxVec, Style},
    plugins::{
        people,
        services::{self, HeaderIcon},
    },
};
use evi_plugin::extensions::{
    ui::{Glyph, Mount},
    HeaderAnchor, Reply,
};
use std::{
    ffi::c_void,
    panic::{catch_unwind, AssertUnwindSafe},
    sync::{Arc, LazyLock},
};
use windows::Win32::{
    Foundation::{HWND, POINT},
    Graphics::Gdi::ScreenToClient,
    UI::WindowsAndMessaging::GetCursorPos,
};

static READY: AtomicBool = AtomicBool::new(false);

const CHAT_HEADER_ADD_PINS_SITE: usize = 0x089f_d572;
const MOUSE_UP_VEC_OFF: usize = 0x1b0;
/// GPUI's `MouseButton::Left`: `Navigate(Back | Forward)` takes 0 and 1. WM_LBUTTONUP passes 2 in
/// 2.0.101989 (0x0f09_20fe), 2.0.102170 and 2.0.102203.
const LEFT: u8 = 2;

/// The bubble phase (0) of the left button coming up
fn is_click(phase: u8, button: u8) -> bool {
    phase == 0 && button == LEFT
}

pub(super) fn interactivity_ready() -> bool {
    READY.load(Ordering::Acquire)
}

pub(crate) fn available() -> bool {
    interactivity_ready() && crate::native_rows::owns(evi_plugin::Place::DmList)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum IconMount {
    HeaderActions,
    ComposerActions,
}

impl IconMount {
    fn as_mount(self) -> Mount {
        match self {
            Self::HeaderActions => Mount::HeaderActions,
            Self::ComposerActions => Mount::ComposerActions,
        }
    }
}

pub(super) fn group() -> Group {
    Group {
        name: "native_header_actions",
        active: &READY,
        layout: Default::default(),
        uses: &[phx::DIV_INTERACTIVITY.was, phx::PHX_VEC_GROW_ONE_DYN.was, phx::HITBOX_IS_HOVERED.was],
        sites: vec![Site::new(CHAT_HEADER_ADD_PINS_SITE, phx::CHAT_HEADER_ADD_PINS.was, chat_header_add_pins_hook as *const ())],
        hook: None,
        data: &[],
        evidence: &[
            // Channel header toolbar builder right before `call phx::CHAT_HEADER_ADD_PINS`
            (0x089f_d567, &[0x48, 0x8d, 0x8d, 0xe0, 0x02, 0x00, 0x00, 0x48, 0x8d, 0x55, 0xd8]),
            (CHAT_HEADER_ADD_PINS_SITE + 5, &[0x90, 0x48, 0x8b, 0x85, 0xd8, 0x06, 0x00, 0x00]),
            (phx::CHAT_HEADER_ADD_PINS.was, &[0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53]),
            // `Div::interactivity(&mut self) -> &mut Interactivity`
            (phx::DIV_INTERACTIVITY.was, &[0x48, 0x83, 0xec, 0x28, 0x48, 0x8b, 0x01, 0x48, 0x85, 0xc0, 0x74, 0x06]),
            // `RawVec::<Box<dyn Fn>>::grow_one` (size 0x10, align 8)
            (phx::PHX_VEC_GROW_ONE_DYN.was, &[0x48, 0x83, 0xec, 0x28, 0x48, 0x8b, 0x11, 0x48, 0xc7, 0x44, 0x24, 0x20]),
            // `Hitbox::is_hovered(&self, window: &Window) -> bool`
            (phx::HITBOX_IS_HOVERED.was, &[0x56, 0x48, 0x83, 0xec, 0x30, 0x48, 0x8b, 0x09, 0x83, 0xba, 0x20, 0x1d]),
            // `Interactivity::mouse_up_listeners` layout: +0x1b0 cap, +0x1b8 ptr, +0x1c0 len
            (0x0005_7225, &[0x48, 0x8b, 0x9e, 0xc0, 0x01, 0x00, 0x00, 0x48, 0x3b, 0x9e, 0xb0, 0x01, 0x00, 0x00]),
        ],
    }
}

struct Click(Box<dyn Fn(HeaderAnchor)>);

/// Rust's `drop_in_place::<Box<dyn Fn>>` runs `vtable[0](data)` and skips `__rust_dealloc`
/// when `vtable[1]` (size) is 0, so GPUI frees `Click` through our allocator only.
static MOUSE_UP_VT: LazyLock<DynVt> = LazyLock::new(|| {
    DynVt([
        drop_click as *const () as usize,
        0,
        1,
        on_mouse_up as *const () as usize,
        on_mouse_up as *const () as usize,
        on_mouse_up as *const () as usize,
    ])
});

unsafe extern "C" fn drop_click(data: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if !data.is_null() {
            drop(Box::from_raw(data.cast::<Click>()));
        }
    }));
}

unsafe extern "C" fn on_mouse_up(
    data: *mut c_void,
    event: *const u8,
    phase: u8,
    hitbox: *const c_void,
    window: *mut c_void,
    _app: *mut c_void,
) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if data.is_null() || event.is_null() || hitbox.is_null() || window.is_null() {
            return;
        }
        // The button is at MouseUpEvent + 0x10
        if !is_click(phase, *event.add(0x10)) {
            return;
        }
        if !Hitbox::is_hovered(hitbox, window) {
            return;
        }
        let click = &*data.cast::<Click>();
        let hwnd = crate::pages::main_hwnd().unwrap_or(0);
        let mut pt = POINT::default();
        let (x, y) = if hwnd != 0
            && GetCursorPos(&mut pt).is_ok()
            && ScreenToClient(HWND(hwnd as _), &mut pt).as_bool()
        {
            (pt.x, pt.y)
        } else {
            (0, 0)
        };
        if !services::gestures::went_down_by(x, y) {
            return;
        }
        let anchor = HeaderAnchor {
            window: hwnd as u64,
            left: (x - 16).max(0),
            top: (y - 16).max(0),
            right: (x + 16).max(0),
            bottom: (y + 16).max(0),
        };
        (click.0)(anchor);
    }));
}

pub(super) unsafe fn attach_mouse_up(div: &mut Div, press: Box<dyn Fn(HeaderAnchor)>) {
    let interactivity = div.interactivity();
    if interactivity.is_null() {
        return;
    }
    let listeners = &mut *interactivity.add(MOUSE_UP_VEC_OFF).cast::<PhxVec<[usize; 2]>>();
    let vt: *const DynVt = &*MOUSE_UP_VT;
    let click = Box::into_raw(Box::new(Click(press)));
    if !listeners.push_dyn([click as usize, vt as usize]) {
        drop(Box::from_raw(click));
    }
}

/// Logical pixels
const ICON: f32 = 20.0;

fn icon_uri(icon: &HeaderIcon, argb: u32) -> Option<Arc<str>> {
    glyph_url(&Glyph { image: icon.image.clone(), argb: Some(argb), fallback: None }, ICON)
}

/// As Phoenix's own toolbar and composer buttons: their icon centred, corners of 8 px
unsafe fn button_style(style: Style) {
    style.flex_none().corner_radius(8.0).relative().flex().items_center().justify_center().pointing_hand();
}

/// Appends up to 8 clickable 32x32 GPUI icon buttons (20x20 centered PNG `Img` + `MOUSE_UP_VT`)
/// into `parent`. Caller must ensure `interactivity_ready()` and that `native_rows` is ready.
pub(super) unsafe fn append_icon_buttons(
    parent: &mut Div,
    mount: IconMount,
    icons: Vec<HeaderIcon>,
) {
    if icons.is_empty() {
        return;
    }
    let argb = people::interactive_argb();
    for icon in icons.into_iter().take(8) {
        let Some(uri) = icon_uri(&icon, argb) else { continue };
        let mut btn = Div::sized(32.0, 32.0);
        button_style(btn.style_mut());

        let mut inner = Div::sized(ICON, ICON);
        inner.style_mut().flex_none();
        inner.push_image(&uri);
        btn.push_div(inner);

        attach_mouse_up(&mut btn, Box::new(move |anchor| {
            if matches!(services::mount_icon_pressed(mount.as_mount(), &icon, anchor), Some(Reply::Pass)) {
                crate::render::open_plugin_dialog(icon.id.clone());
            }
        }));
        parent.push_div(btn);
    }
}

unsafe extern "C" fn chat_header_add_pins_hook(out: *mut Div, input: *mut Div, ctx: *const c_void) -> *mut Div {
    if available() && !input.is_null() {
        let _ = crate::cost::ui(crate::cost::Group::Views, || catch_unwind(AssertUnwindSafe(|| {
            if let Some(icons) = services::header_icons() {
                append_icon_buttons(&mut *input, IconMount::HeaderActions, icons);
            }
        })));
    }
    phx::CHAT_HEADER_ADD_PINS.get()(out, input, ctx)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_left_click_presses_a_button() {
        assert!(is_click(0, LEFT));
        assert!(!is_click(1, LEFT));
        // Back, forward, right, middle
        assert!([0, 1, 3, 4].iter().all(|b| !is_click(0, *b)));
    }

    #[test]
    fn a_button_has_round_corners_and_no_border() {
        let mut s = [0u8; 0x280];
        unsafe { button_style(Style::of(&mut s)) };
        assert!(s[0x110..0x130].iter().all(|b| *b == 0), "border widths");
        for corner in s[0x130..0x150].chunks(8) {
            assert_eq!(corner, [[0; 4], 8.0_f32.to_le_bytes()].concat());
        }
        assert_eq!([s[0x275], s[0x277], s[0x279], s[0x27c], s[0x27d]], [0, 1, 4, 4, 5]);
    }

    #[test]
    fn header_vtable_has_zero_size_for_safe_cross_allocator_drop() {
        let vt = &*MOUSE_UP_VT;
        assert_eq!(vt.0[1], 0);
        assert_eq!(vt.0[2], 1);
        assert_ne!(vt.0[0], 0);
        assert_eq!(vt.0[3], vt.0[5]);
    }
}
