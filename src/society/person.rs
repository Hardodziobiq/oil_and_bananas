/// USES & IMPORTS
use crate::society::{
    happiness::Happiness,
    household::HouseholdId,
    person_types::{Education, Sex, State, Wealth},
};

/// PERSON ID STRUCT
#[derive(Clone, Copy)]
pub struct PersonId(pub u64);

/// PERSON STRUCT
pub struct Person {
    /// IDENTITY
    first_name: String,
    last_name: String,
    age: u8,
    sex: Sex,

    /// HAPPINESS
    happiness: Happiness,

    /// CONDITION
    wealth: Wealth,
    state: State,
    education: Education,

    /// FAMILY
    parents: Vec<Option<PersonId>>,
    household_id: HouseholdId,
}

/// PERSON MAIN CONSTRUCTOR
impl Person {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        first_name: String,
        last_name: String,
        age: u8,
        sex: Sex,
        happiness: Happiness,
        wealth: Wealth,
        state: State,
        education: Education,
        parents: Vec<Option<PersonId>>,
        household_id: HouseholdId,
    ) -> Self {
        Self {
            first_name,
            last_name,
            age,
            sex,
            happiness,
            wealth,
            state,
            education,
            parents,
            household_id,
        }
    }
}

/// PERSON MAIN FUNCTIONS
impl Person {
    /// UPDATING FUNCTIONS
    pub fn update_age(&mut self) {
        self.age += 1;
    }
    pub fn update_wealth(&mut self, new_wealth: Wealth) {
        self.wealth = new_wealth;
    }
    pub fn update_state(&mut self, new_state: State) {
        self.state = new_state;
    }
    pub fn update_education(&mut self, new_education: Education) {
        self.education = new_education;
    }
    pub fn update_household_id(&mut self, new_household_id: HouseholdId) {
        self.household_id = new_household_id;
    }

    /// GETTING FUNCTIONS
    pub fn get_first_name(&self) -> &str {
        &self.first_name
    }
    pub fn get_last_name(&self) -> &str {
        &self.last_name
    }
    pub fn get_age(&self) -> u8 {
        self.age
    }
    pub fn get_sex(&self) -> Sex {
        self.sex
    }
    pub fn get_wealth(&self) -> Wealth {
        self.wealth
    }
    pub fn get_state(&self) -> State {
        self.state
    }
    pub fn get_education(&self) -> Education {
        self.education
    }
    pub fn get_parents(&self) -> &[Option<PersonId>] {
        &self.parents
    }
    pub fn get_household_id(&self) -> HouseholdId {
        self.household_id
    }

    /// HAPPINESS UPDATING FUNCTIONS
    pub fn update_crime_safety(&mut self, new_crime_safety: f32) {
        self.happiness.update_crime_safety(new_crime_safety);
    }
    pub fn update_crime_safety_weight(&mut self, new_crime_safety_weight: f32) {
        self.happiness
            .update_crime_safety_weight(new_crime_safety_weight);
    }
    pub fn update_entertainment(&mut self, new_entertainment: f32) {
        self.happiness.update_entertainment(new_entertainment);
    }
    pub fn update_entertainment_weight(&mut self, new_entertainment_weight: f32) {
        self.happiness
            .update_entertainment_weight(new_entertainment_weight);
    }
    pub fn update_food(&mut self, new_food: f32) {
        self.happiness.update_food(new_food);
    }
    pub fn update_food_weight(&mut self, new_food_weight: f32) {
        self.happiness.update_food_weight(new_food_weight);
    }
    pub fn update_healthcare(&mut self, new_healthcare: f32) {
        self.happiness.update_healthcare(new_healthcare);
    }
    pub fn update_healthcare_weight(&mut self, new_healthcare_weight: f32) {
        self.happiness
            .update_healthcare_weight(new_healthcare_weight);
    }
    pub fn update_housing(&mut self, new_housing: f32) {
        self.happiness.update_housing(new_housing);
    }
    pub fn update_housing_weight(&mut self, new_housing_weight: f32) {
        self.happiness.update_housing_weight(new_housing_weight);
    }
    pub fn update_job(&mut self, new_job: f32) {
        self.happiness.update_job(new_job);
    }
    pub fn update_job_weight(&mut self, new_job_weight: f32) {
        self.happiness.update_job_weight(new_job_weight);
    }
    pub fn update_liberty(&mut self, new_liberty: f32) {
        self.happiness.update_liberty(new_liberty);
    }
    pub fn update_liberty_weight(&mut self, new_liberty_weight: f32) {
        self.happiness.update_liberty_weight(new_liberty_weight);
    }
    pub fn update_religion(&mut self, new_religion: f32) {
        self.happiness.update_religion(new_religion);
    }
    pub fn update_religion_weight(&mut self, new_religion_weight: f32) {
        self.happiness.update_religion_weight(new_religion_weight);
    }

