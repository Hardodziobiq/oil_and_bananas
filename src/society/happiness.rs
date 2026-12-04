/// USES & IMPORTS
use crate::utils::config::loader::Loader;
use serde::Deserialize;

/// HAPPINESS INITIAL CONFIG
#[derive(Deserialize)]
pub struct HappinessInitialConfig {
    happiness_clamp_min: f32,
    happiness_clamp_max: f32,
    weight_clamp_min: f32,
    weight_clamp_max: f32,
}

/// HAPPINESS TOML LOADING PATH
const HAPPINESS_INITIAL_CONFIG_TOML_CONTENT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/src/assets/happiness_initial_config.toml"
));

/// MAIN LOADING FUNCTIONS
impl HappinessInitialConfig {
    pub fn load() -> Self {
        let section: &str = "happiness_initial_config";
        Loader::load_section(HAPPINESS_INITIAL_CONFIG_TOML_CONTENT, section)
    }
}

/// HAPPINESS STRUCT
pub struct Happiness {
    /// HAPPINESS & WEIGHTS CLAMPS
    happiness_clamp_min: f32,
    happiness_clamp_max: f32,
    weight_clamp_min: f32,
    weight_clamp_max: f32,

    /// OVERALL HAPPINESS
    overall: f32,

    /// MAIN HAPPINESS CONDTIONS
    crime_safety: f32,
    crime_safety_weight: f32,
    entertainment: f32,
    entertainment_weight: f32,
    food: f32,
    food_weight: f32,
    healthcare: f32,
    healthcare_weight: f32,
    housing: f32,
    housing_weight: f32,
    job: f32,
    job_weight: f32,
    liberty: f32,
    liberty_weight: f32,
    religion: f32,
    religion_weight: f32,
}

/// HAPPINESS MAIN CONSTRUCTOR
impl Happiness {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        happiness_initial_config: HappinessInitialConfig,
        crime_safety: f32,
        crime_safety_weight: f32,
        entertainment: f32,
        entertainment_weight: f32,
        food: f32,
        food_weight: f32,
        healthcare: f32,
        healthcare_weight: f32,
        housing: f32,
        housing_weight: f32,
        job: f32,
        job_weight: f32,
        liberty: f32,
        liberty_weight: f32,
        religion: f32,
        religion_weight: f32,
    ) -> Self {
        let mut happiness: Happiness = Self {
            happiness_clamp_min: happiness_initial_config.happiness_clamp_min,
            happiness_clamp_max: happiness_initial_config.happiness_clamp_max,
            weight_clamp_min: happiness_initial_config.weight_clamp_min,
            weight_clamp_max: happiness_initial_config.weight_clamp_max,
            overall: 0.0,
            crime_safety,
            crime_safety_weight,
            entertainment,
            entertainment_weight,
            food,
            food_weight,
            healthcare,
            healthcare_weight,
            housing,
            housing_weight,
            job,
            job_weight,
            liberty,
            liberty_weight,
            religion,
            religion_weight,
        };
        happiness.calculate_overall();
        happiness
    }
}

