use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=wrapper.h");

    let mut builder = bindgen::Builder::default()
        .header("wrapper.h")
        .allowlist_function("g_mime_.*|internet_address_.*|g_object_unref|pcre2_.*")
        .allowlist_type("PCRE2_.*")
        .allowlist_var("PCRE2_.*")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()));

    for lib in ["gmime-3.0", "libpcre2-8"] {
        let library = pkg_config::Config::new().probe(lib).unwrap();

        for path in library.include_paths {
            builder = builder.clang_arg(format!("-I{}", path.display()));
        }
    }

    builder
        .generate()
        .expect("couldn't generate bindings")
        .write_to_file(PathBuf::from(env::var("OUT_DIR").unwrap()).join("bindings.rs"))
        .expect("couldn't write bindings");
}
