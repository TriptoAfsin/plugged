// SPDX-License-Identifier: AGPL-3.0-or-later

//! Plugged's device model, the rules that turn a snapshot into issues, and
//! report export. Pure Rust: no OS calls (AGENTS.md §2 rule 4), so all of it
//! is unit-tested on every system.

pub mod board;
pub mod dropout;
pub mod events;
pub mod fleet;
pub mod health;
pub mod i18n;
pub mod issues;
pub mod leftovers;
pub mod model;
pub mod netlink;
pub mod notes;
pub mod paths;
pub mod ping;
pub mod ports;
pub mod query;
pub mod report;
pub mod speed;
pub mod stats;
pub mod system;

pub use board::{Board, LaneSource, Placement};
pub use dropout::{DropoutLog, DropoutTracker};
pub use events::{Event, EventKind, History};
pub use issues::{Issue, IssueKind, Severity, issues};
pub use leftovers::{Care, DriverPackage, Ghost, Leftovers, Paired};
pub use model::{Bus, Device, HubPower, Kind, Limit, Port, PortKind, Snapshot};
pub use netlink::NetLink;
pub use notes::notes;
pub use speed::Speed;
pub use system::{Cpu, Firmware};
