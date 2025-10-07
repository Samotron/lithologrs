//! Basic example of using the lithologrs library

use lithologrs::{parse, Parser};

fn main() {
    println!("=== Lithologrs Library Example ===\n");

    // Example 1: Simple parsing
    println!("1. Simple parsing:");
    match parse("Firm CLAY") {
        Ok(desc) => {
            println!("   Raw: {}", desc.raw_description);
            println!("   Type: {}", desc.material_type.as_str());
            if let Some(consistency) = desc.consistency {
                println!("   Consistency: {}", consistency.as_str());
            }
            if let Some(soil_type) = desc.primary_soil_type {
                println!("   Soil: {}", soil_type.as_str());
            }
        }
        Err(e) => eprintln!("   Error: {}", e),
    }

    // Example 2: Rock description
    println!("\n2. Rock description:");
    match parse("Strong slightly weathered LIMESTONE") {
        Ok(desc) => {
            println!("   Type: {}", desc.material_type.as_str());
            if let Some(strength) = desc.rock_strength {
                println!("   Strength: {}", strength.as_str());
            }
            if let Some(weathering) = desc.weathering_grade {
                println!("   Weathering: {}", weathering.as_str());
            }
            if let Some(rock_type) = desc.primary_rock_type {
                println!("   Rock: {}", rock_type.as_str());
            }
        }
        Err(e) => eprintln!("   Error: {}", e),
    }

    // Example 3: Complex soil with secondary constituents
    println!("\n3. Complex soil description:");
    match parse("Firm to stiff slightly sandy gravelly CLAY") {
        Ok(desc) => {
            println!("   Raw: {}", desc.raw_description);
            if let Some(consistency) = desc.consistency {
                println!("   Consistency: {}", consistency.as_str());
            }
            println!("   Secondary constituents: {}", desc.secondary_constituents.len());
            for sc in &desc.secondary_constituents {
                println!("     - {} {}", sc.proportion.as_str(), sc.constituent_type.as_str());
            }
        }
        Err(e) => eprintln!("   Error: {}", e),
    }

    // Example 4: With strength parameters
    println!("\n4. Strength parameters:");
    match parse("Dense SAND") {
        Ok(desc) => {
            if let Some(params) = &desc.strength_parameters {
                println!("   Parameter: {}", params.parameter_type);
                println!("   Range: {:.1} - {:.1} {}", 
                    params.lower_bound.unwrap_or(0.0),
                    params.upper_bound.unwrap_or(0.0),
                    params.unit
                );
                if let Some(typical) = params.typical_value {
                    println!("   Typical: {:.1} {}", typical, params.unit);
                }
            }
        }
        Err(e) => eprintln!("   Error: {}", e),
    }

    // Example 5: JSON serialization
    println!("\n5. JSON output:");
    match parse("Firm CLAY") {
        Ok(desc) => {
            match desc.to_json() {
                Ok(json) => println!("{}", json),
                Err(e) => eprintln!("   JSON error: {}", e),
            }
        }
        Err(e) => eprintln!("   Error: {}", e),
    }

    // Example 6: Batch processing with reusable parser
    println!("\n6. Batch processing:");
    let descriptions = vec![
        "Firm CLAY",
        "Dense SAND",
        "Strong LIMESTONE",
        "Stiff slightly sandy CLAY",
    ];

    let mut parser = Parser::new();
    for desc_str in descriptions {
        match parser.parse(desc_str) {
            Ok(desc) => {
                println!("   ✓ {} -> {}", 
                    desc_str, 
                    desc.material_type.as_str()
                );
            }
            Err(e) => println!("   ✗ {} -> Error: {}", desc_str, e),
        }
    }

    // Example 7: Validation warnings
    println!("\n7. Validation warnings:");
    match parse("CLAY") {
        Ok(desc) => {
            println!("   Valid: {}", desc.is_valid);
            println!("   Confidence: {:.2}", desc.confidence);
            if !desc.warnings.is_empty() {
                println!("   Warnings:");
                for warning in &desc.warnings {
                    println!("     ⚠ {}", warning);
                }
            }
        }
        Err(e) => eprintln!("   Error: {}", e),
    }

    println!("\n=== End of examples ===");
}
