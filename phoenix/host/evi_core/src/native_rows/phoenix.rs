//! Phoenix 2.0.101989. Only the host knows the two representations of a row.
use super::{lists, marks, tips, RowIcon, ICON, READY};
use crate::{
    native_ui::{offset, Arg, Check, Extra, Group, Layout, Site},
    phx::{self, PhxString, RetainedDiv, SvgIcon},
};
use evi_plugin::{Place, Slot};
use std::{ffi::c_void, sync::atomic::Ordering};

const MEMBER_LIST_ADD_TAGS_SITE: usize = 0x0ddd_7c52;
/// Phoenix has `RetainedDiv::new` several times over: the one the chat header calls
const RETAINED_DIV_NEW_CALL: usize = 0x05f0_e56d;

const MESSAGE_HEADER_SITE: usize = 0x05f0_e556;

const EVIDENCE: &[Check] = &[
    // Chat header & retained div helpers
    (0x05f0_dc4c, &[0x48, 0x89, 0x8d, 0xd0, 5, 0, 0]),
    (0x05f0_e50b, &[0x4c, 0x8d, 0x8d, 0x30, 4, 0, 0, 0x49, 0x89, 0x11]),
    (0x05f0_e520, &[0x49, 0x89, 0x41, 0x10, 0x49, 0x89, 0x49, 0x18]),
    (phx::RETAINED_DIV_MIN_WIDTH.was, &[0x55, 0x48, 0x83, 0xec, 0x40, 0x48, 0x8d, 0x6c, 0x24, 0x40]),
    (phx::RETAINED_DIV_MIN_WIDTH.was + 0x32, &[0x48, 0x89, 0x88, 0xf8, 1, 0, 0]),
    (phx::RETAINED_DIV_BACKGROUND.was, &[0x55, 0x56, 0x48, 0x83, 0xec, 0x38, 0x48, 0x8d, 0x6c, 0x24, 0x30]),
    (phx::RETAINED_DIV_BACKGROUND.was + 0x26, &[0x48, 0xc7, 0x80, 0x50, 1, 0, 0, 0, 0, 0, 0, 0x0f, 0x10, 6, 0x0f, 0x11, 0x80, 0x58, 1, 0, 0]),
    (phx::RETAINED_DIV_FLEX.was, &[0x55, 0x48, 0x83, 0xec, 0x30, 0x48, 0x8d, 0x6c, 0x24, 0x30]),
    (phx::RETAINED_DIV_ITEMS_CENTER.was, &[0x55, 0x48, 0x83, 0xec, 0x30, 0x48, 0x8d, 0x6c, 0x24, 0x30]),
    (phx::RETAINED_DIV_GAP.was, &[0x55, 0x48, 0x83, 0xec, 0x40, 0x48, 0x8d, 0x6c, 0x24, 0x40]),
    (phx::RETAINED_DIV_CHILD.was, &[0x55, 0x56, 0x48, 0x81, 0xec, 0x88, 0, 0, 0]),
    (phx::RETAINED_DIV_NEW.was, &[0xe9, 0x6b, 0x85, 0x35, 0x04]),
    (RETAINED_DIV_NEW_CALL, &[0xe8, 0x7e, 0x12, 0xd3, 0, 0x90, 0xc6, 0x85, 0x32, 6, 0, 0, 1, 0x48, 0x89, 0xc1]),
    (phx::RETAINED_DIV_SIZE.was, &[0x55, 0x48, 0x83, 0xec, 0x40, 0x48, 0x8d, 0x6c, 0x24, 0x40]),
    (phx::RETAINED_DIV_SIZE.was + 0x32, &[0x48, 0x89, 0x88, 0xe8, 1, 0, 0, 0x48, 0x89, 0x88, 0xf0, 1, 0, 0]),
    (0x0ddd_618d, &[0x48, 0x81, 0xec, 8, 9, 0, 0, 0x48, 0x8d, 0xac, 0x24, 0x80, 0, 0, 0]),
    (0x0ddd_61ea, &[0x48, 0x8b, 0x82, 0x70, 2, 0, 0, 0x48, 0x89, 0x85, 0x68, 7, 0, 0]),
    (MEMBER_LIST_ADD_TAGS_SITE + 5, &[0x90, 0x48, 0x89, 0x85, 0x60, 3, 0, 0]),
    (phx::MEMBER_LIST_ADD_TAGS.was, &[0x55, 0x56, 0x48, 0x81, 0xec, 0x98, 0, 0, 0]),
    (phx::SVG_ICON_NEW.was, &[0x55, 0x56, 0x53, 0x48, 0x83, 0xec, 0x60]),
    (phx::SVG_ICON_INTO_ANY.was, &[0x55, 0x56, 0x57, 0x48, 0x81, 0xec, 0xe0, 0x00]),
    (phx::RETAINED_DIV_PUSH.was, &[0x55, 0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x58]),
    (phx::RETAINED_DIV_INNER_MUT.was, &[0xe9, 0x4b, 0xbd, 0xf9, 0xff]),
    (phx::MESSAGE_HEADER.was, &[0x55, 0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x53]),
    // Friends & DM arena list layout
    (0x02a7_aa8a, &[0x49, 0x8b, 0x46, 0x70, 0x49, 0x8b, 0x56, 0x10]),
    (0x02a7_aac6, &[0x48, 0x89, 0x85, 0x88, 0x39, 0, 0]),
    (0x02a8_70e4, &[0x48, 0x8d, 0x8d, 0xc0, 0x27, 0, 0, 0x48, 0x8d, 0x95, 0xb0, 0x1e, 0, 0]),
    (lists::FRIEND_SITE + 5, &[0x90]),
    (phx::DIV_CHILDREN_OPTION_DIV_FRIEND.was, &[0x55, 0x56, 0x48, 0x83, 0xec, 0x38, 0x48, 0x8d, 0x6c, 0x24, 0x30]),
    (0x015a_dc65, &[0x48, 0x8b, 0x41, 0x58, 0x48, 0x89, 0x85, 0x20, 0x17, 0, 0]),
    (0x015b_22d2, &[0x48, 0x8b, 0x95, 0x20, 0x17, 0, 0]),
    (0x015b_231e, &[0xe8, 0x2f, 0x83, 0x83, 0x10]),
    (0x11de_a686, &[0x48, 0x89, 0xd7, 0x48, 0x89, 0xce]),
    (0x11de_ac73, &[0x48, 0x8d, 0x8d, 0x88, 5, 0, 0, 0x48, 0x8d, 0x55, 0xb0]),
    (lists::DM_SITE + 5, &[0x90]),
    (phx::DIV_CHILDREN_OPTION_DIV_DM.was, &[0x55, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0xc8, 0, 0, 0]),
    (phx::DIV_NEW.was, &[0x55, 0x56, 0x57, 0x48, 0x81, 0xec, 0x40, 5, 0, 0]),
    (phx::DIV_STYLE_MUT.was, &[0x48, 0x83, 0xec, 0x28, 0x48, 0x8b, 1, 0x48, 0x85, 0xc0]),
    (phx::DIV_STYLE_MUT.was + 0x12, &[0x48, 0x8b, 0x41, 8, 0x48, 0x8b, 0x80, 0x48, 4, 0, 0]),
    (0x0cff_ae35, &[0xc7, 0x80, 0x54, 1, 0, 0, 2, 0, 0, 0]),
    (0x0cff_ade5, &[0xc7, 0x80, 0x10, 1, 0, 0, 2, 0, 0, 0]),
    (0x0cff_aea3, &[0xc7, 0x80, 0xe8, 1, 0, 0, 0xfe, 0xff, 0xff, 0xff]),
    (0x0cff_af1a, &[0xc7, 0x80, 0x50, 2, 0, 0, 0, 0, 0, 0]),
    (0x0cff_af45, &[0xc7, 0x80, 0x72, 2, 0, 0, 2, 2, 2, 2]),
    (phx::DIV_INTO_ANY.was, &[0xe9, 0x6b, 5, 0xea, 0xff]),
    (0x0ce9_e1f0, &[0x55, 0x56, 0x53, 0x48, 0x81, 0xec, 0x70, 1, 0, 0]),
    (phx::DIV_PUSH.was, &[0x48, 0x83, 0xc1, 0x40, 0xe9, 0x97, 0x39, 0, 0]),
    (phx::SHARED_STRING_NEW.was, &[0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x40, 0x4c]),
    (phx::IMG_NEW.was, &[0x55, 0x56, 0x48, 0x81, 0xec, 0x28, 0x05, 0x00, 0x00, 0x48, 0x8d, 0xac]),
    (phx::IMG_SIZE_FULL.was, &[0x56, 0x48, 0x83, 0xec, 0x20, 0x48, 0x89, 0xce, 0x48, 0x8b, 0x82, 0x48]),
    (phx::IMG_INTO_ANY.was, &[0x55, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0x18, 0x0b, 0x00, 0x00, 0x48]),
    // Phoenix has other kinds of image with the same code, of other sizes: these are of the size `Img` is
    (phx::IMG_NEW.was + 0x50, &[0x41, 0xb8, 0xf8, 4, 0, 0]),
    (phx::IMG_SIZE_FULL.was + 0x27, &[0x41, 0xb8, 0x68, 5, 0, 0]),
    (phx::IMG_INTO_ANY.was + 0x41, &[0x41, 0xb8, 0x68, 5, 0, 0]),
    (phx::IMG_INTO_ANY.was + 0x9a, &[0x41, 0xb8, 0x68, 5, 0, 0]),
    (lists::IMG_NEW_CALL - 0xb, &[0x48, 0x8d, 0x4d, 0xa8, 0x48, 0x8d, 0x95, 0x78, 0x0a, 0, 0, 0xe8, 0x2c, 0x2e, 0x2a, 3]),
    (lists::IMG_SIZE_FULL_CALL - 0xb, &[0x48, 0x8d, 0x4d, 0xa8, 0x48, 0x8d, 0x95, 0x10, 5, 0, 0, 0xe8, 0xf3, 0x36, 0xb1, 0]),
    (lists::IMG_INTO_ANY_CALL - 0xb, &[0x48, 0x8d, 0x8d, 0x10, 5, 0, 0, 0x48, 0x8d, 0x55, 0xa8, 0xe8, 0xa4, 5, 0x85, 2]),
];

