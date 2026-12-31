use brado::Document;
use brado::renavam::{
    Renavam, generate, generate_masked, is_bare, is_masked, mask, validate,
};

fn main() {
    let bare = "79072338363";
    let masked = "7907233836-3";

    assert!(validate(bare));
    assert!(validate(masked));
    assert!(!validate("79072338362"));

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

    assert_eq!(Renavam::NAME, "RENAVAM");
    assert_eq!(Renavam::SIZE, 11);
    assert!(Renavam::validate(masked));

    println!("RENAVAM gerado: {gerado_mascarado}");
}
