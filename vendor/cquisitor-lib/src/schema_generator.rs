use schemars::{schema_for};
use serde_json;
use std::collections::HashMap;

use crate::validators::input_contexts::{NecessaryInputData, ValidationInputContext};
use crate::validators::validation_result::ValidationResult;

/// Generate JSON schemas for the three main types
pub fn generate_schemas() -> Result<HashMap<String, serde_json::Value>, String> { unreachable!() 



























}

/// Generate JSON schemas as JSON strings
pub fn generate_schemas_as_json() -> Result<HashMap<String, String>, String> { unreachable!() 










}

/// Generate all schemas and save them to files
pub fn save_schemas_to_files(output_dir: &str) -> Result<(), String> { unreachable!() 













}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_schema_generation() {
        let schemas = generate_schemas().unwrap();
        assert!(schemas.contains_key("NecessaryInputData"));
        assert!(schemas.contains_key("ValidationResult"));
        assert!(schemas.contains_key("ValidationInputContext"));
    }

    #[test]
    fn test_json_schema_generation() {
        let schemas = generate_schemas_as_json().unwrap();
        assert!(schemas.contains_key("NecessaryInputData"));
        assert!(schemas.contains_key("ValidationResult"));
        assert!(schemas.contains_key("ValidationInputContext"));
        
        // Check that each schema is valid JSON
        for (name, schema_json) in schemas {
            serde_json::from_str::<serde_json::Value>(&schema_json)
                .unwrap_or_else(|_| panic!("Invalid JSON for schema: {}", name));
        }
    }
} 