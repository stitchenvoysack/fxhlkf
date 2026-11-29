// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
mod analyzer;
mod detect;
mod swing;
mod types;

pub use analyzer::{IctAnalysis, IctAnalyzer};
pub use types::{
    BosChoch, ConfluenceFlags, Fvg, LiquiditySweep, OrderBlock, Ote, PdArray,
    PdZone, StructureEvent, TradeSignal,
};
