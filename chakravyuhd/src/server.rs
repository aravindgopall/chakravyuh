use anyhow::{Context, Result};
use hyper::body::to_bytes;
use hyper::service::{make_service_fn, service_fn};
use hyper::{Request, Response, Server, StatusCode};
use serde_json::json;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

pub struct AppState {
    pub root: PathBuf,
}

pub async fn run_server(host: &str, port: u16, root: &Option<PathBuf>) -> Result<()> {
    let cwd = std::env::current_dir().context("failed to get current directory")?;
    let root = root.clone().unwrap_or(cwd);

    let state = Arc::new(AppState { root });

    let addr: SocketAddr = format!("{}:{}", host, port)
        .parse()
        .context("failed to parse socket address")?;

    let make_svc = make_service_fn(|_conn| {
        let state = state.clone();
        async move {
            Ok::<_, hyper::Error>(service_fn(move |req| {
                handle_request(req, state.clone())
            }))
        }
    });

    let server = Server::bind(&addr).serve(make_svc);

    eprintln!("Server listening on http://{}", addr);

    server.await.context("server error")?;

    Ok(())
}

async fn handle_request(
    req: Request<hyper::Body>,
    state: Arc<AppState>,
) -> Result<Response<hyper::Body>, hyper::Error> {
    let path = req.uri().path();
    let method = req.method().clone();

    let response = match (method.as_str(), path) {
        ("GET", "/health") => {
            Response::builder()
                .status(StatusCode::OK)
                .header("content-type", "application/json")
                .body(hyper::Body::from(
                    json!({"status": "healthy"}).to_string(),
                ))
                .unwrap()
        }

        ("GET", "/status") => {
            // TODO: Get status from chakravyuh store
            Response::builder()
                .status(StatusCode::OK)
                .header("content-type", "application/json")
                .body(hyper::Body::from(
                    json!({
                        "root": state.root.to_string_lossy(),
                        "status": "ready"
                    })
                    .to_string(),
                ))
                .unwrap()
        }

        ("POST", "/run") => {
            let body_bytes = to_bytes(req.into_body()).await.unwrap_or_default();

            match serde_json::from_slice::<serde_json::Value>(&body_bytes) {
                Ok(payload) => {
                    eprintln!("Run action requested: {:?}", payload);
                    // TODO: Execute action and create checkpoint
                    Response::builder()
                        .status(StatusCode::ACCEPTED)
                        .header("content-type", "application/json")
                        .body(hyper::Body::from(
                            json!({
                                "message": "action queued",
                                "id": uuid::Uuid::new_v4().to_string(),
                                "status": "queued"
                            })
                            .to_string(),
                        ))
                        .unwrap()
                }
                Err(_) => Response::builder()
                    .status(StatusCode::BAD_REQUEST)
                    .header("content-type", "application/json")
                    .body(hyper::Body::from(
                        json!({"error": "invalid JSON payload"}).to_string(),
                    ))
                    .unwrap(),
            }
        }

        ("GET", "/snapshots") => {
            // TODO: List snapshots
            Response::builder()
                .status(StatusCode::OK)
                .header("content-type", "application/json")
                .body(hyper::Body::from(
                    json!({"snapshots": []}).to_string(),
                ))
                .unwrap()
        }

        _ => Response::builder()
            .status(StatusCode::NOT_FOUND)
            .header("content-type", "application/json")
            .body(hyper::Body::from(
                json!({"error": format!("{} {} not found", method, path)}).to_string(),
            ))
            .unwrap(),
    };

    Ok(response)
}

