//! One frame, from its shapes to the graphics card.
use super::Scanned;
use crate::hook::Detour;
use std::sync::atomic::AtomicUsize;

/// `(scene, quad)`
pub(crate) static SCENE_INSERT_QUAD: Scanned<unsafe extern "C" fn(*mut u8, *const u8)> = Scanned::new();
pub(crate) type FinishFn = unsafe extern "C" fn(*mut u8) -> usize;
/// Sorts them
pub(crate) static SCENE_FINISH: Detour<FinishFn> = Detour::new();
pub(crate) type BatchesFn = unsafe extern "C" fn(*mut u8, *const u8) -> *mut u8;
/// `(out, scene)`: an iterator over what's drawn together
pub(crate) static SCENE_BATCHES: Detour<BatchesFn> = Detour::new();

pub(crate) type OverlayPaintFn = unsafe extern "C" fn(*mut u8, *mut u8, f32, f32, f32);
/// `(overlay, scene, width, height, scale)`: `DebugFrameOverlay::paint`, the last to paint
pub(crate) static DEBUG_OVERLAY_PAINT: Detour<OverlayPaintFn> = Detour::new();

/// `(renderer, scene, background_appearance)`. Its original, for the stub in front of it (glass.rs)
pub(crate) static RENDERER_DRAW: AtomicUsize = AtomicUsize::new(0);
