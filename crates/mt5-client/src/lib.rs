// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
mod client;
mod error;
mod types;

pub use client::Mt5Client;
pub use error::Mt5Error;
pub use types::{HealthStatus, OrderCheckResult, TradeRequest, TradeResult};
pub use domain::Deal;
