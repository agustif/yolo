use http_body_util::Full;
use hyper::body::Incoming;
use hyper::service::Service;
use hyper::{Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use hyper_util::server::conn::auto;
use prometheus_client::encoding::text::encode;
use prometheus_client::registry::Registry;
use std::future::Future;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use tokio::net::TcpListener;

async fn serve_metrics(
    req: Request<Incoming>,
    registry: Arc<Registry>,
) -> Result<Response<Full<hyper::body::Bytes>>, hyper::Error> {
    if req.uri().path() == "/metrics" {
        let mut buffer = String::new();
        encode(&mut buffer, &registry).unwrap();
        let response = Response::builder()
            .status(StatusCode::OK)
            .header("Content-Type", "text/plain; version=0.004; charset=utf-8")
            .body(Full::new(hyper::body::Bytes::from(buffer)))
            .unwrap();
        Ok(response)
    } else {
        let response = Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body(Full::new(hyper::body::Bytes::new()))
            .unwrap();
        Ok(response)
    }
}

#[derive(Clone)]
struct MetricsService {
    registry: Arc<Registry>,
}

impl Service<Request<Incoming>> for MetricsService {
    type Response = Response<Full<hyper::body::Bytes>>;
    type Error = hyper::Error;
    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;

    fn call(&self, req: Request<Incoming>) -> Self::Future {
        let registry = self.registry.clone();
        Box::pin(async move { serve_metrics(req, registry).await })
    }
}

pub async fn start_metrics_server(
    addr: SocketAddr,
    registry: Arc<Registry>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let listener = TcpListener::bind(addr).await?;
    tracing::info!("Prometheus metrics server listening on {}", addr);

    loop {
        let (stream, _) = listener.accept().await?;
        let io = TokioIo::new(stream);
        let service = MetricsService {
            registry: registry.clone(),
        };

        tokio::task::spawn(async move {
            if let Err(err) = auto::Builder::new(hyper_util::rt::TokioExecutor::new())
                .serve_connection(io, service)
                .await
            {
                tracing::error!("Error serving connection: {:?}", err);
            }
        });
    }
}
