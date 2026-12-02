# Handoff

Running log for [weirdnet-dsp](https://github.com/WeirdBrains/weirdnet-dsp), newest first. Shared rules: the collective `AGENTS.md` and this repo's [AGENTS.md](AGENTS.md).

## 2026-12-02: seeded 0.1.0

What changed: the first version of the crate, from the audio building blocks that [weirdnet-media](https://github.com/WeirdBrains/weirdnet-media) and the audio crates built on it need: `level` (dB and linear, peak, RMS), `fade` (linear, equal-power and smoothstep, in place on interleaved audio) and `biquad` (RBJ low-pass, high-pass, band-pass and peaking, `BiquadCoeffs::response_db`, `Biquad` and `MultiBiquad`). No dependencies. CI on Linux, macOS and Windows, with the vendored `weirdnet-release` (helpers 0.5.1).

Checks run: `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test` (22 unit tests plus a doc test; each filter is checked against the response its design predicts, each fade against its curve), `cargo doc --no-deps` with `-D warnings`.

Not tested: filter stability at extreme settings beyond the rejected ranges (a cutoff at or above Nyquist, a non-positive Q, non-finite input); no listening tests.

What's left and next: release 0.1.0 with `scripts/weirdnet-release/run --first` once CI is green.
