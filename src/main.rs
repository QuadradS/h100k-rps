use std::sync::Arc;

use tokio::{io::AsyncReadExt, net::TcpListener};

mod config;
use config::Config;

mod processor;
use crate::{
    monitoring::Metrics,
    processor::{factory::ProcessorFactory, RequestProcessor},
};

use dotenvy::dotenv;
use std::sync::atomic::Ordering::Relaxed;

mod monitoring;
use monitoring::run_banner;

mod protocol;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    if let Err(e) = dotenv() {
        eprintln!("Could not load .env: {e}");
    }

    let config = Arc::new(Config::from_env().map_err(std::io::Error::other)?);
    let listener = TcpListener::bind("127.0.0.1:8080").await?;
    let metrics = Arc::new(Metrics::default());
    let processor: Arc<dyn RequestProcessor> =
        Arc::from(ProcessorFactory::create(&config.processor_type).await?);

    let banner_metrics = Arc::clone(&metrics);
    let banner_config = config.clone();

    tokio::spawn(async move {
        run_banner(&banner_config, &banner_metrics).await;
    });

    loop {
        let (mut socket, _) = listener.accept().await?;

        let metrics = Arc::clone(&metrics);
        let processor = Arc::clone(&processor);
        let config = Arc::clone(&config);

        metrics.active_connections.fetch_add(1, Relaxed);
        metrics.total_connections.fetch_add(1, Relaxed);

        tokio::spawn(async move {
            let mut buffer = vec![0u8; config.buffer_size];

            loop {
                match socket.read(&mut buffer).await {
                    Ok(0) => break,
                    Ok(n) => {
                        if let Err(e) = processor.process(&buffer[..n]).await {
                            eprintln!("Processor error: {}", e);
                            break;
                        }

                        metrics.received_bytes.fetch_add(n as u64, Relaxed);
                    }
                    Err(e) => {
                        eprintln!("Socket error: {}", e);
                        break;
                    }
                }
            }

            metrics.active_connections.fetch_sub(1, Relaxed);
        });
    }
}
