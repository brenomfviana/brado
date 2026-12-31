use brado::Document;
use brado::cnh::{
    Cnh, generate, generate_masked, is_bare, is_masked, mask, validate,
};

fn main() {
    let bare = "84718735264";
    let masked = "847 187 352 64";

    assert!(validate(bare));
    assert!(validate(masked));
    assert!(!validate("84718735265"));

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

    assert_eq!(Cnh::NAME, "CNH");
    assert_eq!(Cnh::SIZE, 11);
    assert!(Cnh::validate(masked));

    println!("CNH gerado: {gerado_mascarado}");
}
