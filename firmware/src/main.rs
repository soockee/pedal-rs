//! Pedal firmware for an ESP32-WROOM-32 with a PCM1808 (input) and a PCM5102A (output).
//! The README has the wiring and the letters to send over the serial monitor.

use std::f32::consts::TAU;
use std::io::Read;

use esp_idf_svc::hal::delay::BLOCK;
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

    println!("Ready. t = tone, p = passthrough, d = drive, m = mute");

    let mut buffer = [0u8; FRAMES * FRAME_BYTES];
    let mut mode = b'm';
    let mut phase = 0.0f32;
    let mut peak = 0.0f32;
    let mut frames = 0;

    loop {
        let mut key = [0u8];
        // Returns at once when no key was pressed.
        if let Ok(1) = std::io::stdin().read(&mut key)
            && matches!(key[0], b't' | b'p' | b'd' | b'm')
        {
            mode = key[0];
            println!("mode {}", mode as char);
        }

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
                b'p' => input,
                b'd' => effects::drive(input, 0.5),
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