pub(crate) fn group() -> Group {
    Group {
        name: "native_person_rows",
        active: &READY,
        layout: Layout {
            moves: &[&[0x0ddd_61ea], &[0x02a7_aa8a], &[0x02a7_aa8e], &[0x015a_dc65]],
            leads: &[(RETAINED_DIV_NEW_CALL, phx::RETAINED_DIV_NEW.was), (lists::IMG_NEW_CALL, phx::IMG_NEW.was), (lists::IMG_SIZE_FULL_CALL, phx::IMG_SIZE_FULL.was), (lists::IMG_INTO_ANY_CALL, phx::IMG_INTO_ANY.was)],
            ..Default::default()
        },
        uses: &[
            phx::RETAINED_DIV_NEW.was, phx::RETAINED_DIV_SIZE.was, phx::RETAINED_DIV_FLEX.was, phx::RETAINED_DIV_ITEMS_CENTER.was, phx::RETAINED_DIV_GAP.was, phx::RETAINED_DIV_CHILD.was, phx::RETAINED_DIV_MIN_WIDTH.was, phx::RETAINED_DIV_BACKGROUND.was, phx::RETAINED_DIV_INNER_MUT.was, phx::RETAINED_DIV_PUSH.was, phx::SVG_ICON_NEW.was, phx::SVG_ICON_INTO_ANY.was,
            phx::DIV_NEW.was, phx::DIV_STYLE_MUT.was, phx::DIV_INTO_ANY.was, phx::DIV_PUSH.was, phx::SHARED_STRING_NEW.was, phx::IMG_NEW.was, phx::IMG_SIZE_FULL.was, phx::IMG_INTO_ANY.was,
        ],
        evidence: EVIDENCE,
        data: &[],
        hook: None,
        sites: vec![
            Site::new(MESSAGE_HEADER_SITE, phx::MESSAGE_HEADER.was, message_header_hook as *const ()),
            Site::with(MEMBER_LIST_ADD_TAGS_SITE, phx::MEMBER_LIST_ADD_TAGS.was, member_list_add_tags_hook as *const (), &[Extra::Value(Arg::R8, 0x0ddd_61f1)]),
            Site::with(lists::FRIEND_SITE, phx::DIV_CHILDREN_OPTION_DIV_FRIEND.was, lists::div_children_option_div_friend_hook as *const (), &[Extra::Value(Arg::R9, 0x02a7_aac6)]),
            Site::with(lists::DM_SITE, phx::DIV_CHILDREN_OPTION_DIV_DM.was, lists::div_children_option_div_dm_hook as *const (), &[Extra::Register(Arg::R9, 0x11de_a686)]),
        ],
    }
}

