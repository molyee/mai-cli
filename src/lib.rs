//! MAI - AI tooling package manager library
//!
//! This crate provides the core functionality for managing AI tooling packages,
//! including skills, commands, and MCP connectors for various AI agents.

pub mod cli;
pub mod core;
pub mod error;
pub mod storage;

pub use error::{Error, Result};
