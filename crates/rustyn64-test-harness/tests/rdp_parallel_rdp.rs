//! A whole textured scene against **parallel-rdp**, as ares v148 draws it.
//!
//! The Angrylion vectors in `rdp_conformance.rs` draw one primitive each, mostly
//! with whole-pixel edges or without gradients, so none of them showed that shade
//! and texture were not aligned to where in a pixel the major edge lies. This one
//! is a homebrew frame: 42 triangles in perspective with a CI4 texture, the 3-point
//! filter, light per corner and the depth buffer, leaning to both sides.
//!
//! The vector carries only the scene's own command list, texture and palette, and
//! the framebuffer that ares left in RDRAM (read through its debugger port).

use rustyn64_test_harness::conformance::{parse, replay};

const CRATES: &[u8] = include_bytes!("vectors/parallel-rdp/crates_96x64_16.rvec");

#[test]
fn a_textured_scene_matches_parallel_rdp() {
    let vector = parse(CRATES);
    let got = replay(&vector);
    let differing: Vec<_> = got
        .chunks(2)
        .zip(vector.golden_fb.chunks(2))
        .enumerate()
        .filter(|(_, (got, golden))| got != golden)
        .map(|(n, _)| (n % vector.width as usize, n / vector.width as usize))
        .collect();
    assert!(
        differing.is_empty(),
        "{} of {} pixels differ, the first at {:?}",
        differing.len(),
        vector.width * vector.height,
        &differing[..differing.len().min(6)]
    );
}
