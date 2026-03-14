use mimalloc::MiMalloc;

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

/// AC5.1: Box allocation and drop
#[test]
fn box_alloc_and_drop() {
    let b = Box::new([0u8; 1024]);
    assert_eq!(b.len(), 1024);
    drop(b);
}

/// AC5.2: Vec growth triggers multiple reallocs
#[test]
fn vec_growth() {
    let mut v = Vec::new();
    for i in 0..10_000u32 {
        v.push((i & 0xFF) as u8);
    }
    assert_eq!(v.len(), 10_000);
}

/// AC5.3: High-alignment allocation
#[test]
fn high_alignment() {
    #[repr(align(4096))]
    struct Aligned([u8; 64]);

    let b = Box::new(Aligned([0xAB; 64]));
    let ptr = &*b as *const _ as usize;
    assert_eq!(ptr % 4096, 0, "allocation not aligned to 4096");
    assert_eq!(b.0[0], 0xAB);
}

/// AC5.4: Cross-thread alloc/free
#[test]
fn cross_thread_alloc_free() {
    let data = Box::new(42u64);
    let handle = std::thread::spawn(move || {
        assert_eq!(*data, 42);
        drop(data);
    });
    handle.join().unwrap();
}

/// AC5.5: Large allocation (>1MB)
#[test]
fn large_allocation() {
    let size = 2 * 1024 * 1024; // 2 MiB
    let v: Vec<u8> = vec![0xCD; size];
    assert_eq!(v.len(), size);
    assert_eq!(v[0], 0xCD);
    assert_eq!(v[size - 1], 0xCD);
}
