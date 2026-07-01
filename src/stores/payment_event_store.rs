use crate::aws::dynamodb::DynamoStore;
use crate::errors::IngestError;
use crate::entities::PaymentEventRecord;

// Tokio needs futures to be Send, but async fn in traits does not guarantee it.
// trait_variant generates PaymentEventSaver as a Send version of this trait as a workaround.
#[trait_variant::make(PaymentEventSaver: Send)]
pub trait LocalPaymentEventSaver {
    async fn save(&self, event: &PaymentEventRecord) -> Result<(), IngestError>;
}

pub struct PaymentEventStore {
    store: DynamoStore,
}

impl PaymentEventStore {
    pub async fn new(db_prefix: String) -> Self {
        Self {
            store: DynamoStore::new(format!("{db_prefix}-payment-events")).await,
        }
    }
}

impl PaymentEventSaver for PaymentEventStore {
    async fn save(&self, event: &PaymentEventRecord) -> Result<(), IngestError> {
        self.store
            .put_item(event.to_item(), "attribute_not_exists(event_id)")
            .await
    }
}
