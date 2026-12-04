// Copyright (C) 2026 Jorge Andre Castro

//! EMA (Exponential Moving Average) filter for the `filter-ema` feature.
//!
//! Smooths the ADC signal by applying:
//!
//! ```text
//! output = alpha * input + (1 - alpha) * previous_output
//! ```
//!
//! `alpha` is encoded as a Q8 fixed-point value (0–255) to avoid `f32` in `no_std`.
//! Default value: 32 ≈ 0.125 (strong smoothing, suitable for low-frequency audio).

/// EMA filter using Q8 fixed-point arithmetic.
pub struct EmaFilter {
    /// Alpha coefficient in Q8: alpha_real = alpha_q8 / 256.
    alpha_q8: u16,
    /// Q8 accumulator (filtered value × 256).
    acc: u32,
    /// Indicates whether the filter has received at least one value.
    initialized: bool,
}

impl EmaFilter {
    /// Creates an EMA filter with the default alpha (32/256 ≈ 0.125).
    pub const fn new() -> Self {
        Self {
            alpha_q8: 32,
            acc: 0,
            initialized: false,
        }
    }

    /// Creates an EMA filter with a custom alpha.
    ///
    /// `alpha_q8` ∈ [1, 255] :
    /// - 255 → no smoothing (output = input)
    /// - 1   → maximum smoothing (very slow response)
    pub const fn with_alpha(alpha_q8: u16) -> Self {
        Self {
            alpha_q8,
            acc: 0,
            initialized: false,
        }
    }

    /// Submits a new value and returns the filtered output.
    pub fn update(&mut self, input: u16) -> u16 {
        let input_q8 = (input as u32) << 8;

        if !self.initialized {
            self.acc = input_q8;
            self.initialized = true;
        } else {
            // acc = alpha * input_q8 + (256 - alpha) * acc (Q8*Q8 = Q16, /256 → Q8)
            let alpha = self.alpha_q8 as u32;
            self.acc = (alpha * input_q8 + (256 - alpha) * self.acc) >> 8;
        }

        // Return an integer value (rounded)
        ((self.acc + 128) >> 8) as u16
    }

    /// Resets the filter (the next `update` starts from the raw value).
    pub fn reset(&mut self) {
        self.initialized = false;
        self.acc = 0;
    }
}

impl Default for EmaFilter {
    fn default() -> Self {
        Self::new()
    }
}
