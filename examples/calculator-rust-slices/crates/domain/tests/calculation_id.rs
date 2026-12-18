use domain::{CalculationId, ParseCalculationIdError};

const TEXT: &str = "0193d7a2-5c4e-7b21-9a0f-3c2d1e0f4a5b";

#[test]
fn prints_and_parses_the_hyphenated_lowercase_form() {
    let id: CalculationId = TEXT.parse().unwrap();

    assert_eq!(id.to_string(), TEXT);
    assert_eq!(
        CalculationId::from(1).to_string(),
        "00000000-0000-0000-0000-000000000001"
    );
}

#[test]
fn parses_upper_case_as_the_same_id() {
    let upper: CalculationId = TEXT.to_uppercase().parse().unwrap();

    assert_eq!(upper.to_string(), TEXT);
}

#[test]
fn rejects_anything_but_the_hyphenated_form() {
    let simple = TEXT.replace('-', "");
    let signed = format!("+{}", &TEXT[1..]);
    let moved = format!("{}{}-{}", &TEXT[..8], &TEXT[9..10], &TEXT[10..]);
    let not_hex = TEXT.replace('a', "g");
    for text in [
        "",
        "nope",
        &simple,
        &signed,
        &moved,
        &not_hex,
        &format!("{TEXT}0"),
    ] {
        let parsed = text.parse::<CalculationId>();
        assert_eq!(parsed, Err(ParseCalculationIdError), "{text}");
    }
}
