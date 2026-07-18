//! imgcore-test-utils: shared test utilities, fixtures, and mock plugin helpers.
//!
//! This crate provides convenience functions and types used by integration and
//! unit tests across the imgcore workspace: test image generation
//! (`gradient`, `color_bars`, `solid`), mock plugins, and failure injection.

pub mod fail_inject;
pub mod fixtures;
pub mod mock_plugin;

pub use fixtures::*;
pub use mock_plugin::*;
