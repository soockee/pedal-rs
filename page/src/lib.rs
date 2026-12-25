//! Makes the effects callable from index.html. The browser runs this as WebAssembly.

use effects::{Delay, Flanger, Rig, Settings, Tremolo};
use songs::SONGS;

#[unsafe(no_mangle)]
pub extern "C" fn drive(sample: f32, amount: f32) -> f32 {
    effects::drive(sample, amount)
}

#[unsafe(no_mangle)]
pub extern "C" fn tremolo_new(rate_hz: f32) -> Box<Tremolo> {
    Box::new(Tremolo::new(rate_hz))
}

#[unsafe(no_mangle)]
pub extern "C" fn tremolo_process(tremolo: &mut Tremolo, sample: f32, depth: f32) -> f32 {
    tremolo.process(sample, depth)
}

/// Taking the box and doing nothing with it frees the memory.
#[unsafe(no_mangle)]
pub extern "C" fn tremolo_free(_: Box<Tremolo>) {}

#[unsafe(no_mangle)]
pub extern "C" fn delay_new(milliseconds: f32) -> Box<Delay> {
    Box::new(Delay::new(milliseconds))
}

#[unsafe(no_mangle)]
pub extern "C" fn delay_process(delay: &mut Delay, sample: f32, feedback: f32) -> f32 {
    delay.process(sample, feedback)
}

#[unsafe(no_mangle)]
pub extern "C" fn delay_free(_: Box<Delay>) {}

#[unsafe(no_mangle)]
pub extern "C" fn flanger_new(rate_hz: f32) -> Box<Flanger> {
    Box::new(Flanger::new(rate_hz, 1.0, 5.0))
}

#[unsafe(no_mangle)]
pub extern "C" fn flanger_process(flanger: &mut Flanger, sample: f32, depth: f32) -> f32 {
    flanger.process(sample, depth, 0.0)
}

#[unsafe(no_mangle)]
pub extern "C" fn flanger_free(_: Box<Flanger>) {}

/// Plays the sound that starts at `samples` through one section of a song.
///
/// # Safety
/// The place and the length must come from the same `sound_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn song_play(samples: *mut f32, length: usize, song: usize, section: usize) {
    let samples = unsafe { std::slice::from_raw_parts_mut(samples, length) };
    play(samples, &SONGS[song].sections[section].settings());
}

/// Plays the sound that starts at `samples` through the rig, with the knobs from a text like
/// "fuzz 0.35", one per line.
///
/// # Safety
/// Both places must come from `sound_new` and have room for the given lengths.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rig_play(
    samples: *mut f32,
    length: usize,
    knobs: *const u8,
    knobs_length: usize,
) {
    let samples = unsafe { std::slice::from_raw_parts_mut(samples, length) };
    let knobs = unsafe { std::slice::from_raw_parts(knobs, knobs_length) };
    play(
        samples,
        &Settings::from_text(&String::from_utf8_lossy(knobs)),
    );
}

fn play(samples: &mut [f32], settings: &Settings) {
    let mut rig = Rig::new(48_000.0);
    rig.jump_to(settings);
    rig.process(samples, settings);
}

/// Room for a sound. Belongs to the page until it calls `sound_free`.
#[unsafe(no_mangle)]
pub extern "C" fn sound_new(length: usize) -> *mut f32 {
    Box::into_raw(vec![0.0f32; length].into_boxed_slice()).cast()
}

/// # Safety
/// The place and the length must come from the same `sound_new`, and only once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sound_free(samples: *mut f32, length: usize) {
    drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(samples, length)) });
}

/// One line per song: its name, what is known about it, and then for each section its name
/// and its effects, all separated by tabs. Ends with a zero.
#[unsafe(no_mangle)]
pub extern "C" fn songs_text() -> *mut u8 {
    let mut text = String::new();
    for song in SONGS {
        text += &format!("{}\t{}", song.name, song.about);
        for section in song.sections {
            let used = section.settings().used().join(" → ");
            text += &format!("\t{}\t{used}", section.name);
        }
        text += "\n";
    }
    text.push('\0');
    text.leak().as_mut_ptr() // the page asks only once
}
