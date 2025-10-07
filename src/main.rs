use clap::{Parser, ValueEnum};
use lithologrs::{parse, SoilDescription};
use std::fs;
use std::io::{self, BufRead};

#[derive(Parser)]
#[command(name = "lithologrs")]
#[command(author, version, about = "A geological description parser for BS5930 standard descriptions", long_about = None)]
struct Cli {
    /// Geological description to parse
    #[arg(value_name = "DESCRIPTION")]
    description: Option<String>,

    /// Read descriptions from a file (one per line)
    #[arg(short, long, value_name = "FILE")]
    file: Option<String>,

    /// Output format
    #[arg(short = 'm', long, value_enum, default_value = "compact")]
    mode: OutputMode,

    /// Output as JSON
    #[arg(short, long)]
    json: bool,

    /// Interactive mode
    #[arg(short, long)]
    interactive: bool,

    /// Show confidence scores
    #[arg(short, long)]
    confidence: bool,
}

#[derive(Copy, Clone, PartialEq, Eq, ValueEnum)]
enum OutputMode {
    Compact,
    Verbose,
    Pretty,
    Summary,
}

fn main() {
    let cli = Cli::parse();

    if cli.interactive {
        run_interactive_mode(&cli);
    } else if let Some(ref file_path) = cli.file {
        process_file(file_path, &cli);
    } else if let Some(ref description) = cli.description {
        process_description(description, &cli);
    } else {
        eprintln!("Error: Please provide a description, use --file, or --interactive");
        std::process::exit(1);
    }
}

fn run_interactive_mode(cli: &Cli) {
    println!("Litholog Interactive Mode");
    println!("Enter geological descriptions (Ctrl+D or 'exit' to quit):\n");

    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    while let Some(Ok(line)) = lines.next() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if line.eq_ignore_ascii_case("exit") || line.eq_ignore_ascii_case("quit") {
            break;
        }

        process_description(line, cli);
        println!();
    }
}

fn process_file(file_path: &str, cli: &Cli) {
    let content = match fs::read_to_string(file_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error reading file '{}': {}", file_path, e);
            std::process::exit(1);
        }
    };

    for (i, line) in content.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        if !cli.json && cli.mode != OutputMode::Summary {
            println!("--- Line {} ---", i + 1);
        }
        process_description(line, cli);
        
        if !cli.json {
            println!();
        }
    }
}

fn process_description(description: &str, cli: &Cli) {
    match parse(description) {
        Ok(result) => {
            if cli.json {
                print_json(&result);
            } else {
                match cli.mode {
                    OutputMode::Compact => print_compact(&result, cli.confidence),
                    OutputMode::Verbose => print_verbose(&result),
                    OutputMode::Pretty => print_pretty(&result),
                    OutputMode::Summary => print_summary(&result),
                }
            }
        }
        Err(e) => {
            eprintln!("Error parsing '{}': {}", description, e);
        }
    }
}

fn print_json(result: &SoilDescription) {
    match result.to_json() {
        Ok(json) => println!("{}", json),
        Err(e) => eprintln!("Error serializing to JSON: {}", e),
    }
}

fn print_compact(result: &SoilDescription, show_confidence: bool) {
    print!("\"{}\" -> ", result.raw_description);
    print!("{}", result.material_type.as_str());

    match result.material_type {
        lithologrs::MaterialType::Soil => {
            if let Some(consistency) = result.consistency {
                print!(" | {}", consistency.as_str());
            }
            if let Some(density) = result.density {
                print!(" | {}", density.as_str());
            }
            if let Some(soil_type) = result.primary_soil_type {
                print!(" | {}", soil_type.as_str());
            }
        }
        lithologrs::MaterialType::Rock => {
            if let Some(strength) = result.rock_strength {
                print!(" | {}", strength.as_str());
            }
            if let Some(weathering) = result.weathering_grade {
                print!(" | {}", weathering.as_str());
            }
            if let Some(structure) = result.rock_structure {
                print!(" | {}", structure.as_str());
            }
            if let Some(rock_type) = result.primary_rock_type {
                print!(" | {}", rock_type.as_str());
            }
        }
    }

    if !result.secondary_constituents.is_empty() {
        print!(" | Secondary: ");
        for (i, sc) in result.secondary_constituents.iter().enumerate() {
            if i > 0 {
                print!(", ");
            }
            print!("{} {}", sc.proportion.as_str(), sc.constituent_type.as_str());
        }
    }

    if show_confidence {
        print!(" | confidence: {:.2}", result.confidence);
    }

    println!();

    if !result.warnings.is_empty() {
        for warning in &result.warnings {
            println!("  ⚠ {}", warning);
        }
    }
}

