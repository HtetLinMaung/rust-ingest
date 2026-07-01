use aws_sdk_sqs::Client as SqsClient;

use crate::errors::IngestError;
use crate::models::PaymentEvent;

// Tokio needs futures to be Send, but async fn in traits does not guarantee it.
// trait_variant generates EventPublisher as a Send version of this trait as a workaround.
#[trait_variant::make(EventPublisher: Send)]
pub trait LocalEventPublisher {
    async fn publish(&self, event: &PaymentEvent) -> Result<(), IngestError>;
}

pub struct EventQueue {
    client: SqsClient,
    queue_url: String,
}

impl EventQueue {
    pub async fn new(queue_url: String) -> Self {
        let config = aws_config::load_from_env().await;
        Self {
            client: SqsClient::new(&config),
            queue_url,
        }
    }
}

impl EventPublisher for EventQueue {
    async fn publish(&self, event: &PaymentEvent) -> Result<(), IngestError> {
        let body = serde_json::to_string(event)?;
        self.client
            .send_message()
            .queue_url(&self.queue_url)
            .message_body(body)
            .send()
            .await
            .map_err(|e| IngestError::Queue(e.to_string()))?;
        Ok(())
    }
}
