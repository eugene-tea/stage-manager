//! Stage Manager: a floating-window stage manager for macOS.
//!
//! `engine`, `config`, `app_state` and `private_files` are pure Rust and unit tested;
//! `platform` and `ui` hold the macOS glue. `self_update` is the app's side of the update
//! crate `mac_app_updater`: who the app is to it, and when a ready update installs;
//! `update_words` says what the crate gives as values in the app's own words.

pub(crate) mod app_state;
pub mod config;
pub mod engine;
pub(crate) mod logbook;
pub(crate) mod private_files;
#[cfg(target_os = "macos")]
pub mod platform;
pub mod self_update;
#[cfg(target_os = "macos")]
pub mod update_words;
#[cfg(target_os = "macos")]
pub mod ui;
