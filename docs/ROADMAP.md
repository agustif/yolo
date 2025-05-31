# Crab-VMM Development Roadmap

![status-experimental](https://img.shields.io/badge/status-experimental-orange)

**⚠️ Crab-VMM is pre-alpha research code.** It is *not* hardened, audited, or supported for any production workload. Expect breaking changes and security gaps. Use only in disposable test environments.

This document outlines the planned timeline and key deliverables for the Crab-VMM project, focusing on achieving cross-platform support.

## Timeline

*   **M 0-2:** Freeze `HypervisorBackend` trait definition, implement and publish `crab-hv-hvf` crate (macOS only backend).
*   **M 3-5:** Port to KVM backend (Linux), pass `kselftest`, release version 0.2.
*   **M 6-8:** Add MSHV backend (Windows), achieve CI green across all supported platforms, release version 0.3.
*   **M 9+:** Evaluate and potentially add bhyve (FreeBSD/Illumos) or confidential computing backends (TDX/SEV) based on community interest.

## Key Deliverables by Phase

### Phase 1 (M 0-2): macOS Baseline

*   Define core VMM traits (`HypervisorBackend`, `VmOps`, `VcpuOps`, `Device`).
*   Implement the `crab-hv` crate with the `hvf` backend for macOS.
*   Implement basic `crab-mem`, `crab-arch` (for macOS-supported archs), `crab-devices` (virtio-blk, virtio-net), `crab-loader`, `crab-jail`, `crab-runtime`, `crab-metrics`, and `crab-cli` crates.
*   Set up basic CI for macOS builds and unit tests.
*   Implement cross-platform smoke tests (initial version for macOS).
*   Publish `crab-hv-hvf` (or integrate directly if path dependencies are preferred initially).

### Phase 2 (M 3-5): Linux Port

*   Implement the `kvm` backend within `crab-hv` (or a new `crab-hv-kvm` crate).
*   Add Linux build and test steps to CI.
*   Adapt `crab-mem`, `crab-arch` (for Linux-supported archs), and other crates for Linux compatibility where necessary (minimal changes expected due to trait-based design).
*   Ensure `virtio-devices` and `linux-loader` work correctly on Linux.
*   Pass `kselftest` on Linux.
*   Release v0.2.

### Phase 3 (M 6-8): Windows Port

*   Implement the `mshv` backend within `crab-hv` (or a new `crab-hv-mshv` crate).
*   Add Windows build and test steps to CI.
*   Address Windows-specific gaps (CAP_ROM memory workaround, MSI routing quirks).
*   Ensure CI is green across macOS, Linux, and Windows.
*   Release v0.3.

### Phase 4 (M 9+): Future Exploration

*   Investigate and implement additional backends (bhyve, TDX/SEV) based on community demand and feasibility.
*   Continue refining performance, security, and features across all supported platforms.
*   Enhance documentation and tooling.

---

*This roadmap is subject to change based on development progress and community feedback.* 