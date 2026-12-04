// Copyright (C) 2026 Jorge Andre Castro

//! Sliding-window median filter for the `filter-median` feature.
//!
//! Retains the latest 5 ADC values and returns their median.
//! A window size of 5 provides a good compromise between latency and spike rejection.
//!
//! Fully `no_std`, with no dynamic allocation.

const WINDOW: usize = 5;

/// Median filter using a 5-sample sliding window.
pub struct MedianFilter {
    buf: [u16; WINDOW],
    pos: usize,
    count: usize,
}

impl MedianFilter {
    /// Creates an uninitialized median filter.
    pub const fn new() -> Self {
        Self {
            buf: [0u16; WINDOW],
            pos: 0,
            count: 0,
        }
    }

    /// Submits a new value and returns the current median.
    ///
    /// Until the window is full, the median is calculated
    /// from the available samples.
    pub fn update(&mut self, input: u16) -> u16 {
        self.buf[self.pos] = input;
        self.pos = (self.pos + 1) % WINDOW;
        if self.count < WINDOW {
            self.count += 1;
        }
        self.median()
    }

    /// Calculates the median of the latest `count` values.
    fn median(&self) -> u16 {
        let n = self.count;
        // Partial copy into a working array (insertion sort).
        let mut tmp = [0u16; WINDOW];
        tmp[..n].copy_from_slice(&self.buf[..n]);
        insertion_sort(&mut tmp[..n]);
        tmp[n / 2]
    }

    /// Resets the filter.
    pub fn reset(&mut self) {
        self.buf = [0u16; WINDOW];
        self.pos = 0;
        self.count = 0;
    }
}

impl Default for MedianFilter {
    fn default() -> Self {
        Self::new()
    }
}

/// In-place insertion sort: O(n²), but n ≤ 5, so it is well suited.
fn insertion_sort(arr: &mut [u16]) {
    let n = arr.len();
    for i in 1..n {
        let key = arr[i];
        let mut j = i;
        while j > 0 && arr[j - 1] > key {
            arr[j] = arr[j - 1];
            j -= 1;
        }
        arr[j] = key;
    }
}
