use crate::rng::Rng;

const INTERESTING: [u8; 9] = [0x80, 0xFF, 0, 1, 16, 32, 64, 100, 127];

const ARITH_MAX: usize = 35;

const STACK_POW2: usize = 4;

pub fn havoc(data: &mut [u8], rng: &mut Rng) {
    if data.is_empty() {
        return;
    }
    let stack = 1 << (1 + rng.below(STACK_POW2));
    for _ in 0..stack {
        let pos = rng.below(data.len());
        match rng.below(4) {
            0 => data[pos] ^= 1 << rng.below(8),
            1 => data[pos] = INTERESTING[rng.below(INTERESTING.len())],
            2 => {
                let delta = 1 + rng.below(ARITH_MAX) as u8;
                data[pos] = if rng.below(2) == 0 {
                    data[pos].wrapping_add(delta)
                } else {
                    data[pos].wrapping_sub(delta)
                };
            }
            _ => data[pos] ^= 1 + rng.below(255) as u8,
        }
    }
}
