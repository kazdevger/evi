//! Rust's own types on Phoenix's side: what's in them comes from Phoenix's allocator and goes back
//! to it.
use super::{Anchor, RetainedDiv, Scanned};
use crate::native_ui::menu;
use std::{
    ffi::c_void,
    ptr::{self, NonNull},
};

pub(crate) const PHX_MEMORY_ALLOC: Anchor<unsafe extern "C" fn(usize, usize) -> *mut u8> = Anchor::new(0x0699_01c0);
pub(crate) static PHX_MEMORY_DEALLOC: Scanned<unsafe extern "C" fn(*mut u8, usize, usize)> = Scanned::new();

pub(crate) struct PhxMemory;

impl PhxMemory {
    /// `(size, align)`. Only while `menu::available`
    pub(crate) unsafe fn alloc(size: usize, align: usize) -> *mut u8 {
        PHX_MEMORY_ALLOC.get()(size, align)
    }
}

/// `(out, text, its length)`
pub(crate) static PHX_STRING_FROM: Scanned<extern "system" fn(*mut u8, *const u8, usize)> = Scanned::new();
/// `(out, from)`: std's, the same in every build
pub(crate) static PHX_STRING_CLONE: Scanned<unsafe extern "win64" fn(*mut [usize; 3], *const [usize; 3]) -> *mut [usize; 3]> = Scanned::new();

/// Phoenix's Rust `String` layout (`cap`, `ptr`, `len`) on Windows x64.
#[repr(C)]
pub(crate) struct PhxString {
    pub cap: usize,
    pub ptr: *const u8,
    pub len: usize,
}

impl PhxString {
    pub(crate) unsafe fn as_str(&self, min_len: usize, max_len: usize) -> Option<&str> {
        if self.ptr.is_null()
            || !(min_len..=max_len).contains(&self.len)
            || self.len > self.cap
            || self.cap > isize::MAX as usize
            || (self.len > 0 && !crate::frame::readable(self.ptr as usize, self.len))
        {
            return None;
        }
        std::str::from_utf8(std::slice::from_raw_parts(self.ptr, self.len)).ok()
    }

    /// Allocates a genuine Phoenix-owned Rust `String` (`align = 1`) via Phoenix's allocator.
    pub(crate) unsafe fn clone_to_phoenix(s: &str) -> Option<Self> {
        if s.is_empty() {
            return Some(Self { cap: 0, ptr: NonNull::<u8>::dangling().as_ptr(), len: 0 });
        }
        if !menu::available() {
            return None;
        }
        let ptr = PhxMemory::alloc(s.len(), 1);
        if ptr.is_null() {
            return None;
        }
        ptr::copy_nonoverlapping(s.as_ptr(), ptr, s.len());
        Some(Self { cap: s.len(), ptr, len: s.len() })
    }

    /// Phoenix's own `Vec<u8>` (cap, ptr, len) of these bytes, made by its `String::clone`: also
    /// where `menu::available` isn't
    pub(crate) unsafe fn clone(v: &[u8]) -> Option<[usize; 3]> {
        let from = [v.len(), v.as_ptr() as usize, v.len()];
        let mut out = [0usize; 3];
        PHX_STRING_CLONE.get()?(&mut out, &from);
        (out[1] != 0 && out[2] == v.len()).then_some(out)
    }
}

/// `RawVec::try_allocate_in(out, capacity, zeroed, align, size)`: 0, capacity, pointer
pub(crate) const PHX_VEC_ALLOCATE: Anchor<unsafe extern "C" fn(*mut [usize; 3], usize, usize, usize, usize) -> *mut [usize; 3]> = Anchor::new(0x0a33_7213);
/// `(vec, len, additional, align, size)`
pub(crate) const PHX_VEC_RESERVE: Anchor<unsafe extern "C" fn(*mut u8, usize, usize, usize, usize)> = Anchor::new(0x13f3_d778);
/// `PHX_VEC_RESERVE` again, found by what it is: menus work where Evi knows no places. usize::MAX when it worked
pub(crate) static PHX_VEC_RESERVE_FOUND: Scanned<unsafe extern "C" fn(*mut u8, usize, usize, usize, usize) -> usize> = Scanned::new();
/// `(vec, div)`: pushes it unless it's null
pub(crate) const PHX_VEC_PUSH_OPTION_DIV: Anchor<unsafe extern "C" fn(*mut c_void, RetainedDiv)> = Anchor::new(0x009e_7fb5);
/// `RawVec::<Box<dyn Fn>>::grow_one` (size 0x10, align 8)
pub(crate) const PHX_VEC_GROW_ONE_DYN: Anchor<unsafe extern "C" fn(*mut u8)> = Anchor::new(0x0025_f640);

