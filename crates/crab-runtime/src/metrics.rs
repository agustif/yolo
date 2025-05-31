use prometheus_client::encoding::text::Encode;
use prometheus_client::metrics::{counter::Counter, gauge::Gauge};
use prometheus_client::registry::Registry;
use std::sync::Arc;

#[derive(Clone, Hash, PartialEq, Eq, Encode)]
struct VmLabels {
    vm_id: String,
}

pub struct VmRuntimeMetrics {
    /// Total number of VM exits
    pub vm_exit_count: Counter,
    /// Total number of I/O operations
    pub io_operations_count: Counter,
    /// VM uptime in milliseconds
    pub uptime_ms: Gauge,
    /// VM memory usage in bytes
    pub memory_usage_bytes: Gauge,
    // TODO: Add CPU usage gauge if possible
}

impl VmRuntimeMetrics {
    pub fn new() -> Self {
        Self {
            vm_exit_count: Counter::default(),
            io_operations_count: Counter::default(),
            uptime_ms: Gauge::default(),
            memory_usage_bytes: Gauge::default(),
        }
    }

    pub fn register(registry: &mut Registry) -> Self {
        let sub_registry = registry.sub_registry_with_prefix("crab_vm_runtime");

        let vm_exit_count = Counter::default();
        sub_registry.register(
            "vm_exit_count",
            "Total number of VM exits",
            vm_exit_count.clone(),
        );

        let io_operations_count = Counter::default();
        sub_registry.register(
            "io_operations_count",
            "Total number of I/O operations",
            io_operations_count.clone(),
        );

        let uptime_ms = Gauge::default();
        sub_registry.register(
            "uptime_ms",
            "VM uptime in milliseconds",
            uptime_ms.clone(),
        );

        let memory_usage_bytes = Gauge::default();
        sub_registry.register(
            "memory_usage_bytes",
            "VM memory usage in bytes",
            memory_usage_bytes.clone(),
        );

        Self {
            vm_exit_count,
            io_operations_count,
            uptime_ms,
            memory_usage_bytes,
        }
    }
} 