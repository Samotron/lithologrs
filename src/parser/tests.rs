//! Comprehensive tests for the parser

use crate::parser::Parser;
use crate::types::*;

#[test]
fn test_parse_simple_clay_description() {
    let mut parser = Parser::new();
    let result = parser.parse("Firm CLAY").unwrap();
    
    assert_eq!(result.material_type, MaterialType::Soil);
    assert_eq!(result.consistency, Some(Consistency::Firm));
    assert_eq!(result.primary_soil_type, Some(SoilType::Clay));
}

#[test]
fn test_parse_simple_rock_description() {
    let mut parser = Parser::new();
    let result = parser.parse("Strong LIMESTONE").unwrap();
    
    assert_eq!(result.material_type, MaterialType::Rock);
    assert_eq!(result.rock_strength, Some(RockStrength::Strong));
    assert_eq!(result.primary_rock_type, Some(RockType::Limestone));
}

#[test]
fn test_parse_rock_with_weathering() {
    let mut parser = Parser::new();
    let result = parser.parse("Moderately strong slightly weathered SANDSTONE").unwrap();
    
    assert_eq!(result.material_type, MaterialType::Rock);
    assert_eq!(result.rock_strength, Some(RockStrength::ModeratelyStrong));
    assert_eq!(result.weathering_grade, Some(WeatheringGrade::SlightlyWeathered));
    assert_eq!(result.primary_rock_type, Some(RockType::Sandstone));
}

#[test]
fn test_parse_jointed_rock() {
    let mut parser = Parser::new();
    let result = parser.parse("Weak highly weathered jointed MUDSTONE").unwrap();
    
    assert_eq!(result.material_type, MaterialType::Rock);
    assert_eq!(result.rock_strength, Some(RockStrength::Weak));
    assert_eq!(result.weathering_grade, Some(WeatheringGrade::HighlyWeathered));
    assert_eq!(result.rock_structure, Some(RockStructure::Jointed));
    assert_eq!(result.primary_rock_type, Some(RockType::Mudstone));
}

#[test]
fn test_parse_consistency_range() {
    let mut parser = Parser::new();
    let result = parser.parse("soft to firm very sandy clay").unwrap();
    
    assert_eq!(result.material_type, MaterialType::Soil);
    assert_eq!(result.consistency, Some(Consistency::SoftToFirm));
    assert_eq!(result.primary_soil_type, Some(SoilType::Clay));
    assert_eq!(result.secondary_constituents.len(), 1);
    assert_eq!(result.secondary_constituents[0].proportion, Proportion::Very);
    assert_eq!(result.secondary_constituents[0].constituent_type, SoilType::Sand);
}

#[test]
fn test_parse_complex_soil_description() {
    let mut parser = Parser::new();
    let result = parser.parse("Firm to stiff slightly sandy gravelly CLAY").unwrap();
    
    assert_eq!(result.material_type, MaterialType::Soil);
    assert_eq!(result.consistency, Some(Consistency::FirmToStiff));
    assert_eq!(result.primary_soil_type, Some(SoilType::Clay));
    assert_eq!(result.secondary_constituents.len(), 2);
}

#[test]
fn test_parse_soil_with_strength_parameters_cohesive() {
    let mut parser = Parser::new();
    let result = parser.parse("Firm CLAY").unwrap();
    
    assert_eq!(result.material_type, MaterialType::Soil);
    assert!(result.strength_parameters.is_some());
    
    let params = result.strength_parameters.unwrap();
    assert_eq!(params.parameter_type, "undrained_shear_strength");
    assert_eq!(params.lower_bound, Some(25.0));
    assert_eq!(params.upper_bound, Some(50.0));
    assert_eq!(params.typical_value, Some(37.0));
    assert_eq!(params.unit, "kPa");
}

#[test]
fn test_parse_soil_with_strength_parameters_granular() {
    let mut parser = Parser::new();
    let result = parser.parse("Dense SAND").unwrap();
    
    assert_eq!(result.material_type, MaterialType::Soil);
    assert!(result.strength_parameters.is_some());
    
    let params = result.strength_parameters.unwrap();
    assert_eq!(params.parameter_type, "spt_n_value");
    assert_eq!(params.lower_bound, Some(30.0));
    assert_eq!(params.upper_bound, Some(50.0));
    assert_eq!(params.unit, "blows/300mm");
}

#[test]
fn test_parse_rock_with_strength_parameters() {
    let mut parser = Parser::new();
    let result = parser.parse("Moderately strong LIMESTONE").unwrap();
    
    assert_eq!(result.material_type, MaterialType::Rock);
    assert!(result.strength_parameters.is_some());
    
    let params = result.strength_parameters.unwrap();
    assert_eq!(params.parameter_type, "uniaxial_compressive_strength");
    assert_eq!(params.lower_bound, Some(12.5));
    assert_eq!(params.upper_bound, Some(50.0));
    assert_eq!(params.typical_value, Some(25.0));
    assert_eq!(params.unit, "MPa");
}

#[test]
fn test_validation_cohesive_soil_with_consistency() {
    let mut parser = Parser::new();
    let result = parser.parse("Firm CLAY").unwrap();
    
    assert!(result.is_valid);
    assert!(result.warnings.is_empty());
}

#[test]
fn test_validation_cohesive_soil_missing_consistency() {
    let mut parser = Parser::new();
    let result = parser.parse("CLAY").unwrap();
    
    assert!(!result.warnings.is_empty());
    assert!(result.confidence < 1.0);
}

