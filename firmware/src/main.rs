//! Pedal firmware for an ESP32-WROOM-32 with a PCM1808 (input) and a PCM5102A (output).
//! The README has the wiring and the letters to send over the serial monitor.

mod button;

use std::f32::consts::TAU;
use std::io::Read;

use button::{Button, Press};
use effects::{
    Board, Controls, Pluck, Rig, SONGS, Settings, settings_from_line, settings_line,
    song_and_section, storage_key,
};
use esp_idf_svc::hal::adc::attenuation::DB_12;
use esp_idf_svc::hal::adc::oneshot::config::AdcChannelConfig;
use esp_idf_svc::hal::adc::oneshot::{AdcChannelDriver, AdcDriver};
use esp_idf_svc::hal::delay::BLOCK;
use esp_idf_svc::hal::gpio::{Input, InputPin, Output, OutputPin, PinDriver, Pull};
use esp_idf_svc::hal::i2s::I2sDriver;
use esp_idf_svc::hal::i2s::config::{
    ClockSource, Config, DataBitWidth, SlotMode, StdClkConfig, StdConfig, StdGpioConfig,
    StdSlotConfig,
};
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::nvs::{EspDefaultNvsPartition, EspNvs, NvsDefault};
use esp_idf_svc::sys::{EspError, esp_timer_get_time, link_patches};

const SAMPLE_RATE: u32 = 48_000;
const FRAMES: usize = 64; // 1.3 ms per buffer
const FRAME_BYTES: usize = 8; // left and right, 4 bytes each
const FULL_SCALE: f32 = 2_147_483_648.0;
/// How long one buffer lasts, in microseconds. The effects must be faster than that.
const BUFFER_TIME: f32 = FRAMES as f32 * 1e6 / SAMPLE_RATE as f32;
/// How many buffers the LEDs show the number of a new song: 1.5 s.
const SHOW_SONG: u32 = 1125;

/// A button and the LED next to it.
struct Switch {
    pin: PinDriver<'static, Input>,
    led: PinDriver<'static, Output>,
    button: Button,
}

impl Switch {
    fn new(pin: impl InputPin + 'static, led: impl OutputPin + 'static) -> Result<Self, EspError> {
        Ok(Self {
            // The button connects the pin to GND, so a pressed button reads low.
            pin: PinDriver::input(pin, Pull::Up)?,
            led: PinDriver::output(led)?,
            button: Button::default(),
        })
    }
}

/// The sections that were changed in pedal-desktop, and what the knobs and the rocker control.
/// They stay when the power is off.
struct Storage(EspNvs<NvsDefault>);

impl Storage {
    /// The settings of a section: the changed ones if there are any, otherwise the original.
    fn load(&self, song: usize, section: usize) -> Settings {
        let mut text = [0; 1500];
        match self.0.get_str(&storage_key(song, section), &mut text) {
            Ok(Some(line)) => settings_from_line(line),
            _ => SONGS[song].sections[section].settings(),
        }
    }

    fn load_controls(&self) -> Controls {
        let mut controls = Controls::default();
        let mut text = [0; 200];
        if let Ok(Some(line)) = self.0.get_str("controls", &mut text) {
            controls.listen(line);
        }
        controls
    }

    fn save_controls(&self, controls: &Controls) {
        match self.0.set_str("controls", &controls.line()) {
            Ok(()) => println!("controls: {}", controls.line()),
            Err(error) => println!("controls are not saved: {error}"),
        }
    }

