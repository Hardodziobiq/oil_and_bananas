/// SIZE STRUCT
#[derive(Clone, Copy)]
pub struct Size {
    width: usize,
    height: usize,
}

/// SIZE MAIN CONSTRUCTOR
impl Size {
    pub fn new(width: usize, height: usize) -> Self {
        Self { width, height }
    }
}

/// SIZE MAIN FUNCTIONS
impl Size {
    /// GETTING FUNCTIONS
    pub fn get_width(&self) -> usize {
        self.width
    }
    pub fn get_height(&self) -> usize {
        self.height
    }
}
