use libmimalloc_sys::mi_usable_size;

fn main() {
    let ptr = std::ptr::null();
    let _ = mi_usable_size(ptr);
}
