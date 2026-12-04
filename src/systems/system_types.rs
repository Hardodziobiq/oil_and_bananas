/// USES & IMPORTS
use serde::{Deserialize, Serialize};

/// ERA ENUM
#[derive(Clone, Copy, Serialize, Deserialize)]
pub enum Era {
    ColonialEra,
    WorldWars,
    ColdWar,
    ModernTimes,
}

/// ERA MAIN FUNCTIONS
impl Era {
    pub fn next(&self) -> Option<Era> {
        match self {
            Era::ColonialEra => Some(Era::WorldWars),
            Era::WorldWars => Some(Era::ColdWar),
            Era::ColdWar => Some(Era::ModernTimes),
            Era::ModernTimes => None,
        }
    }
}

// ----- ----- ----- ----- ----- ----- ----- ----- ----- ----- //

/// TIME MULTIPLYER ENUM
pub enum TimeMultiplyer {
    Freeze,
    Times1,
    Times2,
    Times4,
}

/// TIME MULTIPLYER MAIN FUNCTIONS
impl TimeMultiplyer {
    pub fn to_float(&self) -> f32 {
        match self {
            TimeMultiplyer::Freeze => 0.0,
            TimeMultiplyer::Times1 => 1.0,
            TimeMultiplyer::Times2 => 2.0,
            TimeMultiplyer::Times4 => 4.0,
        }
    }
}
