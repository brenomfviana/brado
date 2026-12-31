use brado::{cnpj, cpf, docs};

fn main() {
    assert!(cpf::validate("639.292.470-11"));
    assert!(!cpf::validate("639.292.470-10"));
    assert_eq!(cpf::mask("63929247011"), Ok(String::from("639.292.470-11")));

    assert!(cnpj::validate("E5.200.851/0001-48"));
    assert!(docs::is_cpf("639.292.470-11"));
    assert!(!docs::is_cnpj("639.292.470-11"));

    let gerado: String = cpf::generate_masked();
    assert!(cpf::validate(&gerado));

    println!("CPF gerado: {gerado}");
}
