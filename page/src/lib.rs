//! Makes the effects callable from index.html. The browser runs this as WebAssembly.

use effects::{Delay, Flanger, Tremolo};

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
    Box::new(Flanger::new(rate_hz))
}

#[unsafe(no_mangle)]
pub extern "C" fn flanger_process(flanger: &mut Flanger, sample: f32, depth: f32) -> f32 {
    flanger.process(sample, depth)
}

#[unsafe(no_mangle)]
pub extern "C" fn flanger_free(_: Box<Flanger>) {}
