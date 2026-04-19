const FIXED_LOAD: usize = 1_000;
const LOAD_SPLITTER: usize = 2;

#[derive(Debug)]
pub struct SortedList<T> {
    chunks: Vec<Vec<T>>,
    maxes: Vec<T>,
    index: Vec<usize>,
    load: usize,
    len: usize,
}

impl<T: Ord + Clone> SortedList<T> {
    pub fn new() -> Self {
        Self {
            chunks: Vec::new(),
            maxes: Vec::new(),
            index: Vec::new(),
            load: 1000,
            len: 0,
        }
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.len
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn find_chunk(&self, value: &T) -> Option<usize> {
        if self.maxes.is_empty() {
            return None;
        }

        let idx = self.maxes.partition_point(|x| x < value);
        Some(idx.min(self.maxes.len() - 1))
    }

    pub fn add(&mut self, value: T) {
        match self.find_chunk(&value) {
            None => {
                // First element
                self.chunks.push(vec![value]);
                self.maxes.push(value);
            }
            Some(ch_index) => {
                // When chunk is found
                let chunk_pos = self.chunks.get(chunk_index)
            }
        }
    }
}
