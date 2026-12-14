//! Per-ride progress for a passenger-authored encounter.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PassengerEncounterStatus {
    Pending,
    #[serde(alias = "Glance")]
    ActionTaken,
    #[serde(alias = "Road")]
    DefaultTaken,
}
