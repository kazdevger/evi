//! Tries `evi_plugin::api` on the chat that's open: text into the message box, then a message sent,
//! edited and deleted. The pencil by the message box opens it.
use evi_plugin::extensions::{ui::*, Action, Error, Event, Handle, Input, Reply, Resource};
use evi_plugin::{api, Dialog, Evi, Plugin, Row};
use std::{
    num::NonZeroU64,
    sync::{Mutex, MutexGuard},
};

const WINDOW: &str = "messages";
const LATER: &str = "later";
const PENCIL: &str = "M3 17.25V21h3.75L17.8 9.94l-3.75-3.75L3 17.25ZM20.7 7.04a1 1 0 0 0 0-1.41l-2.34-2.34a1 1 0 0 0-1.41 0l-1.83 1.83 3.75 3.75 1.83-1.83Z";

const ICON: u32 = 1;
const INSERT: u32 = 2;
const SEND: u32 = 3;
const EDIT: u32 = 4;
const DELETE: u32 = 5;

#[derive(Default)]
struct State {
    /// The window is, so what happens is shown in it
    open: bool,
    said: String,
    /// The next press on Send does it
    sure: bool,
    /// The chat and id of the message this sent
    sent: Option<(NonZeroU64, NonZeroU64)>,
}

struct Messages {
    evi: Evi,
    state: Mutex<State>,
    _icon: Option<Handle>,
}

fn id(text: &str) -> Option<NonZeroU64> {
    text.parse().ok()
}

impl Messages {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn say(&self, what: &str, result: Result<&str, Error>) {
        let said = match result {
            Ok(done) => format!("{what}: {done}"),
            Err(why) => format!("{what}: no ({why:?})"),
        };
        self.evi.log(&said);
        self.state().said = said;
    }

    fn press(&self, button: &str) {
        let evi = self.evi;
        let sure = std::mem::take(&mut self.state().sure);
        let sent = self.state().sent;
        match button {
            "insert" => self.say("Insert", api::Drafts::insert(evi, "[inserted]").map(|()| "on its way")),
            "told" => self.say("Insert and tell", evi.perform(INSERT, Action::InsertComposer("[told]".into())).map(|()| "on its way")),
            "set" => self.say("Replace", api::Drafts::set(evi, "[replaced]").map(|()| "on its way, or asked about")),
            "later" => {
                let set = evi.timer(LATER, 5_000);
                self.say("In 5 seconds", if set { Ok("waiting") } else { Err(Error::Unsupported) });
            }
            "send" if !sure => {
                let mut state = self.state();
                state.sure = true;
                state.said = "Everyone in this chat will see it. Press Send again to do it.".into();
            }
            "send" => {
                let sending = evi.here().and_then(|here| id(&here.channel)).ok_or(Error::Missing);
                self.say("Send", sending.and_then(|chat| api::Messages::send(evi, SEND, chat, "Evi test message", None)).map(|()| "on its way, or asked about"));
            }
            "edit" => self.say("Edit", sent.ok_or(Error::Missing).and_then(|(chat, message)| api::Messages::edit(evi, EDIT, chat, message, "Evi test message, edited")).map(|()| "on its way")),
            "delete" => self.say("Delete", sent.ok_or(Error::Missing).and_then(|(chat, message)| api::Messages::delete(evi, DELETE, chat, message)).map(|()| "on its way")),
            _ => {}
        }
    }
}

impl Plugin for Messages {
    const API: &'static str = "POST /channels/*/messages,PATCH /channels/*/messages/*,DELETE /channels/*/messages/*";

    fn new(evi: Evi) -> Self {
        // Evi takes a plain icon there, not a styled one
        let svg = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="currentColor" d="{PENCIL}"/></svg>"#);
        let icon = Resource::View { at: Mount::ComposerActions, root: Node::new(1, Widget::Icon(Image::Svg(svg))) };
        let icon = evi.register(ICON, icon).map_err(|why| evi.log(&format!("no pencil by the message box: {why:?}")));
        Self { evi, state: Mutex::default(), _icon: icon.ok() }
    }

    fn dialog(&self, _: &str) -> Option<Dialog> {
        let state = self.state();
        let row = |id: &str, title: &str, text: &str, button: &str| Row::action(id, title, text, button);
        let mut mine = [
            row("edit", "4. Edit it", "The message this sent. No press needed while it's fresh.", "Edit"),
            row("delete", "5. Delete it", "Only right after a press, as this is.", "Delete"),
        ];
        mine.iter_mut().for_each(|r| r.enabled = state.sent.is_some());
        let [edit, delete] = mine;
        let said = if state.said.is_empty() { "Nothing pressed yet." } else { &state.said };
        let send = if state.sure { "Send, others see it" } else { "Send" };
        Some(
            Dialog::new("Try Evi's message calls")
                .item(evi_plugin::Item::text(said))
                .item(row("insert", "1. Insert at the caret", "Goes in at once, as you pressed for it.", "Insert"))
                .item(row("told", "1b. Insert, and hear how it went", "The line at the top changes when it's in.", "Insert"))
                .item(row("later", "1c. Insert in 5 seconds", "Long after your press, so Evi asks the first time.", "Start"))
                .item(row("set", "2. Replace what's in the box", "Evi asks the first time, also right after a press.", "Replace"))
                .item(row("send", "3. Send a message", "To the chat that's open. Use a server with only you in it.", send))
                .item(edit)
                .item(delete),
        )
    }

