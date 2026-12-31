//! K-mer counting, written two ways so they can be benchmarked against each other.
#![forbid(unsafe_code)]

use std::collections::HashMap;

/// Counts k-mers with `String` keys: simple, but allocates a String per k-mer.
pub fn count_kmers_naive(seq: &str, k: usize) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    if k == 0 || k > seq.len() {
        return counts;
    }
    for i in 0..=seq.len() - k {
        *counts.entry(seq[i..i + k].to_string()).or_insert(0) += 1;
    }
    counts
}

/// Packs a k-mer (k <= 32) into a u64, two bits per base. Returns None for other characters.
pub fn pack(kmer: &[u8]) -> Option<u64> {
    let mut code = 0u64;
    for &b in kmer {
        let bits = match b {
            b'A' => 0,
            b'C' => 1,
            b'G' => 2,
            b'T' => 3,
            _ => return None,
        };
        code = (code << 2) | bits;
    }
    Some(code)
}

/// Turns a packed k-mer back into text.
pub fn unpack(mut code: u64, k: usize) -> String {
    let mut out = vec![b'A'; k];
    for i in (0..k).rev() {
        out[i] = b"ACGT"[(code & 3) as usize];
        code >>= 2;
    }
    String::from_utf8(out).expect("only ACGT")
}

/// Counts k-mers as packed u64 keys, using a rolling code: no allocation per k-mer.
/// K-mers containing anything other than A, C, G or T are skipped.
pub fn count_kmers_packed(seq: &[u8], k: usize) -> HashMap<u64, u32> {
    assert!((1..=32).contains(&k), "k must be between 1 and 32");
    let mut counts = HashMap::with_capacity(seq.len().min(1 << 20));
    let mask = if k == 32 {
        u64::MAX
    } else {
        (1u64 << (2 * k)) - 1
    };
    let mut code = 0u64;
    let mut valid = 0usize; // how many valid bases in a row we have seen
    for &b in seq {
        let bits = match b {
            b'A' => 0,
            b'C' => 1,
            b'G' => 2,
            b'T' => 3,
            _ => {
                valid = 0;
                continue;
            }
        };
        code = ((code << 2) | bits) & mask;
        valid += 1;
        if valid >= k {
            *counts.entry(code).or_insert(0) += 1;
        }
    }
    counts
}

/// The `n` most frequent k-mers, most frequent first (ties alphabetical).
pub fn top_kmers(seq: &[u8], k: usize, n: usize) -> Vec<(String, u32)> {
    let mut v: Vec<(String, u32)> = count_kmers_packed(seq, k)
        .into_iter()
        .map(|(c, n)| (unpack(c, k), n))
        .collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    v.truncate(n);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pack_round_trip() {
        assert_eq!(unpack(pack(b"GATTACA").unwrap(), 7), "GATTACA");
        assert_eq!(pack(b"ACN"), None);
    }

    #[test]
    fn both_methods_agree() {
        let seq = "ACGTTGCAACGTNNACGTACGT";
        let naive = count_kmers_naive(seq, 4);
        let packed = count_kmers_packed(seq.as_bytes(), 4);
        let naive_valid: HashMap<String, u32> = naive
            .into_iter()
            .filter(|(k, _)| !k.contains('N'))
            .collect();
        let unpacked: HashMap<String, u32> =
            packed.into_iter().map(|(c, n)| (unpack(c, 4), n)).collect();
        assert_eq!(naive_valid, unpacked);
    }

    #[test]
    fn top_is_sorted() {
        assert_eq!(
            top_kmers(b"AAAAC", 2, 2),
            vec![("AA".to_string(), 3), ("AC".to_string(), 1)]
        );
    }
}