/// Logical pixels
pub(super) const HEADER_ICON: f32 = 17.0;

/// `spaced`: how far apart they are in a row of their own, after what's in `div_out`. None: into `div_out` itself
pub(super) unsafe fn append_marks(div_out: &mut RetainedDiv, icons: &[RowIcon], size_px: f32, spaced: Option<f32>) {
    if icons.is_empty() || (spaced.is_none() && div_out.is_null()) || !crate::native_ui::menu::available() {
        return;
    }
    if let Some(space) = spaced {
        let badges = *div_out;
        *div_out = RetainedDiv::new().flex().items_center().gap(space);
        if !badges.is_null() {
            *div_out = div_out.child(badges);
        }
    }
    for icon in icons {
        // Allocate a genuine Phoenix-owned Rust `String` so Phoenix frees its own buffer.
        let Some(src) = PhxString::clone_to_phoenix(&icon.url) else { continue };
        let mut slot = RetainedDiv::new().size(size_px).min_width(size_px);
        if icon.tag != 0 {
            slot = slot.background(&tips::background(icon.tag));
        }
        slot.push(&SvgIcon::new(&src, size_px).into_any());
        *div_out = div_out.child(slot);
    }
}

pub(crate) unsafe fn retained_pin(div: RetainedDiv, priority: usize) -> RetainedDiv {
    if div.is_null() || !READY.load(Ordering::Acquire) {
        return div;
    }
    std::panic::catch_unwind(|| {
        let mut row = div;
        if let Some(url) = super::pin_url(priority) {
            append_marks(&mut row, &[RowIcon { slot: Slot::AfterName, url, tag: 0 }], ICON, None);
        }
        row
    })
    .unwrap_or(div)
}

