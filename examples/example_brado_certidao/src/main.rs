use brado::Document;
use brado::certidao::{
    Certidao, generate, generate_masked, is_bare, is_masked, mask, validate,
};

fn main() {
    let bare = "21924201552023106304243115818536";
    let masked = "219242 01 55 2023 1 06304 243 1158185-36";

    assert!(validate(bare));
    assert!(validate(masked));
    assert!(!validate("21924201552023106304243115818535"));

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

    assert_eq!(Certidao::NAME, "Certidão");
    assert_eq!(Certidao::SIZE, 32);
    assert!(Certidao::validate(masked));

    println!("Certidão gerado: {gerado_mascarado}");
}
