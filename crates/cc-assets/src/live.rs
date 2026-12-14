//! Changed shapes go into the program that runs, without building it again. They are in the
//! C64's memory twice: in the program, and where `Shapes::load` has copied them for the VIC.

use cc_vic::sprite::{BYTES, Shape};

/// Each shape takes so much where the VIC sees it.
const STEP: usize = 64;

/// What to write where. `program`: the shapes in the program at the address `at`, as they are
/// now. `seen`: the memory from `from` on, where the copy must be. None: their number is
/// another one, so the program must be built again.
pub fn patch(at: u16, program: &[u8], new: &[Shape], from: u16, seen: &[u8]) -> Option<Vec<(u16, Shape)>> {
    if program.len() != new.len() * BYTES {
        return None;
    }
    let old: Vec<&[u8]> = program.chunks(BYTES).collect();
    let changed: Vec<usize> = (0..new.len()).filter(|i| old[*i] != new[*i]).collect();
    let mut all: Vec<(u16, Shape)> = changed.iter().map(|i| (at + (i * BYTES) as u16, new[*i])).collect();
    // Empty shapes are like empty memory: their copy can't be found.
    if changed.is_empty() || program.iter().all(|b| *b == 0) {
        return Some(all);
    }
    // They were copied together, so they are still side by side.
    for place in (0..seen.len()).step_by(STEP) {
        if old.iter().enumerate().all(|(i, s)| seen.get(place + i * STEP..place + i * STEP + BYTES) == Some(*s)) {
            all.extend(changed.iter().map(|i| (from + (place + i * STEP) as u16, new[*i])));
        }
    }
    Some(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_copies() {
        let shape = |n: u8| -> Shape { [n; BYTES] };
        let program: Vec<u8> = [shape(1), shape(2)].concat();
        let mut seen = vec![0; 4096];
        // Another sprite also has a shape of ones, but no twos behind it.
        for (place, n) in [(0, 1), (3, 1), (4, 2)] {
            seen[place * STEP..][..BYTES].fill(n);
        }
        let p = |new: &[Shape]| patch(0x900, &program, new, 0xD000, &seen);
        assert_eq!(p(&[shape(1), shape(9)]), Some(vec![(0x900 + 63, shape(9)), (0xD000 + 4 * 64, shape(9))]));
        assert_eq!(p(&[shape(1), shape(2)]), Some(vec![]));
        assert_eq!(p(&[shape(1)]), None);
        assert_eq!(patch(0x900, &[0; BYTES], &[shape(3)], 0xD000, &seen), Some(vec![(0x900, shape(3))]));
    }
}
