//! Strength database for geological materials

use crate::types::*;

pub struct StrengthDatabase;

impl StrengthDatabase {
    pub fn new() -> Self {
        Self
    }

    pub fn get_consistency_parameters(&self, consistency: Consistency) -> Option<StrengthParameters> {
        match consistency {
            Consistency::VerySoft => Some(StrengthParameters {
                parameter_type: "undrained_shear_strength".to_string(),
                lower_bound: Some(0.0),
                upper_bound: Some(12.0),
                typical_value: Some(6.0),
                unit: "kPa".to_string(),
            }),
            Consistency::Soft => Some(StrengthParameters {
                parameter_type: "undrained_shear_strength".to_string(),
                lower_bound: Some(12.0),
                upper_bound: Some(25.0),
                typical_value: Some(18.0),
                unit: "kPa".to_string(),
            }),
            Consistency::Firm => Some(StrengthParameters {
                parameter_type: "undrained_shear_strength".to_string(),
                lower_bound: Some(25.0),
                upper_bound: Some(50.0),
                typical_value: Some(37.0),
                unit: "kPa".to_string(),
            }),
            Consistency::Stiff => Some(StrengthParameters {
                parameter_type: "undrained_shear_strength".to_string(),
                lower_bound: Some(50.0),
                upper_bound: Some(100.0),
                typical_value: Some(75.0),
                unit: "kPa".to_string(),
            }),
            Consistency::VeryStiff => Some(StrengthParameters {
                parameter_type: "undrained_shear_strength".to_string(),
                lower_bound: Some(100.0),
                upper_bound: Some(200.0),
                typical_value: Some(150.0),
                unit: "kPa".to_string(),
            }),
            Consistency::Hard => Some(StrengthParameters {
                parameter_type: "undrained_shear_strength".to_string(),
                lower_bound: Some(200.0),
                upper_bound: Some(400.0),
                typical_value: Some(300.0),
                unit: "kPa".to_string(),
            }),
            Consistency::SoftToFirm => Some(StrengthParameters {
                parameter_type: "undrained_shear_strength".to_string(),
                lower_bound: Some(12.0),
                upper_bound: Some(50.0),
                typical_value: Some(31.0),
                unit: "kPa".to_string(),
            }),
            Consistency::FirmToStiff => Some(StrengthParameters {
                parameter_type: "undrained_shear_strength".to_string(),
                lower_bound: Some(25.0),
                upper_bound: Some(100.0),
                typical_value: Some(62.0),
                unit: "kPa".to_string(),
            }),
            Consistency::StiffToVeryStiff => Some(StrengthParameters {
                parameter_type: "undrained_shear_strength".to_string(),
                lower_bound: Some(50.0),
                upper_bound: Some(200.0),
                typical_value: Some(125.0),
                unit: "kPa".to_string(),
            }),
        }
    }

    pub fn get_density_parameters(&self, density: Density) -> Option<StrengthParameters> {
        match density {
            Density::VeryLoose => Some(StrengthParameters {
                parameter_type: "spt_n_value".to_string(),
                lower_bound: Some(0.0),
                upper_bound: Some(4.0),
                typical_value: Some(2.0),
                unit: "blows/300mm".to_string(),
            }),
            Density::Loose => Some(StrengthParameters {
                parameter_type: "spt_n_value".to_string(),
                lower_bound: Some(4.0),
                upper_bound: Some(10.0),
                typical_value: Some(7.0),
                unit: "blows/300mm".to_string(),
            }),
            Density::MediumDense => Some(StrengthParameters {
                parameter_type: "spt_n_value".to_string(),
                lower_bound: Some(10.0),
                upper_bound: Some(30.0),
                typical_value: Some(20.0),
                unit: "blows/300mm".to_string(),
            }),
            Density::Dense => Some(StrengthParameters {
                parameter_type: "spt_n_value".to_string(),
                lower_bound: Some(30.0),
                upper_bound: Some(50.0),
                typical_value: Some(40.0),
                unit: "blows/300mm".to_string(),
            }),
            Density::VeryDense => Some(StrengthParameters {
                parameter_type: "spt_n_value".to_string(),
                lower_bound: Some(50.0),
                upper_bound: Some(100.0),
                typical_value: Some(75.0),
                unit: "blows/300mm".to_string(),
            }),
        }
    }

    pub fn get_rock_strength_parameters(&self, strength: RockStrength) -> Option<StrengthParameters> {
        match strength {
            RockStrength::VeryWeak => Some(StrengthParameters {
                parameter_type: "uniaxial_compressive_strength".to_string(),
                lower_bound: Some(0.25),
                upper_bound: Some(1.0),
                typical_value: Some(0.6),
                unit: "MPa".to_string(),
            }),
            RockStrength::Weak => Some(StrengthParameters {
                parameter_type: "uniaxial_compressive_strength".to_string(),
                lower_bound: Some(1.0),
                upper_bound: Some(5.0),
                typical_value: Some(2.5),
                unit: "MPa".to_string(),
            }),
            RockStrength::ModeratelyWeak => Some(StrengthParameters {
                parameter_type: "uniaxial_compressive_strength".to_string(),
                lower_bound: Some(5.0),
                upper_bound: Some(12.5),
                typical_value: Some(8.0),
                unit: "MPa".to_string(),
            }),
            RockStrength::ModeratelyStrong => Some(StrengthParameters {
                parameter_type: "uniaxial_compressive_strength".to_string(),
                lower_bound: Some(12.5),
                upper_bound: Some(50.0),
                typical_value: Some(25.0),
                unit: "MPa".to_string(),
            }),
            RockStrength::Strong => Some(StrengthParameters {
                parameter_type: "uniaxial_compressive_strength".to_string(),
                lower_bound: Some(50.0),
                upper_bound: Some(100.0),
                typical_value: Some(75.0),
                unit: "MPa".to_string(),
            }),
            RockStrength::VeryStrong => Some(StrengthParameters {
                parameter_type: "uniaxial_compressive_strength".to_string(),
                lower_bound: Some(100.0),
                upper_bound: Some(200.0),
                typical_value: Some(150.0),
                unit: "MPa".to_string(),
            }),
            RockStrength::ExtremelyStrong => Some(StrengthParameters {
                parameter_type: "uniaxial_compressive_strength".to_string(),
                lower_bound: Some(200.0),
                upper_bound: Some(500.0),
                typical_value: Some(300.0),
                unit: "MPa".to_string(),
            }),
        }
    }
}
