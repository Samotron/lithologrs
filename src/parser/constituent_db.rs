//! Constituent database for soil composition guidance

use crate::types::*;

pub struct ConstituentDatabase;

impl ConstituentDatabase {
    pub fn new() -> Self {
        Self
    }

    pub fn get_guidance(
        &self,
        _primary: SoilType,
        secondaries: &[SecondaryConstituent],
    ) -> Option<ConstituentGuidance> {
        if secondaries.is_empty() {
            return None;
        }

        // Calculate primary percentage based on secondary constituents
        let mut primary_min = 100.0;
        let mut primary_max = 100.0;
        let mut secondary_info = Vec::new();

        for constituent in secondaries {
            let (percentage_min, percentage_max, desc) = match constituent.proportion {
                Proportion::Slightly => (5.0, 20.0, "5-20%".to_string()),
                Proportion::Moderately => (20.0, 35.0, "20-35%".to_string()),
                Proportion::Very => (35.0, 50.0, "35-50%".to_string()),
            };

            primary_min -= percentage_max;
            primary_max -= percentage_min;

            secondary_info.push(SecondaryGuidanceInfo {
                proportion: constituent.proportion,
                percentage_min,
                percentage_max,
                description: desc,
            });
        }

        // Ensure primary is at least 35% for it to be considered primary
        primary_min = primary_min.max(35.0);
        primary_max = primary_max.max(50.0);

        Some(ConstituentGuidance {
            primary_percentage_min: primary_min,
            primary_percentage_max: primary_max,
            secondary_info,
        })
    }
}
