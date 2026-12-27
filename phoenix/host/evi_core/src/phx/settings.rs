//! Discord's settings. A page is a number.
use super::RetainedDiv;
use crate::hook::Detour;
use std::ffi::c_void;

/// `(out, page)`
pub(crate) type SettingsPageNameFn = extern "system" fn(*mut u8, u8) -> *mut u8;
pub(crate) static SETTINGS_PAGE_NAME: Detour<SettingsPageNameFn> = Detour::new();
/// `(page, app)`
pub(crate) type SettingsIsVisibleFn = extern "system" fn(u8, u64) -> bool;
pub(crate) static SETTINGS_IS_VISIBLE: Detour<SettingsIsVisibleFn> = Detour::new();
/// Its 7th and 8th are the route's path
pub(crate) type SettingsSidebarFn = extern "system" fn(u64, u64, u64, u64, u64, u64, *const u8, usize, u64, u64, u64, u64) -> u64;
pub(crate) static SETTINGS_SIDEBAR: Detour<SettingsSidebarFn> = Detour::new();
/// `(out, app, page, _, _)`: the rows under a page's own
pub(crate) type SettingsSubRowsFn = extern "system" fn(usize, usize, usize, usize, usize) -> usize;
pub(crate) static SETTINGS_SUB_ROWS: Detour<SettingsSubRowsFn> = Detour::new();
/// `(out, page)`: once each time a page is shown, before the frame it's in
pub(crate) type SettingsPageHeaderFn = extern "system" fn(*mut u8, u8) -> *mut u8;
pub(crate) static SETTINGS_PAGE_HEADER: Detour<SettingsPageHeaderFn> = Detour::new();
/// `(page's element, window, app)`: the pane around it
pub(crate) type SettingsPageBodyFn = extern "system" fn(*const u8, usize, usize) -> RetainedDiv;
pub(crate) static SETTINGS_PAGE_BODY: Detour<SettingsPageBodyFn> = Detour::new();

/// `(out, first, end)`: a `Vec` of badges' numbers, for their order and for the hidden ones
pub(crate) type BadgesSettingsListFn = unsafe extern "C" fn(*mut c_void, *const u32, *const u32) -> *mut c_void;
pub(crate) static BADGES_SETTINGS_LIST: Detour<BadgesSettingsListFn> = Detour::new();
/// `(out, 1 with a user, user)`: a request's `/users/{}/badges`
pub(crate) type BadgesWritePathFn = unsafe extern "C" fn(*mut c_void, usize, u64) -> *mut c_void;
pub(crate) static BADGES_WRITE_PATH: Detour<BadgesWritePathFn> = Detour::new();
