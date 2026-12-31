use brado::Document;
use brado::cnpj::{
    Cnpj, generate, generate_masked, is_bare, is_masked, mask, validate,
};

fn main() {
    let bare = "05200851000100";
    let masked = "05.200.851/0001-00";

    assert!(validate(bare));
    assert!(validate(masked));
    assert!(!validate("05200851000101"));

    assert!(is_bare(bare));
    assert!(!is_bare(masked));
    assert!(is_masked(masked));
    assert_eq!(mask(bare), Ok(String::from(masked)));

    assert!(validate("E5200851000148"));
    assert!(validate("E5.200.851/0001-48"));
    assert_eq!(
        mask("E5200851000148"),
        Ok(String::from("E5.200.851/0001-48"))
    );

    let gerado: String = generate();
    let gerado_mascarado: String = generate_masked();
    assert!(is_bare(&gerado));
    assert!(validate(&gerado));
    assert!(is_masked(&gerado_mascarado));
    assert!(validate(&gerado_mascarado));

    assert_eq!(Cnpj::NAME, "CNPJ");
    assert_eq!(Cnpj::SIZE, 14);
    assert!(Cnpj::validate(masked));

    println!("CNPJ gerado: {gerado_mascarado}");
}
