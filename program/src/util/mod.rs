//! Utility submodule for the CLMM program.
//!
//! This module contains helper functions and math/token utilities used across
//! the program:
//!
//! - [`math`] for decimal scaling and price/bin conversions.
//! - [`token`] for token transfer helpers (user ↔ vault).
//!
//! These utilities centralize common logic to avoid duplication and ensure
//! consistency.

pub mod math;
pub mod token;
