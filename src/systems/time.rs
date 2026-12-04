/// USES & IMPORTS
use crate::{
    systems::system_types::{Era, TimeMultiplyer},
    utils::config::loader::Loader,
};
use serde::Deserialize;

/// TIME TOML LOADING PATH
const TIME_TOML_CONTENT: &str =
    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/assets/time.toml"));

/// TIME CONFIG STRUCT
#[derive(Deserialize)]
pub struct TimeEraConfig {
    era: Era,
    eras_beggining_years: [u32; 4],
}

/// TIME ERA CONFIG MAIN LOADING FUNCTION
impl TimeEraConfig {
    pub fn load() -> Self {
        let section: &str = "time_era_config";
        Loader::load_section(TIME_TOML_CONTENT, section)
    }
}

// ----- ----- ----- ----- ----- ----- ----- ----- ----- ----- ----- ----- ----- ----- ----- ----- ----- ----- ----- ----- //

/// TIME FLOW CONFIG
#[derive(Deserialize)]
pub struct TimeFlowConfig {
    miliseconds_per_month: f32,
}

/// TIME FLOW CONFIG MAIN LOADING FUNCTION
impl TimeFlowConfig {
    pub fn load() -> Self {
        let section: &str = "time_flow_config";
        Loader::load_section(TIME_TOML_CONTENT, section)
    }
}

// ----- ----- ----- ----- ----- ----- ----- ----- ----- ----- ----- ----- ----- ----- ----- ----- ----- ----- ----- ----- //

/// TIME STRUCT
pub struct Time {
    /// ERAS
    era: Era,
    eras_beggining_years: [u32; 4],

    /// CURRENT DATE
    month: u32,
    year: u32,
    month_progress: f32,

    /// TIME PASS UTILITIES
    time_multiplyer: f32,
    miliseconds_per_month: f32,

    /// LAST FRAME TIME
    last_dt: f32,
}

/// TIME MAIN CONSTRUCTOR
impl Time {
    pub fn new(time_era_config: TimeEraConfig, time_flow_config: TimeFlowConfig) -> Self {
        Self {
            era: time_era_config.era,
            eras_beggining_years: time_era_config.eras_beggining_years,
            month: 1,
            year: time_era_config.eras_beggining_years[time_era_config.era as usize],
            month_progress: 0.0,
            time_multiplyer: 1.0,
            miliseconds_per_month: time_flow_config.miliseconds_per_month,
            last_dt: 0.0,
        }
    }
}

/// TIME MAIN FUNCTIONS
impl Time {
    /// UPDATING FUNCTIONS
    pub fn update(&mut self, dt: f32) {
        self.update_month_progress(dt);
        self.last_dt = dt;
    }
    pub fn change_era(&mut self, new_era: Era) {
        self.era = new_era;
        self.month = 1;
        self.year = self.eras_beggining_years[new_era as usize];
        self.month_progress = 0.0;
    }
    pub fn change_time_multiplyer(&mut self, new_time_multiplyer: TimeMultiplyer) {
        self.time_multiplyer = new_time_multiplyer.to_float();
    }

    /// GETTING FUNCTIONS
    pub fn get_era(&self) -> Era {
        self.era
    }
    pub fn get_eras_beggining_years(&self) -> &[u32; 4] {
        &self.eras_beggining_years
    }
    pub fn get_month(&self) -> u32 {
        self.month
    }
    pub fn get_year(&self) -> u32 {
        self.year
    }
    pub fn get_month_progress(&self) -> f32 {
        self.month_progress
    }
    pub fn get_time_multiplyer(&self) -> f32 {
        self.time_multiplyer
    }
    pub fn get_miliseconds_per_month(&self) -> f32 {
        self.miliseconds_per_month
    }
    pub fn get_last_dt(&self) -> f32 {
        self.last_dt
    }
    pub fn get_last_dt_with_time_multiplyer(&self) -> f32 {
        self.last_dt * self.time_multiplyer
    }
}

/// TIME UTILITY FUNCTIONS
impl Time {
    fn update_month_progress(&mut self, dt: f32) {
        self.month_progress += dt * self.time_multiplyer / self.miliseconds_per_month;
        while self.month_progress >= 1.0 {
            self.month_progress -= 1.0;
            if self.next_month() {
                self.next_year();
            }
        }
    }
    fn next_month(&mut self) -> bool {
        self.month += 1;
        if 12 < self.month {
            self.month = 1;
            return true;
        }
        false
    }
    fn next_year(&mut self) {
        self.year += 1;
        if self.eras_beggining_years.contains(&self.year) {
            self.next_era();
        }
    }
    fn next_era(&mut self) {
        if let Some(next_era) = Era::next(&self.era) {
            self.era = next_era;
        }
    }
}
