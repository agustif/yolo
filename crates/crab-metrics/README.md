# CrabVMM Metrics and Telemetry (crab-metrics)

![status-experimental](https://img.shields.io/badge/status-experimental-orange)

**⚠️ Crab-VMM is pre-alpha research code.** It is *not* hardened, audited, or supported for any production workload. Expect breaking changes and security gaps. Use only in disposable test environments.

`crab-metrics` collects and exposes performance and security metrics for micro-VMs via Prometheus and other backends.

## Adding to your project

```toml
[dependencies]
crab-metrics = { path = "crates/crab-metrics", version = "0.0.5-alpha" }
```

Enable optional server feature:

```toml
[features]
server = ["hyper", "prometheus-client"]
```

## Quick Start

```rust
use crab_metrics::metrics_server::start_metrics_server;
use std::sync::Arc;
use prometheus_client::registry::Registry;

let mut registry = Registry::default();
let addr = "127.0.0.1:9000";
start_metrics_server(addr, Arc::new(registry));
```

## Documentation

See observability guidance in [docs/architecture.md](../../docs/architecture.md). 