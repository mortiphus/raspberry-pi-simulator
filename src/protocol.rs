//! Defines the protocol types for communication with the virtual GPIO simulator.
use serde::{Deserialize, Serialize};

use crate::gpio::{PinLevel, PinMode, VirtualPin};

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]

/// Commands sent from WebSocket clients to the server.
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
#[derive(Debug, Serialize)]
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
}
