use lazy_static::lazy_static;
use phf::phf_map;

mod build_paths;
use build_paths::{Env, LibWasmEdgePaths};

mod build_standalone;
use build_standalone::*;

use crate::build_paths::AsPath;

const WASMEDGE_RELEASE_VERSION: &str = "0.18.2";
const PREGENERATED_BINDINGS: &str = "bindings/wasmedge.rs";
const REMOTE_ARCHIVES: phf::Map<&'static str, (&'static str, &'static str)> = phf_map! {
    // The key is: {os}/{arch}[/{libc}][/static]
    //  * The libc abi is only added on linux.
    //  * "static" is added when the `static` feature is enabled.
    //
    // The value is a tuple containing the sha256sum of the archive, and the platform slug as it appears in the archive name:
    //  * The archive name is WasmEdge-{version}-{slug}.tar.gz
    //
    // WasmEdge no longer publishes macOS x86_64 packages, so there is no "macos/x86_64" entry.

    "macos/aarch64"                => ("2008e6f8f00e6341256d22571de460230ed201d6dee0e0862095bd491c9baecc", "darwin_arm64"),
    "macos/aarch64/static"         => ("fe45a83d78406ddb962d78e0fd2b0273862e43e8feb0b64bf29b514d4f52e93b", "darwin_arm64_static"),
    "linux/aarch64/gnu"            => ("ab34ec54254b7a923feb16316b37a2a20807b737728e955bb7e965c833aba200", "manylinux_2_28_aarch64"),
    "linux/x86_64/gnu"             => ("1d898bc1f69f4deee18b833ee32d39e1a2461ea95660eee33eb78f70aff12fec", "manylinux_2_28_x86_64"),
    "linux/aarch64/gnu/static"     => ("fec8079d79e5a12f76b865cf469e489f6c2d90480c80630f78fb55bd42232ff8", "debian12_aarch64_static"),
    "linux/x86_64/gnu/static"      => ("c21865c411ba638867bd1e12d636db9acdfd3648b43cf795487d9f212065f916", "debian12_x86_64_static"),
    "linux/aarch64/musl/static"    => ("d726f09c9a832b43f5e01a9bd321759767cdaea3028314404e8e4a24631752e1", "alpine3.23_aarch64_static"),
    "linux/x86_64/musl/static"     => ("91055734b03c841a253e8b8c3e75d54de55e506d2ce7b199fdba361b5e6a8dc1", "alpine3.23_x86_64_static"),
};

lazy_static! {

static ref SEARCH_LOCATIONS: [Option<LibWasmEdgePaths>; 11] = [
    // search in the env variables: WASMEDGE_INCLUDE_DIR, WASMEDGE_LIB_DIR
    LibWasmEdgePaths::try_from("", Env("WASMEDGE_INCLUDE_DIR"), Env("WASMEDGE_LIB_DIR")),
    // search in the env variable: WASMEDGE_DIR
    LibWasmEdgePaths::try_from(Env("WASMEDGE_DIR"), "include", "lib64"),
    LibWasmEdgePaths::try_from(Env("WASMEDGE_DIR"), "include", "lib"),
    // search in the env variable: WASMEDGE_BUILD_DIR
    LibWasmEdgePaths::try_from(Env("WASMEDGE_BUILD_DIR"), "include/api", "lib64/api"),
    LibWasmEdgePaths::try_from(Env("WASMEDGE_BUILD_DIR"), "include/api", "lib/api"),
    // search in the official docker container
    LibWasmEdgePaths::try_from(Env("HOME"), ".wasmedge/include", ".wasmedge/lib64"),
    LibWasmEdgePaths::try_from(Env("HOME"), ".wasmedge/include", ".wasmedge/lib"),
    // search in /usr/local/
    LibWasmEdgePaths::try_from("/usr/local", "include", "lib64"),
    LibWasmEdgePaths::try_from("/usr/local", "include", "lib"),
    // search in xdg
    LibWasmEdgePaths::try_from(Env("HOME"), ".local/include", ".local/lib64"),
    LibWasmEdgePaths::try_from(Env("HOME"), ".local/include", ".local/lib"),
];

static ref OUT_DIR: std::path::PathBuf = Env("OUT_DIR").expect("failed to get OUT_DIR");
static ref STANDALONE_DIR: std::path::PathBuf = OUT_DIR.join("standalone");

}

