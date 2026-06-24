fn main() {
    // Skip the system library check when only generating documentation.
    if std::env::var_os("DOCS_RS").is_some() {
        return;
    }

    // Probe libpulse using the requirements declared in
    // `[package.metadata.system-deps]` (the minimum version is selected by the
    // enabled `pa_v*` feature). The same metadata is exposed through
    // `cargo metadata`, so the system package can be discovered without building.
    if system_deps::Config::new().probe().is_ok() {
        return;
    }

    // No PulseAudio `.pc` file (dev package not installed), or pkg-config is
    // unavailable: fall back to linking the system library directly. Having to
    // install dev packages for Rust development is unnatural; ideally distros
    // would ship `.pc` files differently.
    let fallback_name = {
        #[cfg(target_os = "linux")]
        { "pulse::libpulse.so.0" }
        #[cfg(target_os = "macos")]
        { "pulse::libpulse.0.dylib" }
        #[cfg(windows)]
        { "pulse::libpulse-0.dll" }
        #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
        { "pulse" }
    };
    println!("cargo:warning=libpulse not found via system-deps/pkg-config, linking fallback {fallback_name}");
    println!("cargo:rustc-link-lib={fallback_name}");
}
