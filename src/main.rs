use axum::{
    extract::Query,
    response::{Html, Json, sse::Sse},
    routing::get,
    Router,
};
use datastar::prelude::*;
use std::convert::Infallible;
use std::time::Duration;
use tokio_stream::{Stream, StreamExt, wrappers::IntervalStream};
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

const CSS: &str = include_str!("./style.css");
const ROOT_HTML: &str = include_str!("./templates/root.html");
const TIME_HTML: &str = include_str!("./templates/time.html");

#[derive(serde::Serialize)]
struct TimeResponse {
    time: String,
}

#[derive(Debug, serde::Deserialize)]
struct TimeQuery {
    html: Option<String>,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .init();

    let app = Router::new()
        .route("/", get(root))
        .route("/time", get(current_time))
        .route("/time/stream", get(time_stream))
        .layer(TraceLayer::new_for_http());

    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let addr = format!("0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .unwrap_or_else(|e| panic!("failed to bind to {addr}: {e}"));
    tracing::debug!("listening on {}", listener.local_addr().unwrap());

    axum::serve(listener, app).await.expect("server error");
}

fn now_string() -> String {
    let now = chrono::Utc::now();
    let frac = now.timestamp_subsec_nanos() / 100_000;
    format!("{}.{:04}+00:00", now.format("%Y-%m-%dT%H:%M:%S"), frac)
}

async fn root() -> Html<String> {
    Html(ROOT_HTML.replace("{{css}}", CSS))
}

async fn current_time(Query(query): Query<TimeQuery>) -> Result<Html<String>, Json<TimeResponse>> {
    let now = now_string();
    if query.html.is_some() {
        Ok(Html(TIME_HTML.replace("{{css}}", CSS).replace("{{time}}", &now)))
    } else {
        Err(Json(TimeResponse { time: now }))
    }
}

async fn time_stream() -> Sse<impl Stream<Item = Result<axum::response::sse::Event, Infallible>> + Send + 'static> {
    let interval = tokio::time::interval(Duration::from_millis(300));
    let stream = IntervalStream::new(interval)
        .map(move |_| {
            let now = now_string();
            let event = PatchElements::new(format!(r#"<h1 id="time">{now}</h1>"#))
                .selector("#time")
                .write_as_axum_sse_event();
            Ok::<_, Infallible>(event)
        });
    Sse::new(stream)
}
