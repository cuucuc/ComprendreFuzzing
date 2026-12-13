const fn bucket(count: usize) -> u8 {
    match count {
        0 => 0,
        1 => 1,
        2 => 2,
        3 => 4,
        4..=7 => 8,
        8..=15 => 16,
        16..=31 => 32,
        32..=127 => 64,
        _ => 128,
    }
}

static COUNT_CLASS: [u8; 256] = {
    let mut table = [0u8; 256];
    let mut i = 0;
    while i < 256 {
        table[i] = bucket(i);
        i += 1;
    }
    table
};

pub fn classify(trace: &mut [u8]) {
    for byte in trace.iter_mut() {
        *byte = COUNT_CLASS[*byte as usize];
    }
}

pub struct VirginMap {
    bits: Vec<u8>,
}

impl VirginMap {
    pub fn new(size: usize) -> VirginMap {
        VirginMap { bits: vec![0xFF; size] }
    }

    pub fn update(&mut self, trace: &[u8]) -> bool {
        let mut new = false;
        for i in 1..trace.len() {
            if trace[i] & self.bits[i] != 0 {
                new = true;
                self.bits[i] &= !trace[i];
            }
        }
        new
    }

    pub fn edges_seen(&self) -> usize {
        self.bits.iter().skip(1).filter(|&&b| b != 0xFF).count()
    }
}
