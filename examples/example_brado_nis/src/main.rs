use brado::Document;
use brado::nis::{
    Nis, generate, generate_masked, is_bare, is_masked, mask, validate,
};

fn main() {
    let bare = "40865658047";
    let masked = "408.65658.04-7";

    assert!(validate(bare));
    assert!(validate(masked));
    assert!(!validate("40865658046"));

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

    assert_eq!(Nis::NAME, "NIS");
    assert_eq!(Nis::SIZE, 11);
    assert!(Nis::validate(masked));

    println!("NIS/NIT/PIS/PASEP gerado: {gerado_mascarado}");
}
