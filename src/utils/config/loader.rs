/// USES & IMPORTS
use serde::de::DeserializeOwned;

/// LOADER STRUCT
pub struct Loader;

/// LOADER MAIN FUNCTION
impl Loader {
    pub fn load_section<T: DeserializeOwned>(content: &str, section: &str) -> T {
        let mut table: toml::Table = toml::from_str(content).expect("Invalid TOML.");
        table
            .remove(section)
            .unwrap_or_else(|| panic!("Missing section [{section}]."))
            .try_into()
            .unwrap_or_else(|e| panic!("Invalid section [{section}]: {e}."))
    }
}
