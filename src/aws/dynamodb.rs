use aws_sdk_dynamodb::{types::AttributeValue, Client as DdbClient};
use std::collections::HashMap;

use crate::errors::IngestError;

pub struct DynamoStore {
    client: DdbClient,
    table_name: String,
}

impl DynamoStore {
    pub async fn new(table_name: String) -> Self {
        let config = aws_config::load_from_env().await;
        Self {
            client: DdbClient::new(&config),
            table_name,
        }
    }

    pub async fn put_item(
        &self,
        item: HashMap<String, AttributeValue>,
        condition: &str,
    ) -> Result<(), IngestError> {
        self.client
            .put_item()
            .table_name(&self.table_name)
            .set_item(Some(item))
            .condition_expression(condition)
            .send()
            .await
            .map_err(|e| IngestError::Database(e.to_string()))?;

        Ok(())
    }
}