/// HAPPINESS MAIN FUNCTIONS
impl Happiness {
    /// UPDATING FUNCTIONS
    pub fn update_crime_safety(&mut self, new_crime_safety: f32) {
        self.crime_safety =
            new_crime_safety.clamp(self.happiness_clamp_min, self.happiness_clamp_max);
        self.calculate_overall();
    }
    pub fn update_crime_safety_weight(&mut self, new_crime_safety_weight: f32) {
        self.crime_safety_weight =
            new_crime_safety_weight.clamp(self.weight_clamp_min, self.weight_clamp_max);
        self.calculate_overall();
    }
    pub fn update_entertainment(&mut self, new_entertainment: f32) {
        self.entertainment =
            new_entertainment.clamp(self.happiness_clamp_min, self.happiness_clamp_max);
        self.calculate_overall();
    }
    pub fn update_entertainment_weight(&mut self, new_entertainment_weight: f32) {
        self.entertainment_weight =
            new_entertainment_weight.clamp(self.weight_clamp_min, self.weight_clamp_max);
        self.calculate_overall();
    }
    pub fn update_food(&mut self, new_food: f32) {
        self.food = new_food.clamp(self.happiness_clamp_min, self.happiness_clamp_max);
        self.calculate_overall();
    }
    pub fn update_food_weight(&mut self, new_food_weight: f32) {
        self.food_weight = new_food_weight.clamp(self.weight_clamp_min, self.weight_clamp_max);
        self.calculate_overall();
    }
    pub fn update_healthcare(&mut self, new_healthcare: f32) {
        self.healthcare = new_healthcare.clamp(self.happiness_clamp_min, self.happiness_clamp_max);
        self.calculate_overall();
    }
    pub fn update_healthcare_weight(&mut self, new_healthcare_weight: f32) {
        self.healthcare_weight =
            new_healthcare_weight.clamp(self.weight_clamp_min, self.weight_clamp_max);
        self.calculate_overall();
    }
    pub fn update_housing(&mut self, new_housing: f32) {
        self.housing = new_housing.clamp(self.happiness_clamp_min, self.happiness_clamp_max);
        self.calculate_overall();
    }
    pub fn update_housing_weight(&mut self, new_housing_weight: f32) {
        self.housing_weight =
            new_housing_weight.clamp(self.weight_clamp_min, self.weight_clamp_max);
        self.calculate_overall();
    }
    pub fn update_job(&mut self, new_job: f32) {
        self.job = new_job.clamp(self.happiness_clamp_min, self.happiness_clamp_max);
        self.calculate_overall();
    }
    pub fn update_job_weight(&mut self, new_job_weight: f32) {
        self.job_weight = new_job_weight.clamp(self.weight_clamp_min, self.weight_clamp_max);
        self.calculate_overall();
    }
    pub fn update_liberty(&mut self, new_liberty: f32) {
        self.liberty = new_liberty.clamp(self.happiness_clamp_min, self.happiness_clamp_max);
        self.calculate_overall();
    }
    pub fn update_liberty_weight(&mut self, new_liberty_weight: f32) {
        self.liberty_weight =
            new_liberty_weight.clamp(self.weight_clamp_min, self.weight_clamp_max);
        self.calculate_overall();
    }
    pub fn update_religion(&mut self, new_religion: f32) {
        self.religion = new_religion.clamp(self.happiness_clamp_min, self.happiness_clamp_max);
        self.calculate_overall();
    }
    pub fn update_religion_weight(&mut self, new_religion_weight: f32) {
        self.religion_weight =
            new_religion_weight.clamp(self.weight_clamp_min, self.weight_clamp_max);
        self.calculate_overall();
    }

    /// GETTING FUNCTIONS
    pub fn get_happiness_clamp_min(&self) -> f32 {
        self.happiness_clamp_min
    }
    pub fn get_happiness_clamp_max(&self) -> f32 {
        self.happiness_clamp_max
    }
    pub fn get_weight_clamp_min(&self) -> f32 {
        self.weight_clamp_min
    }
    pub fn get_weight_clamp_max(&self) -> f32 {
        self.weight_clamp_max
    }
    pub fn get_overall(&self) -> f32 {
        self.overall
    }
    pub fn get_crime_safety(&self) -> f32 {
        self.crime_safety
    }
    pub fn get_crime_safety_weight(&self) -> f32 {
        self.crime_safety_weight
    }
    pub fn get_entertainment(&self) -> f32 {
        self.entertainment
    }
    pub fn get_entertainment_weight(&self) -> f32 {
        self.entertainment_weight
    }
    pub fn get_food(&self) -> f32 {
        self.food
    }
    pub fn get_food_weight(&self) -> f32 {
        self.food_weight
    }
    pub fn get_healthcare(&self) -> f32 {
        self.healthcare
    }
    pub fn get_healthcare_weight(&self) -> f32 {
        self.healthcare_weight
    }
    pub fn get_housing(&self) -> f32 {
        self.housing
    }
    pub fn get_housing_weight(&self) -> f32 {
        self.housing_weight
    }
    pub fn get_job(&self) -> f32 {
        self.job
    }
    pub fn get_job_weight(&self) -> f32 {
        self.job_weight
    }
    pub fn get_liberty(&self) -> f32 {
        self.liberty
    }
    pub fn get_liberty_weight(&self) -> f32 {
        self.liberty_weight
    }
    pub fn get_religion(&self) -> f32 {
        self.religion
    }
    pub fn get_religion_weight(&self) -> f32 {
        self.religion_weight
    }
}

/// HAPPINESS UTILITY FUNCTIONS
impl Happiness {
    fn calculate_overall(&mut self) {
        let upper_value: f32 = self.crime_safety * self.crime_safety_weight
            + self.entertainment * self.entertainment_weight
            + self.food * self.food_weight
            + self.healthcare * self.healthcare_weight
            + self.housing * self.housing_weight
            + self.job * self.job_weight
            + self.liberty * self.liberty_weight
            + self.religion * self.religion_weight;
        let lower_value: f32 = self.crime_safety_weight
            + self.entertainment_weight
            + self.food_weight
            + self.healthcare_weight
            + self.housing_weight
            + self.job_weight
            + self.liberty_weight
            + self.religion_weight;
        self.overall = upper_value / lower_value;
    }
}
