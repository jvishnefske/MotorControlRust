#![no_std]
#![no_main]

use defmt::*;
use embassy_executor::Spawner;
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_time::Timer;
use motor_control::blink::{Phase, PHASE_MS};
use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_stm32::init(Default::default());
    info!("Hello World!");

    let mut led1 = Output::new(p.PE0, Level::High, Speed::Low);
    let mut led2 = Output::new(p.PE1, Level::High, Speed::Low);

    let mut phase = Phase::FIRST;
    loop {
        info!("{=str}", phase.label());
        let levels = phase.levels();
        led1.set_level(Level::from(levels.led1_high));
        led2.set_level(Level::from(levels.led2_high));
        Timer::after_millis(PHASE_MS).await;
        phase = phase.next();
    }
}
