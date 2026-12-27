//! Phoenix's own operations for joining and leaving voice, and for the status, on the account it shows.
//! They're what its buttons run, so its rate limits, settings and voice engine follow as usual.
//!
//! Each is found by which functions call it (known by strings of their own), then by its first
//! instructions, which show where it reads every argument. Anything else and it stays off. None of
//! them needs Phoenix's runtime on the calling thread.
use super::*;
use crate::phx::{ClientRef, Status, Voice, STATUS_SET, VOICE_JOIN, VOICE_LEAVE};
use std::collections::HashSet;

const JOIN_HEAD: &str = "56 57 48 81 ec e8 00 00 00 48 89 d7 48 89 ce 0f b6 84 24 20 01 00 00 4c 89 44 24 ?? 44 88 4c 24 ?? 88 44 24 ?? 48 89 54 24";
const LEAVE_HEAD: &str = "55 56 57 48 81 ec c0 00 00 00 48 8d ac 24 80 00 00 00 48 c7 45 ?? fe ff ff ff 48 89 d7 48 89 ce 48 8d 4d ?? 45 31 c0 41 b1 01 e8";
const STATUS_HEAD: &str = "55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 48 04 00 00 48 8d ac 24 80 00 00 00 48 c7 85 ?? ?? ?? ?? fe ff ff ff 49 89 ?? 49 89 ?? 48 8b 85 30 04 00 00 44 88 85 ?? ?? ?? ?? 4c 89 8d ?? ?? ?? ?? 48 89 85";

fn starts_with(img: &Image, f: usize, head: &str) -> bool {
    img.function_start(f) == Some(f)
        && head.split(' ').enumerate().all(|(i, b)| {
            u8::from_str_radix(b, 16).map_or(true, |b| img.contains(f + i) && unsafe { *((f + i) as *const u8) } == b)
        })
}

/// The functions using each string, in one pass over the code
fn users<const N: usize>(img: &Image, strings: [&[u8]; N]) -> [HashSet<usize>; N] {
    let at = strings.map(|s| img.find_bytes_anywhere(s));
    let uses = img.find_leas(&at.concat());
    at.map(|at| uses.iter().filter(|&&a| at.contains(&img.rel32_target(a + 3))).filter_map(|&a| img.function_start(a)).collect())
}

fn calls_of(img: &Image, f: usize) -> HashSet<usize> {
    img.function_bounds(f).map(|(start, end)| img.calls_in(start, end).into_iter().collect()).unwrap_or_default()
}

/// What every function using each string calls
fn callees<const N: usize>(img: &Image, strings: [&[u8]; N]) -> [HashSet<usize>; N] {
    users(img, strings).map(|users| users.into_iter().map(|f| calls_of(img, f)).reduce(|a, b| &a & &b).unwrap_or_default())
}

fn only(img: &Image, what: &str, set: HashSet<usize>, head: &str) -> Result<usize, String> {
    match set.into_iter().filter(|&f| starts_with(img, f, head)).collect::<Vec<_>>()[..] {
        [one] => Ok(one),
        ref found => Err(format!("{what}: {} candidates", found.len())),
    }
}

fn search(img: &Image) -> Result<Vec<usize>, String> {
    let [rpc, activities, switch, window] = callees(
        img,
        [
            b"User is already joined to a voice channel.",
            b"frame join voice channel",
            b"voice: another account took the voice slot during the join; not sending it",
            b"voice: another window joined a call; leaving ours",
        ],
    );
    Ok(vec![only(img, "joining voice", &rpc & &activities, JOIN_HEAD)?, only(img, "leaving voice", &(&rpc & &switch) & &window, LEAVE_HEAD)?])
}

/// Setting the status tells the function that ends one when it's due, and that one sets it back
fn search_status(img: &Image) -> Result<usize, String> {
    let [expiry, reports] = users(img, [b"CUSTOM_STATUS_MANAGER", b"approx_seconds_since_last_notification"]);
    let Some(&expiry) = expiry.iter().next().filter(|_| expiry.len() == 1) else {
        return Err(format!("the end of a status: {} candidates", expiry.len()));
    };
    let setters = calls_of(img, expiry).into_iter().filter(|f| reports.contains(f) && calls_of(img, *f).contains(&expiry)).collect();
    only(img, "setting the status", setters, STATUS_HEAD)
}

/// Join and leave
pub(crate) fn find(img: &Image) -> Result<[usize; 2], String> {
    let mut err = String::from("joining and leaving voice not found");
    let found = img.memo_found("ops:voice1", |f| starts_with(img, f, JOIN_HEAD) || starts_with(img, f, LEAVE_HEAD), || {
        search(img).unwrap_or_else(|e| {
            err = e;
            Vec::new()
        })
    });
    match found[..] {
        [join, leave] if starts_with(img, join, JOIN_HEAD) && starts_with(img, leave, LEAVE_HEAD) => Ok([join, leave]),
        _ => Err(err),
    }
}

pub(crate) fn find_status(img: &Image) -> Result<usize, String> {
    img.memo_one("ops:status1", "setting the status", |f| starts_with(img, f, STATUS_HEAD), || search_status(img))
}

pub(crate) unsafe fn install(img: &Image) -> Result<(), String> {
    let [join, leave] = find(img)?;
    VOICE_JOIN.found(join);
    VOICE_LEAVE.found(leave);
    Ok(())
}

pub(crate) unsafe fn install_status(img: &Image) -> Result<(), String> {
    STATUS_SET.found(find_status(img)?);
    Ok(())
}

pub(crate) fn available() -> bool {
    VOICE_LEAVE.address().is_some() && history_ops::available()
}

pub(crate) fn can_status() -> bool {
    STATUS_SET.address().is_some() && history_ops::available()
}

/// Waits a few milliseconds for Phoenix's locks, so never call this on its own threads
fn on_client(op: Option<usize>, run: impl FnOnce(ClientRef) -> Result<(), String>) -> Result<(), String> {
    op.ok_or("this Phoenix's operation wasn't found")?;
    history_ops::with_pinned_client(run).ok_or("Phoenix's client for the account shown isn't known or is busy")?
}

pub(crate) fn join_voice(channel: u64) -> Result<(), String> {
    on_client(VOICE_JOIN.address(), |client| unsafe { Voice::join(client, channel) })
}

pub(crate) fn leave_voice() -> Result<(), String> {
    on_client(VOICE_LEAVE.address(), |client| unsafe { Voice::leave(client) })
}

/// `status`: online, idle, do not disturb, invisible, counted from 0
pub(crate) fn set_status(status: u8, ends_in_ms: Option<u64>) -> Result<(), String> {
    on_client(STATUS_SET.address(), |client| unsafe { Status::set(client, status, ends_in_ms) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_runs_before_it_was_found() {
        assert!(!available() && !can_status());
        assert!(join_voice(1).is_err() && leave_voice().is_err() && set_status(0, None).is_err());
    }
}
