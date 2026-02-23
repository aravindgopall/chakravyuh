use anyhow::{Context, Result};
use chakravyuh_core::{Chakravyuh, Limits};
use hyper::body::to_bytes;
use hyper::service::{make_service_fn, service_fn};
use hyper::{Request, Response, Server, StatusCode};
use serde_json::{json, Value};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub struct AppState {
    pub root: PathBuf,
    chakravyuh: Arc<Mutex<Chakravyuh>>,
}

pub async fn run_server(host: &str, port: u16, root: &Option<PathBuf>) -> Result<()> {
    let cwd = std::env::current_dir().context("failed to get current directory")?;
    let root = root.clone().unwrap_or(cwd);

    // Initialize chakravyuh store
    let mut chakravyuh = Chakravyuh::open_or_create(&root)?;
    chakravyuh.init()?;

    let state = Arc::new(AppState {
        root,
        chakravyuh: Arc::new(Mutex::new(chakravyuh)),
    });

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
        ("GET", "/health") => build_response(StatusCode::OK, json!({"status": "healthy"})),

        ("GET", "/status") => {
            let chakravyuh = state.chakravyuh.lock().unwrap();
            let response_body = json!({
                "root": state.root.to_string_lossy(),
                "status": "ready",
                "store": chakravyuh.dir().to_string_lossy()
            });
            build_response(StatusCode::OK, response_body)
        }

        ("POST", "/run") => {
            let body_bytes = match to_bytes(req.into_body()).await {
                Ok(b) => b,
                Err(_) => {
                    return Ok(build_response(
                        StatusCode::BAD_REQUEST,
                        json!({"error": "failed to read request body"}),
                    ))
                }
            };

            match serde_json::from_slice::<RunRequest>(&body_bytes) {
                Ok(payload) => {
                    // Parse limits from request
                    let limits = Limits {
                        cpu_percent: payload.cpu_percent,
                        mem_mb: payload.mem_mb,
                        pids: payload.pids,
                        timeout_s: payload.timeout_s,
                    };

                    // Execute action
                    let mut chakravyuh = state.chakravyuh.lock().unwrap();
                    match chakravyuh.run_action(limits, payload.command) {
                        Ok(_) => {
                            let body = json!({
                                "status": "completed",
                                "message": "action executed successfully"
                            });
                            build_response(StatusCode::OK, body)
                        }
                        Err(e) => {
                            let body = json!({
                                "error": format!("execution failed: {}", e)
                            });
                            build_response(StatusCode::INTERNAL_SERVER_ERROR, body)
                        }
                    }
                }
                Err(e) => {
                    let body = json!({
                        "error": format!("invalid request: {}", e)
                    });
                    build_response(StatusCode::BAD_REQUEST, body)
                }
            }
        }

        ("GET", "/snapshots") => {
            let chakravyuh = state.chakravyuh.lock().unwrap();
            match list_snapshots(&chakravyuh) {
                Ok(snapshots) => {
                    let body = json!({
                        "snapshots": snapshots
                    });
                    build_response(StatusCode::OK, body)
                }
                Err(e) => {
                    let body = json!({
                        "error": format!("failed to list snapshots: {}", e)
                    });
                    build_response(StatusCode::INTERNAL_SERVER_ERROR, body)
                }
            }
        }

        ("GET", "/diff") => {
            let snapshot_id = req.uri().query().and_then(|q| {
                q.split('&')
                    .find(|p| p.starts_with("snapshot="))
                    .map(|p| &p[9..])
            });

            let chakravyuh = state.chakravyuh.lock().unwrap();
            match chakravyuh.diff(snapshot_id) {
                Ok(_) => {
                    let body = json!({"status": "diff printed"});
                    build_response(StatusCode::OK, body)
                }
                Err(e) => {
                    let body = json!({
                        "error": format!("diff failed: {}", e)
                    });
                    build_response(StatusCode::INTERNAL_SERVER_ERROR, body)
                }
            }
        }

        ("GET", "/log") => {
            let n = req
                .uri()
                .query()
                .and_then(|q| {
                    q.split('&')
                        .find(|p| p.starts_with("n="))
                        .map(|p| &p[2..])
                })
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(20);

            let chakravyuh = state.chakravyuh.lock().unwrap();
            match chakravyuh.log(n) {
                Ok(_) => {
                    let body = json!({"status": "log printed"});
                    build_response(StatusCode::OK, body)
                }
                Err(e) => {
                    let body = json!({
                        "error": format!("log failed: {}", e)
                    });
                    build_response(StatusCode::INTERNAL_SERVER_ERROR, body)
                }
            }
        }

        ("POST", "/checkout") => {
            let body_bytes = match to_bytes(req.into_body()).await {
                Ok(b) => b,
                Err(_) => {
                    return Ok(build_response(
                        StatusCode::BAD_REQUEST,
                        json!({"error": "failed to read request body"}),
                    ))
                }
            };

            match serde_json::from_slice::<CheckoutRequest>(&body_bytes) {
                Ok(req) => {
                    let mut chakravyuh = state.chakravyuh.lock().unwrap();
                    match chakravyuh.checkout(&req.snapshot) {
                        Ok(_) => {
                            let body = json!({
                                "status": "checked out",
                                "snapshot": req.snapshot
                            });
                            build_response(StatusCode::OK, body)
                        }
                        Err(e) => {
                            let body = json!({
                                "error": format!("checkout failed: {}", e)
                            });
                            build_response(StatusCode::INTERNAL_SERVER_ERROR, body)
                        }
                    }
                }
                Err(e) => {
                    let body = json!({
                        "error": format!("invalid request: {}", e)
                    });
                    build_response(StatusCode::BAD_REQUEST, body)
                }
            }
        }

        ("POST", "/restore") => {
            let body_bytes = match to_bytes(req.into_body()).await {
                Ok(b) => b,
                Err(_) => {
                    return Ok(build_response(
                        StatusCode::BAD_REQUEST,
                        json!({"error": "failed to read request body"}),
                    ))
                }
            };

            match serde_json::from_slice::<RestoreRequest>(&body_bytes) {
                Ok(req) => {
                    let mut chakravyuh = state.chakravyuh.lock().unwrap();
                    match chakravyuh.restore_path(&req.path) {
                        Ok(_) => {
                            let body = json!({
                                "status": "restored",
                                "path": req.path
                            });
                            build_response(StatusCode::OK, body)
                        }
                        Err(e) => {
                            let body = json!({
                                "error": format!("restore failed: {}", e)
                            });
                            build_response(StatusCode::INTERNAL_SERVER_ERROR, body)
                        }
                    }
                }
                Err(e) => {
                    let body = json!({
                        "error": format!("invalid request: {}", e)
                    });
                    build_response(StatusCode::BAD_REQUEST, body)
                }
            }
        }

        _ => {
            let body = json!({
                "error": format!("{} {} not found", method, path)
            });
            build_response(StatusCode::NOT_FOUND, body)
        }
    };

    Ok(response)
}

