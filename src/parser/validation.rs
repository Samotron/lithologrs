//! Validation module for geological descriptions

use crate::types::*;

pub struct Validator;

impl Validator {
    pub fn new() -> Self {
        Self
    }

    pub fn validate(&self, description: &mut SoilDescription) {
        match description.material_type {
            MaterialType::Soil => self.validate_soil(description),
            MaterialType::Rock => self.validate_rock(description),
        }
    }

    fn validate_soil(&self, description: &mut SoilDescription) {
        // Check if we have a primary soil type
        if description.primary_soil_type.is_none() {
            description.warnings.push(
                "No primary soil type identified".to_string()
            );
            description.is_valid = false;
            return;
        }

        let soil_type = description.primary_soil_type.unwrap();

        // Cohesive soils (clay, silt) should have consistency
        if matches!(soil_type, SoilType::Clay | SoilType::Silt) {
            if description.consistency.is_none() {
                description.warnings.push(format!(
                    "Cohesive soil ({}) should have consistency descriptor",
                    soil_type.as_str()
                ));
                description.confidence *= 0.8;
            }

            // If density is specified for cohesive soil, warn
            if description.density.is_some() {
                description.warnings.push(format!(
                    "Density descriptor used for cohesive soil ({}), consistency is more appropriate",
                    soil_type.as_str()
                ));
                description.confidence *= 0.9;
            }
        }

        // Granular soils (sand, gravel) should have density
        if matches!(soil_type, SoilType::Sand | SoilType::Gravel) {
            if description.density.is_none() {
                description.warnings.push(format!(
                    "Granular soil ({}) should have density descriptor",
                    soil_type.as_str()
                ));
                description.confidence *= 0.8;
            }

            // If consistency is specified for granular soil, warn
            if description.consistency.is_some() {
                description.warnings.push(format!(
                    "Consistency descriptor used for granular soil ({}), density is more appropriate",
                    soil_type.as_str()
                ));
                description.confidence *= 0.9;
            }
        }
    }

    fn validate_rock(&self, description: &mut SoilDescription) {
        // Check if we have a primary rock type
        if description.primary_rock_type.is_none() {
            description.warnings.push(
                "No primary rock type identified".to_string()
            );
            description.is_valid = false;
            return;
        }

        // Rock should have strength descriptor
        if description.rock_strength.is_none() {
            description.warnings.push(
                "Rock description should include strength descriptor".to_string()
            );
            description.confidence *= 0.9;
        }

        // Warn if weathering grade is missing (common for field descriptions)
        if description.weathering_grade.is_none() {
            description.warnings.push(
                "Consider adding weathering grade for more complete description".to_string()
            );
            description.confidence *= 0.95;
        }
    }
}
