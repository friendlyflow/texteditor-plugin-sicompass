//! `.ff` files: a tree of nodes stored as a Merkle tree.
//!
//! The format lives in the SDK ([`sicompass_sdk::ff`]), because it is
//! sicompass's own tree format and other plugins (the spreadsheet) read and
//! write it too. This module re-exports it under its old path, which the
//! app's integration tests import.

pub use sicompass_sdk::ff::*;
