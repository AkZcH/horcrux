use axum::{
    Json, Router,
    extract::{Query, State},
    http::StatusCode,
    routing::{get, post},
};
use horcrux_core::{EpochShare, GetShareQuery, RefreshShareRequest, RefreshShareResponse};
use horcrux_holder::{HolderError, HolderState};
use std::{env, process, sync::{Arc, Mutex}};
use tokio::net::TcpListener;

type SharedState = Arc<Mutex<HolderState>>;
type HttpResult<T> = Result<Json<T>, (StatusCode, String)>;

#[tokio::main]
async fn main() {
    let config = parse_args();
    let state = HolderState::new(config.x, config.y, 0);
    let app_state = Arc::new(Mutex::new(state));

    let app = Router::new()
        .route("/share", get(get_share))
        .route("/refresh", post(refresh))
        .with_state(app_state);

    let addr = format!("127.0.0.1:{}", config.port);
    let listener = TcpListener::bind(&addr).await.unwrap_or_else(|error| {
        eprintln!("failed to bind {addr}: {error}");
        process::exit(1);
    });
    println!(
        "Holder running on {} (x={}, epoch={})",
        config.port, config.x, 0
    );

    axum::serve(listener, app).await.unwrap();
}

struct Config {
    x: u128,
    y: u128,
    port: u16,
}

fn parse_args() -> Config {
    let mut args = env::args().skip(1);

    let x = parse_arg(&mut args, "x");
    let y = parse_arg(&mut args, "y");
    let port = parse_arg(&mut args, "port");

    if args.next().is_some() {
        print_usage_and_exit();
    }

    Config { x, y, port }
}

fn parse_arg<T: std::str::FromStr>(args: &mut impl Iterator<Item = String>, name: &str) -> T {
    let raw = args.next().unwrap_or_else(|| print_usage_and_exit());
    raw.parse().unwrap_or_else(|_| {
        eprintln!("invalid {name}: {raw}");
        print_usage_and_exit();
    })
}

fn print_usage_and_exit() -> ! {
    eprintln!("usage: cargo run -p horcrux-holder -- <x> <y> <port>");
    process::exit(1);
}

async fn get_share(
    State(state): State<SharedState>,
    Query(query): Query<GetShareQuery>,
) -> HttpResult<EpochShare> {
    let state = state
        .lock()
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "lock poisoned".into()))?;

    match state.get_share(query.epoch) {
        Ok(share) => Ok(Json(share)),
        Err(HolderError::RefreshInProgress) => Err((StatusCode::CONFLICT, "busy".into())),
        Err(HolderError::NotFound) => Err((StatusCode::NOT_FOUND, "not found".into())),
        Err(HolderError::WrongEpoch) => Err((StatusCode::INTERNAL_SERVER_ERROR, "error".into())),
    }
}

async fn refresh(
    State(state): State<SharedState>,
    Json(req): Json<RefreshShareRequest>,
) -> HttpResult<RefreshShareResponse> {
    let mut state = state
        .lock()
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "lock poisoned".into()))?;

    match state.refresh(req.epoch) {
        Ok(response) => Ok(Json(response)),
        Err(HolderError::RefreshInProgress) => Err((StatusCode::CONFLICT, "busy".into())),
        Err(HolderError::WrongEpoch) => Err((StatusCode::BAD_REQUEST, "invalid epoch".into())),
        Err(HolderError::NotFound) => Err((StatusCode::INTERNAL_SERVER_ERROR, "error".into())),
    }
}
