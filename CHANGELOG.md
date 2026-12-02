# Changelog

## [Unreleased]

## [0.1.1] - 2026-12-02

### Fixed

- README: the fade curves are linear and equal-power (smoothstep was listed by mistake); the license and Weird Brains are linked.

## [0.1.0] - 2026-12-02

### Added

- `level`: dB and linear conversion, peak and RMS.
- `fade`: linear and equal-power fades in place on interleaved audio.
- `biquad`: RBJ low-pass, high-pass, band-pass and peaking filters with `BiquadCoeffs::response_db`, `Biquad` and `MultiBiquad`.
