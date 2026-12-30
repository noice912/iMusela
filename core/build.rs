//! On a Mac, builds the few system calls kept in `native/mac.m`. Nothing to
//! do on any other system.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    #[cfg(target_os = "macos")]
    {
        println!("cargo:rerun-if-changed=native/mac.m");
        cc::Build::new()
            .file("native/mac.m")
            .flag("-fobjc-arc")
            .flag("-mmacosx-version-min=14.2")
            .warnings(false)
            .compile("imusela_mac");
        for framework in ["AppKit", "CoreAudio", "IOKit"] {
            println!("cargo:rustc-link-lib=framework={framework}");
        }
    }
}
