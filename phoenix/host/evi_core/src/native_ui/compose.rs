//! Text into the open chat's message box (2.0.101989), the way Phoenix's emoji picker puts it there:
//! chat/pane_pickers.rs has GPUI's `App` lend the box's `RichTextState` out, then inserts at the caret.
//! So a mention stays whole, the draft is kept and undo works as after typing it. Nothing is sent.
//!
//! The hook only remembers which box is which chat's, as Phoenix builds its composer. Text goes in from
//! a window message of Evi's, while nothing in GPUI has the `App`.
use super::*;
use crate::phx::{App, Composer, Entity, RichText, APP_UPDATE_ENTITY, COMPOSER_PREPARE, ENTITY_MAP_GET, RICH_TEXT_INSERT, RICH_TEXT_REPLACE};
use std::{cell::RefCell, ffi::c_void, time::{Duration, Instant}};
use windows::Win32::{
    Foundation::HWND,
    Graphics::Gdi::InvalidateRect,
    UI::WindowsAndMessaging::{KillTimer, SetTimer},
};

static READY: AtomicBool = AtomicBool::new(false);

const COMPOSER_PREPARE_SITE: usize = 0x0618_25e0;
/// Where the pane has its box, and where the `App` has its entities
pub(crate) const PANE_BOX: usize = 0x0618_2d00;
pub(crate) const APP_ENTITIES: usize = 0x0cfd_10f7;
/// The box's text and its length
pub(crate) const BOX_TEXT: usize = 0x0b2d_e43e;
pub(crate) const BOX_LEN: usize = 0x0b2d_e442;

const TIMER: usize = 0x4576_6953;
const AGAIN_MS: u32 = 15;
/// A menu or a drag can keep the `App` a while. Later than this it would surprise you
const TOO_LATE: Duration = Duration::from_secs(3);

pub(crate) fn available() -> bool {
    READY.load(Ordering::Acquire)
}

