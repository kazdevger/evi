//! Buttons above the message box (`Mount::AboveComposer`), laid out by Phoenix (2.0.101989).
//!
//! chat/composer.rs builds `composer-area`, a block whose one child in the flow is the message box
//! (wrapped for its shake); the typing line hangs above it on its own. The row goes into that block
//! just before the message box, so the chat gives up its height and nothing is covered.
use super::{header::attach_mouse_up, mounts, *};
use crate::{
    native_rows::{glyph_url, lists::push_picture},
    phx::{AnyElement, Div, DIV_CHILD_ANY_COMPOSER},
    plugins::{people, services},
};
use evi_plugin::extensions::ui::{ButtonStyle, Glyph};
use std::{
    panic::{catch_unwind, AssertUnwindSafe},
};

static READY: AtomicBool = AtomicBool::new(false);

const MESSAGE_BOX_SITE: usize = 0x0618_b362;

pub(crate) fn available() -> bool {
    READY.load(Ordering::Acquire) && mounts::can_draw() && header::available()
}

pub(super) fn group() -> Group {
    Group {
        name: "native_above_composer",
        active: &READY,
        layout: Default::default(),
        uses: &[],
        sites: vec![Site::new(MESSAGE_BOX_SITE, DIV_CHILD_ANY_COMPOSER.was, div_child_any_composer_hook as *const ())],
        hook: None,
        data: &[(0x1493_3a78, b"composer-shaker")],
        evidence: &[
            // `lea rcx, "composer-shaker"; mov edx, 15`: the message box's shake, before the call
            (0x0618_b2d9, &[0x48, 0x8d, 0xd, 0x98, 0x87, 0x7a, 0xe, 0xba, 0xf, 0, 0, 0]),
            // out, parent (composer-area) and child (the message box) of the call
            (0x0618_b34d, &[0x48, 0x8d, 0x8d, 0x40, 0x1f, 0, 0, 0x48, 0x8d, 0x95, 0xd0, 0x17, 0, 0, 0x4c, 0x8d, 0x85, 0, 7, 0, 0]),
            // `child(out, parent, child)`: the child's element pushed on the parent itself, which is
            // then moved to `out` (0x88 bytes)
            (DIV_CHILD_ANY_COMPOSER.was, &[0x55, 0x56, 0x48, 0x83, 0xec, 0x78, 0x48, 0x8d, 0x6c, 0x24, 0x70]),
            (0x0b7e_b1c7, &[0x48, 0x8d, 0x55, 0xd0, 0x48, 0x8b, 0x4d, 0xf8, 0xe8, 0x3c, 0xa9, 0x74, 1, 0x90, 0x41, 0xb8, 0x88, 0, 0, 0]),
            // Style: display flex, items centred, padding left and right
            (0x0cff_d74f, &[0xc6, 0x80, 0x77, 2, 0, 0, 1]),
            (0x0b52_4a83, &[0xc6, 0x80, 0x79, 2, 0, 0, 4]),
            (0x0b1e_3ee3, &[0x48, 0x89, 0x88, 0xb0, 1, 0, 0, 0x48, 0x89, 0x88, 0xa0, 1, 0, 0]),
        ],
    }
}

/// Straight ARGB: (background, text)
fn colours(style: ButtonStyle, disabled: bool, icon: u32) -> (u32, u32) {
    let faint = |argb: u32, alpha: u32| (argb & 0x00ff_ffff) | alpha << 24;
    match style {
        _ if disabled => (faint(icon, 0x14), faint(icon, 0x80)),
        ButtonStyle::Primary => (0xff58_65f2, 0xffff_ffff),
        ButtonStyle::Danger => (0xffda_373c, 0xffff_ffff),
        _ => (faint(icon, 0x29), icon),
    }
}

unsafe fn chip(button: services::BarButton) -> Option<Div> {
    let (back, ink) = colours(button.style, button.disabled, people::interactive_argb());
    let icon = button.image.as_ref().and_then(|image| glyph_url(&Glyph { image: image.clone(), argb: Some(ink), fallback: None }, 16.0));
    if icon.is_none() && button.label.is_empty() {
        return None;
    }
    let mut chip = Div::row();
    chip.style_mut().height(24.0).padding_x(10.0).corner_radius(4.0).background(mounts::hsla(back));
    if let Some(url) = &icon {
        push_picture(&mut chip, url, 16.0, 0.0);
    }
    if !button.label.is_empty() {
        let mut label = mounts::text(&button.label, mounts::BODY_XS_MEDIUM, ink);
        if icon.is_some() {
            label.style_mut().margin_left(6.0);
        }
        chip.push_div(label);
    }
    if !button.disabled {
        chip.style_mut().pointing_hand();
        attach_mouse_up(&mut chip, Box::new(move |_| button.press()));
    }
    Some(chip)
}

unsafe fn add_row(area: &mut Div) {
    let Some(buttons) = services::above_composer().filter(|b| !b.is_empty()) else { return };
    let mut row = Div::row();
    row.style_mut().height(32.0);
    let mut first = true;
    for mut chip in buttons.into_iter().take(8).filter_map(|b| chip(b)) {
        if !std::mem::take(&mut first) {
            chip.style_mut().margin_left(8.0);
        }
        row.push_div(chip);
    }
    if !first {
        area.push_div(row);
    }
}

unsafe extern "C" fn div_child_any_composer_hook(out: *mut Div, area: *mut Div, message_box: *mut AnyElement) -> *mut Div {
    if available() && !area.is_null() {
        let _ = crate::cost::ui(crate::cost::Group::Views, || catch_unwind(AssertUnwindSafe(|| add_row(&mut *area))));
    }
    DIV_CHILD_ANY_COMPOSER.get()(out, area, message_box)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_stay_readable() {
        let icon = 0xffb5_bac1;
        assert_eq!(colours(ButtonStyle::Secondary, false, icon), (0x29b5_bac1, icon));
        assert_eq!(colours(ButtonStyle::Primary, true, icon), (0x14b5_bac1, 0x80b5_bac1), "disabled wins");
        assert_eq!(colours(ButtonStyle::Primary, false, icon).1, 0xffff_ffff);
    }
}
