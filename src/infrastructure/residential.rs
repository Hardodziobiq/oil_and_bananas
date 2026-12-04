// /// USES & IMPORTS
// use crate::{domain::{buildings::building_base::BuildingBase, society::household::HouseholdId}, utils::infrastructure::grid_idx::GridIdx};

// /// RESIDENTIAL TRAIT
// pub trait Residential {

// }

// // ----- ----- ----- ----- ----- ----- ----- ----- ----- ----- //

// /// COUNTRY HOUSE BUILDING BASE
// pub struct CountryHouseBuildingBase;

// /// COUNTRY HOUSE BUILDING BASE MAIN FUNCTIONS
// impl CountryHouseBuildingBase {
//     /// COUNTRY HOUSE BUILDING BASE CONSTRAINTS
//     const COUNTRY_HOUSE_WIDTH: usize = 1;
//     const COUNTRY_HOUSE_HEIGHT: usize = 2;
//     const COUNTRY_HOUSE_UPKEEP_ARRAY: Vec<f32> = vec![10.0, 20.0, 30.0, 40.0, 50.0];

//     fn new(position: GridIdx, ) -> BuildingBase {

//     }
// }

// /// COUNTRY HOUSE CONSTRAINTS
// const DEFAULT_HOUSING_HAPPINESS_ARRAY: [f32; 5] = [25.0, 35.0, 45.0, 55.0, 65.0];
// const DEFAULT_HOUSEHOLDS: [HouseholdId; 0] = [];
// const DEFAULT_CURRENT_RESIDENT_COUNT: usize = 0;
// const DEFAULT_MAX_RESIDENT_COUNT: usize = 8;

// const DEFAULT_COUNTRY_HOUSE_WIDTH: usize = 1;
// const DEFAULT_COUNTRY_HOUSE_HEIGHT: usize = 2;

// /// COUNTRY HOUSE STRUCT
// pub struct CountryHouse {
//     housing_happiness_array: Vec<f32>,
//     households: Vec<HouseholdId>,
//     current_resident_count: usize,
//     max_resident_count: usize,
// }

// /// DEFAULT COUNTRY HOUSE
// impl Default for CountryHouse {
//     fn default() -> Self {
//         Self {
//             housing_happiness_array: DEFAULT_HOUSING_HAPPINESS_ARRAY.to_vec(),
//             households: DEFAULT_HOUSEHOLDS.to_vec(),
//             current_resident_count: DEFAULT_CURRENT_RESIDENT_COUNT,
//             max_resident_count: DEFAULT_MAX_RESIDENT_COUNT,
//         }
//     }
// }

// /// MAIN COUNTRY HOUSE FUNCTIONS
// impl CountryHouse {

// }
