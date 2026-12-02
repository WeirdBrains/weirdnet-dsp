# weirdnet-dsp agents

The collective `AGENTS.md` in `WeirdBrains/agent-rules` is mandatory and wins on conflict.

- Pure functions over slices and small state structs. No I/O, no audio-device or file types, no app-specific names.
- Nothing allocates in a per-sample or per-block path (`process`, `process_interleaved`, `fade_*`); allocate once in constructors.
- Every filter or fade ships with a test against its designed response or a closed-form value.
- Build outside the source checkout, with `CARGO_TARGET_DIR` on a scratch disk; clean targets afterwards.