fn print_verbose(result: &SoilDescription) {
    println!("Raw Description: {}", result.raw_description);
    println!("Material Type: {}", result.material_type.as_str());
    
    if let Some(consistency) = result.consistency {
        println!("Consistency: {}", consistency.as_str());
    }
    if let Some(density) = result.density {
        println!("Density: {}", density.as_str());
    }
    if let Some(soil_type) = result.primary_soil_type {
        println!("Primary Soil Type: {}", soil_type.as_str());
    }
    if let Some(strength) = result.rock_strength {
        println!("Rock Strength: {}", strength.as_str());
    }
    if let Some(weathering) = result.weathering_grade {
        println!("Weathering Grade: {}", weathering.as_str());
    }
    if let Some(structure) = result.rock_structure {
        println!("Rock Structure: {}", structure.as_str());
    }
    if let Some(rock_type) = result.primary_rock_type {
        println!("Primary Rock Type: {}", rock_type.as_str());
    }
    
    if !result.secondary_constituents.is_empty() {
        println!("Secondary Constituents:");
        for sc in &result.secondary_constituents {
            println!("  - {} {}", sc.proportion.as_str(), sc.constituent_type.as_str());
        }
    }

    if let Some(ref params) = result.strength_parameters {
        println!("Strength Parameters:");
        println!("  Type: {}", params.parameter_type);
        if let Some(lower) = params.lower_bound {
            print!("  Range: {}", lower);
            if let Some(upper) = params.upper_bound {
                print!(" - {}", upper);
            } else {
                print!("+");
            }
            println!(" {}", params.unit);
        }
        if let Some(typical) = params.typical_value {
            println!("  Typical: {} {}", typical, params.unit);
        }
    }

    println!("Confidence: {:.2}", result.confidence);
    println!("Valid: {}", result.is_valid);

    if !result.warnings.is_empty() {
        println!("Warnings:");
        for warning in &result.warnings {
            println!("  ⚠ {}", warning);
        }
    }
}

fn print_pretty(result: &SoilDescription) {
    println!("╔═══════════════════════════════════════════════════════");
    println!("║ {}", result.raw_description);
    println!("╠═══════════════════════════════════════════════════════");
    println!("║ Material: {}", result.material_type.as_str());
    
    match result.material_type {
        lithologrs::MaterialType::Soil => {
            if let Some(consistency) = result.consistency {
                println!("║ Consistency: {}", consistency.as_str());
            }
            if let Some(density) = result.density {
                println!("║ Density: {}", density.as_str());
            }
            if let Some(soil_type) = result.primary_soil_type {
                println!("║ Type: {}", soil_type.as_str());
            }
        }
        lithologrs::MaterialType::Rock => {
            if let Some(strength) = result.rock_strength {
                println!("║ Strength: {}", strength.as_str());
            }
            if let Some(weathering) = result.weathering_grade {
                println!("║ Weathering: {}", weathering.as_str());
            }
            if let Some(structure) = result.rock_structure {
                println!("║ Structure: {}", structure.as_str());
            }
            if let Some(rock_type) = result.primary_rock_type {
                println!("║ Type: {}", rock_type.as_str());
            }
        }
    }

    if !result.secondary_constituents.is_empty() {
        println!("║ Secondary:");
        for sc in &result.secondary_constituents {
            println!("║   • {} {}", sc.proportion.as_str(), sc.constituent_type.as_str());
        }
    }

    println!("╚═══════════════════════════════════════════════════════");
}

fn print_summary(result: &SoilDescription) {
    match result.material_type {
        lithologrs::MaterialType::Soil => {
            if let Some(soil_type) = result.primary_soil_type {
                print!("{}", soil_type.as_str());
            } else {
                print!("UNKNOWN");
            }
        }
        lithologrs::MaterialType::Rock => {
            if let Some(rock_type) = result.primary_rock_type {
                print!("{}", rock_type.as_str());
            } else {
                print!("UNKNOWN");
            }
        }
    }
    println!();
}
