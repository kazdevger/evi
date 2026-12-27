//! Phoenix's own functions, each under one name: `phx::Div::new()`, `phx::App::zoom()`.
//!
//! Only here is a function's address kept, with its signature:
//! - `Anchor`: a place in the build the hooks were written against, which places/ finds in others.
//!   Its group (native_ui.rs) has checked it before anything calls it;
//! - `Scanned`: found by what it is (scan.rs), once its integration is in;
//! - `hook::Detour`: one Evi stands in front of.
//!
//! A hook that stands in for a function calls it through the handle, and is named after it, with
//! which call it takes if it isn't all of them: `div_children_friend_buttons_hook`. Everything else
//! uses the namespace.
use crate::native_ui::at;
use std::{marker::PhantomData, sync::OnceLock};

pub(crate) mod abi;
mod account;
mod chat;
mod div;
mod gateway;
mod http;
mod lists;
mod media;
mod memory;
mod menu;
mod picture;
mod quests;
mod retained_div;
mod scene;
mod settings;
mod text;
mod window;

pub(crate) use account::*;
pub(crate) use chat::*;
pub(crate) use div::*;
pub(crate) use gateway::*;
pub(crate) use http::*;
pub(crate) use lists::*;
pub(crate) use media::*;
pub(crate) use memory::*;
pub(crate) use menu::*;
pub(crate) use picture::*;
pub(crate) use quests::*;
pub(crate) use retained_div::*;
pub(crate) use scene::*;
pub(crate) use settings::*;
pub(crate) use text::*;
pub(crate) use window::*;

pub(crate) struct Anchor<F> {
    /// Where it is in `native_ui::BUILD`: for evidence, `uses`, sites and `leads`
    pub(crate) was: usize,
    signature: PhantomData<fn() -> F>,
}

/// An `Anchor`'s signature when Evi never calls it: only that it's unchanged matters
pub(crate) type Checked = *const std::ffi::c_void;

impl<F> Clone for Anchor<F> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<F> Copy for Anchor<F> {}

impl<F: Copy> Anchor<F> {
    pub(crate) const fn new(was: usize) -> Self {
        const { assert!(size_of::<F>() == size_of::<usize>()) };
        Self { was, signature: PhantomData }
    }

    /// Only once a group that names it in `uses`, a site or `leads` is on: 0 in a Phoenix without it
    pub(crate) unsafe fn get(self) -> F {
        std::mem::transmute_copy(&at(self.was))
    }
}

pub(crate) struct Scanned<F> {
    address: OnceLock<usize>,
    signature: PhantomData<fn() -> F>,
}

impl<F: Copy> Scanned<F> {
    pub(crate) const fn new() -> Self {
        const { assert!(size_of::<F>() == size_of::<usize>()) };
        Self { address: OnceLock::new(), signature: PhantomData }
    }

    /// `address` has to be the function `F` describes, in the Phoenix that's running
    pub(crate) unsafe fn found(&self, address: usize) {
        let _ = self.address.set(address);
    }

    pub(crate) fn address(&self) -> Option<usize> {
        self.address.get().copied()
    }

