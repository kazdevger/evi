//! GPUI's app and its windows.
use super::{Anchor, Scanned};
use std::ffi::c_void;

/// `(app, id's low half, high half)`
pub(crate) const APP_NOTIFY: Anchor<unsafe extern "C" fn(*mut u8, u32, u32)> = Anchor::new(0x0b92_9330);
/// The thread-local the zoom is in, and what reads such a one
pub(crate) const APP_ZOOM: Anchor<*const c_void> = Anchor::new(0x143f_fa10);
pub(crate) const APP_ZOOM_GET: Anchor<unsafe extern "C" fn(*const c_void) -> f32> = Anchor::new(0x0d3a_bb80);

pub(crate) struct App;

impl App {
    /// The App is in a `RefCell`, whose count of who has it comes right before it: -1 while something
    /// changes it
    pub(crate) unsafe fn borrowed(app: *mut u8) -> isize {
        app.cast::<isize>().sub(1).read()
    }

    /// The view `id` is drawn again
    pub(crate) unsafe fn notify(app: *mut u8, id: u64) {
        APP_NOTIFY.get()(app, id as u32, (id >> 32) as u32);
    }

    /// Only on Phoenix's UI thread
    pub(crate) unsafe fn zoom() -> f32 {
        APP_ZOOM_GET.get()(APP_ZOOM.get())
    }
}

/// `(out, window, layout id)`
pub(crate) const WINDOW_LAYOUT_BOUNDS: Anchor<unsafe extern "C" fn(*mut [f32; 4], *mut u8, u64) -> *mut [f32; 4]> = Anchor::new(0x0b95_b6d0);
/// Reads which view is being drawn
pub(crate) const WINDOW_REQUEST_ANIMATION_FRAME: Anchor<unsafe extern "C" fn(*mut u8)> = Anchor::new(0x0b96_b3e0);
pub(crate) static WINDOW_REFRESH: Scanned<unsafe extern "C" fn(usize)> = Scanned::new();
/// `(window, bounds, radii, texture)`
pub(crate) static WINDOW_PAINT_GPU_TEXTURE: Scanned<unsafe extern "C" fn(*mut u8, *const [f32; 4], *const [f32; 4], *const GpuTexture)> = Scanned::new();
/// `(registry, data, vtable)`: a boxed FnOnce
pub(crate) static WINDOW_PUSH_FRAME_JOB: Scanned<unsafe extern "C" fn(*mut u8, *const c_void, *const FrameJob)> = Scanned::new();

pub(crate) struct Window;

impl Window {
    /// x, y, width and height in logical px, scrolling included
    pub(crate) unsafe fn layout_bounds(window: *mut u8, layout: u64) -> [f32; 4] {
        let mut bounds = [0.0; 4];
        WINDOW_LAYOUT_BOUNDS.get()(&mut bounds, window, layout);
        bounds
    }

    /// In logical px. False when it isn't found
    pub(crate) unsafe fn paint_gpu_texture(window: *mut u8, bounds: &[f32; 4], texture: &GpuTexture) -> bool {
        let Some(paint) = WINDOW_PAINT_GPU_TEXTURE.get() else { return false };
        paint(window, bounds, &[0.0; 4], texture);
        true
    }

    /// Run before the frame is drawn. `registry` is the one in the window
    pub(crate) unsafe fn push_frame_job(registry: *mut u8, job: &'static FrameJob) {
        if let Some(push) = WINDOW_PUSH_FRAME_JOB.get() {
            push(registry, std::ptr::without_provenance(1), job);
        }
    }
}

/// A frame job's vtable. (Nothing in the box: size 0, so nothing is freed)
#[repr(C)]
pub(crate) struct FrameJob {
    drop: usize,
    size: usize,
    align: usize,
    call: unsafe extern "C" fn(*const c_void, *const c_void),
}

impl FrameJob {
    pub(crate) const fn new(call: unsafe extern "C" fn(*const c_void, *const c_void)) -> Self {
        Self { drop: 0, size: 0, align: 1, call }
    }
}

/// `(out, view, width, height)`: keeps the view
pub(crate) static GPU_TEXTURE_NEW: Scanned<unsafe extern "C" fn(*mut GpuTexture, *mut c_void, i32, i32) -> *mut GpuTexture> = Scanned::new();
/// A job's context -> its device and context, or null
pub(crate) static GPU_TEXTURE_DEVICE_OF: Scanned<unsafe extern "C" fn(*const c_void) -> *const [*mut c_void; 2]> = Scanned::new();

/// 0x20 bytes: an `Arc<dyn Any>` of the view, its size and its id
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct GpuTexture {
    /// strong, weak, the view
    pub(crate) arc: *mut [usize; 3],
    pub(crate) vtable: usize,
    pub(crate) w: i32,
    pub(crate) h: i32,
    pub(crate) id: u32,
    pub(crate) kind: u32,
}

impl GpuTexture {
    /// None when what GPUI made isn't as Evi knows one
    pub(crate) unsafe fn new(view: *mut c_void, (w, h): (u32, u32)) -> Option<Self> {
        let new = GPU_TEXTURE_NEW.get()?;
        let mut t = std::mem::MaybeUninit::<Self>::zeroed();
        new(t.as_mut_ptr(), view, w as i32, h as i32);
        let t = t.assume_init();
        let good = !t.arc.is_null() && (*t.arc)[0] == 1 && (t.w, t.h) == (w as i32, h as i32) && t.kind == 1 && t.id >> 31 == 1;
        good.then_some(t)
    }

    /// The Direct3D 11 device and context a frame job runs with
    pub(crate) unsafe fn device_of(job: *const c_void) -> Option<[*mut c_void; 2]> {
        let both = GPU_TEXTURE_DEVICE_OF.get()?(job);
        (!both.is_null()).then(|| *both)
    }
}

/// `(&self, window) -> bool`
pub(crate) const HITBOX_IS_HOVERED: Anchor<unsafe extern "C" fn(*const c_void, *const c_void) -> bool> = Anchor::new(0x0b92_d7d0);

pub(crate) struct Hitbox;

impl Hitbox {
    pub(crate) unsafe fn is_hovered(hitbox: *const c_void, window: *const c_void) -> bool {
        HITBOX_IS_HOVERED.get()(hitbox, window)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The count is right before what's in a RefCell, as long as Evi's compiler lays them out as
    /// Phoenix's does (checked again before each use)
    #[test]
    fn a_refcells_count_comes_first() {
        struct Inner([usize; 4]);
        let c = std::rc::Rc::new(std::cell::RefCell::new(Inner([7; 4])));
        let at = c.as_ptr().cast::<u8>();
        unsafe {
            assert_eq!(App::borrowed(at), 0);
            let g = c.borrow_mut();
            assert_eq!((App::borrowed(at), g.0[0]), (-1, 7));
        }
    }
}
