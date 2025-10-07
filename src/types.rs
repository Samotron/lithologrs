//! Type definitions for geological descriptions

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MaterialType {
    Soil,
    Rock,
}

impl MaterialType {
    pub fn as_str(&self) -> &'static str {
        match self {
            MaterialType::Soil => "soil",
            MaterialType::Rock => "rock",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Consistency {
    VerySoft,
    Soft,
    Firm,
    Stiff,
    VeryStiff,
    Hard,
    SoftToFirm,
    FirmToStiff,
    StiffToVeryStiff,
}

impl Consistency {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "very soft" => Some(Self::VerySoft),
            "soft" => Some(Self::Soft),
            "firm" => Some(Self::Firm),
            "stiff" => Some(Self::Stiff),
            "very stiff" => Some(Self::VeryStiff),
            "hard" => Some(Self::Hard),
            "soft to firm" => Some(Self::SoftToFirm),
            "firm to stiff" => Some(Self::FirmToStiff),
            "stiff to very stiff" => Some(Self::StiffToVeryStiff),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::VerySoft => "very soft",
            Self::Soft => "soft",
            Self::Firm => "firm",
            Self::Stiff => "stiff",
            Self::VeryStiff => "very stiff",
            Self::Hard => "hard",
            Self::SoftToFirm => "soft to firm",
            Self::FirmToStiff => "firm to stiff",
            Self::StiffToVeryStiff => "stiff to very stiff",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Density {
    VeryLoose,
    Loose,
    MediumDense,
    Dense,
    VeryDense,
}

impl Density {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "very loose" => Some(Self::VeryLoose),
            "loose" => Some(Self::Loose),
            "medium dense" => Some(Self::MediumDense),
            "dense" => Some(Self::Dense),
            "very dense" => Some(Self::VeryDense),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::VeryLoose => "very loose",
            Self::Loose => "loose",
            Self::MediumDense => "medium dense",
            Self::Dense => "dense",
            Self::VeryDense => "very dense",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum SoilType {
    Clay,
    Silt,
    Sand,
    Gravel,
    Peat,
    TopsoilSubsoil,
    Fill,
    Organic,
}

impl SoilType {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_uppercase().as_str() {
            "CLAY" => Some(Self::Clay),
            "SILT" => Some(Self::Silt),
            "SAND" => Some(Self::Sand),
            "GRAVEL" => Some(Self::Gravel),
            "PEAT" => Some(Self::Peat),
            "TOPSOIL" | "SUBSOIL" => Some(Self::TopsoilSubsoil),
            "FILL" => Some(Self::Fill),
            "ORGANIC" => Some(Self::Organic),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Clay => "CLAY",
            Self::Silt => "SILT",
            Self::Sand => "SAND",
            Self::Gravel => "GRAVEL",
            Self::Peat => "PEAT",
            Self::TopsoilSubsoil => "TOPSOIL/SUBSOIL",
            Self::Fill => "FILL",
            Self::Organic => "ORGANIC",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum RockType {
    Limestone,
    Sandstone,
    Mudstone,
    Shale,
    Granite,
    Basalt,
    Chalk,
    Dolomite,
    Quartzite,
    Slate,
    Schist,
    Gneiss,
    Marble,
    Conglomerate,
    Breccia,
}

impl RockType {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "limestone" => Some(Self::Limestone),
            "sandstone" => Some(Self::Sandstone),
            "mudstone" => Some(Self::Mudstone),
            "shale" => Some(Self::Shale),
            "granite" => Some(Self::Granite),
            "basalt" => Some(Self::Basalt),
            "chalk" => Some(Self::Chalk),
            "dolomite" => Some(Self::Dolomite),
            "quartzite" => Some(Self::Quartzite),
            "slate" => Some(Self::Slate),
            "schist" => Some(Self::Schist),
            "gneiss" => Some(Self::Gneiss),
            "marble" => Some(Self::Marble),
            "conglomerate" => Some(Self::Conglomerate),
            "breccia" => Some(Self::Breccia),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Limestone => "LIMESTONE",
            Self::Sandstone => "SANDSTONE",
            Self::Mudstone => "MUDSTONE",
            Self::Shale => "SHALE",
            Self::Granite => "GRANITE",
            Self::Basalt => "BASALT",
            Self::Chalk => "CHALK",
            Self::Dolomite => "DOLOMITE",
            Self::Quartzite => "QUARTZITE",
            Self::Slate => "SLATE",
            Self::Schist => "SCHIST",
            Self::Gneiss => "GNEISS",
            Self::Marble => "MARBLE",
            Self::Conglomerate => "CONGLOMERATE",
            Self::Breccia => "BRECCIA",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RockStrength {
    VeryWeak,
    Weak,
    ModeratelyWeak,
    ModeratelyStrong,
    Strong,
    VeryStrong,
    ExtremelyStrong,
}

impl RockStrength {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "very weak" => Some(Self::VeryWeak),
            "weak" => Some(Self::Weak),
            "moderately weak" => Some(Self::ModeratelyWeak),
            "moderately strong" => Some(Self::ModeratelyStrong),
            "strong" => Some(Self::Strong),
            "very strong" => Some(Self::VeryStrong),
            "extremely strong" => Some(Self::ExtremelyStrong),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::VeryWeak => "very weak",
            Self::Weak => "weak",
            Self::ModeratelyWeak => "moderately weak",
            Self::ModeratelyStrong => "moderately strong",
            Self::Strong => "strong",
            Self::VeryStrong => "very strong",
            Self::ExtremelyStrong => "extremely strong",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WeatheringGrade {
    Fresh,
    SlightlyWeathered,
    ModeratelyWeathered,
    HighlyWeathered,
    CompletelyWeathered,
}

impl WeatheringGrade {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "fresh" => Some(Self::Fresh),
            "slightly weathered" => Some(Self::SlightlyWeathered),
            "moderately weathered" => Some(Self::ModeratelyWeathered),
            "highly weathered" => Some(Self::HighlyWeathered),
            "completely weathered" => Some(Self::CompletelyWeathered),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Fresh => "fresh",
            Self::SlightlyWeathered => "slightly weathered",
            Self::ModeratelyWeathered => "moderately weathered",
            Self::HighlyWeathered => "highly weathered",
            Self::CompletelyWeathered => "completely weathered",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RockStructure {
    Massive,
    Bedded,
    Jointed,
    Fractured,
    Foliated,
    Laminated,
}

impl RockStructure {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "massive" => Some(Self::Massive),
            "bedded" => Some(Self::Bedded),
            "jointed" => Some(Self::Jointed),
            "fractured" => Some(Self::Fractured),
            "foliated" => Some(Self::Foliated),
            "laminated" => Some(Self::Laminated),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Massive => "massive",
            Self::Bedded => "bedded",
            Self::Jointed => "jointed",
            Self::Fractured => "fractured",
            Self::Foliated => "foliated",
            Self::Laminated => "laminated",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Proportion {
    Slightly,
    Moderately,
    Very,
}

impl Proportion {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "slightly" => Some(Self::Slightly),
            "moderately" => Some(Self::Moderately),
            "very" => Some(Self::Very),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Slightly => "slightly",
            Self::Moderately => "moderately",
            Self::Very => "very",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SecondaryConstituent {
    pub proportion: Proportion,
    pub constituent_type: SoilType,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StrengthParameters {
    pub parameter_type: String,
    pub lower_bound: Option<f32>,
    pub upper_bound: Option<f32>,
    pub typical_value: Option<f32>,
    pub unit: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConstituentGuidance {
    pub primary_percentage_min: f32,
    pub primary_percentage_max: f32,
    pub secondary_info: Vec<SecondaryGuidanceInfo>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SecondaryGuidanceInfo {
    pub proportion: Proportion,
    pub percentage_min: f32,
    pub percentage_max: f32,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SoilDescription {
    pub raw_description: String,
    pub material_type: MaterialType,
    
    // Soil properties
    pub consistency: Option<Consistency>,
    pub density: Option<Density>,
    pub secondary_constituents: Vec<SecondaryConstituent>,
    pub primary_soil_type: Option<SoilType>,
    
    // Rock properties
    pub rock_strength: Option<RockStrength>,
    pub weathering_grade: Option<WeatheringGrade>,
    pub rock_structure: Option<RockStructure>,
    pub primary_rock_type: Option<RockType>,
    
    // Strength parameters
    pub strength_parameters: Option<StrengthParameters>,
    
    // Constituent guidance
    pub constituent_guidance: Option<ConstituentGuidance>,
    
    // Common properties
    pub confidence: f32,
    pub warnings: Vec<String>,
    pub is_valid: bool,
}

impl SoilDescription {
    pub fn new(description: &str, material_type: MaterialType) -> Self {
        Self {
            raw_description: description.to_string(),
            material_type,
            consistency: None,
            density: None,
            secondary_constituents: Vec::new(),
            primary_soil_type: None,
            rock_strength: None,
            weathering_grade: None,
            rock_structure: None,
            primary_rock_type: None,
            strength_parameters: None,
            constituent_guidance: None,
            confidence: 1.0,
            warnings: Vec::new(),
            is_valid: true,
        }
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}
