use brado::Document;
use brado::cpf::{
    Cpf, generate, generate_masked, is_bare, is_masked, mask, validate,
};

fn main() {
    let bare = "63929247011";
    let masked = "639.292.470-11";

    assert!(validate(bare));
    assert!(validate(masked));
    assert!(!validate("63929247010"));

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

    assert_eq!(Cpf::NAME, "CPF");
    assert_eq!(Cpf::SIZE, 11);
    assert!(Cpf::validate(masked));

    println!("CPF gerado: {gerado_mascarado}");
}
