# Crab-VMM

A fast-boot micro-VM monitor targeting macOS (Apple Silicon + Intel), built in Rust.

## Project Goal

Crab-VMM aims to provide a production-grade, secure, and performant micro-VM monitor focused on macOS. It is designed for fast boot times and ships as a single, notarized binary. The architecture is modular and built with future expansion to other host platforms in mind.

## Architecture & Design

Crab-VMM is structured as a Cargo workspace, with each major component residing in its own crate under the `crates/` directory. This promotes a clean separation of concerns and enforces strict layering, preventing upward dependencies.

The core interaction with the host hypervisor is abstracted behind a `HypervisorBackend` trait, allowing for different platform-specific implementations (e.g., Hypervisor.framework on macOS, KVM on Linux, MSHV on Windows). The majority of the VMM logic, such as device emulation (`crab-devices`), guest loading (`crab-loader`), and runtime orchestration (`crab-runtime`), interacts only with these generic traits.

Key design principles include:

*   **Modular Crates:** One concept per crate (`crab-types`, `crab-hv`, `crab-mem`, etc.).
*   **Trait-Based Interfaces:** Lower layers expose public traits, enabling flexibility and testability.
*   **Strict Layering:** Enforced dependency rules prevent cycles and simplify the architecture.
*   **Single Binary:** All binary entry points reside in `crab-cli`.

## Supported Platforms

Currently, Crab-VMM primarily targets **macOS (Apple Silicon + Intel)** using the Hypervisor.framework via the `crab-hv` crate. The project layout and backend trait design lay the groundwork for supporting additional hosts.

## Future Expansion

The modular design allows for future support on other platforms by implementing the `HypervisorBackend` trait for new backends and enabling them via feature flags:

*   **Linux (x86-64 & AArch64):** Utilizing `kvm-ioctls` and `kvm-bindings`.
*   **Windows 10+ / Server 2019+:** Using `mshv-ioctls` and `mshv-bindings`.
*   **Stretch Goal: FreeBSD / Illumos:** Exploring `bhyve-api`.

Platform-specific code will be confined to feature-gated files within crates like `crab-hv` (e.g., `hvf.rs`, `kvm.rs`, `mshv.rs`).

## Build & Ship

The project aims for static, self-contained binaries for easy distribution:

*   **macOS:** Built using `cargo zigbuild`, signed with entitlements, and notarized.
*   **Linux:** Built using `cargo zigbuild` for a static musl binary.
*   **Windows:** Built using `cargo build --release` with the `mshv` feature.

## Testing

A multi-layered testing strategy ensures correctness and portability:

*   **Unit Tests:** Within each crate, often using mocked backends.
*   **Cross-Platform Smoke Tests:** Running a minimal guest kernel under each backend in GitHub Actions CI.
*   **Full kselftest:** Comprehensive testing on self-hosted hardware.

## Roadmap

See [ROADMAP.md](ROADMAP.md) for the project timeline and key deliverables.

---

*Built following a recipe. Structure based on lessons learned from Cloud Hypervisor, Firecracker, and crosvm.* 