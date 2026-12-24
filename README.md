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
| `p` | Plays the input through the effects that are on |
| `m` | Mute, the state after power-on |
| `1` to `4` | Turns drive, tremolo, delay or flanger on and off, like its button |
| `?` | Prints which effects are on |

It prints the input level once a second. `-140 dB` is silence.

## VS Code

VS Code runs on Windows, while Rust and its extensions run in the container.

1. Run `esp32.ps1 test` once, so the container image exists.
2. Install the extension [Dev Containers](https://marketplace.visualstudio.com/items?itemName=ms-vscode-remote.remote-containers).
3. In the VS Code settings, search for `dev.containers.dockerPath` and set it to `podman`.
4. Open this folder, press F1 and choose **Dev Containers: Reopen in Container**.

rust-analyzer needs a few minutes the first time, because it compiles ESP-IDF once for itself. If opening hangs at "Starting container" for more than a minute, close the window and reopen the folder in the container: the second try finds the container already running.

To run tests, click **Run Test** above a test, or open the Testing panel (flask icon) and run `effects`. Do not use "run all" there: it also tries to test the firmware, which only runs on the ESP32. **Debug** above a test stops at your breakpoints.

Flash and monitor from a PowerShell window on Windows, because the container cannot reach the USB port.

## Learning Rust: the exercises

The effects are in [effects/src/lib.rs](effects/src/lib.rs) and are written as exercises. The tests describe what each one must do. The words used in the code are explained in the [glossary](GLOSSARY.md).

1. **Drive**: done.
2. **Tremolo**: done.
3. **Delay**: done.
4. **Flanger**: done.

[firmware/src/main.rs](firmware/src/main.rs) runs them one after the other, in this order.

## See what the effects do

**https://soockee.github.io/pedal-rs/** shows each effect's sound wave, with sliders for its inputs. The page runs the real code from `effects`, and every push to `main` publishes it again.

To see your changes before pushing, run this in the VS Code terminal, inside the container:

```bash
bash /project/page/build.sh live
```

Then open http://localhost:7878. After changing an effect, stop it with Ctrl+C, run it again and reload the page.

## Electronics

Unplug USB before changing wires.

### Buttons and LEDs

Each effect has a button that turns it on and off, and an LED that is lit while it is on. They work without the audio modules, and they also switch the effects in [pedal-desktop](https://github.com/soockee/pedal-desktop).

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
