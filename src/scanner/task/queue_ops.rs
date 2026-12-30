//! Scanner Task Queue Operations
//!
//! Queue-related operations including publishers and message publishing.

use crate::queue::api::{Message, QueuePublisher};
use crate::scanner::error::{ScanError, ScanResult};
use crate::scanner::types::ScanMessage;

use super::core::ScannerTask;

impl ScannerTask {
    /// Get the injected queue publisher for this scanner task
    pub fn get_queue_publisher(&self) -> &QueuePublisher {
        &self.queue_publisher
    }

    /// Create a queue message from a scan message (reusable helper)
    pub(crate) fn create_queue_message(&self, scan_message: &ScanMessage) -> ScanResult<Message> {
        let json_data = serde_json::to_string(scan_message).map_err(|e| ScanError::Io {
            message: format!(
                "Failed to serialize {} message for scanner '{}': {}",
                scan_message.message_type(),
                self.scanner_id(),
                e
            ),
        })?;

        let message_type = scan_message.message_type();

        Ok(Message::new(
            self.scanner_id().to_string(),
            message_type.to_string(),
            json_data,
        ))
    }

    /// Publish a single scan message to the queue
    pub async fn publish_message(&self, message: ScanMessage) -> ScanResult<()> {
        let publisher = self.get_queue_publisher();
        let queue_message = self.create_queue_message(&message)?;

        publisher
            .publish(queue_message)
            .map_err(|e| ScanError::Io {
                message: format!("Failed to publish message to queue: {}", e),
            })?;

        Ok(())
    }
}
