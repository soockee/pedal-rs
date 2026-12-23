# pedal-rs

Firmware for a guitar pedal, in Rust, for an ESP32-WROOM-32 with a PCM1808 (input) and a PCM5102A (output).

## Start

Clone this repository and [esp32-rust-dev](https://github.com/soockee/esp32-rust-dev) next to each other, then run in this folder:

```powershell
../esp32-rust-dev/esp32.ps1 test
../esp32-rust-dev/esp32.ps1 flash
../esp32-rust-dev/esp32.ps1 monitor
```

In the monitor, press one letter:

| Letter | What it does |
|---|---|
| `t` | Plays a quiet 440 Hz tone. Needs only the PCM5102A |
| `p` | Plays the input unchanged |
| `d` | Plays the input through the drive |
| `m` | Mute, the state after power-on |

It prints the input level once a second. `-140 dB` is silence.

## Learning Rust: the exercises

The effects are in [effects/src/lib.rs](effects/src/lib.rs) and are written as exercises. The tests describe what each one must do.

1. **Drive** (start here): `esp32.ps1 test` shows one failing test. Change `drive` until all of them pass.
2. Tremolo
3. Delay
4. A chain of all three

## Wiring

Unplug USB before changing wires.

| ESP32 | PCM1808 | PCM5102A |
|---|---|---|
| GPIO 0 | SCK | |
| GPIO 26 | BCK | BCK |
| GPIO 25 | LRC | LCK |
| GPIO 33 | OUT | |
| GPIO 22 | | DIN |
| 5V | +5V | VIN |
| 3V3 | 3.3 | XSMT |
| GND | GND, MD0, MD1, FMY | GND, SCK, FLT, DEMP, FMT |

If flashing fails, unplug the wire on GPIO 0: the ESP32 also uses that pin to enter upload mode.