pub(super) fn group() -> Group {
    Group {
        name: "native_compose",
        active: &READY,
        layout: Layout { moves: &[&[PANE_BOX], &[APP_ENTITIES], &[BOX_TEXT, 0x0b2d_f5d6], &[BOX_LEN, 0x0b2d_f601]], ..Default::default() },
        uses: &[APP_UPDATE_ENTITY.was, ENTITY_MAP_GET.was, RICH_TEXT_INSERT.was, RICH_TEXT_REPLACE.was],
        sites: vec![Site::new(COMPOSER_PREPARE_SITE, COMPOSER_PREPARE.was, composer_prepare_hook as *const ())],
        hook: None,
        data: &[],
        evidence: &[
            // The composer's builder: the pane, the chat's id and the context are its own arguments
            (0x0618_25b8, &[0x4d, 0x89, 0xc5, 0x49, 0x89, 0xd6, 0x49, 0x89, 0xcc, 0x4c, 0x8b, 0xbd, 0x58, 0x2d, 0, 0]),
            (0x0618_25d6, &[0x48, 0x8d, 0x8d, 0xc0, 0x17, 0, 0, 0x4d, 0x89, 0xf9]),
            // A context starts with the `App`
            (0x0618_2622, &[0x49, 0x8b, 0x17]),
            (PANE_BOX, &[0x49, 0x8d, 0x96, 0xa8, 0x1a, 0, 0]),
            // The chat is looked up by that id
            (0x0613_e58c, &[0x48, 0x8b, 0x55, 0, 0x48, 0x83, 0xc2, 0x10, 0x48, 0x8d, 0x4d, 0xe8, 0x4d, 0x89, 0xf0]),
            // `App::update_entity`: counts itself in, then hands on the closure's data and table
            (0x0b92_7dbd, &[0x48, 0xff, 0x81, 0xf0, 5, 0, 0, 0x8b, 0x42, 4]),
            (0x0b92_7e08, &[0x48, 0x8b, 0x45, 0x78, 0x48, 0x8b, 0x4d, 0x70, 0x48, 0x89, 0x44, 0x24, 0x28, 0x48, 0x89, 0x4c, 0x24, 0x20, 0x48, 0x8b, 0x4d, 0xe8]),
            // It takes the entity by its id, and calls the table's fifth with (data, state, its table, app)
            (APP_ENTITIES, &[0x48, 0x8d, 0x71, 0x28, 0x8b, 0x3a, 0x8b, 0x5a, 4, 0x48, 0x89, 0xf1, 0x89, 0xfa, 0x41, 0x89, 0xd8]),
            (0x0cfd_1118, &[0x48, 0x8b, 0x45, 0x78, 0x48, 0x8b, 0x4d, 0x70]),
            (0x0cfd_113a, &[0x48, 0x8b, 0x40, 0x20, 0x4c, 0x89, 0xf2, 0x4d, 0x89, 0xf8, 0x4d, 0x89, 0xe1]),
            // An entity that's gone, or lent out already, isn't found
            (0x0b8e_d1bb, &[0x44, 0x89, 0xc7, 0x89, 0xd6]),
            (0x0b8e_d20c, &[0x4c, 0x8d, 0x04, 0x40, 0x31, 0xc0]),
            (0x0b8e_d224, &[0x48, 0x8b, 0x41, 8, 0x48, 0x8b, 0x51, 0x10]),
            // `RefCell::borrow_mut`: who has the `App` is counted right before it
            (0x0b8e_0a45, &[0x48, 0x83, 0x79, 0x68, 0]),
            (0x0b8e_0a50, &[0x48, 0xc7, 0x41, 0x68, 0xff, 0xff, 0xff, 0xff, 0x48, 0x8d, 0x41, 0x70]),
            // An entity's handle, copied: its map's weak count goes up
            (0x0b8f_97a0, &[0xf2, 0x0f, 0x10, 2, 0x48, 0x8b, 0x42, 8, 0x48, 0x83, 0xf8, 0xff]),
            (0x0b8f_97ae, &[0xf0, 0x48, 0xff, 0x40, 8]),
            // The state's context: the `App`, then such a handle
            (0x05fc_1b6d, &[0x48, 0x8b, 0x56, 8, 0x48, 0x8d, 0x75, 0xc8, 0x48, 0x89, 0xf1]),
            (0x05fc_1b7d, &[0x4c, 0x89, 0x66, 0xf8]),
            // `replace(state, start, end, text, its length, context)`
            (0x05fc_1be5, &[0x4d, 0x8b, 0x4d, 8, 0x49, 0x8b, 0x45, 0x10, 0x48, 0x8d, 0x4d, 0xc0, 0x48, 0x89, 0x4c, 0x24, 0x28, 0x48, 0x89, 0x44, 0x24, 0x20, 0x48, 0x89, 0xf9, 0x48, 0x89, 0xda, 0x4d, 0x89, 0xf0]),
            (RICH_TEXT_REPLACE.was, &[0x48, 0x83, 0xec, 0x48, 0x48, 0x8b, 0x44, 0x24, 0x70, 0x4c, 0x8b, 0x54, 0x24, 0x78, 0x4c, 0x89, 0x54, 0x24, 0x38, 0x48, 0x89, 0x44, 0x24, 0x20, 0xc6, 0x44, 0x24, 0x30, 0, 0xc6, 0x44, 0x24, 0x28, 2]),
            // Both ends are brought back into the text
            (BOX_TEXT, &[0x48, 0x8b, 0x46, 0x38, 0x48, 0x8b, 0x7e, 0x40, 0x48, 0x39, 0xfa, 0x48, 0x0f, 0x43, 0xd7]),
            (0x0b2d_e458, &[0x49, 0x39, 0xf8, 0x4c, 0x0f, 0x43, 0xc7]),
            // `insert(state, text, its length, context)`, in place of what's selected
            (0x0b2d_f5d0, &[0x48, 0x89, 0xd0, 0x48, 0x8b, 0x39, 0x48, 0x8b, 0x71, 0x38]),
            (0x0b2d_f5fb, &[0x48, 0x8b, 0x13, 0x4d, 0x8b, 0x12, 0x4c, 0x8b, 0x59, 0x40]),
            (0x0b2d_f735, &[0x4c, 0x89, 0x4c, 0x24, 0x38, 0x4c, 0x89, 0x44, 0x24, 0x20, 0xc6, 0x44, 0x24, 0x30, 0, 0xc6, 0x44, 0x24, 0x28, 0]),
        ],
    }
}

/// A chat's message box
struct Held {
    channel: u64,
    app: *mut u8,
    text: Entity,
}

const MOST_BOXES: usize = 16;

thread_local! {
    /// The latest last. Only Phoenix's UI thread builds composers and gets window messages
    static BOXES: RefCell<Vec<Held>> = const { RefCell::new(Vec::new()) };
}

