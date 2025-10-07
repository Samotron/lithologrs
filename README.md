# Lithologrs

A fast, accurate Rust library and CLI tool for parsing geological descriptions following the BS5930 standard. This is a Rust port of the original [Litholog](../litholog) Zig library.

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

## Overview

Lithologrs can parse complex soil and rock descriptions and extract structured information including:

- Material type (soil/rock)
- Consistency, density, and strength properties
- Primary and secondary constituents
- Weathering grades and rock structures
- Quantitative strength parameters with typical values and ranges

## Quick Start

### Installation

```bash
# Clone the repository
git clone https://github.com/yourusername/lithologrs.git
cd lithologrs

# Build the project
cargo build --release

# Install globally (optional)
cargo install --path .
```

### Library Usage

Add to your `Cargo.toml`:

```toml
[dependencies]
lithologrs = "0.1"
```

```rust
use lithologrs::parse;

fn main() {
    let description = parse("Firm CLAY").unwrap();
    
    println!("Material type: {}", description.material_type.as_str());
    println!("Consistency: {}", description.consistency.unwrap().as_str());
    println!("Soil type: {}", description.primary_soil_type.unwrap().as_str());
    
    // Get strength parameters
    if let Some(params) = description.strength_parameters {
        println!("Strength: {}-{} {}", 
            params.lower_bound.unwrap(),
            params.upper_bound.unwrap(),
            params.unit
        );
    }
    
    // Serialize to JSON
    let json = description.to_json().unwrap();
    println!("{}", json);
}
```

### CLI Usage

```bash
# Basic parsing
lithologrs "Firm CLAY"

# JSON output
lithologrs --json "Dense SAND"

# Verbose mode
lithologrs --mode verbose "Strong LIMESTONE"

# Pretty output
lithologrs --mode pretty "Moderately strong slightly weathered jointed SANDSTONE"

# Batch processing from file
lithologrs --file descriptions.txt

# Interactive mode
lithologrs --interactive

# Show confidence scores
lithologrs --confidence "CLAY"
```

## Features

### Supported Descriptions

- **Soil types**: Clay, silt, sand, gravel, peat, organic materials, fill
- **Rock types**: Limestone, sandstone, mudstone, shale, granite, basalt, chalk, and more
- **Consistency**: Very soft to hard (for cohesive soils)
- **Density**: Very loose to very dense (for granular soils)
- **Rock strength**: Very weak to extremely strong
- **Weathering**: Fresh to completely weathered
- **Rock structure**: Massive, bedded, jointed, fractured, foliated, laminated
- **Secondary constituents**: Slightly/moderately/very sandy, silty, etc.
- **Strength parameters**: UCS, undrained shear strength, SPT N-values

### Example Parseable Descriptions

```
Firm CLAY
Dense SAND
Strong LIMESTONE
Firm to stiff slightly sandy gravelly CLAY
Moderately strong slightly weathered jointed SANDSTONE
Weak highly weathered MUDSTONE
Very dense slightly silty fine to coarse SAND
```

## CLI Options

```
Usage: lithologrs [OPTIONS] [DESCRIPTION]

Arguments:
  [DESCRIPTION]  Geological description to parse

Options:
  -f, --file <FILE>     Read descriptions from a file (one per line)
  -m, --mode <MODE>     Output format [default: compact] [possible values: compact, verbose, pretty, summary]
  -j, --json            Output as JSON
  -i, --interactive     Interactive mode
  -c, --confidence      Show confidence scores
  -h, --help            Print help
  -V, --version         Print version
```

## Output Formats

### Compact (default)
```
"Firm CLAY" -> soil | firm | CLAY
```

### Verbose
```
Raw Description: Firm CLAY
Material Type: soil
Consistency: firm
Primary Soil Type: CLAY
Strength Parameters:
  Type: undrained_shear_strength
  Range: 25 - 50 kPa
  Typical: 37 kPa
Confidence: 1.00
Valid: true
```

### Pretty
```
╔═══════════════════════════════════════════════════════
║ Firm CLAY
╠═══════════════════════════════════════════════════════
║ Material: soil
║ Consistency: firm
║ Type: CLAY
╚═══════════════════════════════════════════════════════
```

### JSON
```json
{
  "raw_description": "Firm CLAY",
  "material_type": "soil",
  "consistency": "firm",
  "primary_soil_type": "CLAY",
  "strength_parameters": {
    "parameter_type": "undrained_shear_strength",
    "lower_bound": 25.0,
    "upper_bound": 50.0,
    "typical_value": 37.0,
    "unit": "kPa"
  },
  "confidence": 1.0,
  "is_valid": true
}
```

## Library API

### Main Functions

