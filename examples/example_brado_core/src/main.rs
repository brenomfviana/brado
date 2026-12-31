use brado_core::{
    Document,
    common::{get_digits, get_symbols, is_repeated, to_decimal, unmask},
};

struct Registro;

impl Document for Registro {
    const NAME: &'static str = "Registro";
    const SIZE: usize = 3;

    fn validate(doc: &str) -> bool {
        Self::is_bare(doc) && !is_repeated(&get_digits(doc, to_decimal))
    }

    fn is_bare(doc: &str) -> bool {
        doc.chars().count() == Self::SIZE
            && get_digits(doc, to_decimal).len() == Self::SIZE
    }

    fn is_masked(doc: &str) -> bool {
        let chars: Vec<char> = doc.chars().collect();
        chars.len() == 4
            && chars[2] == '-'
            && get_digits(doc, to_decimal).len() == Self::SIZE
    }

    fn mask(doc: &str) -> Result<String, &'static str> {
        if Self::is_bare(doc) {
            let chars: Vec<char> = doc.chars().collect();
            Ok(format!("{}{}-{}", chars[0], chars[1], chars[2]))
        } else {
            Err("The given string cannot be masked as Registro!")
        }
    }

    fn generate() -> String {
        String::from("123")
    }

    fn generate_masked() -> String {
        Self::mask(&Self::generate()).expect("Registro inválido")
    }
}

fn main() {
    assert_eq!(get_digits("639.292.470-11", to_decimal).len(), 11);
    assert_eq!(get_symbols("12-3", to_decimal), vec![(2, '-')]);
    assert_eq!(unmask("12-3", to_decimal), "123");
    assert!(is_repeated(&[1, 1, 1]));

    assert_eq!(Registro::NAME, "Registro");
    assert_eq!(Registro::SIZE, 3);
    assert!(Registro::validate("123"));
    assert!(!Registro::validate("111"));
    assert_eq!(Registro::mask("123"), Ok(String::from("12-3")));
    assert!(Registro::is_masked(&Registro::generate_masked()));

    println!("Registro gerado: {}", Registro::generate_masked());
}
