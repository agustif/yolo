# Crab-VMM

+![status-experimental](https://img.shields.io/badge/status-experimental-orange)
+
+**⚠️ Crab-VMM is pre-alpha research code.** It is *not* hardened, audited, or supported for any production workload. Expect breaking changes and security gaps. Use only in disposable test environments.

 A fast-boot micro-VM monitor targeting macOS (Apple Silicon + Intel), built in Rust.

## Project Goal

Crab-VMM aims to evolve into a production-grade, secure, and performant micro-VM monitor comparable to Firecracker and Cloud Hypervisor. It is designed for fast boot times, robust device emulation, and advanced runtime features like snapshotting and telemetry. The architecture is modular and built with future expansion to other host platforms in mind.

## Architecture & Design

Crab-VMM is structured as a Cargo workspace, with each major component residing in its own crate under the `crates/` directory. This promotes a clean separation of concerns and enforces strict layering, preventing upward dependencies.

The core interaction with the host hypervisor is abstracted behind a `HypervisorBackend` trait, allowing for different platform-specific implementations (e.g., Hypervisor.framework on macOS, KVM on Linux, MSHV on Windows). The VMM logic includes device emulation (`crab-devices`), guest loading (`crab-loader`), and runtime orchestration (`crab-runtime`). Future enhancements will focus on production-grade features like multi-VM orchestration, advanced security, and performance monitoring.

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

Future expansion will also include robust CI/CD pipelines, cross-platform testing, and automated code signing and distribution for macOS, Linux, and Windows binaries.

## Build & Ship

The project aims for static, self-contained binaries for easy distribution:

*   **macOS:** Built using `cargo zigbuild`, signed with entitlements, and notarized.
*   **Linux:** Built using `cargo zigbuild` for a static musl binary.
*   **Windows:** Built using `cargo build --release` with the `mshv` feature.

## Testing

A multi-layered testing strategy ensures correctness and portability:

*   **Unit Tests:** Within each crate, often using mocked backends.
*   **Integration Tests:** Validating VM lifecycle, device interactions, and guest execution.
*   **Fuzzing:** Continuous security testing for MMIO handlers and guest memory access.
*   **Cross-Platform Smoke Tests:** Running a minimal guest kernel under each backend in GitHub Actions CI.
*   **Full kselftest:** Comprehensive testing on self-hosted hardware.

## Roadmap

See [ROADMAP.md](ROADMAP.md) for the project timeline and key deliverables.

---

*Built following a recipe. Structure based on lessons learned from Cloud Hypervisor, Firecracker, and crosvm.* 