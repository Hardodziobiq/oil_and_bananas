/// HAPPINESS STRUCT
pub struct Happiness {
    /// OVERALL HAPPINESS
    overall: u8,

    /// MAIN HAPPINESS CONDTIONS 
    crime_safety: u8,
    crime_safety_weight: u8,
    entertainment: u8,
    entertainment_weight: u8,
    food: u8,
    food_weight: u8,
    healthcare: u8,
    healthcare_weight: u8,
    housing: u8,
    housing_weight: u8,
    job: u8,
    job_weight: u8,
    liberty: u8,
    liberty_weight: u8,
    religion: u8,
    religion_weight: u8,
}

/// HAPPINESS MAIN CONSTRUCTOR
impl Happiness {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        crime_safety: u8,
        crime_safety_weight: u8,
        entertainment: u8,
        entertainment_weight: u8,
        food: u8,
        food_weight: u8,
        healthcare: u8,
        healthcare_weight: u8,
        housing: u8,
        housing_weight: u8,
        job: u8,
        job_weight: u8,
        liberty: u8,
        liberty_weight: u8,
        religion: u8,
        religion_weight: u8,
    ) -> Self {
        let mut happiness: Happiness = Self {
            overall: 0,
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
    pub fn update_crime_safety(&mut self, new_crime_safety: u8) {
        self.crime_safety = new_crime_safety;
        self.calculate_overall();
    }
    pub fn update_crime_safety_weight(&mut self, new_crime_safety_weight: u8) {
        self.crime_safety_weight = new_crime_safety_weight;
        self.calculate_overall();
    }
    pub fn update_entertainment(&mut self, new_entertainment: u8) {
        self.entertainment = new_entertainment;
        self.calculate_overall();
    }
    pub fn update_entertainment_weight(&mut self, new_entertainment_weight: u8) {
        self.entertainment_weight = new_entertainment_weight;
        self.calculate_overall();
    }
    pub fn update_food(&mut self, new_food: u8) {
        self.food = new_food;
        self.calculate_overall();
    }
    pub fn update_food_weight(&mut self, new_food_weight: u8) {
        self.food_weight = new_food_weight;
        self.calculate_overall();
    }
    pub fn update_healthcare(&mut self, new_healthcare: u8) {
        self.healthcare = new_healthcare;
        self.calculate_overall();
    }
    pub fn update_healthcare_weight(&mut self, new_healthcare_weight: u8) {
        self.healthcare_weight = new_healthcare_weight;
        self.calculate_overall();
    }
    pub fn update_housing(&mut self, new_housing: u8) {
        self.housing = new_housing;
        self.calculate_overall();
    }
    pub fn update_housing_weight(&mut self, new_housing_weight: u8) {
        self.housing_weight = new_housing_weight;
        self.calculate_overall();
    }
    pub fn update_job(&mut self, new_job: u8) {
        self.job = new_job;
        self.calculate_overall();
    }
    pub fn update_job_weight(&mut self, new_job_weight: u8) {
        self.job_weight = new_job_weight;
        self.calculate_overall();
    }
    pub fn update_liberty(&mut self, new_liberty: u8) {
        self.liberty = new_liberty;
        self.calculate_overall();
    }
    pub fn update_liberty_weight(&mut self, new_liberty_weight: u8) {
        self.liberty_weight = new_liberty_weight;
        self.calculate_overall();
    }
    pub fn update_religion(&mut self, new_religion: u8) {
        self.religion = new_religion;
        self.calculate_overall();
    }
    pub fn update_religion_weight(&mut self, new_religion_weight: u8) {
        self.religion_weight = new_religion_weight;
        self.calculate_overall();
    }

    /// GETTING FUNCTIONS
    pub fn get_overall(&self) -> u8 {
        self.overall
    }
    pub fn get_crime_safety(&self) -> u8 {
        self.crime_safety
    }
    pub fn get_crime_safety_weight(&self) -> u8 {
        self.crime_safety_weight
    }
    pub fn get_entertainment(&self) -> u8 {
        self.entertainment
    }
    pub fn get_entertainment_weight(&self) -> u8 {
        self.entertainment_weight
    }
    pub fn get_food(&self) -> u8 {
        self.food
    }
    pub fn get_food_weight(&self) -> u8 {
        self.food_weight
    }
    pub fn get_healthcare(&self) -> u8 {
        self.healthcare
    }
    pub fn get_healthcare_weight(&self) -> u8 {
        self.healthcare_weight
    }
    pub fn get_housing(&self) -> u8 {
        self.housing
    }
    pub fn get_housing_weight(&self) -> u8 {
        self.housing_weight
    }
    pub fn get_job(&self) -> u8 {
        self.job
    }
    pub fn get_job_weight(&self) -> u8 {
        self.job_weight
    }
    pub fn get_liberty(&self) -> u8 {
        self.liberty
    }
    pub fn get_liberty_weight(&self) -> u8 {
        self.liberty_weight
    }
    pub fn get_religion(&self) -> u8 {
        self.religion
    }
    pub fn get_religion_weight(&self) -> u8 {
        self.religion_weight
    }
}

/// HAPPINESS UTILITY FUNCTIONS
impl Happiness {
    fn calculate_overall(&mut self) {
        let upper_value: u8 = self.crime_safety * self.crime_safety_weight
            + self.entertainment * self.entertainment_weight
            + self.food * self.food_weight
            + self.healthcare * self.healthcare_weight
            + self.housing * self.housing_weight
            + self.job * self.job_weight
            + self.liberty * self.liberty_weight
            + self.religion * self.religion_weight;
        let lower_value: u8 = self.crime_safety_weight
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

