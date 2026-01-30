#![warn(missing_docs)]

//! # zv-osc
//!
//! `zv-osc` is an Open Sound Control (OSC) controller client for Zeevonk.
//! This crate provides a client for sending and receiving OSC messages to Zeevonk triggers and vice versa.

/// The client implementation.
pub mod client;

/// Configuration structures for the OSC client.
pub mod config;

mod error;

pub use client::Client;
pub use error::{Error, Result};
