// Copyright (C) 2026 Jorge Andre Castro

//! Global signal carrying the latest measurement published by [`crate::Max4466::read_amplitude`].
//!
//! ## Usage
//!
//! The [`MIC_SIGNAL`] signal is a "last-value" channel: only the latest
//! measurement is retained. If no one consumes the data between two
//! readings, the previous value is overwritten.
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

use crate::MicData;
use hazard3_sync::{blocking_mutex::raw::CriticalSectionRawMutex, signal::Signal};

/// Global signal carrying the latest measurement published by [`crate::Max4466`].
///
/// Uses a critical-section mutex (`CriticalSectionRawMutex`),
/// compatible with bare-metal `no_std`.
///
/// # Behavior
///
/// - `signal()` publishes a new measurement (overwriting the previous one if unread)
/// - `wait()` waits asynchronously for the next available measurement
pub static MIC_SIGNAL: Signal<CriticalSectionRawMutex, MicData> = Signal::new();
