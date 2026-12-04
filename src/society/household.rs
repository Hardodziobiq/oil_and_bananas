/// USES & IMPORTS
use crate::society::person::PersonId;

/// HOUSEHOLD ID STRUCT
#[derive(Clone, Copy)]
pub struct HouseholdId(pub u64);

/// HOUSEHOLD STRUCT
pub struct Household {
    adult_1: PersonId,
    adult_2: Option<PersonId>,
    children: Vec<PersonId>,
}

/// HOUSEHOLD MAIN CONSTRUCTOR
impl Household {
    pub fn new(adult_1: PersonId, adult_2: Option<PersonId>, children: Vec<PersonId>) -> Self {
        Self { adult_1, adult_2, children }
    }
}

/// MAIN HOUSEHOLD FUNCTIONS
impl Household {
    /// UPDATING FUNCTIONS
    pub fn merge_both(&mut self, other_household: &Household) -> bool {
        if self.adult_2.is_none() && other_household.adult_2.is_none() {
            self.adult_2 = Some(other_household.adult_1);
            let iter: Vec<PersonId> = other_household.children.clone();
            self.children.extend(iter);
            return true
        }
        false
    }
    pub fn unmerge(&mut self) -> Option<Household> {
        if let Some(adult_1) = self.adult_2 {
            let adult_2: Option<PersonId> = None;
            let children: Vec<PersonId> = Vec::new();
            return Some(Household::new(adult_1, adult_2, children));
        }
        None
    }

    /// GETTING FUNCTIONS
    pub fn get_adult_1(&self) -> PersonId {
        self.adult_1
    }
    pub fn get_adult_2(&self) -> Option<PersonId> {
        self.adult_2
    }
    pub fn get_children(&self) -> &[PersonId] {
        &self.children
    }
}
