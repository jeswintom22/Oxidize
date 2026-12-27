//! One synchronous request per worker. Both buffers live until the next request.
use std::cell::RefCell;

thread_local! {
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static OUTPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

#[no_mangle]
pub extern "C" fn prepare(size: usize) -> *mut u8 {
    INPUT.with_borrow_mut(|bytes| {
        bytes.resize(size, 0);
        bytes.as_mut_ptr()
    })
}

#[no_mangle]
pub extern "C" fn translate() -> *const u8 {
    INPUT.with_borrow(|bytes| {
        let src = String::from_utf8_lossy(bytes);
        OUTPUT.with_borrow_mut(|out| {
            out.clear();
            serde_json::to_writer(&mut *out, &oxidize_core::translate(&src)).unwrap();
            out.as_ptr()
        })
    })
}

#[no_mangle]
pub extern "C" fn output_len() -> usize {
    OUTPUT.with_borrow(Vec::len)
}
