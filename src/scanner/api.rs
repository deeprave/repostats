//! Scanner API
//!
//! This module provides the public API for the scanner system, consolidating all external
//! exports and providing a controlled interface for accessing scanner functionality.
//!
//! This follows the same pattern as the plugin::api and queue::api modules to maintain
//! consistent architecture across the application.

// Core scanner management
pub use crate::scanner::manager::ScannerManager;

// Error handling
#[allow(unused_imports)]
pub use crate::scanner::error::{ScanError, ScanResult};

// Core data types and structures
#[allow(unused_imports)]
pub use crate::scanner::types::{ScanMessage, ScanRequires, ScanStats};
