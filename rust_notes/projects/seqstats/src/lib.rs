//! # seqstats
//!
//! Small DNA utilities used in notebook 04 to show unit tests, integration
//! tests and documentation tests side by side.

use std::fmt;

/// One record from a FASTA file.
#[derive(Debug, Clone, PartialEq)]
pub struct Record {
    pub id: String,
    pub seq: String,
}

/// Everything that can go wrong while reading FASTA text.
#[derive(Debug, PartialEq)]
pub enum ParseError {
    /// The text did not start with a `>` header line.
    MissingHeader { line: usize },
    /// A header line had no identifier after the `>`.
    EmptyId { line: usize },
    /// A sequence line held a character that is not A, C, G, T or N.
    InvalidBase { line: usize, base: char },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::MissingHeader { line } => write!(f, "line {line}: expected a '>' header"),
            ParseError::EmptyId { line } => write!(f, "line {line}: header has no identifier"),
            ParseError::InvalidBase { line, base } => write!(f, "line {line}: invalid base {base:?}"),
        }
    }
}

impl std::error::Error for ParseError {}

/// Parses FASTA text into records.
///
/// Sequence lines are joined and upper-cased. Blank lines are ignored.
///
/// # Examples
///
/// ```
/// let records = seqstats::parse_fasta(">a\nACGT\nGG\n>b\nTTA\n").unwrap();
/// assert_eq!(records.len(), 2);
/// assert_eq!(records[0].seq, "ACGTGG");
/// ```
///
/// # Errors
///
/// Returns a [`ParseError`] that names the line where the problem is.
///
/// ```
/// use seqstats::{parse_fasta, ParseError};
/// assert_eq!(parse_fasta("ACGT"), Err(ParseError::MissingHeader { line: 1 }));
/// ```
pub fn parse_fasta(text: &str) -> Result<Vec<Record>, ParseError> {
    let mut records: Vec<Record> = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let line_no = i + 1;
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(header) = line.strip_prefix('>') {
            let id = header.split_whitespace().next().ok_or(ParseError::EmptyId { line: line_no })?;
            records.push(Record { id: id.to_string(), seq: String::new() });
        } else {
            let current = records.last_mut().ok_or(ParseError::MissingHeader { line: line_no })?;
            for base in line.chars() {
                let upper = base.to_ascii_uppercase();
                if !matches!(upper, 'A' | 'C' | 'G' | 'T' | 'N') {
                    return Err(ParseError::InvalidBase { line: line_no, base });
                }
                current.seq.push(upper);
            }
        }
    }
    Ok(records)
}

/// Fraction of G and C bases, or `None` for an empty sequence.
///
/// ```
/// assert_eq!(seqstats::gc_content("GGCC"), Some(1.0));
/// assert_eq!(seqstats::gc_content(""), None);
/// ```
pub fn gc_content(seq: &str) -> Option<f64> {
    if seq.is_empty() {
        return None;
    }
    let gc = seq.chars().filter(|b| matches!(b, 'G' | 'C')).count();
    Some(gc as f64 / seq.len() as f64)
}

/// Translates DNA into a protein, one letter per codon, stopping at the first stop codon.
///
/// ```
/// assert_eq!(seqstats::translate("ATGGCCTAAGGG"), "MA");
/// ```
pub fn translate(dna: &str) -> String {
    let mut protein = String::new();
    for i in (0..dna.len() / 3).map(|c| c * 3) {
        match codon_to_amino_acid(&dna[i..i + 3]) {
            Some('*') => break,
            Some(aa) => protein.push(aa),
            None => protein.push('X'),
        }
    }
    protein
}

fn codon_to_amino_acid(codon: &str) -> Option<char> {
    let aa = match codon {
        "TTT" | "TTC" => 'F',
        "TTA" | "TTG" | "CTT" | "CTC" | "CTA" | "CTG" => 'L',
        "ATT" | "ATC" | "ATA" => 'I',
        "ATG" => 'M',
        "GTT" | "GTC" | "GTA" | "GTG" => 'V',
        "TCT" | "TCC" | "TCA" | "TCG" | "AGT" | "AGC" => 'S',
        "CCT" | "CCC" | "CCA" | "CCG" => 'P',
        "ACT" | "ACC" | "ACA" | "ACG" => 'T',
        "GCT" | "GCC" | "GCA" | "GCG" => 'A',
        "TAT" | "TAC" => 'Y',
        "TAA" | "TAG" | "TGA" => '*',
        "CAT" | "CAC" => 'H',
        "CAA" | "CAG" => 'Q',
        "AAT" | "AAC" => 'N',
        "AAA" | "AAG" => 'K',
        "GAT" | "GAC" => 'D',
        "GAA" | "GAG" => 'E',
        "TGT" | "TGC" => 'C',
        "TGG" => 'W',
        "CGT" | "CGC" | "CGA" | "CGG" | "AGA" | "AGG" => 'R',
        "GGT" | "GGC" | "GGA" | "GGG" => 'G',
        _ => return None,
    };
    Some(aa)
}

// Unit tests live next to the code they test, in a module that is only
// compiled for `cargo test`. They can reach private functions.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_two_records() {
        let r = parse_fasta(">a desc\nacgt\n\n>b\nNNA\n").unwrap();
        assert_eq!(r, vec![
            Record { id: "a".into(), seq: "ACGT".into() },
            Record { id: "b".into(), seq: "NNA".into() },
        ]);
    }

    #[test]
    fn rejects_sequence_before_header() {
        assert_eq!(parse_fasta("ACGT\n>a\n"), Err(ParseError::MissingHeader { line: 1 }));
    }

    #[test]
    fn reports_the_line_of_a_bad_base() {
        let err = parse_fasta(">a\nACGT\nACXT\n").unwrap_err();
        assert_eq!(err, ParseError::InvalidBase { line: 3, base: 'X' });
        assert_eq!(err.to_string(), "line 3: invalid base 'X'");
    }

    #[test]
    fn gc_of_empty_is_none() {
        assert_eq!(gc_content(""), None);
    }

    #[test]
    fn gc_is_a_fraction() {
        let gc = gc_content("ATGC").unwrap();
        assert!((gc - 0.5).abs() < 1e-12, "expected 0.5, got {gc}");
    }

    #[test]
    fn private_codon_lookup() {
        assert_eq!(codon_to_amino_acid("TGG"), Some('W'));
        assert_eq!(codon_to_amino_acid("NNN"), None);
    }

    #[test]
    fn translate_ignores_trailing_bases() {
        assert_eq!(translate("ATGAAAGG"), "MK");
    }

    #[test]
    fn tests_can_return_result() -> Result<(), ParseError> {
        let r = parse_fasta(">x\nGG\n")?;
        assert_eq!(r[0].seq, "GG");
        Ok(())
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn slicing_past_the_end_panics() {
        let seq = "ACG";
        let _ = &seq[0..10];
    }

    #[test]
    #[ignore = "slow: run with cargo test -- --ignored"]
    fn translate_a_long_sequence() {
        let dna = "GCT".repeat(1_000_000);
        assert_eq!(translate(&dna).len(), 1_000_000);
    }
}
