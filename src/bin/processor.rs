use aws_lambda_events::event::sqs::SqsEvent;
use lambda_runtime::{run, service_fn, Error, LambdaEvent};
use rust_ingest::{persist_event, PaymentEvent, PaymentEventStore};
use std::env;
use tracing::instrument;

#[derive(serde::Serialize)]
struct SqsBatchResponse {
    #[serde(rename = "batchItemFailures")]
    batch_item_failures: Vec<BatchItemFailure>,
}

#[derive(serde::Serialize)]
struct BatchItemFailure {
    #[serde(rename = "itemIdentifier")]
    item_identifier: String,
}

struct AppState {
    payment_event_store: PaymentEventStore,
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    lambda_runtime::tracing::init_default_subscriber();

    let state = std::sync::Arc::new(AppState {
        payment_event_store: PaymentEventStore::new(
            env::var("DB_PREFIX").expect("DB_PREFIX must be set"),
        ).await,
    });

    run(service_fn(move |event| handle(event, state.clone()))).await
}

#[instrument(skip(state))]
async fn handle(
    event: LambdaEvent<SqsEvent>,
    state: std::sync::Arc<AppState>,
) -> Result<SqsBatchResponse, Error> {
    let records = &event.payload.records;
    let mut failures: Vec<BatchItemFailure> = Vec::new();

    for record in records {
        let message_id = record.message_id.clone().unwrap_or_default();

        let body = match &record.body {
            Some(b) => b,
            None => {
                tracing::error!(message_id, "SQS record missing body");
                failures.push(BatchItemFailure { item_identifier: message_id });
                continue;
            }
        };

        let payment_event: PaymentEvent = match serde_json::from_str(body) {
            Ok(e) => e,
            Err(err) => {
                tracing::error!(message_id, error = %err, "failed to deserialize SQS body");
                failures.push(BatchItemFailure { item_identifier: message_id });
                continue;
            }
        };

        match persist_event(&state.payment_event_store, payment_event).await {
            Ok(persisted) => tracing::info!(
                message_id,
                event_id = %persisted.event_id,
                customer_id = ?persisted.customer_id,
                "event persisted"
            ),
            Err(err) => {
                tracing::error!(message_id, error = %err, "failed to persist event");
                failures.push(BatchItemFailure { item_identifier: message_id });
            }
        }
    }

    if !failures.is_empty() {
        tracing::warn!(total = records.len(), failed = failures.len(), "partial batch failure");
    }

    Ok(SqsBatchResponse { batch_item_failures: failures })
}
