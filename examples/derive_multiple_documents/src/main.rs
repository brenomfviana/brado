use brado::Brado;

#[derive(Brado)]
struct Cadastro {
    #[brado(documents = ["cpf", "cnpj"])]
    documento: String,
    #[brado(document = "cpf")]
    #[brado(document = "cnpj")]
    representante: String,
}

fn main() {
    let cadastro = Cadastro {
        documento: String::from("05.200.851/0001-00"),
        representante: String::from("639.292.470-11"),
    };
    assert!(cadastro.validate());

    let invalido = Cadastro {
        documento: String::from("639.292.470-10"),
        representante: String::from("639.292.470-11"),
    };
    assert!(!invalido.validate());

    println!("cadastro válido: {}", cadastro.validate());
}