#[test]
fn test_validation_granular_soil_with_density() {
    let mut parser = Parser::new();
    let result = parser.parse("Dense SAND").unwrap();
    
    assert!(result.is_valid);
    assert!(result.warnings.is_empty());
}

#[test]
fn test_validation_granular_soil_missing_density() {
    let mut parser = Parser::new();
    let result = parser.parse("SAND").unwrap();
    
    assert!(!result.warnings.is_empty());
    assert!(result.confidence < 1.0);
}

#[test]
fn test_parse_soil_with_constituent_guidance() {
    let mut parser = Parser::new();
    let result = parser.parse("Firm slightly sandy CLAY").unwrap();
    
    assert_eq!(result.material_type, MaterialType::Soil);
    assert!(result.constituent_guidance.is_some());
    
    let guidance = result.constituent_guidance.unwrap();
    assert!(guidance.primary_percentage_min >= 35.0);
    assert!(!guidance.secondary_info.is_empty());
}

#[test]
fn test_parse_complex_soil_with_constituent_guidance() {
    let mut parser = Parser::new();
    let result = parser.parse("Stiff slightly sandy slightly gravelly CLAY").unwrap();
    
    assert_eq!(result.secondary_constituents.len(), 2);
    assert!(result.constituent_guidance.is_some());
}

#[test]
fn test_all_consistency_levels() {
    let mut parser = Parser::new();
    
    let tests = vec![
        ("very soft CLAY", Consistency::VerySoft),
        ("soft CLAY", Consistency::Soft),
        ("firm CLAY", Consistency::Firm),
        ("stiff CLAY", Consistency::Stiff),
        ("very stiff CLAY", Consistency::VeryStiff),
        ("hard CLAY", Consistency::Hard),
    ];
    
    for (desc, expected) in tests {
        let result = parser.parse(desc).unwrap();
        assert_eq!(result.consistency, Some(expected), "Failed for: {}", desc);
    }
}

#[test]
fn test_all_density_levels() {
    let mut parser = Parser::new();
    
    let tests = vec![
        ("very loose SAND", Density::VeryLoose),
        ("loose SAND", Density::Loose),
        ("medium dense SAND", Density::MediumDense),
        ("dense SAND", Density::Dense),
        ("very dense SAND", Density::VeryDense),
    ];
    
    for (desc, expected) in tests {
        let result = parser.parse(desc).unwrap();
        assert_eq!(result.density, Some(expected), "Failed for: {}", desc);
    }
}

#[test]
fn test_all_rock_strength_levels() {
    let mut parser = Parser::new();
    
    let tests = vec![
        ("very weak LIMESTONE", RockStrength::VeryWeak),
        ("weak LIMESTONE", RockStrength::Weak),
        ("moderately weak LIMESTONE", RockStrength::ModeratelyWeak),
        ("moderately strong LIMESTONE", RockStrength::ModeratelyStrong),
        ("strong LIMESTONE", RockStrength::Strong),
        ("very strong LIMESTONE", RockStrength::VeryStrong),
        ("extremely strong LIMESTONE", RockStrength::ExtremelyStrong),
    ];
    
    for (desc, expected) in tests {
        let result = parser.parse(desc).unwrap();
        assert_eq!(result.rock_strength, Some(expected), "Failed for: {}", desc);
    }
}

#[test]
fn test_various_soil_types() {
    let mut parser = Parser::new();
    
    let tests = vec![
        ("Firm CLAY", SoilType::Clay),
        ("Firm SILT", SoilType::Silt),
        ("Dense SAND", SoilType::Sand),
        ("Dense GRAVEL", SoilType::Gravel),
        ("Soft PEAT", SoilType::Peat),
    ];
    
    for (desc, expected) in tests {
        let result = parser.parse(desc).unwrap();
        assert_eq!(result.primary_soil_type, Some(expected), "Failed for: {}", desc);
    }
}

#[test]
fn test_various_rock_types() {
    let mut parser = Parser::new();
    
    let tests = vec![
        ("Strong LIMESTONE", RockType::Limestone),
        ("Strong SANDSTONE", RockType::Sandstone),
        ("Strong MUDSTONE", RockType::Mudstone),
        ("Strong GRANITE", RockType::Granite),
        ("Strong BASALT", RockType::Basalt),
        ("Strong CHALK", RockType::Chalk),
    ];
    
    for (desc, expected) in tests {
        let result = parser.parse(desc).unwrap();
        assert_eq!(result.primary_rock_type, Some(expected), "Failed for: {}", desc);
    }
}

#[test]
fn test_case_insensitivity() {
    let mut parser = Parser::new();
    
    let result1 = parser.parse("Firm CLAY").unwrap();
    let result2 = parser.parse("firm clay").unwrap();
    let result3 = parser.parse("FIRM CLAY").unwrap();
    
    assert_eq!(result1.consistency, result2.consistency);
    assert_eq!(result1.primary_soil_type, result2.primary_soil_type);
    assert_eq!(result2.consistency, result3.consistency);
    assert_eq!(result2.primary_soil_type, result3.primary_soil_type);
}

#[test]
fn test_json_serialization() {
    let mut parser = Parser::new();
    let result = parser.parse("Firm CLAY").unwrap();
    
    let json = result.to_json();
    assert!(json.is_ok());
    
    let json_str = json.unwrap();
    assert!(json_str.contains("\"material_type\""));
    assert!(json_str.contains("\"consistency\""));
}
