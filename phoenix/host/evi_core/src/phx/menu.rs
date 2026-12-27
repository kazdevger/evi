//! Right-click menus and the commands behind `/`.
use super::{Anchor, Checked, Scanned};
use crate::hook::Detour;

/// `(out, items: &mut IntoIter<MenuItem>, _, _)`: what every menu's items go through before it's drawn
pub(crate) type MenuCollectItemsFn = unsafe extern "C" fn(*mut u8, *mut u8, usize, usize) -> *mut u8;
pub(crate) static MENU_COLLECT_ITEMS: Detour<MenuCollectItemsFn> = Detour::new();

/// `to_leyline(out, items, how many, prefix, its length)`: turns down a menu with a custom row
pub(crate) type MenuToLeylineFn = unsafe extern "C" fn(*mut u8, *const u8, usize, *const u8, usize) -> *mut u8;
pub(crate) static MENU_TO_LEYLINE: Detour<MenuToLeylineFn> = Detour::new();

pub(crate) const MENU_DROP_ITEMS: Anchor<unsafe extern "C" fn(*mut u8, usize)> = Anchor::new(0x08bd_9ba2);
/// Makes one row of the message menu
pub(crate) const MENU_MESSAGE_ROW: Anchor<Checked> = Anchor::new(0x0624_1d72);

pub(crate) struct Menu;

impl Menu {
    /// What's in them, not the memory they're in
    pub(crate) unsafe fn drop_items(items: *mut u8, n: usize) {
        MENU_DROP_ITEMS.get()(items, n);
    }
}

/// `MenuRow::new(out, label, has a tick box, ticked)`
pub(crate) static MENU_ROW_NEW: Scanned<unsafe extern "C" fn(*mut u8, *const u8, u8, u8) -> *mut u8> = Scanned::new();
/// `(out, item, id, its length)`
pub(crate) static MENU_ROW_WITH_ID: Scanned<unsafe extern "C" fn(*mut u8, *mut u8, *const u8, usize) -> *mut u8> = Scanned::new();
/// `(out, item, text)`
pub(crate) static MENU_ROW_SUBTEXT: Scanned<unsafe extern "C" fn(*mut u8, *mut u8, *const u8) -> *mut u8> = Scanned::new();
/// `(out, item, tone)`
pub(crate) static MENU_ROW_TONE: Scanned<unsafe extern "C" fn(*mut u8, *mut u8, u8) -> *mut u8> = Scanned::new();

/// A row, then the item around it: `out` and `item` are as large as `menus.rs` measured. Only once
/// it has found all four
pub(crate) struct MenuRow;

impl MenuRow {
    /// `ticked`: of its tick box, if it has one
    pub(crate) unsafe fn new(out: *mut u8, label: &[u8; 24], ticked: Option<bool>) {
        MENU_ROW_NEW.get().unwrap()(out, label.as_ptr(), ticked.is_some() as u8, ticked.unwrap_or(false) as u8);
    }

    pub(crate) unsafe fn with_id(out: *mut u8, item: *mut u8, id: &str) {
        MENU_ROW_WITH_ID.get().unwrap()(out, item, id.as_ptr(), id.len());
    }

    pub(crate) unsafe fn subtext(out: *mut u8, item: *mut u8, text: &[u8; 24]) {
        MENU_ROW_SUBTEXT.get().unwrap()(out, item, text.as_ptr());
    }

    pub(crate) unsafe fn tone(out: *mut u8, item: *mut u8, tone: u8) {
        MENU_ROW_TONE.get().unwrap()(out, item, tone);
    }
}

/// `(out, commands: &mut slice::Iter)`: the list of Phoenix's own
pub(crate) type CommandsCollectFn = unsafe extern "C" fn(*mut usize, *mut [usize; 2]) -> *mut usize;
pub(crate) static COMMANDS_COLLECT: Detour<CommandsCollectFn> = Detour::new();
/// `(out, client, channel, line, its length)`: what a line about to be sent is
pub(crate) type CommandsClassifyFn = unsafe extern "C" fn(*mut usize, *const u8, u64, *const u8, usize) -> *mut usize;
pub(crate) static COMMANDS_CLASSIFY: Detour<CommandsClassifyFn> = Detour::new();
/// `(out, text, its length, cursor)`: the word that opens a list over the message box, -1 for none
pub(crate) type CommandsFindTriggerFn = unsafe extern "C" fn(*mut usize, *const u8, usize, usize) -> *mut usize;
pub(crate) static COMMANDS_FIND_TRIGGER: Detour<CommandsFindTriggerFn> = Detour::new();
