//! Plugins' text inside Phoenix's own panels, in one of Phoenix's text styles, and lines of it with
//! icons and buttons (`Mount::MemberList`, `Mount::UserPanel`) (2.0.101989).
use super::*;
use crate::{
    native_rows::{glyph_url, lists::push_picture},
    phx::{self, abi::rgb_to_hsla, Div, PhxVec, UserPanelPart},
    plugins::{people::token_argb, services::{self, lines::Line}},
};
use evi_plugin::extensions::ui::{Glyph, Image, Mount, TextStyle, Widget};
use std::{
    ffi::c_void,
    panic::{catch_unwind, AssertUnwindSafe},
};

static TEXT: AtomicBool = AtomicBool::new(false);
static MEMBERS: AtomicBool = AtomicBool::new(false);
static PANEL: AtomicBool = AtomicBool::new(false);

pub(super) fn can_draw() -> bool {
    TEXT.load(Ordering::Acquire)
}

pub(crate) fn available(at: &Mount) -> bool {
    let line = match at {
        Mount::MemberList => &MEMBERS,
        Mount::UserPanel => &PANEL,
        _ => return false,
    };
    line.load(Ordering::Acquire) && can_draw() && header::available()
}

/// 0x28 bytes for each of Phoenix's text styles
const TEXT_STYLES: usize = 0x1759_9d88;
pub(super) const BODY_XS_MEDIUM: u16 = 13;
const BODY_XS_SEMIBOLD: u16 = 14;
const BODY_SM_SEMIBOLD: u16 = 17;

pub(super) fn text_group() -> Group {
    Group {
        name: "native_line_text",
        active: &TEXT,
        layout: Layout {
            // Size and line height, then weight, of the styles above: 12, 16 and 500; 12, 16 and 600; 14, 18 and 600
            cells: &[
                (TEXT_STYLES, 0x218, 0x4180_0000_4140_0000), (TEXT_STYLES, 0x220, 0x1f4_0000_0000),
                (TEXT_STYLES, 0x240, 0x4180_0000_4140_0000), (TEXT_STYLES, 0x248, 0x258_0000_0000),
                (TEXT_STYLES, 0x2b8, 0x4190_0000_4160_0000), (TEXT_STYLES, 0x2c0, 0x258_0000_0000),
            ],
            ..Default::default()
        },
        uses: &[phx::DIV_TEXT_VARIANT.was, phx::DIV_TRUNCATE.was, phx::SHARED_STRING_INTO_ANY.was],
        sites: vec![],
        hook: None,
        data: &[],
        evidence: &[
            (phx::DIV_TEXT_VARIANT.was, &[0x55, 0x56, 0x57, 0x48, 0x81, 0xec, 0xc0, 0, 0, 0]),
            (phx::DIV_TEXT_VARIANT.was + 0x1a, &[0x66, 0x44, 0x89, 0xc7]),
            // The table, and where a style's size, line height and weight are in it
            (0x0b52_580c, &[0x4f, 0x8d, 0x34, 0xbf, 0x4c, 0x8d, 0x25, 0x71, 0x45, 7, 0xc]),
            (0x0b52_5861, &[0x4f, 0x8d, 0x34, 0xf4, 0xf3, 0x41, 0x0f, 0x10, 0x76, 0x10]),
            (0x0b52_58c8, &[0xf3, 0x41, 0x0f, 0x10, 0x76, 0x14]),
            (0x0b52_592e, &[0x66, 0x41, 0x8b, 0x5e, 0x1c]),
            // Overflow hidden, one line, an ellipsis
            (phx::DIV_TRUNCATE.was, &[0x55, 0x56, 0x57, 0x48, 0x81, 0xec, 0x40, 1, 0, 0]),
            (phx::DIV_TRUNCATE.was + 0x36, &[0xc6, 0x80, 0xcd, 0, 0, 0, 1]),
            // Moves a 24-byte SharedString into the arena
            (phx::SHARED_STRING_INTO_ANY.was, &[0x55, 0x56, 0x53, 0x48, 0x81, 0xec, 0x90, 0, 0, 0]),
            (phx::SHARED_STRING_INTO_ANY.was + 0x3d, &[0x48, 0x8b, 0x42, 0x10, 0x48, 0x89, 0x45, 0xc0, 0x0f, 0x10, 2]),
            // Style: the text's colour, padding (top, bottom, left, right), gap, a height that's all of the parent's
            (0x0b52_55f9, &[0xc7, 0x80, 0x88, 0, 0, 0, 1, 0, 0, 0, 0x0f, 0x10, 0x45, 0x34, 0x0f, 0x11, 0x80, 0x8c, 0, 0, 0]),
            (0x0b1e_98b3, &[0x48, 0x89, 0x88, 0x98, 1, 0, 0, 0x48, 0x89, 0x88, 0xa8, 1, 0, 0, 0x48, 0x89, 0x88, 0xb0, 1, 0, 0, 0x48, 0x89, 0x88, 0xa0, 1, 0, 0]),
            (0x0b1e_9e73, &[0x48, 0x89, 0x88, 0xb8, 1, 0, 0, 0x48, 0x89, 0x88, 0xc0, 1, 0, 0]),
            (0x06da_4f46, &[0x48, 0xb9, 2, 0, 0, 0, 0, 0, 0x80, 0x3f, 0x48, 0x89, 0x88, 0xf0, 1, 0, 0]),
        ],
    }
}

