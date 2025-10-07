//! Lexer for tokenizing geological descriptions

use crate::types::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenType {
    Word,
    ConsistencyRange,
    Consistency,
    Density,
    Proportion,
    SoilType,
    RockType,
    RockStrength,
    WeatheringGrade,
    RockStructure,
    Adjective,
    Unknown,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub token_type: TokenType,
    pub value: String,
    pub start: usize,
    pub end: usize,
}

pub struct Lexer {
    input: String,
    tokens: Vec<Token>,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        Self {
            input: input.to_string(),
            tokens: Vec::new(),
        }
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, String> {
        let mut pos = 0;

        while pos < self.input.len() {
            // Skip whitespace
            while pos < self.input.len() && self.input.chars().nth(pos).unwrap().is_whitespace() {
                pos += 1;
            }

            if pos >= self.input.len() {
                break;
            }

            // Try to match multi-word patterns first
            if let Some((token, new_pos)) = self.match_consistency_range(pos) {
                self.tokens.push(token);
                pos = new_pos;
                continue;
            }

            if let Some((token, new_pos)) = self.match_multi_word(pos) {
                self.tokens.push(token);
                pos = new_pos;
                continue;
            }

            // Match single words
            let start = pos;
            while pos < self.input.len() && !self.input.chars().nth(pos).unwrap().is_whitespace() {
                pos += 1;
            }

            let word = &self.input[start..pos];
            let token_type = self.classify_word(word);

            self.tokens.push(Token {
                token_type,
                value: word.to_string(),
                start,
                end: pos,
            });
        }

        Ok(self.tokens.clone())
    }

    fn match_consistency_range(&self, pos: usize) -> Option<(Token, usize)> {
        let patterns = [
            "soft to firm",
            "firm to stiff",
            "stiff to very stiff",
            "very soft to soft",
        ];

        for pattern in &patterns {
            if let Some(end_pos) = self.match_pattern(pattern, pos) {
                return Some((
                    Token {
                        token_type: TokenType::ConsistencyRange,
                        value: self.input[pos..end_pos].to_string(),
                        start: pos,
                        end: end_pos,
                    },
                    end_pos,
                ));
            }
        }

        None
    }

    fn match_multi_word(&self, pos: usize) -> Option<(Token, usize)> {
        // Multi-word consistency terms
        let consistency_patterns = [
            "very soft", "very stiff", "soft", "firm", "stiff", "hard",
        ];
        
        for pattern in &consistency_patterns {
            if let Some(end_pos) = self.match_pattern(pattern, pos) {
                return Some((
                    Token {
                        token_type: TokenType::Consistency,
                        value: self.input[pos..end_pos].to_string(),
                        start: pos,
                        end: end_pos,
                    },
                    end_pos,
                ));
            }
        }

        // Multi-word density terms
        let density_patterns = [
            "very loose", "very dense", "medium dense", "loose", "dense",
        ];
        
        for pattern in &density_patterns {
            if let Some(end_pos) = self.match_pattern(pattern, pos) {
                return Some((
                    Token {
                        token_type: TokenType::Density,
                        value: self.input[pos..end_pos].to_string(),
                        start: pos,
                        end: end_pos,
                    },
                    end_pos,
                ));
            }
        }

        // Multi-word rock strength terms
        let strength_patterns = [
            "very weak", "moderately weak", "moderately strong", "very strong",
            "extremely strong", "weak", "strong",
        ];
        
        for pattern in &strength_patterns {
            if let Some(end_pos) = self.match_pattern(pattern, pos) {
                return Some((
                    Token {
                        token_type: TokenType::RockStrength,
                        value: self.input[pos..end_pos].to_string(),
                        start: pos,
                        end: end_pos,
                    },
                    end_pos,
                ));
            }
        }

        // Multi-word weathering grades
        let weathering_patterns = [
            "slightly weathered", "moderately weathered", "highly weathered",
            "completely weathered", "fresh",
        ];
        
        for pattern in &weathering_patterns {
            if let Some(end_pos) = self.match_pattern(pattern, pos) {
                return Some((
                    Token {
                        token_type: TokenType::WeatheringGrade,
                        value: self.input[pos..end_pos].to_string(),
                        start: pos,
                        end: end_pos,
                    },
                    end_pos,
                ));
            }
        }

        None
    }

