use rust_ingest::{EventPublisher, IngestError, PaymentEvent, publish_event};
use std::sync::Mutex;

struct MockQueue {
    published: Mutex<Vec<PaymentEvent>>,
    should_fail: bool,
}

impl MockQueue {
    fn new() -> Self {
        Self { published: Mutex::new(vec![]), should_fail: false }
    }

    fn failing() -> Self {
        Self { published: Mutex::new(vec![]), should_fail: true }
    }
}

impl EventPublisher for MockQueue {
    async fn publish(&self, event: &PaymentEvent) -> Result<(), IngestError> {
        if self.should_fail {
            return Err(IngestError::Queue("connection refused".to_string()));
        }
        self.published.lock().unwrap().push(event.clone());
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
async fn publishes_correct_event_payload() {
    let queue = MockQueue::new();
    let event = make_event();
    publish_event(&queue, event.clone()).await.unwrap();

    let published = queue.published.lock().unwrap();
    assert_eq!(published[0], event);
}

#[tokio::test]
async fn returns_error_when_queue_fails() {
    let queue = MockQueue::failing();
    let result = publish_event(&queue, make_event()).await;

    assert!(result.is_err());
}
