//! Litholog - A geological description parser for BS5930 standard descriptions
//!
//! This library provides functionality to parse geological descriptions following
//! the BS5930 standard and extract structured information.

pub mod parser;
pub mod types;

pub use parser::Parser;
pub use types::*;

/// Parse a geological description string
pub fn parse(description: &str) -> Result<SoilDescription, String> {
    let mut parser = Parser::new();
    parser.parse(description)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_parse() {
        let result = parse("Firm CLAY");
        assert!(result.is_ok());
        let desc = result.unwrap();
        assert_eq!(desc.material_type, MaterialType::Soil);
    }
}
