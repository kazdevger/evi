//! 2.0.101989 guild-rail/rail/items.rs and channel-list/{rows,mana_list}.rs.
use super::*;
use crate::{
    native_rows,
    phx::{AnyElement, Div, RetainedDiv, DIV_CURSOR_POINTER, DIV_INTO_ANY, RETAINED_DIV_ID_NUMBER},
    plugins::services,
};
use evi_plugin::links::Destination;
use std::{cell::RefCell, collections::HashMap};

static READY: AtomicBool = AtomicBool::new(false);
const ROW_KEY_CALL: usize = 0x03c2_251e;

pub(super) fn group() -> Group {
    Group {
        name: "native_channel_pins",
        active: &READY,
        layout: Layout { moves: &[&[0x026b_0af7], &[0x03c2_082f], &[0x026b_20f8]], apart: &[(0x026b_20ff, 0x026b_2106)], leads: &[(ROW_KEY_CALL, RETAINED_DIV_ID_NUMBER.was)], ..Default::default() },
        uses: &[],
        sites: vec![
            // The guild's id, and where its name is
            Site::with(0x026b_35b5, DIV_INTO_ANY.was, div_into_any_guild_hook as *const (), &[Extra::Value(Arg::R8, 0x026b_20e0), Extra::Address(Arg::R9, 0x026b_20ff)]),
            Site::with(0x03d1_cc9f, DIV_CURSOR_POINTER.was, div_cursor_pointer_channel_hook as *const (), &[Extra::Value(Arg::R8, 0x03d1_7dd3)]),
            Site::new(ROW_KEY_CALL, RETAINED_DIV_ID_NUMBER.was, retained_div_id_number_channel_hook as *const ()),
        ],
        hook: None,
        data: &[],
        evidence: &[
            (0x026b_0af7, &[0x49, 0x8b, 0xb8, 0xf8, 0, 0, 0]),
            (0x026b_20e0, &[0x48, 0x89, 0xbd, 0xa8, 0x10, 0, 0]),
            (0x026b_20f8, &[0x49, 0x8b, 0x8f, 0xe0, 0, 0, 0, 0x48, 0x89, 0x85, 0x68, 0x10, 0, 0, 0x48, 0x89, 0x8d, 0x70, 0x10, 0, 0]),
            (0x026b_3049, &[0x48, 0x8d, 0x85, 0xa8, 0x10, 0, 0, 0x48, 0x89, 6]),
            (0x026b_3065, &[0x48, 0x8d, 0x15, 0x1f, 0x71, 0xd1, 0x11]),
            (0x026b_359a, &[0x41, 0xb8, 0x88, 0, 0, 0, 0x48, 0x89, 0xf1]),
            (0x026b_35af, &[0x4c, 0x89, 0xf1, 0x48, 0x89, 0xf2]),
            (0x03d1_7dcc, &[0x48, 0x8b, 0x85, 0x78, 0x12, 0, 0, 0x48, 0x89, 0x85, 0x60, 0x15, 0, 0]),
            (0x03d1_b780, &[0x48, 0x8b, 0x85, 0x60, 0x15, 0, 0, 0xc6, 0x46, 0x10, 0x18]),
            (0x03d1_b79e, &[0x48, 0x89, 0x46, 8, 0xc6, 6, 5]),
            (0x03d1_cc91, &[0x48, 0x8d, 0x8d, 0xd0, 0x0d, 0, 0, 0x48, 0x8d, 0x95, 0xa8, 5, 0, 0]),
            (DIV_CURSOR_POINTER.was + 0x2a, &[0x41, 0xb8, 0x88, 0, 0, 0]),
            (0x03c2_082f, &[0x48, 0x8b, 0x81, 0xd8, 0, 0, 0, 0x48, 0x89, 0x85, 0x60, 5, 0, 0]),
            (0x03c2_24f9, &[0x4c, 0x8b, 0x8d, 0x60, 5, 0, 0]),
            (0x03c2_250e, &[0x48, 0x8d, 0x15, 0x98, 0x2d, 0xa0, 0x10, 0x41, 0xb8, 3, 0, 0, 0, 0x48, 0x89, 0xc1]),
            (ROW_KEY_CALL, &[0xe8, 0x56, 0x23, 3, 3, 0x90, 0x48, 0x89, 0x85, 0x28, 5, 0, 0]),
        ],
    }
}

