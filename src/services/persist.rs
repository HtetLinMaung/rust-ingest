use tracing::instrument;

use crate::entities::PaymentEventRecord;
use crate::errors::IngestError;
use crate::models::PaymentEvent;
use crate::stores::PaymentEventSaver;

#[instrument(skip(store))]
pub async fn persist_event(
    store: &impl PaymentEventSaver,
    event: PaymentEvent,
) -> Result<PaymentEventRecord, IngestError> {
    let record = PaymentEventRecord::from_payment_event(event);
    store.save(&record).await?;
    Ok(record)
}
