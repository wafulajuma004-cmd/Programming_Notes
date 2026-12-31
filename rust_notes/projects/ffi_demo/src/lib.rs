//! Two directions of FFI (foreign function interface):
//!
//! 1. Rust calling C: `csrc/revcomp.c` is compiled by `build.rs` and wrapped
//!    in a safe Rust function, [`reverse_complement`].
//! 2. C calling Rust: [`seq_gc_content`] is exported with the C calling
//!    convention, so the C program in `c_caller/` can call it.

use std::ffi::{c_char, CStr};

// ---- 1. Rust calling C ------------------------------------------------------

unsafe extern "C" {
    // The signature must match the C function exactly. The compiler cannot
    // check this, which is why calling it is unsafe.
    fn revcomp(input: *const c_char, output: *mut c_char, n: usize) -> usize;
}

/// The reverse complement of `seq`, and how many bases were unknown.
///
/// A safe wrapper: it owns the buffers, so the C code always gets valid
/// pointers and enough room.
pub fn reverse_complement(seq: &str) -> (String, usize) {
    let mut out = vec![0u8; seq.len()];
    // SAFETY: both pointers are valid for seq.len() bytes, the C function
    // writes exactly n bytes, and neither buffer is used elsewhere meanwhile.
    let unknown = unsafe { revcomp(seq.as_ptr().cast(), out.as_mut_ptr().cast(), seq.len()) };
    // The C code only writes A, C, G, T or N, which are valid UTF-8.
    (String::from_utf8(out).expect("C wrote ASCII"), unknown)
}

// ---- 2. C calling Rust ------------------------------------------------------

/// GC fraction of a NUL-terminated C string. Returns -1.0 for a null pointer
/// or an empty string.
///
/// # Safety
///
/// `seq` must be null or point to a valid NUL-terminated string that stays
/// alive for the duration of the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seq_gc_content(seq: *const c_char) -> f64 {
    if seq.is_null() {
        return -1.0;
    }
    // SAFETY: the caller promises a valid NUL-terminated string.
    let bytes = unsafe { CStr::from_ptr(seq) }.to_bytes();
    if bytes.is_empty() {
        return -1.0;
    }
    let gc = bytes.iter().filter(|b| matches!(b, b'G' | b'C' | b'g' | b'c')).count();
    gc as f64 / bytes.len() as f64
}
