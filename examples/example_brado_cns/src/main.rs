use brado::Document;
use brado::cns::{
    Cns, generate, generate_masked, is_bare, is_masked, mask, validate,
};

fn main() {
    let bare = "144082627260004";
    let masked = "144 0826 2726 0004";

    assert!(validate(bare));
    assert!(validate(masked));
    assert!(!validate("144082627260005"));

    assert!(is_bare(bare));
    assert!(!is_bare(masked));
    assert!(is_masked(masked));
    assert_eq!(mask(bare), Ok(String::from(masked)));

    assert!(validate("812297346500000")); // segundo caso

    let gerado: String = generate();
    let gerado_mascarado: String = generate_masked();
    assert!(is_bare(&gerado));
    assert!(validate(&gerado));
    assert!(is_masked(&gerado_mascarado));
    assert!(validate(&gerado_mascarado));

    assert_eq!(Cns::NAME, "CNS");
    assert_eq!(Cns::SIZE, 15);
    assert!(Cns::validate(masked));

    println!("CNS gerado: {gerado_mascarado}");
}