#[repr(C)]
pub(crate) struct PhxVec<T> {
    pub cap: usize,
    pub ptr: *mut T,
    pub len: usize,
}

impl PhxVec<u8> {
    pub(crate) unsafe fn allocate(cap: usize) -> Option<Self> {
        let mut v = [1usize, 0, 0];
        PHX_VEC_ALLOCATE.get()(&mut v, cap, 0, 1, 1);
        (v[0] as u32 == 0 && v[1] == cap && v[2] != 0).then_some(Self { cap, ptr: v[2] as *mut u8, len: 0 })
    }
}

impl<T> PhxVec<T> {
    pub(crate) unsafe fn push(&mut self, value: T) {
        if self.len == self.cap {
            PHX_VEC_RESERVE.get()((self as *mut Self).cast(), self.len, 1, align_of::<T>(), size_of::<T>());
        }
        self.ptr.add(self.len).write(value);
        self.len += 1;
    }
}

/// Of `Box<dyn Fn>`: its data and its table
impl PhxVec<[usize; 2]> {
    /// False when there's no room for it: it's still the caller's
    pub(crate) unsafe fn push_dyn(&mut self, value: [usize; 2]) -> bool {
        if self.len == self.cap {
            PHX_VEC_GROW_ONE_DYN.get()((self as *mut Self).cast());
        }
        if self.ptr.is_null() {
            return false;
        }
        self.ptr.add(self.len).write(value);
        self.len += 1;
        true
    }
}

pub(crate) static PHX_BYTES_FROM_VEC: Scanned<unsafe extern "C" fn(*mut PhxBytes, *const [usize; 3]) -> *mut PhxBytes> = Scanned::new();

/// `bytes::Bytes`
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct PhxBytes {
    pub(crate) vtable: *const [usize; 5],
    pub(crate) ptr: *const u8,
    pub(crate) len: usize,
    pub(crate) data: usize,
}

impl PhxBytes {
    /// These bytes, in memory of Phoenix's own
    pub(crate) unsafe fn new(v: &[u8]) -> Option<Self> {
        let from_vec = PHX_BYTES_FROM_VEC.get()?;
        let vec = PhxString::clone(v)?;
        let mut out = Self { vtable: ptr::null(), ptr: ptr::null(), len: 0, data: 0 };
        from_vec(&mut out, &vec);
        Some(out)
    }

    /// Drop takes `data` itself; clone, the first in the table, takes its address
    pub(crate) unsafe fn release(&self) {
        let drop: unsafe extern "C" fn(usize, *const u8, usize) = std::mem::transmute((*self.vtable)[4]);
        drop(self.data, self.ptr, self.len);
    }
}

/// `(future)`: its table's drop, then its memory unless its size there is 0
pub(crate) const PHX_FUTURE_DROP: Anchor<unsafe extern "C" fn(*mut PhxFuture)> = Anchor::new(0x0000_4a90);

/// A boxed future: its data and its vtable. Phoenix returns the two in rax and rdx, as Rust does
/// (`extern "C"` would return them through a pointer the caller doesn't pass).
pub(crate) type Pair = (usize, usize);

/// A `Box<dyn Future>` in memory
#[repr(C)]
pub(crate) struct PhxFuture {
    pub(crate) data: usize,
    pub(crate) table: usize,
}

impl PhxFuture {
    pub(crate) unsafe fn drop(mut self) {
        PHX_FUTURE_DROP.get()(&mut self);
    }
}

pub(crate) const PHX_JOIN_HANDLE_DROP: Anchor<unsafe extern "C" fn(*const usize)> = Anchor::new(0x0ec6_f5e3);

pub(crate) struct PhxJoinHandle(pub(crate) usize);

impl PhxJoinHandle {
    /// The task goes on by itself
    pub(crate) unsafe fn drop(self) {
        PHX_JOIN_HANDLE_DROP.get()(&self.0);
    }
}

/// `parking_lot::RawRwLock::unlock_shared_slow`
pub(crate) const PHX_RW_LOCK_UNLOCK_SHARED_SLOW: Anchor<unsafe extern "C" fn(usize)> = Anchor::new(0x13f4_cace);

pub(crate) struct PhxRwLock;

impl PhxRwLock {
    pub(crate) unsafe fn unlock_shared_slow(lock: usize) {
        PHX_RW_LOCK_UNLOCK_SHARED_SLOW.get()(lock);
    }
}
