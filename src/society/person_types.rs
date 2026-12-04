/// EDUCATION ENUM
#[derive(Clone, Copy)]
pub enum Education {
    Illiterate,
    HighSchool,
    College,
}

// ----- ----- ----- ----- ----- ----- ----- ----- ----- ----- //

/// SEX ENUM
#[derive(Clone, Copy)]
pub enum Sex {
    Male,
    Female,
}

// ----- ----- ----- ----- ----- ----- ----- ----- ----- ----- //

/// ADULTHOOD ENUM
pub enum Adulthood {
    Child,
    Teen,
    Adult,
}

// ----- ----- ----- ----- ----- ----- ----- ----- ----- ----- //

/// STATE ENUM
#[derive(Clone, Copy)]
pub enum State {
    Student,
    Employed,
    Unemployed,
    Pensioner,
}

// ----- ----- ----- ----- ----- ----- ----- ----- ----- ----- //

/// WEALTH ENUM
#[derive(Clone, Copy)]
pub enum Wealth {
    Broke,
    Poor,
    WellOff,
    Rich,
    FilthyRich,
}
