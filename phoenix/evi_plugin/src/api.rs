//! What a plugin can do in Discord, by what it's done to: `api::Voice::join(evi, ..)`,
//! `api::State::user(evi, id)`. Each calls the method of [`Evi`] its own docs name, which says when Evi
//! asks the person and what it needs. Those stay as they are, and either way does the same.
//!
//! - An id is a `NonZeroU64`.
//! - Every call answers with a `Result`. `Error::Unsupported`: this Evi or this Phoenix can't.
//!   `Error::Refused`: not now, or not for this plugin.
//! - With a `tag`, `Ok` only means it started. How it went comes as `Event::Completed` with that tag,
//!   or as `Event::HistoryPage` and `HistoryDone`.
//!
//! ```
//! use evi_plugin::{api, extensions::Error, Evi};
//! use std::num::NonZeroU64;
//!
//! fn follow(evi: Evi, user: NonZeroU64) -> Result<(), Error> {
//!     let Some(voice) = api::State::voice_state(evi, user)? else { return Ok(()) };
//!     match voice.channel_id.and_then(NonZeroU64::new) {
//!         Some(channel) => api::Voice::join(evi, voice.guild_id.and_then(NonZeroU64::new), channel),
//!         None => api::Voice::leave(evi),
//!     }
//! }
//! ```
//!
//! Name them with `api::` in front: `Voice` and `Status` are types elsewhere in this crate.
use crate::{
    extensions::{
        discord::{self, DiscordOp},
        history::{HistoryPage, HistoryRequest, SearchQuery},
        stores::{ChannelSummary, EntityKind, EntityLookup, GuildSummary, MemberSummary, UserSummary, VoiceState},
        Error,
    },
    links::Destination,
    Evi, Feature, Request, Response,
};
use std::num::NonZeroU64;

/// For the calls that only say whether it worked
fn answer(evi: Evi, feature: Feature, worked: bool) -> Result<(), Error> {
    if worked {
        Ok(())
    } else if evi.has(feature) {
        Err(Error::Refused)
    } else {
        Err(Error::Unsupported)
    }
}

/// Being in voice. `Ok` can mean the person is asked first
pub struct Voice;

impl Voice {
    /// [`Evi::voice`]. `guild`: none for a call in a DM or a group
    pub fn join(evi: Evi, guild: Option<NonZeroU64>, channel: NonZeroU64) -> Result<(), Error> {
        let join = crate::Voice::Join { guild: guild.map(|id| id.to_string()), channel: channel.to_string() };
        answer(evi, Feature::Voice, evi.voice(join))
    }

    /// [`Evi::voice`]
    pub fn leave(evi: Evi) -> Result<(), Error> {
        answer(evi, Feature::Voice, evi.voice(crate::Voice::Leave))
    }
}

/// Online, idle, do not disturb, invisible
pub struct Status;

impl Status {
    /// [`DiscordOp::SetStatus`]. `until`: in Unix milliseconds
    pub fn set(evi: Evi, tag: u32, status: discord::Status, until: Option<u64>) -> Result<(), Error> {
        evi.discord_op(tag, DiscordOp::SetStatus { status, expires_at_ms: until })
    }
}

/// Messages in a chat. They're requests as [`Evi::discord`] makes them, on the same terms: `Plugin::API`
/// has to list the route, the person is asked once for that list, one request is out at a time, and
/// deleting a message, or editing one over an hour old, takes a press on something of the plugin's.
/// `Event::Completed` has Discord's JSON of the message, `null` for a deleted one.
pub struct Messages;

impl Messages {
    /// [`DiscordOp::SendMessage`], `POST /channels/*/messages`. A reply mentions whom it answers, as in
    /// Discord
    pub fn send(evi: Evi, tag: u32, channel: NonZeroU64, content: impl Into<String>, reply_to: Option<NonZeroU64>) -> Result<(), Error> {
        evi.discord_op(tag, DiscordOp::SendMessage { channel, content: content.into(), reply_to, mention_replied_user: None })
    }

    /// [`DiscordOp::EditMessage`], `PATCH /channels/*/messages/*`
    pub fn edit(evi: Evi, tag: u32, channel: NonZeroU64, message: NonZeroU64, content: impl Into<String>) -> Result<(), Error> {
        evi.discord_op(tag, DiscordOp::EditMessage { channel, message, content: content.into() })
    }