    fn input(&self, _: &str, button: &str, _: &str) {
        if button.is_empty() {
            self.state().open = false;
        } else {
            self.press(button);
        }
    }

    fn timer(&self, timer: &str) {
        if timer == LATER {
            self.say("In 5 seconds", api::Drafts::insert(self.evi, "[later]").map(|()| "on its way, or asked about"));
        }
    }

    fn extension(&self, event: Event) -> Reply {
        match event {
            Event::Input { tag: ICON, input: Input::Press | Input::Header(_), .. } => {
                self.state().open = self.evi.show(WINDOW);
                return Reply::Handled;
            }
            Event::Completed { tag: INSERT, result } => self.say("Insert and tell", result.map(|_| "it's in the box")),
            Event::Completed { tag: SEND, result } => {
                let message = result.map(|m| Some((id(m["channel_id"].as_str()?)?, id(m["id"].as_str()?)?)));
                if let Ok(sent) = message {
                    self.state().sent = sent;
                }
                self.say("Send", message.map(|_| "sent"));
            }
            Event::Completed { tag: EDIT, result } => self.say("Edit", result.map(|_| "edited")),
            Event::Completed { tag: DELETE, result } => {
                if result.is_ok() {
                    self.state().sent = None;
                }
                self.say("Delete", result.map(|_| "deleted"));
            }
            // Also the first one, as Discord starts
            Event::AccountChanged(_) => {
                let mut state = self.state();
                *state = State { open: state.open, ..State::default() };
            }
            _ => return Reply::Pass,
        }
        if self.state().open {
            self.evi.show(WINDOW);
        }
        Reply::Pass
    }
}

evi_plugin::export!(Messages);

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn every_button_makes_its_call() {
        let evi = Evi::for_tests();
        let plugin = Messages::new(evi);
        plugin.press("insert");
        plugin.press("set");
        assert_eq!(Evi::composed_for_tests(), [("insert", "[inserted]".to_string()), ("draft", "[replaced]".to_string())]);
        plugin.press("later");
        assert_eq!(Evi::timers_for_tests(), [(LATER.to_string(), 5_000)]);
        plugin.timer(LATER);
        assert_eq!(Evi::composed_for_tests(), [("insert", "[later]".to_string())]);
    }

    #[test]
    fn only_the_pencil_opens_the_window() {
        let plugin = Messages::new(Evi::for_tests());
        plugin.extension(Event::AccountChanged(111));
        plugin.extension(Event::Completed { tag: INSERT, result: Ok(serde_json::Value::Null) });
        assert!(Evi::shown_for_tests().is_empty());
        plugin.extension(Event::Input { tag: ICON, node: 1, input: Input::Press, here: None });
        plugin.extension(Event::Completed { tag: INSERT, result: Ok(serde_json::Value::Null) });
        assert_eq!(Evi::shown_for_tests().len(), 2, "opened, then brought up to date");
        plugin.input(WINDOW, "", "");
        plugin.extension(Event::Completed { tag: INSERT, result: Ok(serde_json::Value::Null) });
        assert!(Evi::shown_for_tests().is_empty(), "closed stays closed");
    }

    #[test]
    fn a_message_takes_two_presses_and_only_its_own_is_changed() {
        let plugin = Messages::new(Evi::for_tests());
        plugin.press("send");
        assert!(plugin.state().sure);
        plugin.press("insert");
        assert!(!plugin.state().sure, "another button takes it back");
        let enabled = |p: &Messages| p.dialog(WINDOW).unwrap().items.iter().filter(|i| matches!(i, evi_plugin::Item::Row(r) if r.enabled)).count();
        let sent = |p: &Messages| p.state().sent;
        assert_eq!(enabled(&plugin), 5);
        plugin.extension(Event::Completed { tag: SEND, result: Ok(json!({ "id": "7", "channel_id": "5" })) });
        assert_eq!((sent(&plugin), enabled(&plugin)), (Some((id("5").unwrap(), id("7").unwrap())), 7));
        plugin.extension(Event::Completed { tag: DELETE, result: Err(Error::Failed("HTTP 403: Missing Permissions".into())) });
        assert!(sent(&plugin).is_some());
        assert!(plugin.state().said.contains("Missing Permissions"));
        plugin.extension(Event::Completed { tag: DELETE, result: Ok(serde_json::Value::Null) });
        assert_eq!((sent(&plugin), enabled(&plugin)), (None, 5));
    }
}
