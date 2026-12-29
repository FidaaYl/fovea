pub mod config;
pub mod core;
pub mod error;
pub mod models;
pub mod ui;

pub use app::FoveaApp;
pub use error::{FoveaError, FoveaResult};

pub mod app;