pub(crate) fn available() -> bool {
    (READY.load(Ordering::Acquire) && native_rows::owns(evi_plugin::Place::DmList))
        || cfg!(test) && crate::host::has("fixture_channel_pins")
}

#[derive(Default)]
struct Pins {
    generation: u64,
    channels: HashMap<u64, usize>,
    guilds: HashMap<u64, usize>,
}
impl Pins {
    fn from(generation: u64, pins: &[Destination]) -> Self {
        let mut out = Self { generation, ..Default::default() };
        for (priority, pin) in pins.iter().enumerate() {
            let Some(guild) = pin.guild else { continue };
            if pin.message.is_some() {
                continue;
            }
            out.channels.entry(pin.channel.get()).or_insert(priority);
            out.guilds.entry(guild.get()).or_insert(priority);
        }
        out
    }
}

thread_local! {
    static PINS: RefCell<Pins> = RefCell::default();
}

fn rank(id: u64, guild: bool) -> Option<usize> {
    if id == 0 || !READY.load(Ordering::Acquire) || !native_rows::owns(evi_plugin::Place::DmList) {
        return None;
    }
    PINS.try_with(|p| {
        let mut p = p.try_borrow_mut().ok()?;
        let rev = services::layout_generation();
        if rev != p.generation {
            let pins = services::channel_pins()?;
            if rev != services::layout_generation() {
                return None;
            }
            *p = Pins::from(rev, &pins);
        }
        if guild { p.guilds.get(&id) } else { p.channels.get(&id) }.copied()
    })
    .ok()
    .flatten()
}

unsafe extern "C" fn div_into_any_guild_hook(out: *mut AnyElement, div: *mut Div, id: u64, info: *const u8) -> *mut AnyElement {
    let _ = crate::cost::ui(crate::cost::Group::Views, || std::panic::catch_unwind(|| {
        if READY.load(Ordering::Acquire) {
            super::labels::guild(id, info);
        }
        if let Some(priority) = rank(id, true) {
            native_rows::pin(div, priority, true);
        }
    }));
    DIV_INTO_ANY.get()(out, div)
}

unsafe extern "C" fn div_cursor_pointer_channel_hook(out: *mut Div, div: *mut Div, id: u64) -> *mut Div {
    let row = DIV_CURSOR_POINTER.get()(out, div);
    let _ = crate::cost::ui(crate::cost::Group::Views, || std::panic::catch_unwind(|| {
        if let Some(priority) = rank(id, false) {
            native_rows::pin(row, priority, false);
        }
    }));
    row
}

unsafe extern "C" fn retained_div_id_number_channel_hook(div: RetainedDiv, key: *const u8, n: usize, id: u64) -> RetainedDiv {
    let row = RETAINED_DIV_ID_NUMBER.get()(div, key, n, id);
    crate::cost::ui(crate::cost::Group::Views, || std::panic::catch_unwind(|| rank(id, false).map_or(row, |p| native_rows::retained_pin(row, p)))).unwrap_or(row)
}

#[test]
fn priorities_are_distinct_from_server_or_channel_identity() {
    let dest = |g, c| Destination { guild: std::num::NonZeroU64::new(g), channel: std::num::NonZeroU64::new(c).unwrap(), message: None };
    let p = Pins::from(3, &[dest(1, 2), dest(1, 3), dest(4, 5), dest(0, 6)]);
    assert_eq!(p.guilds, HashMap::from([(1, 0), (4, 2)]));
    assert_eq!(p.channels, HashMap::from([(2, 0), (3, 1), (5, 2)]));
}
