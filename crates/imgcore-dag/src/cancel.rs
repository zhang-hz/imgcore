//! Re-export of the canonical [`CancelToken`] defined in `imgcore-ops-sdk`.
//!
//! The DAG has historically exposed its own `CancelToken` with the same
//! `Arc<AtomicBool>` shape as the SDK's. Both are now unified to the SDK's
//! type so the scheduler can hand the token directly to [`OpContext`] without
//! type conversion. The DAG still re-exports the name here so that
//! `crate::cancel::CancelToken` keeps working as a stable import path.

pub use imgcore_ops_sdk::CancelToken;
