# Handoff

Running log for [weirdnet-dsp](https://github.com/WeirdBrains/weirdnet-dsp), newest first. Shared rules: the collective `AGENTS.md` and this repo's [AGENTS.md](AGENTS.md).

## 2026-12-03: 0.3.0 released (the resampler, SongNotes S2)

- Released 0.3.0 (tag v0.3.0) after green CI on c1b302c. On [crates.io](https://crates.io/crates/weirdnet-dsp/0.3.0).

- What changed: `src/resample.rs`, `Resampler` (windowed sinc, 512 table phases, the kernel widened by 1/cutoff when going down; the position is kept as a whole index and a fraction, so moving the history never changes the rounding and the output does not depend on input chunking). `DspError::NoChannels` (a new variant: the next release is 0.3.0).
- Checks: unit tests (1:1 passes through, chunking, tone accuracy at four rate pairs, aliasing, the trim) and `tests/resample_alloc.rs`.
- Next: weirdnet-audio-stream uses it for remote routes.

## 2026-12-02: released 0.2.0 and 0.2.1

Released 0.2.0 (tag v0.2.0, the `stretch` feature, CI green on Linux, macOS and Windows with all features) and 0.2.1 (tag v0.2.1, release commit 7d3bd54), both on [crates.io](https://crates.io/crates/weirdnet-dsp/0.2.1) and [docs.rs](https://docs.rs/weirdnet-dsp/0.2.1). 0.2.1 fixes a real bug found while writing the duration plugin: Signalsmith Stretch returns silence for input shorter than about its latency (60 ms at 48 kHz), so drum hits stretched to nothing. Short input is now padded with silence, processed and cut back. Use 0.2.1, not 0.2.0, for stretch.

## 2026-12-02: the stretch module

What changed: `stretch` behind the cargo feature `stretch` (off by default, so the crate stays pure Rust without it): `time_stretch` to an exact number of frames and `pitch_shift` keeping the length, over interleaved audio, on Signalsmith Stretch 0.1.3 (MIT; builds C++ with bindgen, so clang and libclang are needed). Whole-buffer calls that allocate, for worker threads. CI now also runs clippy and the tests with all features on Linux, macOS and Windows.

Checks run: fmt, clippy `-D warnings` and tests with all features locally (five stretch tests: exact length and pitch kept at four lengths, stereo channels stay apart, pitch shift of an octave and zero, tiny, empty and bad input, same input same output), docs with `-D warnings`.

Not tested: quality by ear (the P0 spike in the drum machine repo measured it on synthetic drums only), long buffers, and the build on macOS and Windows until CI says so.

## 2026-12-02: released 0.1.1

What changed: a patch release of README fixes: the fade curves listed are linear and equal-power (smoothstep was listed by mistake in 0.1.0), and the license and Weird Brains are linked. Docs only; the code is unchanged. Release commit [`191495a`](https://github.com/WeirdBrains/weirdnet-dsp/commit/191495a94f091c2a419e7b8d2ab3701aaff04dec), tag [`v0.1.1`](https://github.com/WeirdBrains/weirdnet-dsp/releases/tag/v0.1.1), on [crates.io](https://crates.io/crates/weirdnet-dsp/0.1.1) and [docs.rs](https://docs.rs/weirdnet-dsp/0.1.1).

Checks run: CI on the commit before the release (green on Linux, macOS and Windows), the release tool's checks (fmt, clippy `-D warnings`, tests, docs), `cargo publish` verification.

Not tested: as in the seed entry.

What's left and next: nothing for this release.

## 2026-12-02: released 0.1.0

What changed: the first release with `scripts/weirdnet-release/run cut --first`. Release commit [`351839e`](https://github.com/WeirdBrains/weirdnet-dsp/commit/351839e5e978900f97d7acc0079899a9c035ef1b), tag [`v0.1.0`](https://github.com/WeirdBrains/weirdnet-dsp/releases/tag/v0.1.0), on [crates.io](https://crates.io/crates/weirdnet-dsp/0.1.0) and [docs.rs](https://docs.rs/weirdnet-dsp/0.1.0).

Checks run: CI on the commit before the release (green on Linux, macOS and Windows), the release tool's checks (fmt, clippy `-D warnings`, tests, docs), `cargo publish` verification.

Not tested: as in the seed entry.

What's left and next: nothing for this release. [weirdnet-media](https://github.com/WeirdBrains/weirdnet-media) takes it as a dependency for its `waveform` module.

## 2026-12-02: seeded 0.1.0

What changed: the first version of the crate, from the audio building blocks that [weirdnet-media](https://github.com/WeirdBrains/weirdnet-media) and the audio crates built on it need: `level` (dB and linear, peak, RMS), `fade` (linear and equal-power, in place on interleaved audio) and `biquad` (RBJ low-pass, high-pass, band-pass and peaking, `BiquadCoeffs::response_db`, `Biquad` and `MultiBiquad`). No dependencies. CI on Linux, macOS and Windows, with the vendored `weirdnet-release` (helpers 0.5.1).

Checks run: `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test` (22 unit tests plus a doc test; each filter is checked against the response its design predicts, each fade against its curve), `cargo doc --no-deps` with `-D warnings`.

Not tested: filter stability at extreme settings beyond the rejected ranges (a cutoff at or above Nyquist, a non-positive Q, non-finite input); no listening tests.

What's left and next: release 0.1.0 with `scripts/weirdnet-release/run --first` once CI is green.
