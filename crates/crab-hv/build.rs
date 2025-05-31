use std::env;
use std::process::Command;
use std::path::Path;

fn main() {
    // Only run on macOS with hvf-ffi feature
    if !cfg!(target_os = "macos") {
        return;
    }

    // Check if hvf-ffi feature is enabled
    let features = env::var("CARGO_CFG_FEATURE_HVF_FFI").is_ok();
    if !features {
        return;
    }

    // Only sign test binaries
    let profile = env::var("PROFILE").unwrap_or_default();
    if profile != "debug" {
        return;
    }

    // Get the target directory
    let target_dir = env::var("CARGO_TARGET_DIR")
        .or_else(|_| env::var("OUT_DIR").map(|d| format!("{}/../../..", d)))
        .unwrap_or_else(|_| "target".to_string());

    // Create a post-build hook script
    let entitlements_path = format!("{}/../../entitlements.plist", env::var("CARGO_MANIFEST_DIR").unwrap());
    
    // Print rerun conditions
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={}", entitlements_path);
    println!("cargo:rerun-if-env-changed=CARGO_CFG_FEATURE_HVF_FFI");

    // Create a post-build script that will sign test binaries
    let script_content = format!(r#"#!/bin/bash
# Auto-entitlements for HVF test binaries

ENTITLEMENTS="{}"
TARGET_DIR="{}"

# Find and sign all test binaries in deps directory
find "$TARGET_DIR/debug/deps" -name "*crab_hv-*" -type f -perm +111 2>/dev/null | while read binary; do
    if [[ -f "$binary" ]] && [[ -x "$binary" ]]; then
        # Check if it's actually a test binary by looking for test symbols
        if nm "$binary" 2>/dev/null | grep -q "test_"; then
            echo "Signing HVF test binary: $binary"
            codesign --force --sign - --entitlements "$ENTITLEMENTS" "$binary" 2>/dev/null || true
        fi
    fi
done
"#, entitlements_path, target_dir);

    let script_path = format!("{}/debug/sign_hvf_tests.sh", target_dir);
    if let Ok(()) = std::fs::write(&script_path, script_content) {
        // Make script executable
        let _ = Command::new("chmod")
            .arg("+x")
            .arg(&script_path)
            .status();

        // Execute the signing script
        let _ = Command::new("bash")
            .arg(&script_path)
            .status();
    }

    // Link against Hypervisor framework
    println!("cargo:rustc-link-lib=framework=Hypervisor");
}