    /// HAPPINESS GETTING FUNCTIONS
    pub fn get_happiness_clamp_min(&self) -> f32 {
        self.happiness.get_happiness_clamp_min()
    }
    pub fn get_happiness_clamp_max(&self) -> f32 {
        self.happiness.get_happiness_clamp_max()
    }
    pub fn get_weight_clamp_min(&self) -> f32 {
        self.happiness.get_weight_clamp_min()
    }
    pub fn get_weight_clamp_max(&self) -> f32 {
        self.happiness.get_weight_clamp_max()
    }
    pub fn get_overall(&self) -> f32 {
        self.happiness.get_overall()
    }
    pub fn get_crime_safety(&self) -> f32 {
        self.happiness.get_crime_safety()
    }
    pub fn get_crime_safety_weight(&self) -> f32 {
        self.happiness.get_crime_safety_weight()
    }
    pub fn get_entertainment(&self) -> f32 {
        self.happiness.get_entertainment()
    }
    pub fn get_entertainment_weight(&self) -> f32 {
        self.happiness.get_entertainment_weight()
    }
    pub fn get_food(&self) -> f32 {
        self.happiness.get_food()
    }
    pub fn get_food_weight(&self) -> f32 {
        self.happiness.get_food_weight()
    }
    pub fn get_healthcare(&self) -> f32 {
        self.happiness.get_healthcare()
    }
    pub fn get_healthcare_weight(&self) -> f32 {
        self.happiness.get_healthcare_weight()
    }
    pub fn get_housing(&self) -> f32 {
        self.happiness.get_housing()
    }
    pub fn get_housing_weight(&self) -> f32 {
        self.happiness.get_housing_weight()
    }
    pub fn get_job(&self) -> f32 {
        self.happiness.get_job()
    }
    pub fn get_job_weight(&self) -> f32 {
        self.happiness.get_job_weight()
    }
    pub fn get_liberty(&self) -> f32 {
        self.happiness.get_liberty()
    }
    pub fn get_liberty_weight(&self) -> f32 {
        self.happiness.get_liberty_weight()
    }
    pub fn get_religion(&self) -> f32 {
        self.happiness.get_religion()
    }
    pub fn get_religion_weight(&self) -> f32 {
        self.happiness.get_religion_weight()
    }
}

// ---------- ---------- ---------- ---------- ---------- ---------- ---------- ---------- ---------- ---------- //

// /// USES & IMPORTS
// use rand::{RngExt, rngs::ThreadRng, seq::IndexedRandom};
// /// MALE FIRST NAMES ARRAY
// pub const MALE_FIRST_NAMES: &[&str] = &[
//     "Alejandro",
//     "Alessandro",
//     "Anders",
//     "Antonio",
//     "Arturo",
//     "Benedikt",
//     "Boris",
//     "Bruno",
//     "Carlos",
//     "Cesar",
//     "Conrad",
//     "Dario",
//     "Desmond",
//     "Diego",
//     "Dimitri",
//     "Domingo",
//     "Eduardo",
//     "Emilio",
//     "Enzo",
//     "Erik",
//     "Esteban",
//     "Fabian",
//     "Felipe",
//     "Fidel",
//     "Gabriel",
//     "Giorgio",
//     "Gonzalo",
//     "Gustavo",
//     "Hector",
//     "Hugo",
//     "Ignacio",
//     "Ivan",
//     "Jacques",
//     "Javier",
//     "Jorge",
//     "Karl",
//     "Klaus",
//     "Lars",
//     "Leonardo",
//     "Lorenzo",
//     "Luis",
//     "Magnus",
//     "Manuel",
//     "Marco",
//     "Mateo",
//     "Mikhail",
//     "Nico",
//     "Nikolai",
//     "Oscar",
//     "Pablo",
//     "Paolo",
//     "Pedro",
//     "Pierre",
//     "Rafael",
//     "Ramon",
//     "Raul",
//     "Ricardo",
//     "Ruben",
//     "Salvador",
//     "Sandro",
//     "Santiago",
//     "Sebastian",
//     "Sergio",
//     "Stefan",
//     "Tomas",
//     "Ulrich",
//     "Victor",
//     "Vincent",
//     "Walter",
//     "Yuri",
// ];

