# Changelog

## [Unreleased]

## [0.2.0] - 2026-12-02

### Added

- `stretch` (cargo feature `stretch`, off by default): `time_stretch` to an exact number of frames and `pitch_shift` over interleaved audio, on the Signalsmith Stretch library (MIT). It builds C++ with bindgen, so clang and libclang must be installed.

## [0.1.1] - 2026-12-02

### Fixed

- README: the fade curves are linear and equal-power (smoothstep was listed by mistake); the license and Weird Brains are linked.

## [0.1.0] - 2026-12-02

### Added

- `level`: dB and linear conversion, peak and RMS.
- `fade`: linear and equal-power fades in place on interleaved audio.
- `biquad`: RBJ low-pass, high-pass, band-pass and peaking filters with `BiquadCoeffs::response_db`, `Biquad` and `MultiBiquad`.
