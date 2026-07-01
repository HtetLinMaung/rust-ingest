use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PaymentEvent {
    pub id: String,
    pub event_type: String,
    pub amount: u64,
    pub currency: String,
    pub customer_id: Option<String>,
}
