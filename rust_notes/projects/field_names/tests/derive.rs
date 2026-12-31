use field_names::FieldNames;

#[derive(FieldNames)]
struct Sample {
    id: String,
    tissue: &'static str,
    reads: u64,
}

#[test]
fn lists_fields_in_order() {
    assert_eq!(Sample::field_names(), ["id", "tissue", "reads"]);
}

#[test]
fn describes_values() {
    let s = Sample { id: "S1".into(), tissue: "tumour", reads: 1_200_000 };
    assert_eq!(s.describe(), r#"Sample { id = "S1", tissue = "tumour", reads = 1200000 }"#);
}
