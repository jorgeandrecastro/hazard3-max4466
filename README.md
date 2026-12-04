# hazard3-max4466

[![Documentation](https://docs.rs/hazard3-max4466/badge.svg)](https://docs.rs/hazard3-max4466)
[![Crate](https://img.shields.io/crates/v/hazard3-max4466.svg)](https://crates.io/crates/hazard3-max4466)


Async `no_std` driver for the **MAX4466** microphone sensor, based on the hazard3 async project

# Version 0.2.0 of hazard3-max4466
was adopted to stabilize integration with the hazard3 ecosystem and reduce dependency conflicts. This update improves consistency with the project's other crates and makes the microphone driver more reliable in embedded environments.

```[dependencies]
hazard3-time = "0.5"
hazard3-sync = "0.3"
```

# Version 0.1.1 provides a ready-to-use example

## Features

| Feature          | Description                                        |
|------------------|----------------------------------------------------|
| *(default)*      | Raw ADC value, no filter                            |
| `filter-ema`     | EMA filter (exponential smoothing, configurable alpha) |
| `filter-median`  | Median filter (5-sample sliding window)             |

Both features can be enabled together.


## Usage

### Cargo.toml

```toml
# Raw value only
hazard3-max4466 = { version = "0.2" }

# With EMA filter
hazard3-max4466 = { version = "0.2", features = ["filter-ema"] }

# With median filter
hazard3-max4466 = { version = "0.2", features = ["filter-median"] }

# Both filters
hazard3-max4466 = { version = "0.2", features = ["filter-ema", "filter-median"] }
```

### Implementing the `AdcReader` trait (hazard3-rp example)

```rust
use hazard3_max4466::driver::AdcReader;
use hazard3_rp::adc::{Adc, Async, Channel};

pub struct RpAdc<'d> {
    adc: Adc<'d, Async>,
    channel: Channel<'d>,
}

impl AdcReader for RpAdc<'_> {
    async fn read(&mut self) -> u16 {
        self.adc.read(&mut self.channel).await.unwrap_or(0)
    }
}
```

### Complete example

```rust
use hazard3_executor::Spawner;
use hazard3_max4466::{Max4466, signals::MIC_SIGNAL};

#[hazard3_executor::task]
async fn micro_task(adc: RpAdc<'static>) {
    let mut mic = Max4466::new(adc);
    mic.calibrate().await;

    loop {
        let amplitude = mic.read_amplitude(50).await;
        defmt::info!("Amplitude: {}", amplitude);
    }
}

#[hazard3_executor::task]
async fn display_signal() {
    loop {
        let data = MIC_SIGNAL.wait().await;
        defmt::info!("raw={} amplitude={}", data.raw, data.amplitude);
    }
}
```


## Simple example

```rust
use hazard3_executor::Spawner;
use hazard3_max4466::{Max4466, signals::MIC_SIGNAL};
use hazard3_max4466::driver::AdcReader;

#[hazard3_executor::task]
async fn audio_task(mut adc: impl AdcReader) {
    let mut mic = Max4466::new(adc);
    mic.calibrate().await;

    loop {
        let amplitude = mic.read_amplitude(50).await;
        defmt::info!("Amplitude: {}", amplitude);
        Timer::after_millis(100).await;
    }
}

#[hazard3_executor::task]
async fn signal_handler() {
    loop {
        let data = MIC_SIGNAL.wait().await;
        defmt::info!("Raw: {}, Amplitude: {}", data.raw, data.amplitude);
    }
}
```

## License

GPL-2.0-or-later