/// BUDGET ENUM
#[derive(Clone, Copy)]
pub enum Budget {
    VeryLow,
    Low,
    Standard,
    High,
    VeryHigh,
}

/// DEFAULT BUDGET
impl Default for Budget {
    fn default() -> Self {
        Budget::Standard
    }
}