// /// FEMALE FIRST NAMES ARRAY
// pub const FEMALE_FIRST_NAMES: &[&str] = &[
//     "Adriana",
//     "Agnes",
//     "Alicia",
//     "Alma",
//     "Amelia",
//     "Anastasia",
//     "Astrid",
//     "Beatriz",
//     "Bianca",
//     "Camila",
//     "Carla",
//     "Carmen",
//     "Chiara",
//     "Claudia",
//     "Cristina",
//     "Dagmar",
//     "Dalia",
//     "Daniela",
//     "Dolores",
//     "Elena",
//     "Elsa",
//     "Esperanza",
//     "Eva",
//     "Fernanda",
//     "Florence",
//     "Francesca",
//     "Freya",
//     "Gabriela",
//     "Gloria",
//     "Greta",
//     "Hanna",
//     "Helga",
//     "Ilse",
//     "Ines",
//     "Ingrid",
//     "Irina",
//     "Isabel",
//     "Josefina",
//     "Juanita",
//     "Julia",
//     "Katarina",
//     "Laura",
//     "Leticia",
//     "Liesel",
//     "Lorena",
//     "Lucia",
//     "Margarita",
//     "Maria",
//     "Marta",
//     "Mercedes",
//     "Milena",
//     "Monique",
//     "Natalia",
//     "Nina",
//     "Noemi",
//     "Olga",
//     "Paloma",
//     "Pilar",
//     "Renata",
//     "Rosa",
//     "Simone",
//     "Sofia",
//     "Svetlana",
//     "Tatiana",
//     "Teresa",
//     "Ursula",
//     "Valentina",
//     "Vera",
//     "Ximena",
//     "Yolanda",
//     "Zofia",
// ];

// /// LAST NAMES ARRAY
// pub const LAST_NAMES: &[&str] = &[
//     "Abramov",
//     "Acosta",
//     "Aguilar",
//     "Albrecht",
//     "Alvarez",
//     "Andersen",
//     "Aranda",
//     "Arriaga",
//     "Baptiste",
//     "Barros",
//     "Becker",
//     "Bellini",
//     "Beltran",
//     "Bianchi",
//     "Blanco",
//     "Bogdanov",
//     "Brandt",
//     "Bustamante",
//     "Caballero",
//     "Cabrera",
//     "Calderon",
//     "Campos",
//     "Castillo",
//     "Cordero",
//     "Costa",
//     "Cruz",
//     "Dahl",
//     "De Luca",
//     "Delgado",
//     "Dimitrov",
//     "Dominguez",
//     "Duarte",
//     "Dubois",
//     "Echeverria",
//     "Eriksson",
//     "Espinoza",
//     "Esposito",
//     "Falcone",
//     "Ferrari",
//     "Figueroa",
//     "Fischer",
//     "Fontaine",
//     "Fuentes",
//     "Galindo",
//     "Garcia",
//     "Gomez",
//     "Grassi",
//     "Guerrero",
//     "Gutierrez",
//     "Haas",
//     "Hansen",
//     "Herrera",
//     "Hoffmann",
//     "Iglesias",
//     "Iturbe",
//     "Ivanov",
//     "Jansen",
//     "Jimenez",
//     "Kaminski",
//     "Keller",
//     "Kowalski",
//     "Kraus",
//     "Lambert",
//     "Larsen",
//     "Lindqvist",
//     "Lombardi",
//     "Lopez",
//     "Lund",
//     "Machado",
//     "Mancini",
//     "Marchetti",
//     "Medina",
//     "Mendoza",
//     "Molina",
//     "Morales",
//     "Moreau",
//     "Nascimento",
//     "Navarro",
//     "Nielsen",
//     "Novak",
//     "Orlov",
//     "Ortega",
//     "Ostrowski",
//     "Pacheco",
//     "Paredes",
//     "Pereira",
//     "Petrov",
//     "Quintero",
//     "Ramirez",
//     "Reyes",
//     "Ricci",
//     "Rios",
//     "Rivera",
//     "Romano",
//     "Rossi",
//     "Ruiz",
//     "Salazar",
//     "Sandoval",
//     "Santos",
//     "Schneider",
//     "Silva",
//     "Sokolov",
//     "Soto",
//     "Tavares",
//     "Torres",
//     "Uribe",
//     "Valdez",
//     "Varga",
//     "Vargas",
//     "Vega",
//     "Volkov",
//     "Weber",
//     "Wolff",
//     "Yanez",
//     "Zamora",
//     "Zapata",
//     "Zielinski",
// ];

