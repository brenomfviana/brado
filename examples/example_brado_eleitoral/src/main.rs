use brado::Document;
use brado::eleitoral::{
    Eleitoral, generate, generate_masked, is_bare, is_masked, mask, validate,
};

fn main() {
    let bare = "773537801651";
    let masked = "7735 3780 1651";

    assert!(validate(bare));
    assert!(validate(masked));
    assert!(!validate("773537801650"));

    assert!(is_bare(bare));
    assert!(!is_bare(masked));
    assert!(is_masked(masked));
    assert_eq!(mask(bare), Ok(String::from(masked)));

    let gerado: String = generate();
    let gerado_mascarado: String = generate_masked();
    assert!(is_bare(&gerado));
    assert!(validate(&gerado));
    assert!(is_masked(&gerado_mascarado));
    assert!(validate(&gerado_mascarado));

    assert_eq!(Eleitoral::NAME, "Título Eleitoral");
    assert_eq!(Eleitoral::SIZE, 12);
    assert!(Eleitoral::validate(masked));

    println!("Título Eleitoral gerado: {gerado_mascarado}");
}
