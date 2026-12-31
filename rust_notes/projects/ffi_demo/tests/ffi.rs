use ffi_demo::{reverse_complement, seq_gc_content};
use std::ffi::CString;

#[test]
fn c_reverse_complement() {
    assert_eq!(reverse_complement("ATGCN"), ("NGCAT".to_string(), 1));
    assert_eq!(reverse_complement(""), (String::new(), 0));
}

#[test]
fn exported_gc_content() {
    let s = CString::new("GGCA").unwrap();
    assert_eq!(unsafe { seq_gc_content(s.as_ptr()) }, 0.75);
    assert_eq!(unsafe { seq_gc_content(std::ptr::null()) }, -1.0);
}
