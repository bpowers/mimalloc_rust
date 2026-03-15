use std::{env, fs, path::PathBuf};

fn main() {
    let cargo_manifest_dir = env!("CARGO_MANIFEST_DIR");
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR is set by cargo"));
    let secure = if env::var("CARGO_FEATURE_SECURE").is_ok() {
        Some("secure")
    } else {
        None
    };
    let extended = if env::var("CARGO_FEATURE_EXTENDED").is_ok() {
        Some("extended")
    } else {
        None
    };
    let version = if env::var("CARGO_FEATURE_V3").is_ok() {
        "v3"
    } else {
        "v2"
    };

    fn not_mi(name: &str) -> bool {
        !name.starts_with("mi_") && !name.starts_with("MI_") && !name.starts_with("_mi_")
    }

    let mut cfg = ctest2::TestGenerator::new();
    cfg.header("mimalloc.h")
        .include(format!(
            "{cargo_manifest_dir}/../c_src/mimalloc/{version}/include"
        ))
        .cfg("feature", secure)
        .cfg("feature", extended)
        .cfg("feature", (version == "v3").then_some("v3"))
        .fn_cname(|rust, link_name| link_name.unwrap_or(rust).to_string())
        // ignore whether or not the option enum is signed.
        .skip_signededness(|c| c.ends_with("_t") || c.ends_with("_e"))
        // bindgen pulls in system types/constants/structs -- only validate mimalloc items
        .skip_const(not_mi)
        .skip_type(|name| {
            not_mi(name)
                // opaque structs -- no layout to validate
                || name == "mi_heap_t"
                || name == "mi_heap_s"
                || name == "mi_theap_t"
                || name == "mi_theap_s"
                // function pointer type that ctest2 can't handle as a typedef
                || name == "mi_commit_fun_t"
        })
        .skip_struct(|name| {
            not_mi(name)
                // opaque structs
                || name == "mi_heap_s"
                || name == "mi_theap_s"
        })
        .skip_fn(move |name| {
            if not_mi(name) {
                return true;
            }
            // declared in the header but not defined in the library
            match name {
                "mi_uzalloc_small" => true,
                "mi_collect_reduce" | "mi_stats_merge" | "mi_theap_set_default"
                    if version == "v3" =>
                {
                    true
                }
                _ => false,
            }
        })
        // bindgen names enum variants as `<enum_type>_<variant>`, strip the prefix
        .const_cname(|name| {
            if let Some(rest) = name.strip_prefix("mi_option_e_") {
                rest.to_string()
            } else {
                name.to_string()
            }
        })
        .type_name(|ty, is_struct, _is_union| {
            match ty {
                // Special cases. We do this to avoid having both
                // `mi_blah_{s,e}` and `mi_blah_t`.
                "mi_heap_area_t" | "mi_heap_area_s" => "struct mi_heap_area_s".into(),
                "mi_heap_t" | "mi_heap_s" => "struct mi_heap_s".into(),
                "mi_theap_t" | "mi_theap_s" => "struct mi_theap_s".into(),
                "mi_options_t" => "enum mi_options_e".into(),
                "mi_option_e" => "mi_option_t".into(),

                "f32" => "float".into(),
                "f64" => "double".into(),
                "bool" => "bool".into(),

                // mimalloc defines its callbacks with the pointer at the
                // location of use, e.g. `typedef ret mi_some_fun(a0 x, a1 y);`
                // and then uses `mi_some_fun *arg` as argument types, which
                // appears to upset ctest, which would prefer function pointers
                // be declared as pointers, so we clean things up for it.
                t if t.ends_with("_fun") => format!("{}*", t),

                t if is_struct => format!("struct {}", t),
                t => t.to_string(),
            }
        });

    let mut source = fs::read_to_string("../src/lib.rs").expect("read libmimalloc-sys/src/lib.rs");

    if extended.is_some() {
        let bindings_file = if version == "v3" {
            "bindings_v3.rs"
        } else {
            "bindings_v2.rs"
        };
        let exports_file = if version == "v3" {
            "extended_exports_v3.rs"
        } else {
            "extended_exports_v2.rs"
        };
        let bindings_mod = bindings_file
            .strip_suffix(".rs")
            .expect("bindings file should end with .rs");
        let bindings =
            fs::read_to_string(format!("../src/{bindings_file}")).expect("read bindings file");
        let exports =
            fs::read_to_string(format!("../src/{exports_file}")).expect("read exports file");

        // Remove mod/pub use lines for generated modules from lib.rs (we inline the content instead)
        source = source
            .lines()
            .filter(|line| {
                !line.contains("mod bindings_v2")
                    && !line.contains("mod bindings_v3")
                    && !line.contains("mod extended_exports_v2")
                    && !line.contains("mod extended_exports_v3")
                    && !line.contains("pub use bindings_v2")
                    && !line.contains("pub use bindings_v3")
                    && !line.contains("pub use extended_exports_v2")
                    && !line.contains("pub use extended_exports_v3")
            })
            .collect::<Vec<_>>()
            .join("\n");

        // Strip inner attributes from bindings (can't appear mid-file)
        let bindings_cleaned: String = bindings
            .lines()
            .filter(|line| !line.starts_with("#!["))
            .map(|line| {
                if line.starts_with("pub const mi_option_e_")
                    || line.starts_with("pub type mi_option_e =")
                    || line.starts_with("pub const MI_SMALL_WSIZE_MAX:")
                {
                    line.replacen("pub ", "", 1)
                } else {
                    line.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        let exports_cleaned: String = exports
            .lines()
            .filter(|line| !line.starts_with("#!["))
            .collect::<Vec<_>>()
            .join("\n")
            .replace(&format!("pub use super::{bindings_mod}::{{"), "pub use self::{")
            .replace(&format!("super::{bindings_mod}::"), "");

        source.push('\n');
        source.push_str(&bindings_cleaned);
        source.push('\n');
        source.push_str(&exports_cleaned);
    }

    // ctest2's garando_syntax parser doesn't understand unsafe extern blocks
    let ctest_source = source.replace("unsafe extern \"C\"", "extern \"C\"");
    let ctest_input = out_dir.join("ctest-input.rs");
    fs::write(&ctest_input, ctest_source).expect("write generated ctest input");

    cfg.generate(ctest_input, "all.rs");
}