    /// "save 3 1 fuzz 0.4 ..." stores a section, "reset 3 1" brings the original back.
    /// Returns what to answer.
    fn command(&self, line: &str) -> Option<String> {
        let (command, rest) = line.split_once(' ')?;
        let (song, section, settings) = song_and_section(rest)?;
        let key = storage_key(song, section);
        let result = match command {
            "save" => {
                let line = settings_line(&settings_from_line(settings));
                let mut stored = [0; 1500];
                // The flash wears out with every write, so skip what is already there.
                if self.0.get_str(&key, &mut stored).ok().flatten() == Some(line.as_str()) {
                    Ok(())
                } else {
                    self.0.set_str(&key, &line)
                }
            }
            "reset" => self.0.remove(&key).map(|_| ()),
            _ => return None,
        };
        Some(match result {
            Ok(()) => format!("stored {song} {section}"),
            Err(error) => format!("not stored {song} {section}: {error}"),
        })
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

    // From left to right on the breadboard: a button and its LED.
    let mut switches = [
        Switch::new(pins.gpio32, pins.gpio23)?,
        Switch::new(pins.gpio27, pins.gpio21)?,
        Switch::new(pins.gpio14, pins.gpio19)?,
        Switch::new(pins.gpio13, pins.gpio18)?,
    ];
    // One reading at a time, because the ESP32 can only read all the time through the I2S
    // that the sound needs.
    let adc = AdcDriver::new(board.adc1)?;
    let up_to_3_volts = AdcChannelConfig {
        attenuation: DB_12,
        ..Default::default()
    };
    let mut knob1 = AdcChannelDriver::new(&adc, pins.gpio34, &up_to_3_volts)?;
    let mut knob2 = AdcChannelDriver::new(&adc, pins.gpio35, &up_to_3_volts)?;
    let mut knob3 = AdcChannelDriver::new(&adc, pins.gpio39, &up_to_3_volts)?;
    let mut rocker = AdcChannelDriver::new(&adc, pins.gpio36, &up_to_3_volts)?;

    let storage = Storage(EspNvs::new(EspDefaultNvsPartition::take()?, "songs", true)?);
    let mut board = Board::default();
    let mut section = storage.load(0, 0);
    let mut controls = storage.load_controls();
    let mut rig = Box::new(Rig::new(SAMPLE_RATE as f32));
    let mut string = Pluck::new();
    let mut show_song = 0;

    println!(
        "Ready. 1 to 4 = buttons, b and n = last and next song, ? = what is on, t = tone, s = string, p = play, m = mute, r = readings, c = calibrate the rocker"
    );

    let mut buffer = [0u8; FRAMES * FRAME_BYTES];
    let mut sound = [0.0f32; FRAMES];
    let mut line: Option<Vec<u8>> = None;
    let mut mode = b'p';
    let mut phase = 0.0f32;
    let mut peak = 0.0f32;
    let mut frames = 0;
    let mut show_readings = false;
    let mut next_pot = 0;
    let (mut busy, mut longest) = (0, 0);

    loop {
        let before = board;
        let mut storage_changed = false;

        let mut keys = [0u8; 64];
        // Returns at once when no key was pressed.
        let count = std::io::stdin().read(&mut keys).unwrap_or(0);
        for &key in &keys[..count] {
            // A command from pedal-desktop starts with ":" and ends with the line.
            if let Some(command) = &mut line {
                if key != b'\n' && key != b'\r' {
                    if command.len() < 1500 {
                        command.push(key);
                    }
                    continue;
                }
                let command = String::from_utf8_lossy(command).into_owned();
                line = None;
                if let Some(answer) = storage.command(&command) {
                    println!("{answer}");
                    storage_changed = true;
                } else if let Some(change) = command.strip_prefix("control ") {
                    if controls.listen(change) {
                        storage.save_controls(&controls);
                    } else {
                        println!("unknown control or parameter");
                    }
                } else if !board.listen(&command) {
                    println!("unknown command");
                }
                continue;
            }
            match key {
                b':' => line = Some(Vec::new()),
                b't' | b's' | b'p' | b'm' => {
                    mode = key;
                    println!("mode {}", mode as char);
                }
                b'1'..=b'4' => {
                    board.press(usize::from(key - b'1'));
                }
                b'b' => {
                    board.choose((board.song + SONGS.len() - 1) % SONGS.len(), 0);
                }
                b'n' => {
                    board.choose((board.song + 1) % SONGS.len(), 0);
                }
                b'?' => print!("{}", board.report()),
                b'r' => show_readings = !show_readings,
                b'c' if controls.calibrate() => {
                    println!("now press the toe down slowly, until it clicks");
                }
                b'c' => println!("no rocker, or its toe switch is pressed"),
                _ => {}
            }
        }

        for (number, switch) in switches.iter_mut().enumerate() {
            match switch.button.pressed(switch.pin.is_low()) {
                Some(Press::Down) => board.press(number),
                Some(Press::Held) => board.hold(number),
                None => false,
            };
        }

        if board != before {
            print!("{}", board.report());
            if board.song != before.song {
                show_song = SHOW_SONG;
            }
        }
        if storage_changed || (board.song, board.section) != (before.song, before.section) {
            section = storage.load(board.song, board.section);
            controls.release();
        }
        show_song = u32::saturating_sub(show_song, 1);
        let lights = if show_song > 0 {
            board.song_lights()
        } else {
            board.lights()
        };
        for (switch, light) in switches.iter_mut().zip(lights) {
            switch.led.set_level(light.into())?;
        }

        // The driver may return part of a buffer; keep reading until it is full.
        let mut filled = 0;
        while filled < buffer.len() {
            filled += audio.read(&mut buffer[filled..], BLOCK)?;
        }

        // SAFETY: only reads a clock.
        let start = unsafe { esp_timer_get_time() };
        // Only one per buffer, to keep it short. So each one is read 187 times per second.
        let reading = match next_pot {
            0 => knob1.read_raw(),
            1 => knob2.read_raw(),
            2 => knob3.read_raw(),
            _ => rocker.read_raw(),
        };
        if let Ok(reading) = reading {
            match controls.read(next_pot, reading, &mut section) {
                Some(true) => storage.save_controls(&controls),
                Some(false) => println!("the rocker moved too little, nothing has changed"),
                None => {}
            }
        }
        next_pot = (next_pot + 1) % 4;
        let settings = board.apply(controls.apply(section));

        for (sample, frame) in sound.iter_mut().zip(buffer.chunks_exact(FRAME_BYTES)) {
            let left = i32::from_le_bytes([frame[0], frame[1], frame[2], frame[3]]);
            *sample = left as f32 / FULL_SCALE;
            peak = peak.max(sample.abs());
        }
        match mode {
            b't' => sound.fill_with(|| {
                phase = (phase + 440.0 / SAMPLE_RATE as f32).fract();
                0.05 * (phase * TAU).sin()
            }),
            b's' => {
                sound.fill_with(|| string.next_sample());
                rig.process(&mut sound, &settings);
            }
            b'p' => rig.process(&mut sound, &settings),
            _ => sound.fill(0.0),
        }
        for (frame, sample) in buffer.chunks_exact_mut(FRAME_BYTES).zip(&sound) {
            // "as" stops at the largest value instead of overflowing.
            let bytes = ((sample * FULL_SCALE) as i32).to_le_bytes();
            frame[..4].copy_from_slice(&bytes);
            frame[4..].copy_from_slice(&bytes);
        }
        let time = unsafe { esp_timer_get_time() } - start;
        busy += time;
        longest = longest.max(time);

        audio.write_all(&buffer, BLOCK)?;

        // Five times a second, and never together with the line below: the serial port takes only
        // 128 letters at once, and more would hold up the sound.
        if show_readings && frames as usize / FRAMES % 150 == 75 {
            println!("{}", controls.readings());
        }

        // Once a second: the input level, where 0 dB is the loudest the PCM1808 can measure,
        // and how much of the time the effects need. Above 100 % the sound has gaps.
        frames += FRAMES as u32;
        if frames >= SAMPLE_RATE {
            string.pluck();
            println!(
                "input peak {:.0} dB, busy {:.0} %, longest {:.0} %",
                20.0 * peak.max(1e-7).log10(),
                busy as f32 / 1e6 * 100.0,
                longest as f32 / BUFFER_TIME * 100.0,
            );
            (peak, frames, busy, longest) = (0.0, 0, 0, 0);
        }
    }
}
