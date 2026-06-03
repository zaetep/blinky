#![no_std]
#![no_main]

use defmt::*;
use embassy_executor::Spawner;
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_time::Timer;
use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::main]
async fn main(_spawner: Spawner) -> ! {
    let p = embassy_stm32::init(Default::default());

    let mut led = Output::new(p.PA5, Level::Low, Speed::Medium);

    loop {
        led.toggle();
        defmt::info!("toggle");
        Timer::after_millis(500).await;
    }
}