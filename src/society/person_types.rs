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

/// STATE ENUM
#[derive(Clone, Copy)]
pub enum State {
    Child,
    Student,
    Employed,
    Unemployed,
    Pensioner,
    Criminal,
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
