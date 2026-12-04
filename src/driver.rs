// Copyright (C) 2026 Jorge Andre Castro


//! Main `Max4466` driver.
//!
//! Uses hazard3 ADC types directly through generics constrained by the
//! `AdcReader` trait defined here, without a custom abstraction.

use hazard3_time::Timer;

#[cfg(feature = "filter-ema")]
use crate::filter_ema::EmaFilter;

#[cfg(feature = "filter-median")]
use crate::filter_median::MedianFilter;

/// Minimal abstract trait for asynchronously reading an ADC channel.
///
/// hazard3 does not yet provide an ADC trait in `embedded-hal-async`.
/// This module defines a minimal trait that users can implement for their HAL
/// (hazard3-rp, hazard3-stm32, etc.) in a few lines.
///
/// ## hazard3-rp implementation
///
/// ```rust,ignore
/// use hazard3_max4466::AdcReader;
/// use hazard3_rp::adc::{Adc, Async, Channel};
///
/// pub struct RpAdc<'d> {
///     adc: Adc<'d, Async>,
///     channel: Channel<'d>,
/// }
///
/// impl AdcReader for RpAdc<'_> {
///     async fn read(&mut self) -> u16 {
///         self.adc.read(&mut self.channel).await.unwrap_or(0)
///     }
/// }
/// ```
pub trait AdcReader {
    /// Reads a raw ADC value (typically 0–4095 for 12 bits).
    async fn read(&mut self) -> u16;
}

/// Driver for the MAX4466 microphone sensor.
///
/// Generic over `A: AdcReader` to remain compatible with every hazard3 HAL
/// without depending on a specific HAL crate.
pub struct Max4466<A: AdcReader> {
    adc: A,
    /// Zero point (DC offset) determined during calibration.
    zero_point: u16,

    #[cfg(feature = "filter-ema")]
    ema: EmaFilter,

    #[cfg(feature = "filter-median")]
    median: MedianFilter,
}

impl<A: AdcReader> Max4466<A> {
    /// Creates a new driver.
    ///
    /// `zero_point` is initialized to 2048 (the midpoint of a 12-bit range).
    /// Call [`calibrate`](Self::calibrate) to refine it.
    pub fn new(adc: A) -> Self {
        Self {
            adc,
            zero_point: 2048,

            #[cfg(feature = "filter-ema")]
            ema: EmaFilter::new(),

            #[cfg(feature = "filter-median")]
            median: MedianFilter::new(),
        }
    }

    /// Calibrates the zero point by averaging 128 readings spaced 500 µs apart.
    ///
    /// Call at startup while the microphone has no signal (silence).
    pub async fn calibrate(&mut self) {
        let mut sum: u32 = 0;
        for _ in 0..128 {
            sum += self.adc.read().await as u32;
            Timer::after_micros(500).await;
        }
        self.zero_point = (sum / 128) as u16;
    }

    /// Reads a raw ADC value without post-processing.
    pub async fn read_raw(&mut self) -> u16 {
        self.adc.read().await
    }

    /// Reads a filtered value.
    ///
    /// - With `filter-ema`: returns the EMA filter output.
    /// - With `filter-median`: returns the median filter output.
    /// - With neither feature: equivalent to [`read_raw`](Self::read_raw).
    ///
    /// If both features are enabled, EMA is applied first, then the median filter.
    pub async fn read_filtered(&mut self) -> u16 {
        let raw = self.adc.read().await;

        #[allow(unused_mut, unused_variables)]
        let mut value = raw;

        #[cfg(feature = "filter-ema")]
        {
            value = self.ema.update(value);
        }

        #[cfg(feature = "filter-median")]
        {
            value = self.median.update(value);
        }

        value
    }

    /// Measures the peak-to-peak amplitude over a `window_ms` millisecond window.
    ///
    /// Performs approximately 5 readings per millisecond (spaced 200 µs apart).
    /// Returns `max - min` from the readings.
    ///
    /// Automatically publishes the result on [`crate::signals::MIC_SIGNAL`].
    pub async fn read_amplitude(&mut self, window_ms: u32) -> u16 {
        let samples = window_ms * 5;
        let mut min = u16::MAX;
        let mut max = u16::MIN;

        for _ in 0..samples {
            let val = self.read_filtered().await;
            if val > max {
                max = val;
            }
            if val < min {
                min = val;
            }
            Timer::after_micros(200).await;
        }

        let amplitude = if max > min { max - min } else { 0 };

        // Publish to the global signal (always available).
        let raw = self.adc.read().await;
        crate::signals::MIC_SIGNAL.signal(crate::MicData { raw, amplitude });

        amplitude
    }

    /// Returns the current zero point (calibrated DC offset).
    pub fn zero_point(&self) -> u16 {
        self.zero_point
    }
}