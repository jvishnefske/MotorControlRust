//! Hardware-free logic of the motor-control firmware.
//!
//! Everything here is plain `no_std` Rust with no peripheral access, so the
//! same code that runs on the STM32F407ZE is unit-tested on the host
//! (`make test`, `make coverage`).
#![no_std]

pub mod blink;
