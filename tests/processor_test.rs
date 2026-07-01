use rust_ingest::{IngestError, PaymentEvent, PaymentEventRecord, PaymentEventSaver, persist_event};
use std::sync::Mutex;

struct MockStore {
    saved: Mutex<Vec<PaymentEventRecord>>,
    should_fail: bool,
}

impl MockStore {
    fn new() -> Self {
        Self { saved: Mutex::new(vec![]), should_fail: false }
    }

    fn failing() -> Self {
        Self { saved: Mutex::new(vec![]), should_fail: true }
    }
}

impl PaymentEventSaver for MockStore {
    async fn save(&self, record: &PaymentEventRecord) -> Result<(), IngestError> {
        if self.should_fail {
            return Err(IngestError::Database("connection refused".to_string()));
        }
        self.saved.lock().unwrap().push(record.clone());
        Ok(())
    }
}

fn make_event() -> PaymentEvent {
    PaymentEvent {
        id: "evt_1Nls0X2eZvKYlo2C".to_string(),
        event_type: "payment_intent.succeeded".to_string(),
        amount: 4999,
        currency: "usd".to_string(),
        customer_id: Some("cus_1234".to_string()),
    }
}

#[tokio::test]
async fn persists_event_with_correct_fields() {
    let store = MockStore::new();
    let event = make_event();
    let record = persist_event(&store, event.clone()).await.unwrap();

    assert_eq!(record.event_id, event.id);
    assert_eq!(record.event_type, event.event_type);
    assert_eq!(record.amount, event.amount);
    assert_eq!(record.currency, event.currency);
    assert_eq!(record.customer_id, event.customer_id);
}

#[tokio::test]
async fn returns_error_when_store_fails() {
    let store = MockStore::failing();
    let result = persist_event(&store, make_event()).await;

    assert!(result.is_err());
}
