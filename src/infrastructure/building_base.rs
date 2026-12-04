/// USES & IMPORTS
use crate::utils::{
    economy::budget::Budget,
    infrastructure::{grid_idx::GridIdx, size::Size},
};

/// BUILDING BASE STRUCT
pub struct BuildingBase {
    position: GridIdx,
    size: Size,
    budget: Budget,
    upkeep_array: Vec<f32>,
}

/// BUILDING BASE MAIN CONSTRUCTOR
impl BuildingBase {
    pub fn new(position: GridIdx, size: Size, budget: Budget, upkeep_array: Vec<f32>) -> Self {
        Self {
            position,
            size,
            budget,
            upkeep_array,
        }
    }
}

/// BUILDING BASE MAIN FUNCTIONS
impl BuildingBase {
    /// UPDATING FUNCTIONS
    pub fn update_position(&mut self, new_position: GridIdx) {
        self.position = new_position;
    }
    pub fn update_budget(&mut self, new_budget: Budget) {
        self.budget = new_budget;
    }
    pub fn update_upkeep_array(&mut self, new_upkeep_array: Vec<f32>) {
        self.upkeep_array = new_upkeep_array;
    }

    /// GETTING FUNCTIONS
    pub fn get_position(&self) -> GridIdx {
        self.position
    }
    pub fn get_size(&self) -> Size {
        self.size
    }
    pub fn get_budget(&self) -> Budget {
        self.budget
    }
    pub fn get_upkeep(&self) -> f32 {
        self.upkeep_array[self.budget as usize]
    }
}
