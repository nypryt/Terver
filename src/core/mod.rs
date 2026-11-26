//! Core application types and state management

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::config::Config;
use crate::server::{Server, ServerType, ServerStatus};
use crate::mods::{ModManager, ModInfo};
use crate::theme::Theme;

pub mod app;
pub mod state;
pub mod events;
pub mod actions;

pub use app::App;
pub use state::AppState;
pub use events::Event;
pub use actions::Action;