unsafe extern "C" fn composer_prepare_hook(out: *mut c_void, pane: *mut u8, channel: u64, cx: *const *mut u8) -> *mut c_void {
    let _ = crate::cost::ui(crate::cost::Group::Views, || std::panic::catch_unwind(|| {
        let app = *cx;
        if !available() {
            return;
        }
        static SAID: std::sync::Once = std::sync::Once::new();
        let known = App::borrowed(app) == -1;
        SAID.call_once(|| crate::log(if known { "compose: Phoenix built a message box" } else { "compose: a message box's context isn't as Evi knows it, so nothing is written in one" }));
        if known {
            let text = Composer::text(pane);
            BOXES.with_borrow_mut(|boxes| {
                boxes.retain(|b| b.channel != channel);
                if boxes.len() == MOST_BOXES {
                    boxes.remove(0);
                }
                boxes.push(Held { channel, app, text });
            });
        }
    }));
    COMPOSER_PREPARE.get()(out, pane, channel, cx)
}

pub(crate) type Done = Box<dyn FnOnce(Result<(), &'static str>) + Send>;

struct Write {
    account: (u64, Option<u64>),
    channel: u64,
    text: String,
    /// In place of everything in the box
    all: bool,
    since: Instant,
    done: Done,
}

static WAITING: Mutex<Vec<Write>> = Mutex::new(Vec::new());

/// From any thread. `done` hears of it on a thread of its own
pub(crate) fn put(channel: u64, text: String, all: bool, done: Done) {
    let write = Write { account: (crate::discord::revision(), crate::discord::confirmed()), channel, text, all, since: Instant::now(), done };
    WAITING.lock().unwrap_or_else(|e| e.into_inner()).push(write);
    crate::in_frame::send();
}

/// Evi's message arrived in Phoenix's main window (its UI thread)
pub(crate) unsafe fn answer(hwnd: HWND) {
    // Phoenix's thread doesn't wait for one that's adding to it
    let Ok(mut waiting) = WAITING.try_lock() else { return later(hwnd) };
    let writes = std::mem::take(&mut *waiting);
    drop(waiting);
    if writes.is_empty() {
        return;
    }
    let mut busy = Vec::new();
    let mut told = Vec::new();
    for write in writes {
        match apply(&write) {
            None if write.since.elapsed() < TOO_LATE => busy.push(write),
            result => told.push((write.done, result.unwrap_or(Err("Phoenix was busy")))),
        }
    }
    if !busy.is_empty() {
        if let Ok(mut waiting) = WAITING.try_lock() {
            waiting.splice(0..0, busy);
        }
        later(hwnd);
    }
    if !told.is_empty() {
        let _ = InvalidateRect(hwnd, None, false);
        let _ = std::thread::Builder::new().name("evi compose".into()).spawn(move || told.into_iter().for_each(|(done, result)| done(result)));
    }
}

unsafe fn later(hwnd: HWND) {
    unsafe extern "system" fn again(hwnd: HWND, _: u32, id: usize, _: u32) {
        let _ = KillTimer(hwnd, id);
        answer(hwnd);
    }
    SetTimer(hwnd, TIMER, AGAIN_MS, Some(again));
}

/// None while GPUI is in the middle of something
unsafe fn apply(write: &Write) -> Option<Result<(), &'static str>> {
    if write.account != (crate::discord::revision(), crate::discord::confirmed()) {
        return Some(Err("another account is shown"));
    }
    if crate::pages::open_channel() != Some(write.channel) {
        return Some(Err("another chat is open"));
    }
    let Some((app, text)) = BOXES.with_borrow(|boxes| boxes.iter().find(|b| b.channel == write.channel).map(|b| (b.app, b.text))) else {
        return Some(Err("this chat has no message box"));
    };
    if App::borrowed(app) != 0 {
        return None;
    }
    if !App::has(app, &text) {
        return Some(Err("this chat's message box is gone"));
    }
    let mut changed = false;
    App::update_entity(app, &text, &mut |state, cx| {
        let before = RichText::text(state).to_vec();
        if write.all {
            RichText::replace(state, 0..usize::MAX, &write.text, cx);
        } else {
            RichText::insert(state, &write.text, cx);
        }
        let after = RichText::text(state);
        changed = after != before || write.all && after == write.text.as_bytes();
    });
    Some(if changed { Ok(()) } else { Err("the message box didn't take it") })
}
