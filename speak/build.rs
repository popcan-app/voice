fn main() {
    println!("cargo:rerun-if-env-changed=ESPEAK_DIR");
    if std::env::var_os("CARGO_FEATURE_ESPEAK").is_some() {
        let dir = std::env::var("ESPEAK_DIR").expect("ESPEAK_DIR: folder with libespeak-ng.a and libucd.a");
        println!("cargo:rustc-link-search=native={dir}");
        println!("cargo:rustc-link-lib=static=espeak-ng");
        println!("cargo:rustc-link-lib=static=ucd");
        println!("cargo:rustc-link-lib=m");
    }
}
