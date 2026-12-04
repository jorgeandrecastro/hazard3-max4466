// Copyright (C) 2026  Jorge Andre Castro

//! # hazard3-max4466
//!
//! Async `no_std` driver for the MAX4466 microphone sensor, based on hazard3.
//!
//! ## Optional features
//!
//! | Feature          | Description                                  |
//! |------------------|----------------------------------------------|
//! | `filter-ema`     | Enables the EMA filter (exponential moving average) |
//! | `filter-median`  | Enables the median filter (5-sample sliding window) |
//!
//! By default, no filter is enabled: `read_raw` returns the raw ADC value.
//!
//! ## Minimal example
//!
//! ```rust,ignore
//! use hazard3_max4466::Max4466;
//! use hazard3_rp::adc::{Adc, Channel, Config};
//!
//! #[hazard3_executor::task]
//! async fn micro_task(adc: Adc<'static, Async>, ch: Channel<'static>) {
//!     let mut mic = Max4466::new(adc, ch);
//!     mic.calibrate().await;
//!
//!     loop {
//!         let amplitude = mic.read_amplitude(50).await;
//!         defmt::info!("Amplitude: {}", amplitude);
//!     }
//! }
//! ```
//!
//! ## Exemple avec signal global
//!
//! ```rust,ignore
//! use hazard3_max4466::signals::MIC_SIGNAL;
//!
//! #[hazard3_executor::task]
//! async fn display_microphone() {
//!     loop {
//!         let data = MIC_SIGNAL.wait().await;
//!         defmt::info!("Amplitude: {}  Raw: {}", data.amplitude, data.raw);
//!     }
//! }
//! ```

#![no_std]
#![allow(async_fn_in_trait)]

pub mod driver;
pub mod signals;

#[cfg(feature = "filter-ema")]
pub mod filter_ema;

#[cfg(feature = "filter-median")]
pub mod filter_median;

pub use driver::Max4466;

/// Data published on [`signals::MIC_SIGNAL`].
#[derive(Clone, Copy)]
pub struct MicData {
    /// Raw ADC value (0–4095 for 12 bits).
    pub raw: u16,
    /// Peak-to-peak amplitude over the measurement window.
    pub amplitude: u16,
}
