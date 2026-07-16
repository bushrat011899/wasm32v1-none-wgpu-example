use cfg_aliases::cfg_aliases;

// Only relevant for examples and Winit, our usage of println! is fine here.
#[allow(clippy::disallowed_macros)]
fn main() {
    // Dummy invocation to enable change-tracking in build scripts.
    println!("cargo:rerun-if-changed=build.rs");

    // Setup cfg aliases.
    cfg_aliases! {
        // Systems.
        web_platform: { all(target_family = "wasm", any(target_os = "unknown", target_os = "none")) },
        no_std: { all(web_platform, target_os = "none") },
        std: { not(no_std) },
    }

    // Winit defined cfgs.
    println!("cargo:rustc-check-cfg=cfg(unreleased_changelogs)");
}
