//! Pedal firmware for an ESP32-WROOM-32 with a PCM1808 (input) and a PCM5102A (output).
//! The README has the wiring and the letters to send over the serial monitor.

mod button;

use std::f32::consts::TAU;
use std::io::Read;

use button::Button;
use effects::{Delay, Flanger, Tremolo, drive};
use esp_idf_svc::hal::delay::BLOCK;
use esp_idf_svc::hal::gpio::{Input, InputPin, Output, OutputPin, PinDriver, Pull};
use esp_idf_svc::hal::i2s::I2sDriver;
use esp_idf_svc::hal::i2s::config::{
    ClockSource, Config, DataBitWidth, SlotMode, StdClkConfig, StdConfig, StdGpioConfig,
    StdSlotConfig,
};
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::sys::{EspError, link_patches};

const SAMPLE_RATE: u32 = 48_000;
const FRAMES: usize = 64; // 1.3 ms per buffer
const FRAME_BYTES: usize = 8; // left and right, 4 bytes each
const FULL_SCALE: f32 = 2_147_483_648.0;

/// A button that turns one effect on and off, and the LED that shows it.
struct Switch {
    name: &'static str,
    pin: PinDriver<'static, Input>,
    led: PinDriver<'static, Output>,
    button: Button,
    on: bool,
}

impl Switch {
    fn new(
        name: &'static str,
        pin: impl InputPin + 'static,
        led: impl OutputPin + 'static,
    ) -> Result<Self, EspError> {
        Ok(Self {
            name,
            // The button connects the pin to GND, so a pressed button reads low.
            pin: PinDriver::input(pin, Pull::Up)?,
            led: PinDriver::output(led)?,
            button: Button::default(),
            on: false,
        })
    }

    fn update(&mut self) -> Result<(), EspError> {
        if self.button.pressed(self.pin.is_low()) {
            self.toggle()?;
        }
        Ok(())
    }

    fn toggle(&mut self) -> Result<(), EspError> {
        self.on = !self.on;
        self.led.set_level(self.on.into())?;
        self.report();
        Ok(())
    }

    /// pedal-desktop reads this line.
    fn report(&self) {
        println!("{} {}", self.name, if self.on { "on" } else { "off" });
    }

    /// `value` while the effect is on, otherwise 0, which leaves the sound unchanged.
    fn amount(&self, value: f32) -> f32 {
        if self.on { value } else { 0.0 }
    }
}

fn main() -> Result<(), EspError> {
    link_patches();
    let board = Peripherals::take()?;

    let config = StdConfig::new(
        Config::default()
            .dma_buffer_count(3)
            .frames_per_buffer(FRAMES as u32)
            .auto_clear(true), // silence instead of repeating old sound when late
        // The audio clock (APLL) is exact and low in jitter. The master clock is 256 x rate.
        StdClkConfig::from_sample_rate_hz(SAMPLE_RATE).clk_src(ClockSource::Apll),
        StdSlotConfig::philips_slot_default(DataBitWidth::Bits32, SlotMode::Stereo),
        StdGpioConfig::default(),
    );
    let pins = board.pins;
    let mut audio = I2sDriver::new_std_bidir(
        board.i2s0,
        &config,
        pins.gpio26,      // BCK
        pins.gpio33,      // data from the PCM1808
        pins.gpio22,      // data to the PCM5102A
        Some(pins.gpio0), // master clock for the PCM1808
        pins.gpio25,      // LRCK
    )?;
    audio.tx_enable()?;
    audio.rx_enable()?;

    // One line per effect: its button and its LED.
    let mut switches = [
        Switch::new("drive", pins.gpio32, pins.gpio23)?,
        Switch::new("tremolo", pins.gpio27, pins.gpio21)?,
        Switch::new("delay", pins.gpio14, pins.gpio19)?,
        Switch::new("flanger", pins.gpio13, pins.gpio18)?,
    ];
    let mut tremolo = Tremolo::new(4.0);
    let mut delay = Delay::new(440.0);
    let mut flanger = Flanger::new(0.25);

    println!("Ready. t = tone, p = play, m = mute, 1 to 4 = effects, ? = what is on");

    let mut buffer = [0u8; FRAMES * FRAME_BYTES];
    let mut mode = b'm';
    let mut phase = 0.0f32;
    let mut peak = 0.0f32;
    let mut frames = 0;

    loop {
        let mut key = [0u8];
        // Returns at once when no key was pressed.
        if let Ok(1) = std::io::stdin().read(&mut key) {
            match key[0] {
                b't' | b'p' | b'm' => {
                    mode = key[0];
                    println!("mode {}", mode as char);
                }
                number @ b'1'..=b'9' => {
                    if let Some(switch) = switches.get_mut(usize::from(number - b'1')) {
                        switch.toggle()?;
                    }
                }
                b'?' => switches.iter().for_each(Switch::report),
                _ => {}
            }
        }

        for switch in &mut switches {
            switch.update()?;
        }
        let amount = switches[0].amount(0.5);
        let tremolo_depth = switches[1].amount(0.8);
        let feedback = switches[2].amount(0.4);
        let flanger_depth = switches[3].amount(0.7);

        // The driver may return part of a buffer; keep reading until it is full.
        let mut filled = 0;
        while filled < buffer.len() {
            filled += audio.read(&mut buffer[filled..], BLOCK)?;
        }

        for frame in buffer.chunks_exact_mut(FRAME_BYTES) {
            let left = i32::from_le_bytes([frame[0], frame[1], frame[2], frame[3]]);
            let input = left as f32 / FULL_SCALE;
            peak = peak.max(input.abs());

            let output = match mode {
                b't' => {
                    phase = (phase + 440.0 / SAMPLE_RATE as f32).fract();
                    0.05 * (phase * TAU).sin()
                }
                b'p' => {
                    let driven = drive(input, amount);
                    let wobbling = tremolo.process(driven, tremolo_depth);
                    let echoing = delay.process(wobbling, feedback);
                    flanger.process(echoing, flanger_depth)
                }
                _ => 0.0,
            };

            // "as" stops at the largest value instead of overflowing.
            let bytes = ((output * FULL_SCALE) as i32).to_le_bytes();
            frame[..4].copy_from_slice(&bytes);
            frame[4..].copy_from_slice(&bytes);
        }

        audio.write_all(&buffer, BLOCK)?;

        // Input level once a second. 0 dB is the loudest the PCM1808 can measure.
        frames += FRAMES as u32;
        if frames >= SAMPLE_RATE {
            println!("input peak {:.0} dB", 20.0 * peak.max(1e-7).log10());
            peak = 0.0;
            frames = 0;
        }
    }
}