    /// [`DiscordOp::DeleteMessage`], `DELETE /channels/*/messages/*`
    pub fn delete(evi: Evi, tag: u32, channel: NonZeroU64, message: NonZeroU64) -> Result<(), Error> {
        evi.discord_op(tag, DiscordOp::DeleteMessage { channel, message })
    }
}

/// Read and unread
pub struct ReadState;

impl ReadState {
    /// [`DiscordOp::MarkRead`]: up to `message`, or all of it
    pub fn ack(evi: Evi, tag: u32, channel: NonZeroU64, message: Option<NonZeroU64>) -> Result<(), Error> {
        evi.discord_op(tag, DiscordOp::MarkRead { channel, message })
    }
}

/// A chat's messages (see [`crate::extensions::history`])
pub struct History;

impl History {
    /// [`Evi::history_cached`]: what's on this PC already, at once
    pub fn cached(evi: Evi, request: HistoryRequest) -> Result<HistoryPage, Error> {
        evi.history_cached(request)
    }

    /// [`Evi::history_fetch`]
    pub fn fetch(evi: Evi, tag: u32, request: HistoryRequest) -> Result<(), Error> {
        evi.history_fetch(tag, request)
    }

    /// [`Evi::history_search`]
    pub fn search(evi: Evi, tag: u32, query: SearchQuery) -> Result<(), Error> {
        evi.history_search(tag, query)
    }

    /// [`Evi::history_cancel`]: `tag` is the fetch's or search's
    pub fn cancel(evi: Evi, tag: u32) -> Result<(), Error> {
        evi.history_cancel(tag)
    }
}

/// What Phoenix knows, for the account that's signed in; `None` for what it doesn't. All of them are
/// [`Evi::entity`], which has more kinds and more fields (see [`crate::extensions::stores`])
pub struct State;

impl State {
    pub fn user(evi: Evi, id: NonZeroU64) -> Result<Option<UserSummary>, Error> {
        evi.entity(EntityLookup::new(EntityKind::User, id))
    }

    pub fn guild(evi: Evi, id: NonZeroU64) -> Result<Option<GuildSummary>, Error> {
        evi.entity(EntityLookup::new(EntityKind::Guild, id))
    }

    /// A DM or a thread too
    pub fn channel(evi: Evi, id: NonZeroU64) -> Result<Option<ChannelSummary>, Error> {
        evi.entity(EntityLookup::new(EntityKind::Channel, id))
    }

    pub fn member(evi: Evi, guild: NonZeroU64, user: NonZeroU64) -> Result<Option<MemberSummary>, Error> {
        evi.entity(EntityLookup::member(guild, user))
    }

    pub fn voice_state(evi: Evi, user: NonZeroU64) -> Result<Option<VoiceState>, Error> {
        evi.entity(EntityLookup::new(EntityKind::VoiceState, user))
    }
}

/// Going somewhere in Phoenix
pub struct Navigation;

impl Navigation {
    /// [`Evi::navigate`]
    pub fn open(evi: Evi, tag: u32, destination: Destination) -> Result<(), Error> {
        evi.navigate(tag, destination)
    }
}

/// A person's profile
pub struct Profile;

impl Profile {
    /// [`Evi::open_profile`]
    pub fn open(evi: Evi, tag: u32, user: NonZeroU64) -> Result<(), Error> {
        evi.open_profile(tag, user)
    }
}

/// Discord's API
pub struct Http;

impl Http {
    /// [`Evi::discord`]. `done` is only called after an `Ok`
    pub fn request(evi: Evi, request: Request, done: impl FnOnce(Result<Response, String>) + Send + 'static) -> Result<(), Error> {
        answer(evi, Feature::Discord, evi.discord(request, done))
    }
}

/// Events from Discord to Phoenix
pub struct Gateway;

impl Gateway {
    /// [`Evi::dispatch`]: one of the plugin's own
    pub fn send_event(evi: Evi, json: &str) -> Result<(), Error> {
        answer(evi, Feature::Dispatch, evi.dispatch(json))
    }

