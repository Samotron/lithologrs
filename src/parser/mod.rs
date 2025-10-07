//! Parser module for geological descriptions

mod lexer;
mod strength_db;
mod constituent_db;
mod validation;

#[cfg(test)]
mod tests;

use crate::types::*;
use lexer::{Lexer, Token, TokenType};
use strength_db::StrengthDatabase;
use constituent_db::ConstituentDatabase;
use validation::Validator;

fn adjective_to_soil_type(adjective: &str) -> Option<SoilType> {
    match adjective.to_lowercase().as_str() {
        "sandy" => Some(SoilType::Sand),
        "silty" => Some(SoilType::Silt),
        "clayey" => Some(SoilType::Clay),
        "gravelly" => Some(SoilType::Gravel),
        "peaty" => Some(SoilType::Peat),
        _ => None,
    }
}

pub struct Parser {
    strength_db: StrengthDatabase,
    constituent_db: ConstituentDatabase,
}

impl Parser {
    pub fn new() -> Self {
        Self {
            strength_db: StrengthDatabase::new(),
            constituent_db: ConstituentDatabase::new(),
        }
    }

    pub fn parse(&mut self, description: &str) -> Result<SoilDescription, String> {
        let mut lexer = Lexer::new(description);
        let tokens = lexer.tokenize()?;

        // Determine material type
        let material_type = self.determine_material_type(&tokens);

        let mut result = SoilDescription::new(description, material_type);
        result = self.parse_tokens(&tokens, result)?;

        // Validate the parsed description
        let validator = Validator::new();
        validator.validate(&mut result);

        Ok(result)
    }

    fn determine_material_type(&self, tokens: &[Token]) -> MaterialType {
        // Check for rock-specific tokens
        for token in tokens {
            match token.token_type {
                TokenType::RockType
                | TokenType::RockStrength
                | TokenType::WeatheringGrade
                | TokenType::RockStructure => {
                    return MaterialType::Rock;
                }
                _ => {}
            }
        }

        // Check for rock type names in word tokens
        for token in tokens {
            if token.token_type == TokenType::Word {
                if RockType::from_str(&token.value).is_some() {
                    return MaterialType::Rock;
                }
            }
        }

        // Default to soil
        MaterialType::Soil
    }

    fn parse_tokens(&mut self, tokens: &[Token], mut result: SoilDescription) -> Result<SoilDescription, String> {
        let mut i = 0;
        let mut secondary_constituents = Vec::new();

        while i < tokens.len() {
            let token = &tokens[i];

            match token.token_type {
                TokenType::ConsistencyRange | TokenType::Consistency => {
                    if result.material_type == MaterialType::Soil && result.consistency.is_none() {
                        if let Some(consistency) = Consistency::from_str(&token.value) {
                            result.consistency = Some(consistency);
                            
                            // Look up strength parameters
                            if let Some(params) = self.strength_db.get_consistency_parameters(consistency) {
                                result.strength_parameters = Some(params);
                            }
                        }
                    }
                }
                TokenType::Density => {
                    if result.material_type == MaterialType::Soil && result.density.is_none() {
                        if let Some(density) = Density::from_str(&token.value) {
                            result.density = Some(density);
                            
                            // Look up strength parameters
                            if let Some(params) = self.strength_db.get_density_parameters(density) {
                                result.strength_parameters = Some(params);
                            }
                        }
                    }
                }
                TokenType::RockStrength => {
                    if result.material_type == MaterialType::Rock && result.rock_strength.is_none() {
                        if let Some(strength) = RockStrength::from_str(&token.value) {
                            result.rock_strength = Some(strength);
                            
                            // Look up strength parameters
                            if let Some(params) = self.strength_db.get_rock_strength_parameters(strength) {
                                result.strength_parameters = Some(params);
                            }
                        }
                    }
                }
                TokenType::WeatheringGrade => {
                    if result.material_type == MaterialType::Rock && result.weathering_grade.is_none() {
                        if let Some(grade) = WeatheringGrade::from_str(&token.value) {
                            result.weathering_grade = Some(grade);
                        }
                    }
                }
                TokenType::RockStructure => {
                    if result.material_type == MaterialType::Rock && result.rock_structure.is_none() {
                        if let Some(structure) = RockStructure::from_str(&token.value) {
                            result.rock_structure = Some(structure);
                        }
                    }
                }
                TokenType::SoilType => {
                    if result.material_type == MaterialType::Soil && result.primary_soil_type.is_none() {
                        if let Some(soil_type) = SoilType::from_str(&token.value) {
                            result.primary_soil_type = Some(soil_type);
                        }
                    }
                }
                TokenType::RockType => {
                    if result.material_type == MaterialType::Rock && result.primary_rock_type.is_none() {
                        if let Some(rock_type) = RockType::from_str(&token.value) {
                            result.primary_rock_type = Some(rock_type);
                        }
                    }
                }
                TokenType::Proportion => {
                    if let Some(proportion) = Proportion::from_str(&token.value) {
                        // Look ahead for adjective or soil type
                        if i + 1 < tokens.len() {
                            let next_token = &tokens[i + 1];
                            if next_token.token_type == TokenType::Adjective {
                                // Convert adjective to soil type
                                if let Some(soil_type) = adjective_to_soil_type(&next_token.value) {
                                    secondary_constituents.push(SecondaryConstituent {
                                        proportion,
                                        constituent_type: soil_type,
                                    });
                                    i += 1; // Skip adjective
                                }
                            } else if next_token.token_type == TokenType::SoilType {
                                if let Some(soil_type) = SoilType::from_str(&next_token.value) {
                                    secondary_constituents.push(SecondaryConstituent {
                                        proportion,
                                        constituent_type: soil_type,
                                    });
                                    i += 1; // Skip soil type
                                }
                            }
                        }
                    }
                }
                TokenType::Adjective => {
                    // Check if this is a standalone adjective (not after a proportion we already handled)
                    // This handles cases like "slightly sandy gravelly CLAY" where gravelly comes after sandy
                    if i > 0 && tokens[i-1].token_type != TokenType::Proportion {
                        // Use the last proportion we saw, or default to "slightly"
                        let proportion = if let Some(last_sc) = secondary_constituents.last() {
                            last_sc.proportion
                        } else {
                            Proportion::Slightly
                        };
                        
                        if let Some(soil_type) = adjective_to_soil_type(&token.value) {
                            secondary_constituents.push(SecondaryConstituent {
                                proportion,
                                constituent_type: soil_type,
                            });
                        }
                    }
                }
                _ => {}
            }

            i += 1;
        }

        result.secondary_constituents = secondary_constituents;

        // Get constituent guidance if we have a primary soil type
        if let Some(primary_type) = result.primary_soil_type {
            if !result.secondary_constituents.is_empty() {
                result.constituent_guidance = 
                    self.constituent_db.get_guidance(primary_type, &result.secondary_constituents);
            }
        }

        Ok(result)
    }
}

impl Default for Parser {
    fn default() -> Self {
        Self::new()
    }
}
