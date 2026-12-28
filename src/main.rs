use std::env;
use std::net::SocketAddr;

use axum::{
    Router,
    extract::Request,
    response::Redirect,
    routing::{get, patch, post},
};
use axum_login::AuthManagerLayerBuilder;
use axum_login::require::Require;
use tower_http::csrf::CsrfLayer;
use tower_http::trace::TraceLayer;
use tower_sessions::cookie::{SameSite, time::Duration};
use tower_sessions::{ExpiredDeletion, Expiry, SessionManagerLayer};
use tower_sessions_sqlx_store::PostgresStore;

mod auth;
mod create_user;
mod db;
mod error;
mod models;
mod routes;
mod state;
mod types;

use auth::Backend;
use error::AppError;
use state::AppState;

#[tokio::main]
async fn main() {
    // Load .env file if present
    dotenvy::dotenv().ok();

    // Initialize tracing
    tracing_subscriber::fmt::init();

    // Create database pool
    let pool = db::pool::create_pool()
        .await
        .expect("Failed to create database pool");

    // Run migrations
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run migrations");

    let args: Vec<String> = env::args().skip(1).collect();
    if args.first().is_some_and(|arg| arg == "create-user") {
        match create_user::run(&pool, &args[1..]).await {
            Ok(email) => println!("Created {email}"),
            Err(error) => {
                eprintln!("{error}");
                std::process::exit(1);
            }
        }
        return;
    }

    let sessions = PostgresStore::new(pool.clone());
    sessions
        .migrate()
        .await
        .expect("Failed to create the session table");
    sessions
        .delete_expired()
        .await
        .expect("Failed to delete expired sessions");

    // Secure unless told otherwise, so forgetting the setting is safe.
    let insecure = env::var("INSECURE_COOKIES").is_ok_and(|v| v == "1");
    let session_layer = SessionManagerLayer::new(sessions)
        .with_secure(!insecure)
        .with_same_site(SameSite::Lax)
        .with_expiry(Expiry::OnInactivity(Duration::days(30)))
        // Without this, the 30 days count from the login.
        .with_always_save(true);
    let auth_layer =
        AuthManagerLayerBuilder::new(Backend::new(pool.clone()), session_layer).build();

    // In both groups below, `route_layer` has to stay last: it only
    // protects the routes above it.
    let pages = Router::new()
        .route("/requests", get(routes::pages::requests))
        .route("/requests/{id}/accept", post(routes::pages::accept))
        .route("/requests/{id}/reject", post(routes::pages::reject))
        .route("/logout", post(routes::pages::logout))
        .route_layer(
            Require::<Backend>::builder()
                // A 303. The crate's own redirect would repeat the form.
                .unauthenticated(|_: Request| async { Redirect::to("/login") })
                .build(),
        );

    let api = Router::new()
        .route("/api/bookings", get(routes::bookings::list))
        .route("/api/bookings", post(routes::bookings::create))
        .route("/api/bookings/{id}", get(routes::bookings::get))
        .route("/api/bookings/{id}", patch(routes::bookings::update_status))
        .route_layer(
            Require::<Backend>::builder()
                .unauthenticated(|_: Request| async { AppError::Unauthorized })
                .build(),
        );

    // Everything that needs to know who is logged in.
    let with_session = Router::new()
        .route("/login", get(routes::pages::login_form))
        .route("/login", post(routes::pages::login))
        .merge(pages)
        .merge(api)
        .layer(auth_layer);

    // Routes added here never touch the session. The last layer runs first.
    let app = Router::new()
        .route("/health", get(routes::health::check))
        .route("/style.css", get(routes::pages::style))
        .merge(with_session)
        .with_state(AppState { pool })
        .layer(CsrfLayer::new())
        .layer(TraceLayer::new_for_http());

    // Start server
    let addr = SocketAddr::from(([127, 0, 0, 1], 4040));
    tracing::info!("API server listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
