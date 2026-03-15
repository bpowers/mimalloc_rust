#![cfg(feature = "extended")]

use core::{ffi::c_void, mem::size_of};

use libmimalloc_sys::*;

#[test]
fn option_aliases_follow_c_header_names() {
    assert_eq!(mi_option_show_errors, 0);
    assert_eq!(mi_option_show_stats, 1);
    assert_eq!(mi_option_verbose, 2);

    assert_eq!(mi_option_large_os_pages, mi_option_allow_large_os_pages);
    assert_eq!(mi_option_eager_region_commit, mi_option_arena_eager_commit);
    assert_eq!(mi_option_reset_decommits, mi_option_purge_decommits);
    assert_eq!(mi_option_reset_delay, mi_option_purge_delay);
    assert_eq!(mi_option_limit_os_alloc, mi_option_disallow_os_alloc);

    #[cfg(feature = "v3")]
    {
        assert_eq!(mi_option_page_reclaim_on_free, 35);
        assert_eq!(mi_option_arena_max_object_size, 45);
        assert_eq!(_mi_option_last, 46);
    }

    #[cfg(not(feature = "v3"))]
    {
        assert_eq!(mi_option_target_segments_per_thread, 35);
        assert_eq!(mi_option_abandoned_page_reset, mi_option_abandoned_page_purge);
        assert_eq!(_mi_option_last, 38);
    }
}

#[test]
fn small_size_max_tracks_pointer_width() {
    assert_eq!(MI_SMALL_SIZE_MAX, 128 * size_of::<*mut c_void>());
}