```rust
// Parse a description
pub fn parse(description: &str) -> Result<SoilDescription, String>

// Create a parser instance for reuse
let mut parser = Parser::new();
let result = parser.parse("Firm CLAY")?;
```

### Core Types

```rust
pub struct SoilDescription {
    pub raw_description: String,
    pub material_type: MaterialType,
    pub consistency: Option<Consistency>,
    pub density: Option<Density>,
    pub primary_soil_type: Option<SoilType>,
    pub rock_strength: Option<RockStrength>,
    pub weathering_grade: Option<WeatheringGrade>,
    pub rock_structure: Option<RockStructure>,
    pub primary_rock_type: Option<RockType>,
    pub secondary_constituents: Vec<SecondaryConstituent>,
    pub strength_parameters: Option<StrengthParameters>,
    pub constituent_guidance: Option<ConstituentGuidance>,
    pub confidence: f32,
    pub warnings: Vec<String>,
    pub is_valid: bool,
}

pub enum MaterialType { Soil, Rock }
pub enum Consistency { VerySoft, Soft, Firm, Stiff, VeryStiff, Hard, ... }
pub enum Density { VeryLoose, Loose, MediumDense, Dense, VeryDense }
pub enum SoilType { Clay, Silt, Sand, Gravel, Peat, ... }
pub enum RockType { Limestone, Sandstone, Mudstone, Granite, ... }
pub enum RockStrength { VeryWeak, Weak, ModeratelyWeak, ... }
pub enum WeatheringGrade { Fresh, SlightlyWeathered, ... }
pub enum RockStructure { Massive, Bedded, Jointed, ... }
```

## Development

### Building

```bash
# Debug build
cargo build

# Release build (optimized)
cargo build --release

# Build and install
cargo install --path .
```

### Testing

```bash
# Run all tests
cargo test

# Run specific test
cargo test test_parse_simple_clay_description

# Run tests with output
cargo test -- --nocapture

# Run benchmarks (if available)
cargo bench
```

### Project Structure

```
lithologrs/
├── src/
│   ├── lib.rs              # Library entry point
│   ├── main.rs             # CLI application
│   ├── types.rs            # Core type definitions
│   └── parser/
│       ├── mod.rs          # Parser implementation
│       ├── lexer.rs        # Tokenization
│       ├── strength_db.rs  # Strength parameter database
│       ├── constituent_db.rs  # Constituent guidance
│       ├── validation.rs   # Description validation
│       └── tests.rs        # Comprehensive tests
├── Cargo.toml              # Project configuration
└── README.md               # This file
```

## Validation

The parser performs automatic validation:

- **Cohesive soils** (clay, silt) should have consistency descriptors
- **Granular soils** (sand, gravel) should have density descriptors
- **Rock descriptions** should include strength descriptors
- Warnings are generated for incomplete or inconsistent descriptions
- Confidence scores reflect the completeness and correctness of the description

## Strength Parameters

The library provides strength parameter ranges based on BS5930 standards:

- **Cohesive soils**: Undrained shear strength (cu) in kPa
- **Granular soils**: SPT N-values (blows/300mm)
- **Rock**: Uniaxial compressive strength (UCS) in MPa

Each descriptor provides:
- Lower bound
- Upper bound  
- Typical value
- Engineering units

## Standards Compliance

This parser implements rules based on:

- **BS 5930:2015** - Code of practice for ground investigations
- **Eurocode 7** - Geotechnical design standards
- **Industry best practices** for geological description

## Performance

- **Parsing speed**: Very fast, suitable for processing thousands of descriptions
- **Memory usage**: Minimal, all allocations are tracked
- **Binary size**: Small, optimized release builds
- **Zero-copy**: Where possible, to minimize allocations

## Comparison with Zig Version

This Rust implementation provides:

- ✅ **Same parsing accuracy** as the original Zig version
- ✅ **All test cases pass** with identical results
- ✅ **Matching strength parameters** from BS5930
- ✅ **CLI compatibility** with similar interface
- ✅ **Memory safety** with Rust's ownership system
- ✅ **Type safety** with strong compile-time guarantees
- ✅ **Better integration** with Rust ecosystems via Cargo

## License

MIT License - see [LICENSE](../LICENSE) file for details.

## Contributing

Contributions are welcome! Please:

1. Fork the repository
2. Create a feature branch
3. Add tests for new functionality
4. Ensure all tests pass (`cargo test`)
5. Submit a pull request

## Support

- 📖 [Documentation](https://docs.rs/lithologrs)
- 🐛 [Issue Tracker](https://github.com/yourusername/lithologrs/issues)
- 💬 [Discussions](https://github.com/yourusername/lithologrs/discussions)

## Acknowledgments

- Original Zig implementation by the Litholog team
- BS 5930 standard for geological description formats
- Rust community for excellent tooling and libraries
