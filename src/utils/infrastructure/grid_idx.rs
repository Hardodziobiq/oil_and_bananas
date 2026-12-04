/// GRID IDX STRUCT
#[derive(Clone, Copy)]
pub struct GridIdx {
    x: usize,
    y: usize,
}

/// GRID IDX MAIN CONSTRUCTORS
impl GridIdx {
    pub fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }
    pub fn from_single(idx: usize, width: usize) -> Self {
        let x: usize = idx / width;
        let y: usize = idx % width;
        Self { x, y }
    }
}

/// GRID IDX MAIN FUNCTIONS
impl GridIdx {
    pub fn to_single(&self, width: usize) -> usize {
        self.x * width + self.y
    }
}
