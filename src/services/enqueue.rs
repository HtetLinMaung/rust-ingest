use tracing::instrument;

use crate::errors::IngestError;
use crate::models::PaymentEvent;
use crate::aws::queue::EventPublisher;

#[instrument(skip(queue))]
pub async fn publish_event(queue: &impl EventPublisher, event: PaymentEvent) -> Result<(), IngestError> {
    tracing::info!(event_id = %event.id, event_type = %event.event_type, "enqueuing payment event");
    queue.publish(&event).await
}
