# pedal-rs

Firmware for a bass pedal, in Rust, for an ESP32-WROOM-32 with a PCM1808 (input) and a PCM5102A (output). It keeps one sound and plays it without a computer. Which sound, for example one of a song by Tool, you choose in [pedal-desktop](https://github.com/soockee/pedal-desktop).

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
| `p` | Plays the input through the effects, the state after power-on |
| `s` | Plays a built-in string through the effects, once a second. Needs only the PCM5102A |
| `t` | Plays a quiet 440 Hz tone. Needs only the PCM5102A |
| `m` | Mute |
| `1` to `4` | The same as the four buttons, see below |
| `r` | Shows the readings of the [knobs and the rocker](#knobs-and-rocker) five times a second. Press it again to stop |
| `c` | Calibrates the rocker |
| `?` | Prints which effects are on |

It prints the input level once a second, where `-140 dB` is silence, and how busy the chip is. The effects have to be ready before the next buffer, so `longest` must stay below 100 %.

## The sound

The pedal keeps one sound: the position of every knob in [rig.rs](effects/src/rig.rs). The four buttons turn its drive, tremolo, delay and flanger on and off. A new pedal starts with a neutral sound and all four off.

Put another sound on it with the button **Put this sound on the board** in [pedal-desktop](https://github.com/soockee/pedal-desktop). The effects that it uses are then on, and the pedal remembers it when the power is off. Without the app, send `:sound` and some knobs in the monitor, for example `:sound fuzz 0.4 delay_level 0.5`. The other knobs go to their defaults.

The pedal does not know any songs. Their sounds are in [songs](songs/src/lib.rs), for the desktop app and the web page. Interviews and gear lists tell which effects are used in which song, but almost never how the knobs stand. A few sounds are measured on the recordings, and the text of each song says which. The rest are starting points.

## VS Code

VS Code runs on Windows, while Rust and its extensions run in the container.

1. Run `esp32.ps1 test` once, so the container image exists.
2. Install the extension [Dev Containers](https://marketplace.visualstudio.com/items?itemName=ms-vscode-remote.remote-containers).
3. In the VS Code settings, search for `dev.containers.dockerPath` and set it to `podman`.
4. Open this folder, press F1 and choose **Dev Containers: Reopen in Container**.

rust-analyzer needs a few minutes the first time, because it compiles ESP-IDF once for itself. If opening hangs at "Starting container" for more than a minute, close the window and reopen the folder in the container: the second try finds the container already running.

To run tests, click **Run Test** above a test, or open the Testing panel (flask icon) and run `effects`, `board` or `songs`. Do not use "run all" there: it also tries to test the firmware, which only runs on the ESP32. **Debug** above a test stops at your breakpoints.

Flash and monitor from a PowerShell window on Windows, because the container cannot reach the USB port.

## Effects

```text
bass - compressor - tone filter - equalizer -+- clean amp -------------------------------------------+- level
                                             +- tremolo - octave - chorus - flanger - drive - delay -+
```

They are in the crate [effects](effects/src), which also runs in the desktop app and on the web page:

| File | What is in it |
|---|---|
| [lib.rs](effects/src/lib.rs) | The basic effects: drive, tremolo, delay, flanger (also used as the chorus) and filter |
| [compressor.rs](effects/src/compressor.rs) | The compressor: notes ring longer and are equally loud |
| [amp.rs](effects/src/amp.rs) | The distorted amp with its speaker, and the gate |
| [echo.rs](effects/src/echo.rs) | The delay of the rig: its time can change while playing |
| [room.rs](effects/src/room.rs) | The small room around both amps |
| [pitch.rs](effects/src/pitch.rs) | The octave and the fifth, for one note at a time |
| [rig.rs](effects/src/rig.rs) | All of them together, and the knobs |

The effects know nothing about the pedal or about songs. Those have crates of their own:

| File | What is in it |
|---|---|
| [board: buttons.rs](board/src/buttons.rs) | The sound on the pedal, what the buttons do, and how the pedal and the computer talk |
| [board: controls.rs](board/src/controls.rs) | The knobs and the rocker: taking over, calibration and toe switch |
| [songs](songs/src/lib.rs) | The songs and their sections: only which knob stands where |

The words used in the code are explained in the [glossary](GLOSSARY.md).

## See what the effects do

**https://soockee.github.io/pedal-rs/** shows what each effect does to the sound, with sliders for its inputs. A part of its own at the end plays the Tool songs with a bass string. The page runs the real code from `effects`, and every push to `main` publishes it again.

To see your changes before pushing, run this in the VS Code terminal, inside the container:

```bash
bash /project/page/build.sh live
```

Then open http://localhost:7878. After changing an effect, stop it with Ctrl+C, run it again and reload the page.

## Electronics

Unplug USB before changing wires.

### Buttons and LEDs

The four buttons switch the effects of [the sound](#the-sound), and the LEDs show what is on. They work without the audio modules, and they also control [pedal-desktop](https://github.com/soockee/pedal-desktop).

![Breadboard with four buttons, four LEDs and four resistors](page/breadboard.svg)

You need four push buttons, four LEDs, four 220 Ω resistors and jumper wires. The drawing shows the breadboard with row `a` at the top and column 1 on the right. Other columns work too, as long as the parts of one effect stay lined up.

| Effect | Button | LED | Colour |
|---|---|---|---|
| Drive | GPIO 32 | GPIO 23 | yellow (orange in the app) |
| Tremolo | GPIO 27 | GPIO 21 | green |
| Delay | GPIO 14 | GPIO 19 | blue |
| Flanger | GPIO 13 | GPIO 18 | red |
| free for more | GPIO 4 | GPIO 17, 16 | |

- Button: GPIO → button → GND, across the middle gap. No resistor, the ESP32 has one inside.
- LED: GPIO → long leg, short leg → 220 Ω resistor → GND. Never leave out the resistor. An LED that stays dark while its effect is on is usually the wrong way round.
- On some terminal boards, the `GND` terminal beside `5V` is really the ESP32's `CMD` pin. Do not use it: the board will not start.

### Knobs and rocker

Four potentiometers with 10 kΩ, linear. Without them the pedal works as before: the knobs are switched off at first, and the rocker waits for its calibration.

| Potentiometer | Middle contact | Outer contacts |
|---|---|---|
| Knob 1 | GPIO 34 | 3V3 and GND |
| Knob 2 | GPIO 35 | 3V3 and GND |
| Knob 3 | GPIO 39 (`VN` or `SN` on some boards) | 3V3 and GND |
| Rocker | GPIO 36 (`VP` or `SP` on some boards) | 3V3 through a resistor of 220 to 470 Ω, and GND |

- Never connect them to 5V: that destroys the pins.
- If a knob works the wrong way round, swap its outer contacts. For the rocker it does not matter.
- The toe switch connects the middle contact of the rocker to the outer one with the resistor. Without the resistor, it can short 3V3 to GND.
- If the rocker has a plug, also put a resistor of 47 to 100 kΩ between GPIO 36 and GND. Only then does the pedal notice that the rocker is not plugged in.

**Test the parts on the breadboard.** Start the monitor and press `r`:

```text
knob1 2048 off, knob2 17 off, knob3 4095 off, rocker 1800 not calibrated
```

Each number must follow its potentiometer from 0 to 4095 and rest when you let go, give or take 30. A number that jumps around belongs to a pin with nothing connected. While the toe switch is pressed, it says `toe pressed`. Without the gear, a potentiometer turned far up looks like a pressed toe switch too: as a rocker, use only its middle part.

**Switch the knobs on** when they are connected. Type this in the monitor and press Enter. You will not see what you type, only the answer:

```text
:control knob1 master knob2 fuzz knob3 middle
```

- `master` is the volume of the whole pedal. It works at once with every sound, from silent up to the volume that belongs to the sound.
- `fuzz` and `middle` are values of the sound. After power-on and with a new sound, such a knob does nothing (`waits`) until you turn it past the stored value, and then it takes over (`on`). What you turn is not stored: after the next power-on, the stored values are there again.

These three are only a suggestion. Instead of `fuzz` and `middle` you can choose every parameter in the list at the top of [rig.rs](effects/src/rig.rs), by its name in the first quotation marks. `off` switches a knob off, also a single one: `:control knob2 off`. Do that when a potentiometer is missing, because its pin reads anything. The pedal remembers all this when the power is off.

**Calibrate the rocker** once. Put the heel down, press `c` in the monitor, then press the toe down slowly until it clicks. After that, the toe switch turns the rocker on and off:

- On: the rocker decides. At first that is `cutoff`, a wah: low at the heel, high at the toe. A sound with little resonance gets more of it meanwhile, otherwise you would hardly hear the wah. How much is `WAH_RESONANCE` in [controls.rs](board/src/controls.rs). To choose something else, for example a volume pedal: `:control rocker master`.
- Off, as after power-on: the stored value of the sound counts.

While you move a knob or the rocker, watch `longest` in the monitor: it must stay below 100 %.

### Audio modules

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
