// ✅ FULL Rust Backend for MetaMask-Style Wallet Authentication Using Axum + Diesel + JWT

use std::net::SocketAddr;

use axum::{routing::{get, post}, Router};
use dotenvy::dotenv;
use envconfig::Envconfig;
use tracing::info;
use tracing_subscriber::fmt;
// use tower_http::cors::CorsLayer;

mod config;
mod db_util;
mod dto;
mod handler;
mod mapper;
mod model;
mod repository;
mod schemas;
mod service;

use config::app_state::AppState;
use db_util::{establish_connection, run_pending_migrations};
use handler::auth_handler::{request_nonce, verify_signature, me};

#[tokio::main]
async fn main() {
    dotenv().ok();
    let app_settings = config::app_settings::AppSettings::init_from_env().unwrap();

    fmt::init();
    info!("Logger initialized with level \"{}\"", app_settings.log_level());

    // ✅ Connect to PostgreSQL using Diesel
    let db_pool = establish_connection(app_settings.database_url().to_string());
    info!("Database connection established at \"{}\"", app_settings.database_url());

    // ✅ Apply Diesel migrations
    run_pending_migrations(db_pool.get().unwrap());
    info!("Database migrations run");

    // ✅ Create shared app state
    let app_state = AppState::new(db_pool.clone());

    // ✅ Define routes for wallet-based auth
    let app = Router::new()
        .route("/auth/request-nonce", post(request_nonce))
        .route("/auth/verify", post(verify_signature))
        .route("/auth/me", get(me))
        // .layer(CorsLayer::permissive()) // Allow requests from any frontend (like MetaMask browser)
        .with_state(app_state);

    let addr = SocketAddr::from(([0, 0, 0, 0], app_settings.server_port()));
    info!("listening on {}", addr);

    axum::Server::bind(&addr)
        .serve(app.into_make_service())
        .await
        .unwrap();
}