fn find_libwasmedge<'a, L: IntoIterator<Item = &'a Option<LibWasmEdgePaths>>>(
    locations: L,
) -> Option<LibWasmEdgePaths> {
    locations
        .into_iter()
        .flatten()
        .find(|paths| paths.is_wasmedge_dir())
        .cloned()
}

fn main() {
    // rerun if the other build sources change
    println!("cargo:rerun-if-changed=build_paths.rs");
    println!("cargo:rerun-if-changed=build_standalone.rs");

    if Env("DOCS_RS").lossy().is_some() {
        println!("cargo:rerun-if-changed={PREGENERATED_BINDINGS}");
        std::fs::copy(PREGENERATED_BINDINGS, OUT_DIR.join("wasmedge.rs"))
            .expect("failed to copy the pregenerated bindings");
        return;
    }

    // find the location of the libwasmedge
    let paths = if cfg!(feature = "standalone") {
        // use a standalone library from an extracted archive
        let standalone_dir = get_standalone_libwasmedge();
        debug!("using standalone extraction at {standalone_dir:?}");
        let locations = [
            LibWasmEdgePaths::try_from(&standalone_dir, "include", "lib64"),
            LibWasmEdgePaths::try_from(&standalone_dir, "include", "lib"),
        ];
        find_libwasmedge(&locations)
    } else {
        // find the library in the system
        debug!("searching for existing libwasmedge install");
        find_libwasmedge(&*SEARCH_LOCATIONS)
    };

    let paths = paths.expect("Failed to locate the required header and/or library file. Please reference the link: https://wasmedge.org/book/en/embed/rust.html");
    debug!("found libwasmedge at {paths:?}");

    let lib_dir = paths.lib_dir.to_string_lossy().to_string();

    if cfg!(feature = "static") {
        // Tell cargo to look for static libraries in the specified directory
        println!("cargo:rustc-link-search=native={lib_dir}");

        // Tell cargo to tell rustc to link our `wasmedge` library statically.
        println!("cargo:rustc-link-lib=static=wasmedge");

        // fmt: macOS static archive merges fmt into libwasmedge.a and does not
        // ship libfmt.a separately. macOS developer hosts typically lack
        // libfmt.dylib on the linker's default search path (brew installs to
        // /opt/homebrew/lib which clang doesn't search by default), so the
        // dynamic fallback breaks clean macOS builds. Skip the explicit fmt
        // link on macOS — the symbols are already in libwasmedge.a.
        let fmt_static = std::path::Path::new(&lib_dir).join("libfmt.a");
        if fmt_static.exists() {
            debug!("found static libfmt at {fmt_static:?}");
            println!("cargo:rustc-link-lib=static=fmt");
        } else if !cfg!(target_os = "macos") {
            debug!("static libfmt not found, linking dynamically");
            println!("cargo:rustc-link-lib=dylib=fmt");
        } else {
            debug!(
                "static libfmt not found on macOS; skipping (assumed merged into libwasmedge.a)"
            );
        }

        // Platform-conditional system deps for the static-link path.
        // macOS: libSystem already provides rt/dl/pthread/m; libstdc++ is
        //        libc++. When the archive was built with
        //        WASMEDGE_LINK_LLVM_STATIC=ON (default for the darwin_arm64
        //        static workflow), LLVM's compression code pulls in zlib
        //        (libz), terminfo support pulls in ncurses, and archive
        //        parsing pulls in libxar — all available as /usr/lib system
        //        libraries on every macOS install.
        // Linux: needs the full set.
        let deps: &[&str] = if cfg!(target_os = "macos") {
            &["c++", "z", "ncurses", "xar"]
        } else {
            &["rt", "dl", "pthread", "m", "stdc++"]
        };
        for dep in deps {
            link_lib(dep);
        }

        // zstd: mirror the libfmt.a fallback pattern. macOS static archive
        // won't ship libzstd.a; fall back to skipping rather than dynamic-linking
        // a library the host may not have.
        let zstd_static = std::path::Path::new(&lib_dir).join("libzstd.a");
        if zstd_static.exists() {
            debug!("found static libzstd at {zstd_static:?}");
            println!("cargo:rustc-link-lib=static=zstd");
        } else if !cfg!(target_os = "macos") {
            debug!("static libzstd not found, linking dynamically");
            println!("cargo:rustc-link-lib=dylib=zstd");
        } else {
            debug!(
                "static libzstd not found on macOS; skipping (assumed merged into libwasmedge.a)"
            );
        }
    } else {
        println!("cargo:rustc-env=LD_LIBRARY_PATH={lib_dir}");
        println!("cargo:rustc-link-search={lib_dir}");
        println!("cargo:rustc-link-lib=dylib=wasmedge");
    }

    let inc_dir = paths.inc_dir.to_string_lossy().to_string();
    let header = paths.header().to_string_lossy().to_string();

    // Tell cargo to invalidate the built crate whenever the header changes.
    println!("cargo:rerun-if-changed={}", header);

    let out_file = OUT_DIR.join("wasmedge.rs");

    debug!("generating bindgen header {out_file:?}");
    if let Some(bindgen_path) = Env("WASMEDGE_RUST_BINDGEN_PATH").as_path() {
        let success = std::process::Command::new(bindgen_path)
            .arg("--no-prepend-enum-name") // The API already prepends the name.
            .arg("--dynamic-link-require-all")
            .arg("--allowlist-item")
            .arg("WasmEdge.*")
            .arg("--no-layout-tests")
            .arg("--formatter=none")
            .arg("-o")
            .arg(out_file)
            .arg(header)
            .arg("--")
            .arg(format!("-I{inc_dir}"))
            .arg("-fretain-comments-from-system-headers")
            .status()
            .expect("failed to run rust bindgen")
            .success();
        assert!(success, "failed to run rust bindgen");
    } else {
        bindgen::builder()
            .header(header)
            .clang_arg(format!("-I{inc_dir}"))
            .clang_arg("-fretain-comments-from-system-headers")
            .prepend_enum_name(false)
            .dynamic_link_require_all(true)
            .allowlist_item("WasmEdge.*")
            .layout_tests(false)
            .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
            .generate()
            .expect("failed to generate bindings")
            .write_to_file(out_file)
            .expect("failed to write bindings");
    }
}

