//! Native Phoenix 2.0.101989 safe Discord operations (`DiscordOp::MarkRead`).
//!
//! Dispatches `ops::read_ack` (cancel debounce timer + apply local
//! `ReadStates` update and spawn `POST /channels/{id}/messages/{msg_id}/ack` on Phoenix's Tokio
//! runtime) using the confirmed account's pinned `Client` from `native_ui::history_ops`.
//! Pure `.text` verification group (0 patched sites).
use super::*;
use crate::phx::{ReadState, READ_STATE_ACK, READ_STATE_CANCEL_ACK_TIMER, READ_STATE_CAN_ACK, READ_STATE_MARK_READ};

static READY: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct MarkReadOutcome {
    pub(crate) acked: bool,
    pub(crate) message_id: Option<u64>,
}

pub(crate) fn available() -> bool {
    READY.load(Ordering::Acquire) && super::history_ops::available()
}

pub(super) fn group() -> Group {
    Group {
        name: "native_discord_ops",
        active: &READY,
        layout: Default::default(),
        uses: &[READ_STATE_CANCEL_ACK_TIMER.was, READ_STATE_ACK.was],
        sites: vec![],
        hook: None,
        data: &[],
        evidence: &[
            // `ops::read_ack` cancel pending debounce timer (`(&Client, channel_id: u64) -> u64`)
            (READ_STATE_CANCEL_ACK_TIMER.was, &[0x55, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0xf8, 0x00, 0x00, 0x00, 0x48, 0x8d, 0xac, 0x24, 0x80, 0x00, 0x00, 0x00, 0x48]),
            // `ops::read_ack::apply_and_dispatch_ack` (`(*mut AckResult, &Client, channel_id, msg_tag, msg_id)`)
            (READ_STATE_ACK.was, &[0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0x98, 0x00, 0x00, 0x00, 0x48]),
            // `ops::read_ack` 2-step wrapper locking exact register order, 5th stack arg, and 24-byte out-param
            (READ_STATE_MARK_READ.was, &[
                0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x48,
                0x4c, 0x89, 0xcb, 0x4d, 0x89, 0xc6, 0x49, 0x89, 0xd7, 0x49, 0x89, 0xcc,
                0xe8, 0x42, 0xfe, 0xff, 0xff,
                0x48, 0x89, 0xc7, 0x48, 0x89, 0xd6, 0x48, 0x89, 0x5c, 0x24, 0x20,
                0x48, 0x8d, 0x4c, 0x24, 0x30, 0x4c, 0x89, 0xe2, 0x4d, 0x89, 0xf8, 0x4d, 0x89, 0xf1,
                0xe8, 0x84, 0xee, 0xff, 0xff, 0x48, 0x8b, 0x44, 0x24,
            ]),
            // `Cache` ack candidate validator (`msg_tag: 0 = None, 1 = Some(msg_id)` checked via `cmp r12, 1`)
            (READ_STATE_CAN_ACK.was, &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xec, 0xd8, 0x00, 0x00, 0x00, 0x66]),
            (0x0feb_c05b, &[0x49, 0x83, 0xfc, 0x01, 0x0f, 0x85, 0x75, 0x01, 0x00, 0x00, 0x4c, 0x3b]),
        ],
    }
}

/// Marks `channel_id` read (up to `message_id`, or latest cached message when `None`) via Phoenix's
/// native `ops::read_ack` pipeline on the confirmed account's pinned `Client`.
pub(crate) fn mark_read(channel_id: u64, message_id: Option<u64>) -> Result<MarkReadOutcome, &'static str> {
    if cfg!(test) || !available() {
        return Err("native Discord ops unavailable");
    }
    if channel_id == 0 {
        return Err("invalid channel id");
    }
    if message_id == Some(0) {
        return Err("invalid message id");
    }
    let out = super::history_ops::with_pinned_client(|client| unsafe {
        ReadState::cancel_ack_timer(client, channel_id);
        ReadState::ack(client, channel_id, message_id)
    })
    .ok_or("no active Phoenix client observed for confirmed account")?;

    match out.tag {
        2 => Ok(MarkReadOutcome { acked: false, message_id: None }),
        0 => Ok(MarkReadOutcome { acked: true, message_id: None }),
        1 => Ok(MarkReadOutcome { acked: true, message_id: (out.message_id != 0).then_some(out.message_id) }),
        _ => Err("unexpected ack result"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn group_structure() {
        let g = group();
        assert_eq!(g.name, "native_discord_ops");
        assert!(g.sites.is_empty());
        assert!(g.hook.is_none());
        assert_eq!(g.evidence.len(), 5);
        assert!(!available());
        assert!(mark_read(42, None).is_err());
        assert!(mark_read(42, Some(100)).is_err());
    }
}
