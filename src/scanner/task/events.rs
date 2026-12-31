//! Scanner Task Event Operations
//!
//! Event and notification-related operations for scanner lifecycle management.

use super::core::ScannerTask;
use crate::notifications::api::{Event, EventFilter, EventReceiver, ScanEvent, ScanEventType};
use crate::scanner::error::{ScanError, ScanResult};
use std::time::SystemTime;

impl ScannerTask {
    /// Create a notification subscriber for this scanner task
    pub async fn create_notification_subscriber(&self) -> ScanResult<EventReceiver> {
        // Use the injected notification manager
        let mut notification_manager = self.notification_manager.lock().await;

        // Create a subscriber using the scanner ID with queue event filter
        let subscriber_id = format!("{}-notifications", self.scanner_id());
        let filter = EventFilter::QueueOnly; // Scanner is interested in queue events
        let source = format!("Scanner-{}", self.scanner_id());

        let receiver = notification_manager
            .subscribe(subscriber_id, filter, source)
            .map_err(|e| ScanError::Configuration {
                message: format!("Failed to create notification subscriber: {}", e),
            })?;

        Ok(receiver)
    }

    /// Publish scanner lifecycle events via notification system
    pub async fn publish_scanner_event(
        &self,
        event_type: ScanEventType,
        message: Option<String>,
    ) -> ScanResult<()> {
        // Use the injected notification manager
        let mut notification_manager = self.notification_manager.lock().await;

        // Create scanner event
        let scan_event = ScanEvent {
            event_type,
            timestamp: SystemTime::now(),
            scan_id: self.scanner_id().to_string(),
            message,
        };

        // Wrap in main Event enum
        let event = Event::Scan(scan_event);

        // Publish the event
        notification_manager
            .publish(event)
            .await
            .map_err(|e| ScanError::Io {
                message: format!("Failed to publish scanner event: {}", e),
            })?;

        Ok(())
    }
}
