//! VM runtime metrics and performance monitoring
//!
//! Provides Prometheus-compatible metrics for VM runtime performance,
//! resource usage, and operational statistics.

use prometheus_client::encoding::text::encode;
use prometheus_client::metrics::{counter::Counter, gauge::Gauge};
use prometheus_client::registry::Registry;

use std::time::Instant;

/// VM-specific labels for metrics
#[derive(Clone, Hash, PartialEq, Eq)]
struct VmLabels {
    vm_id: String,
}

/// Runtime metrics for a VM instance
#[derive(Debug)]
pub struct VmRuntimeMetrics {
    /// Total number of VM exits
    pub vm_exit_count: Counter,
    /// Total number of I/O operations
    pub io_operations_count: Counter,
    /// VM uptime in milliseconds
    pub uptime_ms: Gauge<i64>,
    /// VM memory usage in bytes
    pub memory_usage_bytes: Gauge<i64>,
    /// CPU usage percentage (0-100)
    pub cpu_usage_percent: Gauge<i64>,
    /// Number of active vCPUs
    pub active_vcpus: Gauge<i64>,
}

impl VmRuntimeMetrics {
    /// Create new VM runtime metrics
    pub fn new() -> Self {
        Self {
            vm_exit_count: Counter::default(),
            io_operations_count: Counter::default(),
            uptime_ms: Gauge::default(),
            memory_usage_bytes: Gauge::default(),
            cpu_usage_percent: Gauge::default(),
            active_vcpus: Gauge::default(),
        }
    }

    /// Register metrics with Prometheus registry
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

        let uptime_ms = Gauge::<i64>::default();
        sub_registry.register("uptime_ms", "VM uptime in milliseconds", uptime_ms.clone());

        let memory_usage_bytes = Gauge::<i64>::default();
        sub_registry.register(
            "memory_usage_bytes",
            "VM memory usage in bytes",
            memory_usage_bytes.clone(),
        );

        let cpu_usage_percent = Gauge::<i64>::default();
        sub_registry.register(
            "cpu_usage_percent",
            "CPU usage percentage (0-100)",
            cpu_usage_percent.clone(),
        );

        let active_vcpus = Gauge::<i64>::default();
        sub_registry.register(
            "active_vcpus",
            "Number of active vCPUs",
            active_vcpus.clone(),
        );

        Self {
            vm_exit_count,
            io_operations_count,
            uptime_ms,
            memory_usage_bytes,
            cpu_usage_percent,
            active_vcpus,
        }
    }

    /// Increment VM exit counter
    pub fn increment_vm_exit_count(&self) {
        self.vm_exit_count.inc();
    }

    /// Increment I/O operations counter
    pub fn increment_io_operations_count(&self) {
        self.io_operations_count.inc();
    }

    /// Update uptime metrics
    pub fn update_uptime(&self, start_time: Instant) {
        let uptime = start_time.elapsed().as_millis() as i64;
        self.uptime_ms.set(uptime);
    }

    /// Update memory usage metrics
    pub fn update_memory_usage(&self, bytes: u64) {
        self.memory_usage_bytes.set(bytes as i64);
    }

    /// Update CPU usage metrics
    pub fn update_cpu_usage(&self, percent: f64) {
        self.cpu_usage_percent.set(percent as i64);
    }

    /// Update active vCPU count
    pub fn update_active_vcpus(&self, count: u32) {
        self.active_vcpus.set(count as i64);
    }
}

impl Default for VmRuntimeMetrics {
    fn default() -> Self {
        Self::new()
    }
}
