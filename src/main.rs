#![no_std]
#![no_main]

use panic_halt as _;
use attiny_hal::prelude::*;

/*
 * ATtiny85
 * to flash with PGM-11801
 *  cargo +nightly run -Z build-std=core --release
 */

#[attiny_hal::entry]
fn main() -> ! {
    let dp = attiny_hal::Peripherals::take().unwrap();
    let pins = attiny_hal::pins!(dp); // Do not use dp.PORTB

    // PB4 is Physical Pin 3
    let mut led = pins.pb4.into_output();

    // Use a simple delay
    // Note: If your chip is factory-new, change MHz8 to MHz1
    let mut delay = attiny_hal::delay::Delay::<attiny_hal::clock::MHz1>::new();

    loop {
        led.toggle();
        delay.delay_ms(2000u16);
    }
}
