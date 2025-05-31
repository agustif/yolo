#!/usr/bin/env bash

set -euo pipefail

# Build and sign Rust test binary with Hypervisor framework entitlements

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
ENTITLEMENTS_FILE="$PROJECT_ROOT/entitlements.plist"

echo "🔨 Building crab-hv with HVF support..."
cd "$PROJECT_ROOT"

# Build the test binary
cargo test --no-run --package crab-hv --features "hvf-ffi,mock" --target-dir target/hvf

# Find the test binary (macOS compatible)
TEST_BINARY=$(find target/hvf/debug/deps -name "crab_hv-*" -type f -perm +111 | head -1)

if [[ ! -f "$TEST_BINARY" ]]; then
    echo "❌ Test binary not found!"
    exit 1
fi

echo "📦 Test binary: $TEST_BINARY"

# Check if we have a signing identity
SIGNING_IDENTITY=$(security find-identity -v -p codesigning | grep "Developer ID" | head -1 | cut -d'"' -f2 || true)

if [[ -z "$SIGNING_IDENTITY" ]]; then
    echo "⚠️  No Developer ID found, trying with ad-hoc signing..."
    SIGNING_IDENTITY="-"
fi

echo "🔐 Signing with identity: $SIGNING_IDENTITY"

# Sign the binary with hypervisor entitlements
codesign --force --sign "$SIGNING_IDENTITY" --entitlements "$ENTITLEMENTS_FILE" "$TEST_BINARY"

# Verify the entitlements were applied
echo "🔍 Verifying entitlements..."
codesign -d --entitlements - "$TEST_BINARY" | grep -q "com.apple.security.hypervisor" && \
    echo "✅ Hypervisor entitlement confirmed" || \
    echo "❌ Hypervisor entitlement missing"

# Check HVF support
echo "🔍 Checking system HVF support..."
HV_SUPPORT=$(sysctl -n kern.hv_support 2>/dev/null || echo "0")
if [[ "$HV_SUPPORT" == "1" ]]; then
    echo "✅ System supports Hypervisor framework"
else
    echo "❌ System does not support Hypervisor framework"
    exit 1
fi

# Run the specific MVP test
echo "🚀 Running MVP hypervisor test..."
RUST_LOG=debug RUST_BACKTRACE=full "$TEST_BINARY" test_mvp_hypervisor_loop --nocapture

echo "🎉 HVF test completed successfully!"