    pub(crate) fn get(&self) -> Option<F> {
        self.address().map(|a| unsafe { std::mem::transmute_copy(&a) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Add = extern "C" fn(usize) -> usize;
    extern "C" fn add(n: usize) -> usize {
        n + 1
    }

    #[test]
    fn a_scanned_function_is_there_once_its_found() {
        static ADD: Scanned<Add> = Scanned::new();
        assert!(ADD.get().is_none());
        unsafe { ADD.found(add as *const () as usize) };
        assert_eq!(ADD.get().unwrap()(1), 2);
    }

    /// The number after each `before`, however it's written: 0x0b1e_5170 and 0xb1e5170 are one place
    fn numbers(text: &str, before: &str) -> Vec<usize> {
        text.match_indices(before)
            .filter_map(|(i, _)| {
                let digits: String = text[i + before.len()..].chars().take_while(|c| c.is_ascii_hexdigit() || *c == '_').filter(|c| *c != '_').collect();
                usize::from_str_radix(&digits, 16).ok()
            })
            .collect()
    }

    /// What breaks the rules at the top of this file
    fn broken(sources: &[(String, String)]) -> Vec<String> {
        let mut bad = Vec::new();
        let owned: Vec<usize> = sources.iter().flat_map(|s| numbers(&s.1, "Anchor::new(0x")).collect();
        for &place in &owned {
            let said: Vec<&str> = sources.iter().flat_map(|s| numbers(&s.1, "0x").into_iter().filter(|&n| n == place).map(|_| s.0.as_str())).collect();
            if said.len() > 1 {
                bad.push(format!("+{place:#x} is written in {}: use its anchor's `was`", said.join(", ")));
            }
        }
        for (file, text) in sources {
            for (i, _) in text.match_indices(".install(") {
                let slot = text[..i].rsplit(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).next().unwrap_or_default();
                if slot.is_empty() || slot.chars().any(|c| c.is_ascii_lowercase()) {
                    continue;
                }
                // `install(find(img)?, hook)`: the second argument, whatever is in the first
                let mut depth = 0;
                let mut arguments = text[i + ".install(".len()..].split(|c| {
                    depth += i32::from(c == '(') - i32::from(c == ')');
                    depth < 0 || c == ',' && depth == 0
                });
                let hook = arguments.nth(1).unwrap_or_default().trim();
                let name = slot.to_ascii_lowercase();
                if hook != format!("{name}_hook") && hook != format!("{name}_entry") {
                    bad.push(format!("{file}: what stands in front of {slot} is {hook}, not {name}_hook or its stub, {name}_entry"));
                }
            }
            for site in ["Site::new(", "Site::with("].iter().flat_map(|new| text.match_indices(new).map(|(i, _)| &text[i + new.len()..])) {
                let mut arguments = site.split(',').skip(1);
                let (handle, hook) = (arguments.next().unwrap_or_default().trim(), arguments.next().unwrap_or_default().trim());
                let Some(hook) = hook.strip_suffix(" as *const ()").or(hook.strip_suffix(" as *const ())")) else { continue };
                let hook = hook.rsplit("::").next().unwrap_or_default();
                let name = handle.rsplit("::").next().unwrap_or_default().strip_suffix(".was").map(str::to_ascii_lowercase);
                // Several sites of one function: what each is for goes in between
                if !name.as_ref().is_some_and(|name| hook.starts_with(&format!("{name}_"))) || !(hook.ends_with("_hook") || hook.ends_with("_entry")) {
                    bad.push(format!("{file}: what a call of {handle} goes to is {hook}"));
                }
            }
        }
        bad
    }

    /// Casts of a place outside its handle, from before there were any
    const CASTS_LEFT: usize = 0;

    #[test]
    fn a_function_has_one_name() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let (mut dirs, mut sources) = (vec![root.clone()], Vec::new());
        while let Some(dir) = dirs.pop() {
            for e in std::fs::read_dir(dir).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    dirs.push(p);
                } else if p.extension().is_some_and(|e| e == "rs") && p != root.join("phx.rs") {
                    sources.push((p.strip_prefix(&root).unwrap().display().to_string(), std::fs::read_to_string(&p).unwrap()));
                }
            }
        }
        assert!(sources.len() > 100);
        assert_eq!(broken(&sources), Vec::<String>::new());
        let casts = sources.iter().flat_map(|s| s.1.lines()).filter(|l| l.contains("transmute") && l.contains("(at(")).count();
        assert!(casts <= CASTS_LEFT, "{casts} casts of a place: give it an Anchor");
        assert_eq!(casts, CASTS_LEFT, "fewer are left: lower CASTS_LEFT");
    }

    #[test]
    fn a_wrong_or_second_name_is_noticed() {
        let file = |text: &str| ("a.rs".to_string(), text.to_string());
        let anchor = file("const DIV_NEW: Anchor<NewFn> = Anchor::new(0x0b1e_5170);");
        assert!(broken(&[anchor.clone(), file("const OTHER: usize = 0x0b1e_5171;")]).is_empty());
        for second in ["const CHILDREN: usize = 0x0b1e_5170;", "(0xb1e5170, &[0x55]),", "const AGAIN: Anchor<NewFn> = Anchor::new(0x0b1e_5170);"] {
            assert!(!broken(&[anchor.clone(), file(second)]).is_empty(), "{second}");
        }
        assert!(broken(&[file("SCENE_FINISH.install(finish, scene_finish_hook)?;")]).is_empty());
        assert!(broken(&[file("SCENE_FINISH.install(find(img, 1)?, scene_finish_hook)")]).is_empty());
        assert!(broken(&[file("SCENE_FINISH.install(finish, scene_finish_entry)")]).is_empty());
        for other in ["SCENE_FINISH.install(finish, detour)?;", "SCENE_FINISH.install(find(img, 1)?, detour)"] {
            assert_eq!(broken(&[file(other)]).len(), 1, "{other}");
        }
        for right in ["Site::new(SITE, DIV_PUSH.was, div_push_hook as *const ()),", "Site::with(1, phx::DIV_PUSH.was, rows::div_push_row_hook as *const (), &[])", "Site::new(1, DIV_PUSH.was, div_push_entry as *const ())];"] {
            assert!(broken(&[file(right)]).is_empty(), "{right}");
        }
        for other in ["Site::new(SITE, DIV_PUSH.was, detour as *const ()),", "Site::new(SITE, 0x1100, div_push_hook as *const ()),", "Site::new(SITE, DIV_PUSH.was, div_push as *const ()),"] {
            assert_eq!(broken(&[file(other)]).len(), 1, "{other}");
        }
    }
}