unsafe extern "C" fn member_list_add_tags_hook(div: RetainedDiv, tags: *mut c_void, user: u64) -> RetainedDiv {
    let mut name = phx::MEMBER_LIST_ADD_TAGS.get()(div, tags);
    if READY.load(Ordering::Acquire) {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| crate::cost::ui(crate::cost::Group::Rows, || {
            append_marks(&mut name, &marks(user, Place::MemberList), ICON, None);
        })));
    }
    name
}

unsafe extern "C" fn message_header_hook(style: *mut c_void, name: *mut c_void, prefix: *mut c_void, children: *mut RetainedDiv) -> *mut c_void {
    if !children.is_null() && READY.load(Ordering::Acquire) {
        let _ = std::panic::catch_unwind(|| crate::cost::ui(crate::cost::Group::Rows, || {
            let msg = children.cast::<u8>().wrapping_offset((offset(0x05f0_dc4c, 0x5d0) - offset(0x05f0_e50b, 0x430)) as isize).cast::<u64>().read_unaligned();
            let Some(user) = crate::discord::people::header_author(msg) else { return };
            let (after, before): (Vec<_>, Vec<_>) = marks(user, Place::ChatHeader).into_iter().partition(|i| i.slot == Slot::AfterTimestamp);
            append_marks(&mut *children, &before, HEADER_ICON, Some(3.0));
            let timestamp = children.add(1);
            if !(*timestamp).is_null() {
                append_marks(&mut *timestamp, &after, HEADER_ICON, Some(3.0));
            }
        }));
    }
    phx::MESSAGE_HEADER.get()(style, name, prefix, children)
}
