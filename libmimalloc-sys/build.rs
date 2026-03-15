use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn probe_name(lib: &str) -> String {
    lib.chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() {
                ch
            } else {
                '_'
            }
        })
        .collect()
}

fn can_link_lib(build: &cc::Build, out_dir: &Path, lib: &str) -> bool {
    let probe_name = probe_name(lib);
    let source = out_dir.join(format!("link-probe-{probe_name}.c"));
    let output = out_dir.join(format!("link-probe-{probe_name}"));

    fs::write(&source, "int main(void) { return 0; }\n").expect("write link probe source");

    let mut command = build.get_compiler().to_command();
    command.arg(&source);
    command.arg("-o");
    command.arg(&output);
    command.arg(format!("-l{lib}"));

    match command.output() {
        Ok(output) => output.status.success(),
        Err(_) => false,
    }
}

fn emit_link_lib_if_found(build: &cc::Build, out_dir: &Path, lib: &str) {
    if can_link_lib(build, out_dir, lib) {
        println!("cargo:rustc-link-lib={lib}");
    }
}

fn main() {
    println!("cargo:rerun-if-env-changed=DEP_ATOMIC");

    let mut build = cc::Build::new();
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));

    let version = if env::var("CARGO_FEATURE_V3").is_ok() {
        "v3"
    } else {
        "v2"
    };

    let cargo_manifest_dir = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set");
    let include_dir = Path::new(&cargo_manifest_dir)
        .join("c_src/mimalloc/")
        .join(version)
        .join("include")
        .to_str()
        .expect("include path is not valid UTF-8")
        .to_string();
    // Make the include directory available to consumers via the `DEP_MIMALLOC_INCLUDE_DIR`
    // environment variable.
    println!("cargo:INCLUDE_DIR={include_dir}");

    build.include(format!("c_src/mimalloc/{version}/include"));
    build.include(format!("c_src/mimalloc/{version}/src"));
    build.file(format!("c_src/mimalloc/{version}/src/static.c"));

    let target_os = env::var("CARGO_CFG_TARGET_OS").expect("target_os not defined!");
    let target_family = env::var("CARGO_CFG_TARGET_FAMILY").expect("target_family not defined!");
    let target_vendor = env::var("CARGO_CFG_TARGET_VENDOR").expect("target_vendor not defined!");

    if target_family != "windows" {
        build.flag("-Wno-error=date-time");
    }

    if env::var_os("CARGO_FEATURE_OVERRIDE").is_some() {
        // Overriding malloc is only available on windows in shared mode, but we
        // only ever build a static lib.
        if target_family != "windows" {
            build.define("MI_MALLOC_OVERRIDE", None);
            build.flag("-fno-builtin-malloc");
            build.flag("-fno-builtin-calloc");
            build.flag("-fno-builtin-realloc");
            build.flag("-fno-builtin-free");
        }
        if target_vendor == "apple" {
            build.define("MI_OSX_ZONE", Some("1"));
            build.define("MI_OSX_INTERPOSE", Some("1"));
        }
    }

    if env::var_os("CARGO_FEATURE_SECURE").is_some() {
        build.define("MI_SECURE", "4");
    }

    let dynamic_tls = env::var("CARGO_FEATURE_LOCAL_DYNAMIC_TLS").is_ok();

    if target_family == "unix" && target_os != "haiku" {
        if dynamic_tls {
            build.flag_if_supported("-ftls-model=local-dynamic");
        } else {
            build.flag_if_supported("-ftls-model=initial-exec");
        }
    }

    if (target_os == "linux" || target_os == "android")
        && env::var_os("CARGO_FEATURE_NO_THP").is_some()
    {
        build.define("MI_NO_THP", "1");
    }

    let profile = env::var("PROFILE").unwrap_or_default();
    let is_debug_profile = profile == "debug";

    if env::var_os("CARGO_FEATURE_DEBUG").is_some() {
        build.define("MI_DEBUG", "3");
        build.define("MI_SHOW_ERRORS", "1");
    } else if env::var_os("CARGO_FEATURE_DEBUG_IN_DEBUG").is_some() {
        if is_debug_profile {
            build.define("MI_DEBUG", "3");
            build.define("MI_SHOW_ERRORS", "1");
        } else {
            build.define("MI_DEBUG", "0");
        }
    } else if is_debug_profile {
        build.define("MI_DEBUG", "2");
    } else {
        build.define("MI_DEBUG", "0");
    }

    if build.get_compiler().is_like_msvc() {
        build.cpp(true);
    }

    build.compile("mimalloc");

    if target_family == "unix" {
        emit_link_lib_if_found(&build, &out_dir, "pthread");
        emit_link_lib_if_found(&build, &out_dir, "rt");

        let atomic_name = env::var("DEP_ATOMIC").unwrap_or_else(|_| "atomic".to_owned());
        emit_link_lib_if_found(&build, &out_dir, &atomic_name);
    }

    if target_os == "windows" {
        let libs = ["psapi", "shell32", "user32", "advapi32", "bcrypt"];
        for lib in libs {
            println!("cargo:rustc-link-lib={}", lib);
        }
    }
}