    /// [`Evi::replace_event`]: the one `Plugin::gateway` is in
    pub fn replace_event(evi: Evi, json: &str) -> Result<(), Error> {
        answer(evi, Feature::Rewrite, evi.replace_event(json))
    }
}

/// The open chat's message box. `Ok` can mean the person is asked first. To hear how it went, use
/// `Action::InsertComposer`
pub struct Drafts;

impl Drafts {
    /// [`Evi::insert_text`]
    pub fn insert(evi: Evi, text: &str) -> Result<(), Error> {
        answer(evi, Feature::Compose, evi.insert_text(text))
    }

    /// [`Evi::set_draft`]
    pub fn set(evi: Evi, text: &str) -> Result<(), Error> {
        answer(evi, Feature::Compose, evi.set_draft(text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        extensions::{history::SearchScope, Answer, Call, Query},
        Host, Sink, Str,
    };
    use serde_json::json;
    use std::{cell::{Cell, RefCell}, ffi::c_void};

    std::thread_local! {
        static CALLS: RefCell<Vec<Call>> = const { RefCell::new(Vec::new()) };
        static HAS: Cell<bool> = const { Cell::new(true) };
        static SAYS: Cell<bool> = const { Cell::new(true) };
    }

    unsafe extern "C" fn has(_: *mut c_void, _: Str) -> bool {
        HAS.get()
    }
    unsafe extern "C" fn exchange(_: *mut c_void, json: Str, sink: *mut c_void, push: Sink) {
        let call: Call = serde_json::from_str(json.get()).unwrap();
        let answer = match &call {
            Call::Read(Query::History(_)) => Answer::Data(json!({"complete": true})),
            Call::Read(Query::Entity(e)) if e.id.get() == 404 => Answer::Data(json!(null)),
            Call::Read(_) => Answer::Data(json!({"id": 5, "user_id": 5, "name": "x"})),
            _ => Answer::Ok,
        };
        CALLS.with_borrow_mut(|c| c.push(call));
        push(sink, Str::new(&serde_json::to_string(&answer).unwrap()));
    }
    unsafe extern "C" fn says(_: *mut c_void, _: Str) -> bool {
        SAYS.get()
    }
    unsafe extern "C" fn composes(_: *mut c_void, _: Str, _: bool) -> bool {
        SAYS.get()
    }

    fn host() -> Host {
        let mut host = unsafe { Evi::for_tests().host.read() };
        host.has = has;
        host.extension = Some(exchange);
        host
    }

    fn id(n: u64) -> NonZeroU64 {
        NonZeroU64::new(n).unwrap()
    }

    /// Both, given the same, ask the host for the same and answer the same
    fn same<T: PartialEq + std::fmt::Debug>(named: impl Fn() -> T, method: impl Fn() -> T) {
        let asked = |f: &dyn Fn() -> T| (f(), CALLS.take());
        let (a, b) = (asked(&named), asked(&method));
        assert_eq!(a, b);
        assert_eq!(a.1.len(), 1);
    }

    #[test]
    fn a_name_does_what_its_method_does() {
        let host = host();
        let evi = Evi { host: &host };
        let destination = Destination { guild: Some(id(1)), channel: id(2), message: Some(id(3)) };
        let (latest, search) = (HistoryRequest::latest(id(2), 20), SearchQuery::new(SearchScope::Channel(id(2)), 20));
        let op = |op: DiscordOp| move || evi.discord_op(7, op.clone());

        same(|| Status::set(evi, 7, discord::Status::Dnd, Some(9)), op(DiscordOp::SetStatus { status: discord::Status::Dnd, expires_at_ms: Some(9) }));
        same(|| Messages::send(evi, 7, id(2), "hi", Some(id(3))), op(DiscordOp::SendMessage { channel: id(2), content: "hi".into(), reply_to: Some(id(3)), mention_replied_user: None }));
        same(|| Messages::edit(evi, 7, id(2), id(3), "hi"), op(DiscordOp::EditMessage { channel: id(2), message: id(3), content: "hi".into() }));
        same(|| Messages::delete(evi, 7, id(2), id(3)), op(DiscordOp::DeleteMessage { channel: id(2), message: id(3) }));
        same(|| ReadState::ack(evi, 7, id(2), Some(id(3))), op(DiscordOp::MarkRead { channel: id(2), message: Some(id(3)) }));
        same(|| History::cached(evi, latest.clone()), || evi.history_cached(latest.clone()));
        same(|| History::fetch(evi, 7, latest.clone()), || evi.history_fetch(7, latest.clone()));
        same(|| History::search(evi, 7, search.clone()), || evi.history_search(7, search.clone()));
        same(|| History::cancel(evi, 7), || evi.history_cancel(7));
        same(|| Navigation::open(evi, 7, destination), || evi.navigate(7, destination));
        same(|| Profile::open(evi, 7, id(5)), || evi.open_profile(7, id(5)));
        same(|| State::user(evi, id(5)), || evi.entity(EntityLookup::new(EntityKind::User, id(5))));
        same(|| State::guild(evi, id(5)), || evi.entity(EntityLookup::new(EntityKind::Guild, id(5))));
        same(|| State::channel(evi, id(5)), || evi.entity(EntityLookup::new(EntityKind::Channel, id(5))));
        same(|| State::member(evi, id(1), id(5)), || evi.entity(EntityLookup::member(id(1), id(5))));
        same(|| State::voice_state(evi, id(5)), || evi.entity(EntityLookup::new(EntityKind::VoiceState, id(5))));

        assert_eq!(State::user(evi, id(5)).unwrap().unwrap().id, 5);
        assert_eq!(State::user(evi, id(404)), Ok(None));
        assert!(matches!(Messages::send(evi, 7, id(2), " ", None), Err(Error::Invalid(_))));
    }

    #[test]
    fn what_goes_to_the_host_is_what_was_asked_for() {
        let evi = Evi::for_tests();
        Voice::join(evi, Some(id(1)), id(2)).unwrap();
        Voice::join(evi, None, id(2)).unwrap();
        Voice::leave(evi).unwrap();
        let lines = [crate::Voice::join(Some("1"), "2"), crate::Voice::join(None, "2"), crate::Voice::Leave].map(|v| v.line());
        assert_eq!(Evi::voice_for_tests(), lines);

        Drafts::insert(evi, "a").unwrap();
        Drafts::set(evi, "b").unwrap();
        assert_eq!(Evi::composed_for_tests(), [("insert", "a".to_string()), ("draft", "b".to_string())]);

        Gateway::send_event(evi, "{}").unwrap();
        Gateway::replace_event(evi, "[]").unwrap();
        assert_eq!((Evi::dispatched_for_tests(), Evi::replaced_for_tests()), (vec!["{}".to_string()], Some("[]".to_string())));

        let (send, answer) = std::sync::mpsc::channel();
        Http::request(evi, Request::get("/users/5"), move |r| send.send(r.unwrap().text()).unwrap()).unwrap();
        assert_eq!(Evi::discord_for_tests(), [("GET".to_string(), "/users/5".to_string(), vec![])]);
        assert!(Evi::answer_discord_for_tests(200, "hi"));
        assert_eq!(answer.recv().unwrap(), "hi");
    }

    #[test]
    fn a_no_says_which_kind_it_is() {
        let mut host = host();
        (host.voice, host.dispatch, host.replace, host.compose) = (says, says, says, composes);
        let evi = Evi { host: &host };
        let all = || [Voice::leave(evi), Voice::join(evi, None, id(2)), Gateway::send_event(evi, "{}"), Gateway::replace_event(evi, "{}"), Drafts::insert(evi, ""), Drafts::set(evi, "")];
        assert!(all().iter().all(Result::is_ok));
        SAYS.set(false);
        assert!(all().iter().all(|r| *r == Err(Error::Refused)));
        HAS.set(false);
        assert!(all().iter().all(|r| *r == Err(Error::Unsupported)));
        // One without extensions, and one older than all of these
        host.size = std::mem::offset_of!(Host, fetch) as u32;
        let evi = Evi { host: &host };
        assert_eq!(State::user(evi, id(5)), Err(Error::Unsupported));
        assert_eq!(Http::request(evi, Request::get("/users/5"), |_| panic!("never made")), Err(Error::Unsupported));
        assert_eq!(Voice::leave(evi), Err(Error::Unsupported));
        assert!(CALLS.take().is_empty());
    }
}