fn build_response(status: StatusCode, body: Value) -> Response<hyper::Body> {
    Response::builder()
        .status(status)
        .header("content-type", "application/json")
        .body(hyper::Body::from(body.to_string()))
        .expect("failed to build response")
}

#[derive(serde::Deserialize)]
struct RunRequest {
    command: Vec<String>,
    cpu_percent: Option<u64>,
    mem_mb: Option<u64>,
    pids: Option<u64>,
    timeout_s: Option<u64>,
}

#[derive(serde::Deserialize)]
struct CheckoutRequest {
    snapshot: String,
}

#[derive(serde::Deserialize)]
struct RestoreRequest {
    path: String,
}

fn list_snapshots(chakravyuh: &Chakravyuh) -> Result<Vec<Value>> {
    use std::fs;

    let snapshots_dir = chakravyuh.dir().join("snapshots");
    let mut snapshots = Vec::new();

    for entry in fs::read_dir(snapshots_dir)? {
        let entry = entry?;
        let path = entry.path();

        if path.extension().map_or(false, |ext| ext == "json") {
            if let Ok(contents) = fs::read_to_string(&path) {
                if let Ok(snap) = serde_json::from_str::<Value>(&contents) {
                    snapshots.push(snap);
                }
            }
        }
    }

    Ok(snapshots)
}