    fn match_pattern(&self, pattern: &str, pos: usize) -> Option<usize> {
        let remaining = &self.input[pos..];
        let pattern_lower = pattern.to_lowercase();
        
        if remaining.len() < pattern.len() {
            return None;
        }

        let candidate = remaining[..pattern.len()].to_lowercase();
        
        if candidate == pattern_lower {
            // Make sure we're at a word boundary
            let end_pos = pos + pattern.len();
            if end_pos >= self.input.len() || 
               self.input.chars().nth(end_pos).unwrap().is_whitespace() {
                return Some(end_pos);
            }
        }

        None
    }

    fn classify_word(&self, word: &str) -> TokenType {
        let word_lower = word.to_lowercase();

        // Check proportions
        if ["slightly", "moderately", "very"].contains(&word_lower.as_str()) {
            return TokenType::Proportion;
        }

        // Check soil types
        if SoilType::from_str(word).is_some() {
            return TokenType::SoilType;
        }

        // Check rock types
        if RockType::from_str(word).is_some() {
            return TokenType::RockType;
        }

        // Check rock structures
        if ["massive", "bedded", "jointed", "fractured", "foliated", "laminated"]
            .contains(&word_lower.as_str())
        {
            return TokenType::RockStructure;
        }

        // Check adjectives (for secondary constituents)
        // These adjectives correspond to soil types
        if word_lower.ends_with("y") {
            // sandy -> sand, silty -> silt, clayey -> clay, gravelly -> gravel, peaty -> peat
            let base = if word_lower == "clayey" {
                "clay"
            } else if word_lower == "sandy" {
                "sand"
            } else if word_lower == "silty" {
                "silt"
            } else if word_lower == "gravelly" {
                "gravel"
            } else if word_lower == "peaty" {
                "peat"
            } else {
                return TokenType::Word;
            };
            
            // Verify this is a valid soil type
            if SoilType::from_str(base).is_some() {
                return TokenType::Adjective;
            }
        }

        TokenType::Word
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_tokenization() {
        let mut lexer = Lexer::new("Firm CLAY");
        let tokens = lexer.tokenize().unwrap();
        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0].token_type, TokenType::Consistency);
        assert_eq!(tokens[1].token_type, TokenType::SoilType);
    }

    #[test]
    fn test_multi_word_consistency() {
        let mut lexer = Lexer::new("very soft CLAY");
        let tokens = lexer.tokenize().unwrap();
        assert_eq!(tokens[0].token_type, TokenType::Consistency);
        assert_eq!(tokens[0].value, "very soft");
    }

    #[test]
    fn test_consistency_range() {
        let mut lexer = Lexer::new("firm to stiff CLAY");
        let tokens = lexer.tokenize().unwrap();
        assert_eq!(tokens[0].token_type, TokenType::ConsistencyRange);
        assert_eq!(tokens[0].value, "firm to stiff");
    }

    #[test]
    fn test_complex_description_tokens() {
        let mut lexer = Lexer::new("Firm to stiff slightly sandy gravelly CLAY");
        let tokens = lexer.tokenize().unwrap();
        
        println!("Tokens:");
        for (i, token) in tokens.iter().enumerate() {
            println!("  {}: {:?} = '{}'", i, token.token_type, token.value);
        }
        
        assert_eq!(tokens[0].token_type, TokenType::ConsistencyRange);
        assert_eq!(tokens[1].token_type, TokenType::Proportion);
        assert_eq!(tokens[2].token_type, TokenType::Adjective);
        assert_eq!(tokens[3].token_type, TokenType::Adjective);
        assert_eq!(tokens[4].token_type, TokenType::SoilType);
    }
}
