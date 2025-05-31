#!/bin/bash
set -euo pipefail

# Code signing script for Crab VMM binaries with HVF entitlements
# Usage: ./scripts/sign_binaries.sh [debug|release|all]

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
ENTITLEMENTS="$PROJECT_ROOT/entitlements.plist"

echo "🔐 Crab VMM - Code Signing Script"
echo "=================================="

# Check if entitlements file exists
if [[ ! -f "$ENTITLEMENTS" ]]; then
    echo "❌ Error: entitlements.plist not found at $ENTITLEMENTS"
    exit 1
fi

sign_binary() {
    local binary_path="$1"
    local binary_name="$(basename "$binary_path")"
    
    if [[ -f "$binary_path" ]]; then
        echo "🔑 Signing $binary_name..."
        codesign --entitlements "$ENTITLEMENTS" -s - "$binary_path"
        echo "✅ Signed $binary_name"
    else
        echo "⚠️  Binary not found: $binary_name"
    fi
}

sign_profile() {
    local profile="$1"
    echo ""
    echo "📦 Signing $profile binaries..."
    
    # Main CLI binary
    sign_binary "$PROJECT_ROOT/target/$profile/crab"
    
    # Demo integration binary
    sign_binary "$PROJECT_ROOT/target/$profile/demo_vm_integration"
    
    # Any other binaries that might exist
    for binary in "$PROJECT_ROOT/target/$profile"/*; do
        if [[ -x "$binary" && ! -d "$binary" && "$binary" != *".d" && "$binary" != *".dSYM" ]]; then
            binary_name="$(basename "$binary")"
            if [[ "$binary_name" != "crab" && "$binary_name" != "demo_vm_integration" ]]; then
                sign_binary "$binary"
            fi
        fi
    done
}

# Parse command line arguments
MODE="${1:-all}"

case "$MODE" in
    "debug")
        sign_profile "debug"
        ;;
    "release") 
        sign_profile "release"
        ;;
    "all")
        if [[ -d "$PROJECT_ROOT/target/debug" ]]; then
            sign_profile "debug"
        fi
        if [[ -d "$PROJECT_ROOT/target/release" ]]; then
            sign_profile "release"
        fi
        ;;
    *)
        echo "❌ Usage: $0 [debug|release|all]"
        exit 1
        ;;
esac

echo ""
echo "🎉 Code signing complete!"
echo ""
echo "💡 Pro tip: Add this to your build workflow:"
echo "   cargo build --release && ./scripts/sign_binaries.sh release"
echo "   cargo build && ./scripts/sign_binaries.sh debug"