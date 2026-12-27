//! Friends and DM rows, and pictures for any of Phoenix's `Div`s.
use super::*;
use crate::phx::{abi, Div, DIV_CHILDREN_OPTION_DIV_DM, DIV_CHILDREN_OPTION_DIV_FRIEND};
use std::ffi::c_void;

pub(super) const FRIEND_SITE: usize = 0x02a8_70f9;
pub(super) const DM_SITE: usize = 0x11de_ac85;
/// Where one function of Phoenix's calls the three of them, one after the other, for one image
pub(super) const IMG_NEW_CALL: usize = 0x0aa1_096f;
pub(super) const IMG_SIZE_FULL_CALL: usize = 0x0aa1_0998;
pub(super) const IMG_INTO_ANY_CALL: usize = 0x0aa1_09a9;

pub(crate) unsafe fn push_picture(parent: &mut Div, uri: &str, size: f32, margin_left: f32) {
    push_tagged(parent, uri, size, margin_left, 0);
}

pub(super) unsafe fn push_tagged(parent: &mut Div, uri: &str, size: f32, margin_left: f32, tag: u32) {
    let mut slot = Div::sized(size, size);
    let style = slot.style_mut().min_width(size);
    if margin_left != 0.0 {
        style.margin_left(margin_left);
    }
    if tag != 0 {
        style.background(tips::background(tag));
    }
    slot.push_image(uri);
    parent.push_div(slot);
}

/// A box all over `parent`, out of its layout
pub(crate) unsafe fn push_cover(parent: &mut Div, colour: [f32; 4]) {
    let mut part = Div::new();
    part.style_mut().cover().background(colour);
    parent.push_div(part);
}

fn rgb_color(rgb: u32) -> [f32; 4] {
    let [_, r, g, b] = rgb.to_be_bytes();
    abi::rgb_to_hsla([r, g, b, 255])
}

/// Absolute guild marker leaves the rail item's measured size and hit area unchanged.
pub(crate) unsafe fn pin(parent: *mut Div, priority: usize, guild: bool) {
    if parent.is_null() || !READY.load(Ordering::Acquire) {
        return;
    }
    let _ = std::panic::catch_unwind(|| crate::cost::ui(crate::cost::Group::Rows, || {
        let parent = &mut *parent;
        if guild {
            let mut dot = Div::sized(8.0, 8.0);
            dot.style_mut().absolute(1.0, 3.0).corner_radius(4.0).background(rgb_color(pin_color(priority)));
            parent.push_div(dot);
        } else if let Some(url) = pin_url(priority) {
            push_picture(parent, &url, 16.0, 3.0);
        }
    }));
}

unsafe fn name(out: *mut Div, row: *mut Div, tag: *mut c_void, key: u64, dm: bool) -> *mut Div {
    let result = if dm { DIV_CHILDREN_OPTION_DIV_DM } else { DIV_CHILDREN_OPTION_DIV_FRIEND }.get()(out, row, tag);
    if READY.load(Ordering::Acquire) && !result.is_null() && key != 0 {
        let _ = std::panic::catch_unwind(|| crate::cost::ui(crate::cost::Group::Rows, || {
            let row = &mut *result;
            if dm {
                if let Some(rgb) = crate::native_ui::sidebar::color(key) {
                    let priority = usize::from(rgb != pin_color(0));
                    if let Some(url) = pin_url(priority) {
                        push_picture(row, &url, 16.0, 3.0);
                    }
                }
            }
            let (user, place) = if dm {
                let Some(user) = crate::discord::dm_user(key) else { return };
                (user, Place::DmList)
            } else {
                (key, Place::FriendsList)
            };
            for icon in marks(user, place) {
                push_tagged(row, &icon.url, 16.0, 3.0, icon.tag);
            }
        }));
    }
    result
}

pub(super) unsafe extern "C" fn div_children_option_div_friend_hook(out: *mut Div, row: *mut Div, tag: *mut c_void, user: u64) -> *mut Div {
    name(out, row, tag, user, false)
}

pub(super) unsafe extern "C" fn div_children_option_div_dm_hook(out: *mut Div, row: *mut Div, tag: *mut c_void, channel: u64) -> *mut Div {
    name(out, row, tag, channel, true)
}
