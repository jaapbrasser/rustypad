//! Text buffer module
//!
//! This module provides efficient text storage and manipulation using
//! the rope data structure for optimal performance with large files.

mod rope_buffer;

pub use rope_buffer::{Encoding, RopeBuffer};
