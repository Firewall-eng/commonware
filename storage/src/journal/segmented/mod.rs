//! Segmented journals with section-based storage.
//!
//! This module provides journal implementations that organize data into sections,
//! where each section is stored in a separate blob.

pub mod fixed;
#[cfg(not(target_os = "zkvm"))]
pub mod glob;
mod manager;
#[cfg(not(target_os = "zkvm"))]
pub mod oversized;
#[cfg(not(target_os = "zkvm"))]
pub mod variable;
