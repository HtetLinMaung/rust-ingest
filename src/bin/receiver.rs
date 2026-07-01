use lambda_http::{http::StatusCode, run, service_fn, Error, IntoResponse, Request, RequestPayloadExt, Response};
use rust_ingest::{publish_event, EventQueue, PaymentEvent};
use serde_json::json;
use std::env;
use tracing::instrument;

struct AppState {
    queue: EventQueue,
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    lambda_http::tracing::init_default_subscriber();

    let state = std::sync::Arc::new(AppState {
        queue: EventQueue::new(
            env::var("PAYMENT_INGEST_QUEUE_URL").expect("PAYMENT_INGEST_QUEUE_URL must be set"),
        )
        .await,
    });

    run(service_fn(|req| handle(req, state.clone()))).await
}

#[instrument(skip(state), fields(event_id))]
async fn handle(req: Request, state: std::sync::Arc<AppState>) -> Result<impl IntoResponse, Error> {
    let event = match req.payload::<PaymentEvent>()? {
        Some(p) => p,
        None => {
            return Ok(Response::builder()
                .status(StatusCode::BAD_REQUEST)
                .header("Content-Type", "application/json")
                .body(json!({ "error": "empty body" }).to_string())
                .map_err(Box::new)?);
        }
    };

    tracing::Span::current().record("event_id", &event.id.as_str());

    match publish_event(&state.queue, event).await {
        Ok(()) => Ok(Response::builder()
            .status(StatusCode::ACCEPTED)
            .header("Content-Type", "application/json")
            .body(json!({ "status": "accepted" }).to_string())
            .map_err(Box::new)?),
        Err(err) => Ok(Response::builder()
            .status(StatusCode::INTERNAL_SERVER_ERROR)
            .header("Content-Type", "application/json")
            .body(json!({ "error": err.to_string() }).to_string())
            .map_err(Box::new)?),
    }
}
