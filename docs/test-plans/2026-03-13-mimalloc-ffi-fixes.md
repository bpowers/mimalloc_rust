# Human Test Plan: mimalloc FFI Fixes

## Prerequisites

- Rust stable toolchain with edition 2024 support (1.85+)
- Linux or macOS development environment
- Working checkout of the `mimalloc-ffi-fixes` branch
- Run `cargo test -p libmimalloc-sys --features extended` and `cargo test -p mimalloc --test global_allocator` to confirm all automated tests pass before starting manual verification

## Phase 1: Build Script Debug Defines

| Step | Action | Expected |
|------|--------|----------|
| 1.1 | Run `cargo clean -p libmimalloc-sys && cargo build -p libmimalloc-sys -vv 2>&1 \| grep MI_DEBUG` | Output includes `-DMI_DEBUG=2` (debug profile default) |
| 1.2 | Run `cargo clean -p libmimalloc-sys && cargo build -p libmimalloc-sys --features debug -vv 2>&1 \| grep -E 'MI_DEBUG\|MI_SHOW_ERRORS'` | Output includes `-DMI_DEBUG=3` and `-DMI_SHOW_ERRORS=1` |
| 1.3 | Run `cargo clean -p libmimalloc-sys && cargo build -p libmimalloc-sys --features debug --release -vv 2>&1 \| grep -E 'MI_DEBUG\|MI_SHOW_ERRORS'` | Output includes `-DMI_DEBUG=3` and `-DMI_SHOW_ERRORS=1` (same regardless of profile) |
| 1.4 | Run `cargo clean -p libmimalloc-sys && cargo build -p libmimalloc-sys --features debug_in_debug -vv 2>&1 \| grep MI_DEBUG` | Output includes `-DMI_DEBUG=3` (debug profile) |
| 1.5 | Run `cargo clean -p libmimalloc-sys && cargo build -p libmimalloc-sys --features debug_in_debug --release -vv 2>&1 \| grep MI_DEBUG` | Output includes `-DMI_DEBUG=0` (release profile) |

**Acceptance criteria covered:** AC2.1 (step 1.1), AC2.2 (steps 1.2-1.3), AC2.3 (steps 1.4-1.5)

## Phase 2: Override Compiler Flags

| Step | Action | Expected |
|------|--------|----------|
| 2.1 | Run `cargo clean -p libmimalloc-sys && cargo build -p libmimalloc-sys --features override -vv 2>&1 \| grep fno-builtin` | Output includes all four flags: `-fno-builtin-malloc`, `-fno-builtin-calloc`, `-fno-builtin-realloc`, `-fno-builtin-free` |
| 2.2 | Open `libmimalloc-sys/build.rs` and inspect the `CARGO_FEATURE_OVERRIDE` block | Confirms: (a) all four `-fno-builtin-*` flags are set, (b) they are gated behind `target_family != "windows"`, (c) macOS gets `MI_OSX_ZONE` and `MI_OSX_INTERPOSE` defines |

**Acceptance criteria covered:** AC2.4

## Phase 3: Documentation Review

| Step | Action | Expected |
|------|--------|----------|
| 3.1 | Open `libmimalloc-sys/src/lib.rs` and read the crate-level doc comment | Contains a "Windows override" section stating the override feature is a no-op on Windows due to static library limitation |
| 3.2 | Same file, same doc comment | Contains a "musl libc and `dlopen`" section stating that `local_dynamic_tls` feature is required for `dlopen` on musl |
| 3.3 | Open `src/lib.rs` and read the platform notes in the crate doc | Contains "Windows override is a no-op" note explaining the static library limitation |
| 3.4 | Same file, same doc block | Contains "musl + `dlopen` requires `local_dynamic_tls`" note |
| 3.5 | (Optional) Run `cargo doc -p libmimalloc-sys --features extended --open` | Both platform notes are visible and clearly formatted in the rendered HTML |
| 3.6 | (Optional) Run `cargo doc -p mimalloc --open` | Both platform notes are visible in the mimalloc crate docs |

