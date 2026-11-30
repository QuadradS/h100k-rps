use std::sync::atomic::Ordering::Relaxed;

use crate::{config::Config, monitoring::Metrics};
use std::time::Duration;
use std::io::{self, Write};
use tokio::time::interval;

pub fn print_banner(config: &Config, metrics: &Metrics) {

    let active = metrics.active_connections.load(Relaxed);
    let total = metrics.total_connections.load(Relaxed);
    let bytes = metrics.received_bytes.load(Relaxed);

    println!("╔══════════════════════════════════════════════╗");
    println!("║          HIGH THROUGHPUT PROCESSOR           ║");
    println!("╠══════════════════════════════════════════════╣");
    println!("║ Protocol:       {:<28} ║", "TCP");
    println!("║ Processor:      {:<28} ║", format!("{:?}", config.processor_type));
    println!("║ Buffer size:    {:<28} ║", format!("{} KB", config.buffer_size / 1024));
    println!("║ Queue limit:    {:<28} ║", format!("{} MB", config.queue_memory_limit / 1024 / 1024));
    println!("╠══════════════════════════════════════════════╣");
    println!("║ Active conn:    {:<28} ║", active);
    println!("║ Total conn:     {:<28} ║", total);
    println!("║ Received bytes: {:<28} ║", bytes);
    println!("╚══════════════════════════════════════════════╝");
}

pub async fn run_banner(config: &Config, metrics: &Metrics) {
    let mut timer = interval(Duration::from_secs(1));

    loop {
        timer.tick().await;

        print!("\x1B[2J\x1B[3J\x1B[H");

        print_banner(config, metrics);

        let _ = io::stdout().flush();
    }
}