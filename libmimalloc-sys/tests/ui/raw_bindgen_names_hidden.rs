use libmimalloc_sys::{
    MI_SMALL_WSIZE_MAX, mi_option_e, mi_option_e__mi_option_last, mi_option_e_mi_option_show_errors,
};

fn main() {
    let _ = MI_SMALL_WSIZE_MAX;
    let _: mi_option_e = mi_option_e_mi_option_show_errors;
    let _ = mi_option_e__mi_option_last;
}
