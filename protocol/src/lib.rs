#![cfg_attr(not(any(test)), no_std)]

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(target_os = "none", derive(defmt::Format))]
pub enum ClientToSensor {
    Ping,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(target_os = "none", derive(defmt::Format))]
pub enum SensorToClient {
    Pong,
}