/// Straight ARGB as GPUI has a colour
pub(super) fn hsla(argb: u32) -> [f32; 4] {
    let [a, r, g, b] = argb.to_be_bytes();
    rgb_to_hsla([r, g, b, a])
}

/// A line of text that ends in dots where there's no room
pub(super) unsafe fn text(value: &str, variant: u16, argb: u32) -> Div {
    let mut plain = Div::new();
    plain.style_mut().min_width(0.0).colour(hsla(argb));
    let mut cut = plain.text_variant(variant).truncate();
    cut.push_text(value);
    cut
}

unsafe fn row(gap: f32, padding: [f32; 4]) -> Div {
    let mut row = Div::row();
    row.style_mut().gap(gap).padding(padding);
    row
}

fn opaque(rgb: u32) -> u32 {
    0xff00_0000 | rgb
}

fn picture(image: &Image, argb: u32) -> Option<std::sync::Arc<str>> {
    glyph_url(&Glyph { image: image.clone(), argb: Some(argb), fallback: None }, 16.0)
}

unsafe fn line(Line { plugin, scope, key, pieces }: Line, padding: [f32; 4]) -> Div {
    let mut line = row(6.0, padding);
    line.style_mut().width_full();
    for piece in pieces {
        match piece.widget {
            Widget::Text { value, style, rgb } => {
                let (variant, token) = match style {
                    TextStyle::Heading => (BODY_SM_SEMIBOLD, "text-strong"),
                    TextStyle::Label => (BODY_XS_SEMIBOLD, "text-default"),
                    TextStyle::Muted => (BODY_XS_MEDIUM, "text-muted"),
                    _ => (BODY_XS_MEDIUM, "text-default"),
                };
                let argb = rgb.map_or_else(|| token_argb(&[token, "text-muted"]), opaque);
                line.push_div(text(&value, variant, argb));
            }
            Widget::Icon(image) => {
                if let Some(url) = picture(&image, token_argb(&["icon-muted"])) {
                    push_picture(&mut line, &url, 16.0, 0.0);
                }
            }
            Widget::Button { label, icon, active, disabled, active_rgb, .. } => {
                let argb = match (active, active_rgb) {
                    (true, Some(rgb)) => opaque(rgb),
                    (true, None) => token_argb(&["interactive-icon-active", "text-strong"]),
                    _ if disabled => token_argb(&["icon-muted"]),
                    _ => token_argb(&["interactive-icon-default", "icon-muted"]),
                };
                let url = icon.and_then(|image| picture(&image, argb));
                if url.is_none() && label.trim().is_empty() {
                    continue;
                }
                let mut button = row(4.0, [4.0; 4]);
                if let Some(url) = url {
                    push_picture(&mut button, &url, 16.0, 0.0);
                }
                if !label.is_empty() {
                    button.push_div(text(&label, BODY_XS_SEMIBOLD, argb));
                }
                if !disabled {
                    button.style_mut().pointing_hand();
                    let (plugin, node) = (plugin.clone(), piece.tag);
                    header::attach_mouse_up(&mut button, Box::new(move |_| services::press(plugin.clone(), scope, key, node)));
                }
                line.push_div(button);
            }
            _ => {}
        }
    }
    line
}

const MEMBERS_SITE: usize = 0x0ddf_2a66;

pub(super) fn members_group() -> Group {
    Group {
        name: "native_member_line",
        active: &MEMBERS,
        layout: Default::default(),
        uses: &[],
        sites: vec![Site::new(MEMBERS_SITE, phx::DIV_CHILD_DIV.was, div_child_div_members_hook as *const ())],
        hook: None,
        data: &[(0x1818_01b8, b"member-list-aside")],
        evidence: &[
            // The list's outer element, a column, just before the scrolling part is added to it
            (0x0ddf_2802, &[0x4c, 0x8d, 5, 0xaf, 0xd9, 0x38, 0xa]),
            (0x0ddf_2843, &[0xe8, 0x88, 0x4a, 0xa1, 0xfd]),
            (0x0b80_72f3, &[0xc6, 0x80, 0x77, 2, 0, 0, 1]),
            (0x0ddf_286b, &[0xe8, 0x20, 3, 0x73, 0xfd]),
            (0x0b52_2bb3, &[0xc6, 0x80, 0x78, 2, 0, 0, 1]),
            (0x0ddf_2a55, &[0x48, 0x8d, 0x8d, 0xf0, 0x12, 0, 0, 0x48, 0x8d, 0x95, 0xe0, 9, 0, 0, 0x49, 0x89, 0xf0]),
            (MEMBERS_SITE + 5, &[0x90, 0x31, 0xc0]),
            (phx::DIV_CHILD_DIV.was, &[0x55, 0x56, 0x48, 0x83, 0xec, 0x78]),
            // Its children are pushed as any Div's are
            (phx::DIV_CHILD_DIV.was + 0x3f, &[0xe8, 0x9c, 0x65, 0x60, 0]),
            (0x0b7e_ab50, &[0xe9, 0xbb, 0xaf, 0x74, 1]),
        ],
    }
}

