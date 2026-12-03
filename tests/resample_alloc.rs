//! The resampler's process path does not allocate.
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use weirdnet_dsp::resample::Resampler;

struct Counting;
thread_local! {
    static ALLOCS: Cell<usize> = const { Cell::new(0) };
}
// SAFETY: forwards every call to the system allocator unchanged and only counts.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.with(|c| c.set(c.get() + 1));
        // SAFETY: the caller upholds `GlobalAlloc::alloc`'s contract, which `System` shares.
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: `ptr` and `layout` come from a matching `alloc` above, which used `System`.
        unsafe { System.dealloc(ptr, layout) }
    }
}
#[global_allocator]
static A: Counting = Counting;

#[test]
fn process_does_not_allocate() {
    let mut r = Resampler::new(44_100, 48_000, 2).unwrap();
    let input = vec![0.1f32; 2 * 441];
    let mut out = vec![0.0f32; 2 * 512];
    let before = ALLOCS.with(Cell::get);
    for i in 0..200 {
        r.set_trim(1.0 + (i % 7) as f64 * 1e-4);
        let mut at = 0;
        while at < input.len() {
            let (used, _) = r.process(&input[at..], &mut out);
            at += used * 2;
        }
    }
    assert_eq!(ALLOCS.with(Cell::get), before);
}
