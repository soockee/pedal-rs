# Glossary

The words used in [effects](effects/src), [board](board/src) and [songs](songs/src). A new effect should use the same ones.

## Sound

| Word | Meaning |
|---|---|
| `sample` | One value of the sound coming in, from -1.0 to 1.0. There are 48,000 per second. |
| `output` | The value going out, also from -1.0 to 1.0. |
| `echo` | Delay: the sound read back from the buffer. It also contains the earlier echoes. |
| `copy` | Flanger: the sound from a moment ago. Without `feedback` it is the plain sound. |
| `wet` | The sound with effects. The plain one is called dry. |

## Knobs

| Word | Meaning |
|---|---|
| `amount` | Drive: how strongly the sound is distorted. |
| `depth` | Tremolo and flanger: how strong the effect is. |
| `feedback` | Delay: how much of the output goes back into the buffer, and so how slowly the echoes fade. Flanger: how much of the copy goes back, which makes it sing. |
| `level` | How loud the echoes or the shifted notes are next to the plain sound. |
| `gain` | How many times louder the sound gets before the distortion. The knob for it is called fuzz. |
| `bite_hz` | Amp: the highest tones the speaker lets through. |
| `Deep` | More of the lowest notes, below about 110 Hz. |
| `Presence` | Equalizer: how much louder the tones around `presence_at` get, like the metallic clank of the strings. |
| `split_hz` | Amp: only tones above it are distorted. |
| `Compress` | How strongly loud notes get quieter and quiet ones louder. |
| `Room` | How loud the small room around the bass is. |
| `cutoff_hz` | Filter: tones above it get quieter. |
| `resonance` | Filter: how much louder the tones right at the cutoff get. |
| `touch` | How much the filter opens when you play harder, like a wah that follows your hand. |
| `ratio` | Octave: how much faster the sound is read. 2.0 is an octave up. |
| `rate_hz` | Tremolo and flanger: how many cycles run per second. |
| `milliseconds` | Delay: the time between two echoes. |
| `Settings` | Where all knobs stand. |
| `now`, `goal` | Where a knob is and where it should be. It glides there, so that nothing clicks. |

## Knobs and rocker on the pedal

| Word | Meaning |
|---|---|
| `Controls` | The three knobs you can touch, and the rocker. |
| `Target` | What one of them controls: one of the knobs above, or `Master`. |
| `Master` | The volume of the whole pedal, on top of the `volume` of the sound. |
| `Pot` | Potentiometer: the part inside that measures how far it is turned. |
| `reading` | What the ESP32 measures there, from 0 to 4095. |
| `travel` | How far something is turned, from 0.0 to 1.0. |
| `steady` | The reading without its shaking. |
| `taken` | The knob has passed the stored value and has taken over. |
| `heel`, `toe` | The two ends of the rocker. The toe switch clicks when you press past the toe end. |

## Movement

| Word | Meaning |
|---|---|
| `phase` | Where we are in the current cycle: 0.0 is the start, 1.0 is the end. |
| `dip` | Tremolo: how far the volume is lowered, from 0.0 to 1.0 and back in each cycle. |
| `sweep` | Flanger: how far the delay is between the shortest and the longest, from 0.0 to 1.0 and back in each cycle. The tone filter has one too, which moves its cutoff. |
| `envelope` | How hard you play: follows the loudness of the bass. |

`dip` and `sweep` are calculated the same way, but they move different things.

## Memory

| Word | Meaning |
|---|---|
| `buffer` | The stored samples. After the last place it starts again at the first. |
| `position` | The current place in the buffer. |
| `block` | A few samples that are calculated together. The knobs are looked at once per block. |
| `delay_in_samples` | Flanger: how far back the copy is. 48 samples are 1 ms. |
| `older_index`, `newer_index` | Flanger: the two places in the buffer next to the delay. The older one is further back. |
| `fraction` | Flanger: the part of the delay after the decimal point. It is the older sample's share; the newer one gets the rest. |

## Songs

| Word | Meaning |
|---|---|
| `Rig` | All effects together, with the clean amp and the effects amp. |
| `Song`, `Section` | A song and one part of it. Each section has its own settings. |
| `Board` | The one sound that the pedal keeps, and which of its effects are switched on. |
| `scale` | For other sample rates than 48,000: times and frequencies are multiplied by it. |

The web page draws the places in the buffer as plates. The code calls them samples.
