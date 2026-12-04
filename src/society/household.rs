/// USES & IMPORTS
use crate::society::person::PersonId;

/// HOUSEHOLD ID STRUCT
#[derive(Clone, Copy)]
pub struct HouseholdId(pub u64);

/// HOUSEHOLD STRUCT
pub struct Household {
    adults: Vec<PersonId>,
    children: Vec<PersonId>,
}

/// HOUSEHOLD MAIN CONSTRUCTOR
impl Household {
    pub fn new(adults: Vec<PersonId>, children: Vec<PersonId>) -> Self {
        Self { adults, children }
    }
}

/// MAIN HOUSEHOLD FUNCTIONS
impl Household {
    /// UPDATING FUNCTIONS
    pub fn update_adults(&mut self, new_adults: Vec<PersonId>) {
        self.adults = new_adults;
    }
    pub fn update_children(&mut self, new_children: Vec<PersonId>) {
        self.children = new_children;
    }

    /// GETTING FUNCTIONS
    pub fn get_adults(&self) -> &[PersonId] {
        &self.adults
    }
    pub fn get_children(&self) -> &[PersonId] {
        &self.children
    }
}
