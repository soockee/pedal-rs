//! Makes the effects callable from index.html. The browser runs this as WebAssembly.

use effects::Tremolo;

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
