use aws_sdk_dynamodb::types::AttributeValue;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::models::payment_event::PaymentEvent;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentEventRecord {
    pub event_id: String,
    pub event_type: String,
    pub amount: u64,
    pub currency: String,
    pub customer_id: Option<String>,
    pub received_at: DateTime<Utc>,
}

impl PaymentEventRecord {
    pub fn from_payment_event(event: PaymentEvent) -> Self {
        Self {
            event_id: event.id,
            event_type: event.event_type,
            amount: event.amount,
            currency: event.currency,
            customer_id: event.customer_id,
            received_at: Utc::now(),
        }
    }

    pub fn to_item(&self) -> HashMap<String, AttributeValue> {
        let ttl = (self.received_at + Duration::days(365)).timestamp();

        let mut item = HashMap::new();
        item.insert("event_id".to_owned(), AttributeValue::S(self.event_id.clone()));
        item.insert("event_type".to_owned(), AttributeValue::S(self.event_type.clone()));
        item.insert("amount".to_owned(), AttributeValue::N(self.amount.to_string()));
        item.insert("currency".to_owned(), AttributeValue::S(self.currency.clone()));
        item.insert("received_at".to_owned(), AttributeValue::S(self.received_at.to_rfc3339()));
        item.insert("ttl".to_owned(), AttributeValue::N(ttl.to_string()));

        if let Some(customer_id) = &self.customer_id {
            item.insert("customer_id".to_owned(), AttributeValue::S(customer_id.clone()));
        }

        item
    }
}
