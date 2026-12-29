//! What a program sees of the WebAssembly file. A text goes in and out through its memory:
//!
//! 1. `alloc(length)` gives the place for a text, and the caller writes it there in UTF-8.
//! 2. `tell(place, length)` takes that text back and gives the place of the answer in the upper 32 bits, and its length
//!    in the lower ones.
//! 3. The caller reads the answer and gives its memory back with `free(place, length)`.

use std::cell::RefCell;

use serde_json::json;

use crate::Dialekt;

thread_local! {
    static DIALEKT: RefCell<Dialekt> = RefCell::default();
}

#[unsafe(no_mangle)]
extern "C" fn alloc(length: usize) -> *mut u8 {
    Box::leak(vec![0; length].into_boxed_slice()).as_mut_ptr()
}

/// # Safety
/// The place and its length come from `alloc` or `tell`, and are given back once.
#[unsafe(no_mangle)]
unsafe extern "C" fn free(place: *mut u8, length: usize) {
    drop(unsafe { taken(place, length) });
}

/// # Safety
/// The place and its length come from `alloc`, and aren't used again.
#[unsafe(no_mangle)]
unsafe extern "C" fn tell(place: *mut u8, length: usize) -> u64 {
    let told = unsafe { taken(place, length) };
    let answer = match serde_json::from_slice(&told) {
        Ok(told) => DIALEKT.with_borrow_mut(|dialekt| dialekt.tell(&told)),
        Err(why) => json!({ "error": format!("dialekt can't read this: {why}") }),
    };
    let answer = Box::leak(answer.to_string().into_bytes().into_boxed_slice());
    ((answer.as_ptr() as u64) << 32) | answer.len() as u64
}

unsafe fn taken(place: *mut u8, length: usize) -> Box<[u8]> {
    unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(place, length)) }
}
