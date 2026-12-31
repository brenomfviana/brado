use brado::Brado;

#[derive(Brado)]
struct Cadastro {
    #[brado(document = "cpf")]
    cpf: String,
    #[brado(document = "cnpj")]
    cnpj: String,
    observacao: String,
}

fn main() {
    let valido = Cadastro {
        cpf: String::from("639.292.470-11"),
        cnpj: String::from("05.200.851/0001-00"),
        observacao: String::new(),
    };
    assert!(valido.validate());
    assert!(valido.observacao.is_empty());

    let invalido = Cadastro {
        cpf: String::from("639.292.470-10"),
        cnpj: String::from("05.200.851/0001-00"),
        observacao: String::new(),
    };
    assert!(!invalido.validate());

    println!("cadastro válido: {}", valido.validate());
}