fn link_lib(dep: &str) {
    // Sanitize dependency name for evn-vars, particularly `stdc++`.
    let dep_slug: String = dep.replace('+', "x").to_uppercase();

    let generic_link_type_var = Env!("WASMEDGE_DEPS_LINK_TYPE");
    let generic_lib_path_var = Env!("WASMEDGE_DEPS_LIB_PATH");
    let named_link_type_var = Env!("WASMEDGE_DEP_{dep_slug}_LINK_TYPE");
    let named_lib_path_var = Env!("WASMEDGE_DEP_{dep_slug}_LIB_PATH");

    let link_type = named_link_type_var
        .lossy()
        .or_else(|| generic_link_type_var.lossy())
        .unwrap_or("dylib".to_string());

    for path_var in [named_lib_path_var, generic_lib_path_var] {
        if let Some(path) = path_var.lossy() {
            println!("cargo:rustc-link-search={path}");
        }
    }

    println!("cargo:rustc-link-lib={link_type}={dep}");
}

#[macro_export]
macro_rules! debug {
    ($($args:expr),+) => {
        println!("cargo:warning=[wasmedge-sys] {}", format!($($args),+))
    };
}

#[macro_export]
macro_rules! Env {
    ($($args:expr),+) => { Env(format!($($args),+)) };
}