// /// DEFAULT NAMES
// const MALE_FIRST_NAME_DEFAULT: &str = "John";
// const FEMALE_FIRST_NAME_DEFAULT: &str = "Jane";
// const LAST_NAME_DEFAULT: &str = "Doe";

// /// IMMIGRANT AGE CLAMP
// const ARRIVED_AGE_MIN: u8 = 20;
// const ARRIVED_AGE_MAX: u8 = 30;

// /// NAMES ALLOCATION ENGINE
// pub struct PersonDataAllocationEngine;

// /// NAMES ALLOCATION ENGINE MAIN FUNCTION
// impl PersonDataAllocationEngine {
//     pub fn new_random(rng: &mut ThreadRng) -> (String, String, u8, Sex) {
//         let sex: Sex = Self::random_sex(rng);
//         let first_name: String = match sex {
//             Sex::Male => Self::random_male_first_name(rng),
//             Sex::Female => Self::random_female_first_name(rng),
//         };
//         let last_name: String = Self::random_last_name(rng);
//         let age: u8 = Self::random_age(rng);
//         (first_name, last_name, age, sex)
//     }
//     pub fn new_born(rng: &mut ThreadRng) -> (String, Sex) {
//         let sex: Sex = Self::random_sex(rng);
//         let first_name: String = match sex {
//             Sex::Male => Self::random_male_first_name(rng),
//             Sex::Female => Self::random_female_first_name(rng),
//         };
//         (first_name, sex)
//     }
// }

// /// NAMES ALLOCATION ENGINE UTILITY FUNCTIONS
// impl PersonDataAllocationEngine {
//     /// RANDOM UTILITY FUNCTIONS
//     fn random_sex(rng: &mut ThreadRng) -> Sex {
//         if rng.random_bool(0.5) {
//             Sex::Male
//         } else {
//             Sex::Female
//         }
//     }
//     fn random_male_first_name(rng: &mut ThreadRng) -> String {
//         MALE_FIRST_NAMES
//             .choose(rng)
//             .copied()
//             .unwrap_or(MALE_FIRST_NAME_DEFAULT)
//             .to_string()
//     }
//     fn random_female_first_name(rng: &mut ThreadRng) -> String {
//         FEMALE_FIRST_NAMES
//             .choose(rng)
//             .copied()
//             .unwrap_or(FEMALE_FIRST_NAME_DEFAULT)
//             .to_string()
//     }
//     fn random_last_name(rng: &mut ThreadRng) -> String {
//         LAST_NAMES
//             .choose(rng)
//             .copied()
//             .unwrap_or(LAST_NAME_DEFAULT)
//             .to_string()
//     }
//     fn random_age(rng: &mut ThreadRng) -> u8 {
//         rng.random_range(ARRIVED_AGE_MIN..=ARRIVED_AGE_MAX)
//     }
// }
