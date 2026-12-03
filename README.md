# weirdnet-dsp

Small, dependency-free DSP building blocks for [Weirdnet](https://net.weirdbrains.com) audio crates, by [Weird Brains](https://weirdbrains.com). Pure functions and small state structs over `f32` slices: no I/O, no audio types, no allocation in the per-block paths.

- `level`: dB and linear conversion, peak and RMS.
- `fade`: linear and equal-power fades in place on interleaved audio.
- `biquad`: RBJ-cookbook biquads (low-pass, high-pass, band-pass, peaking) designed from a cutoff, Q and gain, with the exact frequency response (`BiquadCoeffs::response_db`) so a filter can be checked against its design. `Biquad` filters one channel; `MultiBiquad` filters interleaved audio with one state per channel.
- `resample`: streaming sample-rate conversion. `Resampler::new(from, to, channels)` and `process(input, output)` on interleaved slices, with no allocation after `new`; the output does not depend on how the input is cut, and a 1:1 ratio passes samples through unchanged. A windowed-sinc kernel (16 zero crossings each side under a Blackman-Harris window, cut off at the lower Nyquist frequency) keeps a 1 kHz tone within 0.002 of the ideal from 44.1 to 48 kHz and back and from 48 to 96 kHz and back, and a 30 kHz tone more than 40 dB down when going from 96 to 48 kHz. `set_trim` moves the ratio by up to 1 % to follow another device's clock.
- `stretch` (cargo feature `stretch`, off by default): `time_stretch` to an exact number of frames and `pitch_shift` over interleaved audio, on the [Signalsmith Stretch](https://github.com/Signalsmith-Audio/signalsmith-stretch) library (MIT). It builds C++ with bindgen, so it needs clang and libclang.

```rust
use weirdnet_dsp::{BiquadCoeffs, FilterKind, MultiBiquad};

let coeffs = BiquadCoeffs::design(FilterKind::LowPass, 48_000, 1_000.0, std::f64::consts::FRAC_1_SQRT_2, 0.0)?;
let mut filter = MultiBiquad::new(2, coeffs); // stereo
let mut block = vec![0.0f32; 512];            // interleaved
filter.process_interleaved(&mut block);
# Ok::<(), weirdnet_dsp::DspError>(())
```

Designing a filter is checked: a zero sample rate, a cutoff at or above the Nyquist frequency, a non-positive Q and non-finite values are errors, not silent garbage.

Rust 1.99 or newer, edition 2024. [BSD-3-Clause](LICENSE), Copyright (c) 2026, [Weird Brains LLC](https://weirdbrains.com).
