//! Defines the protocol types for communication with the virtual GPIO simulator.
use serde::{Deserialize, Serialize};

use crate::gpio::{PinEdge, PinLevel, PinMode, VirtualPin};

/// Commands sent form Websockt clients to the server
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMessage {
    RegisterPin {
        id: String,
        number: u32,
        mode: PinMode,
        initial_level: PinLevel,
    },

    ListPins {
        id: String,
    },
    SetPinLevel {
        id: String,
        number: u32,
        level: PinLevel,
    },
}

/// Messages sent from the server to WebSocket clients.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    PinRegistered {
        id: String,
        number: u32,
    },
    PinLevelChanged {
        id: String,
        number: u32,
        level: PinLevel,
    },
    PinList {
        id: String,
        pins: Vec<VirtualPin>,
    },

    Error {
        id: String,
        message: String,
    },

    /// Reply to a message that could not be understood, so it has no `id` to echo back.
    InvalidMessage {
        message: String,
    },

    /// Sent to every client when a pin's level changes. Nobody asked for it,
    /// so it has no `id`.
    PinEdge {
        number: u32,
        edge: PinEdge,
    },
}