**Acceptance criteria covered:** AC7.1 (steps 3.1, 3.3, 3.5-3.6), AC7.2 (steps 3.2, 3.4, 3.5-3.6)

## End-to-End: Full Feature Matrix Build and Test

1. `cargo clean`
2. `cargo build -p libmimalloc-sys --features extended && cargo test -p libmimalloc-sys --features extended` -- v2 path
3. `cargo clean -p libmimalloc-sys && cargo build -p libmimalloc-sys --features extended,v3 && cargo test -p libmimalloc-sys --features extended,v3` -- v3 path
4. `cargo test -p mimalloc --test global_allocator` -- v2 default
5. `cargo test -p mimalloc --test global_allocator --features v3` -- v3
6. `cargo test -p mimalloc --test global_allocator --features secure` -- v2+secure
7. `cargo test -p mimalloc --test global_allocator --features v3,secure` -- v3+secure

## End-to-End: ABI Validation via ctest2

1. `cargo run -p libmimalloc-sys-test --features extended` -- v2 ABI validated (373 tests)
2. `cargo run -p libmimalloc-sys-test --features extended,v3` -- v3 ABI validated (418 tests)

## Human Verification Required

| Criterion | Why Manual | Steps |
|-----------|------------|-------|
| AC2.1: Debug profile sets MI_DEBUG=2 | C preprocessor defines cannot be introspected from Rust test code | Phase 1, Step 1.1 |
| AC2.2: `--features debug` sets MI_DEBUG=3 and MI_SHOW_ERRORS=1 | Compiler flags only visible in verbose build output | Phase 1, Steps 1.2-1.3 |
| AC2.3: `--features debug_in_debug` is profile-aware | `cfg!(debug_assertions)` vs `env::var("PROFILE")` distinction untestable from `#[test]` | Phase 1, Steps 1.4-1.5 |
| AC2.4: `--features override` passes -fno-builtin flags | `cc::Build::flag()` has no stable query API | Phase 2, Steps 2.1-2.2 |
| AC7.1: Crate docs mention Windows override no-op | Documentation quality requires human review | Phase 3, Steps 3.1, 3.3 |
| AC7.2: Crate docs mention musl + dlopen TLS requirement | Documentation content requires human review | Phase 3, Steps 3.2, 3.4 |

## Traceability

| Acceptance Criterion | Automated Test | Manual Step |
|----------------------|----------------|-------------|
| AC1.1 | Build with `--features extended` | -- |
| AC1.2 | Build + `mi_arena_id_t_size_v3` | -- |
| AC1.3 | Build + `mi_arena_id_t_size_v2` | -- |
| AC1.4 | ctest2 v3 (418 tests) | ABI Validation step 2 |
| AC1.5 | ctest2 v2 (373 tests) | ABI Validation step 1 |
| AC1.6 | trybuild `unsafe_required.rs` | -- |
| AC2.1 | -- | Phase 1, Step 1.1 |
| AC2.2 | -- | Phase 1, Steps 1.2-1.3 |
| AC2.3 | -- | Phase 1, Steps 1.4-1.5 |
| AC2.4 | -- | Phase 2, Steps 2.1-2.2 |
| AC2.5 | Build + link success | -- |
| AC3.1 | ctest2 v2 (373 tests) | ABI Validation step 1 |
| AC3.2 | ctest2 v3 (418 tests) | ABI Validation step 2 |
| AC3.3 | ctest2 struct layout checks | -- |
| AC4.1 | `mi_arena_id_t_size_v2/v3` | -- |
| AC4.2 | `option_last_sentinel_v2/v3` | -- |
| AC4.3 | `option_get_set_roundtrip` | -- |
| AC4.4 | trybuild `unsafe_required.rs` | -- |
| AC5.1-AC5.5 | `tests/global_allocator.rs` | Feature Matrix steps 4-7 |
| AC5.6 | Feature matrix test runs | Feature Matrix steps 4-7 |
| AC6.1 | `cargo tree` verification | -- |
| AC7.1 | -- | Phase 3, Steps 3.1, 3.3 |
| AC7.2 | -- | Phase 3, Steps 3.2, 3.4 |
