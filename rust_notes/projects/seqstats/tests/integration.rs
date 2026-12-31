// Integration tests use the crate exactly as another program would:
// only its public API, through `use seqstats::...`.
use seqstats::{gc_content, parse_fasta, translate};

#[test]
fn reads_a_real_file() {
    let text = std::fs::read_to_string("tests/data/sample.fasta").expect("test data is present");
    let records = parse_fasta(&text).expect("sample file parses");
    let ids: Vec<&str> = records.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, ["BRCA1_fragment", "TP53_fragment"]);
    assert!(records.iter().all(|r| r.seq.len() == 120));
}

#[test]
fn proteins_start_with_methionine() {
    let text = std::fs::read_to_string("tests/data/sample.fasta").unwrap();
    for record in parse_fasta(&text).unwrap() {
        let protein = translate(&record.seq);
        assert!(protein.starts_with('M'), "{} translated to {protein}", record.id);
    }
}

#[test]
fn gc_content_is_between_zero_and_one() {
    let text = std::fs::read_to_string("tests/data/sample.fasta").unwrap();
    for record in parse_fasta(&text).unwrap() {
        let gc = gc_content(&record.seq).unwrap();
        assert!((0.0..=1.0).contains(&gc));
    }
}
