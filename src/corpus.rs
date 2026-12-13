pub struct Entry {
    pub data: Vec<u8>,
}

pub struct Corpus {
    entries: Vec<Entry>,
    cursor: usize,
}

impl Corpus {
    pub fn new() -> Corpus {
        Corpus { entries: Vec::new(), cursor: 0 }
    }

    pub fn add(&mut self, data: Vec<u8>) {
        self.entries.push(Entry { data });
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn get(&self, id: usize) -> &Entry {
        &self.entries[id]
    }

    pub fn next(&mut self) -> usize {
        let id = self.cursor % self.entries.len();
        self.cursor = id + 1;
        id
    }
}