unsafe extern "C" fn div_child_div_members_hook(out: *mut Div, aside: *mut Div, list: *mut Div) -> *mut Div {
    if available(&Mount::MemberList) && !aside.is_null() {
        let _ = crate::cost::ui(crate::cost::Group::Views, || catch_unwind(AssertUnwindSafe(|| {
            for at in services::lines::at(&Mount::MemberList) {
                (*aside).push_div(line(at, [12.0, 16.0, 0.0, 16.0]));
            }
        })));
    }
    phx::DIV_CHILD_DIV.get()(out, aside, list)
}

const USER_PANEL_PARTS_SITE: usize = 0x08d5_a4a8;

pub(super) fn panel_group() -> Group {
    Group {
        name: "native_panel_line",
        active: &PANEL,
        layout: Default::default(),
        uses: &[phx::USER_PANEL_NEW_PART.was, phx::PHX_VEC_RESERVE.was],
        sites: vec![Site::new(USER_PANEL_PARTS_SITE, phx::USER_PANEL_COLLECT_PARTS.was, user_panel_collect_parts_hook as *const ())],
        hook: None,
        data: &[(0x1724_e89d, b"voice-panel")],
        evidence: &[
            // The voice panel is the last of the elements collected here, above your name
            (0x08d5_a287, &[0x48, 0x8d, 0x15, 0xf, 0x46, 0x4f, 0xe, 0x48, 0x8d, 0x8d, 0x10, 0x18, 0, 0, 0x41, 0xb8, 0xb, 0, 0, 0]),
            (0x08d5_a49a, &[0x48, 0x8d, 0x8d, 0xf0, 0x2a, 0, 0, 0x48, 0x8d, 0x95, 0x10, 0x18, 0, 0]),
            (USER_PANEL_PARTS_SITE + 5, &[0x90, 0x48, 0x8b, 0x85, 0, 0x2b, 0, 0]),
            // Vec { cap, ptr, len } of 0x168-byte elements, and how Phoenix grows one
            (0x08d8_6030, &[0x48, 0xc7, 0x46, 8, 8, 0, 0, 0, 0x48, 0x89, 0x46, 0x10]),
            (0x08d8_60cd, &[0x49, 0x89, 0x3e, 0x49, 0x89, 0x5e, 8, 0x49, 0xc7, 0x46, 0x10, 1, 0, 0, 0]),
            (0x08b9_8965, &[0x48, 0xc7, 0x44, 0x24, 0x20, 0x68, 1, 0, 0, 0x41, 0xb8, 1, 0, 0, 0, 0x41, 0xb9, 8, 0, 0, 0, 0x48, 0x89, 0xf1, 0x4c, 0x89, 0xf2]),
            (phx::PHX_VEC_RESERVE.was, &[0x48, 0x83, 0xec, 0x28, 0x48, 0x8b, 0x44, 0x24, 0x50, 0x48, 0x89, 0x44, 0x24, 0x20]),
            // (out, name, name length, AnyElement) -> one such element
            (phx::USER_PANEL_NEW_PART.was, &[0x55, 0x56, 0x57, 0x48, 0x81, 0xec, 0xf0, 4, 0, 0]),
            (phx::USER_PANEL_NEW_PART.was + 0x124, &[0x41, 0xb8, 0x68, 1, 0, 0, 0x48, 0x89, 0xf1]),
            // Style: display flex, a column
            (0x0cff_d74f, &[0xc6, 0x80, 0x77, 2, 0, 0, 1]),
            (0x0cff_daef, &[0xc6, 0x80, 0x78, 2, 0, 0, 1]),
        ],
    }
}

unsafe extern "C" fn user_panel_collect_parts_hook(out: *mut PhxVec<UserPanelPart>, elements: *mut c_void) -> *mut PhxVec<UserPanelPart> {
    let out = phx::USER_PANEL_COLLECT_PARTS.get()(out, elements);
    if available(&Mount::UserPanel) && !out.is_null() {
        let _ = crate::cost::ui(crate::cost::Group::Views, || catch_unwind(AssertUnwindSafe(|| add_lines(&mut *out))));
    }
    out
}

unsafe fn add_lines(panels: &mut PhxVec<UserPanelPart>) {
    let lines = services::lines::at(&Mount::UserPanel);
    if lines.is_empty() {
        return;
    }
    let mut column = Div::new();
    column.style_mut().flex_column().width_full();
    for at in lines {
        column.push_div(line(at, [6.0, 8.0, 6.0, 12.0]));
    }
    panels.push(UserPanelPart::new("evi-lines", column.into_any()));
}
