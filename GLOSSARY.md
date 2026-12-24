# Glossary

The words used in [effects/src/lib.rs](effects/src/lib.rs). A new effect should use the same ones.

## Sound

| Word | Meaning |
|---|---|
| `sample` | One value of the sound coming in, from -1.0 to 1.0. There are 48,000 per second. |
| `output` | The value going out, also from -1.0 to 1.0. |
| `echo` | Delay: the sound read back from the buffer. It also contains the earlier echoes. |
| `copy` | Flanger: the plain sound from a moment ago, without earlier copies. |

## Knobs

| Word | Meaning |
|---|---|
| `amount` | Drive: how strongly the sound is distorted. |
| `depth` | Tremolo and flanger: how strong the effect is. |
| `feedback` | Delay: how much of the output goes back into the buffer, and so how slowly the echoes fade. |
| `rate_hz` | Tremolo and flanger: how many cycles run per second. |
| `milliseconds` | Delay: the time between two echoes. |

## Movement

| Word | Meaning |
|---|---|
| `phase` | Where we are in the current cycle: 0.0 is the start, 1.0 is the end. |
| `dip` | Tremolo: how far the volume is lowered, from 0.0 to 1.0 and back in each cycle. |
| `sweep` | Flanger: how far the delay is between the shortest and the longest, from 0.0 to 1.0 and back in each cycle. |

`dip` and `sweep` are calculated the same way, but they move different things.

## Memory

| Word | Meaning |
|---|---|
| `buffer` | The stored samples. After the last place it starts again at the first. |
| `position` | The current place in the buffer. |
| `delay_in_samples` | Flanger: how far back the copy is. 48 samples are 1 ms. |
| `older_index`, `newer_index` | Flanger: the two places in the buffer next to the delay. The older one is further back. |
| `fraction` | Flanger: the part of the delay after the decimal point. It is the older sample's share; the newer one gets the rest. |

The web page draws the places in the buffer as plates. The code calls them samples.
