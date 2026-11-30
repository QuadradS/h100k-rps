use std::sync::atomic::AtomicU64;

#[derive(Default)]
pub struct Metrics {
    pub active_connections: AtomicU64,
    pub total_connections: AtomicU64,
    pub received_bytes: AtomicU64,
}