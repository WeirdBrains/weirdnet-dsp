# Handoff

Running log for [weirdnet-dsp](https://github.com/WeirdBrains/weirdnet-dsp), newest first. Shared rules: the collective `AGENTS.md` and this repo's [AGENTS.md](AGENTS.md).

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
