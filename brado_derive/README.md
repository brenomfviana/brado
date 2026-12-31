# brado_derive

Macros procedurais do workspace [`brado`](https://github.com/brenomfviana/brado), uma biblioteca Rust para validação, mascaramento e geração de documentos brasileiros.

Disponibiliza `#[derive(Brado)]`, que gera um método `pub fn validate(&self) -> bool` para structs cujos campos são anotados com `#[brado(document = "...")]`. O código gerado chama a função `validate` do módulo correspondente da fachada `brado`; portanto, o pacote `brado` precisa estar disponível no projeto.

## Instalação

Normalmente, use a feature `derive` da fachada (que já traz `brado_derive`):

```toml
[dependencies]
brado = { version = "2.0.0", features = ["derive"] }
```

É possível também adicionar `brado` com as features apenas dos documentos utilizados:

```toml
[dependencies]
brado = { version = "2.0.0", default-features = false, features = ["derive", "cpf"] }
```

Se preferir declarar `brado_derive` diretamente, mantenha `brado` como dependência com as features dos documentos usados:

```toml
[dependencies]
brado = { version = "2.0.0", default-features = false, features = ["cpf"] }
brado_derive = "1.0.0"
```

## Atributos

`#[brado(document = "<nome>")]` marca um campo para validação. Os nomes aceitos são `"cpf"`, `"cnpj"`, `"cnh"`, `"cns"`, `"nis"`, `"eleitoral"`, `"renavam"` e `"certidao"`, exigindo a feature homônima habilitada em `brado`. Campos sem o atributo são ignorados.

Para aceitar mais de um documento no mesmo campo (por exemplo, CPF **ou** CNPJ), o campo é válido quando corresponde a qualquer um dos documentos listados. É possível declarar múltiplos documentos de três formas equivalentes:

```rust
#[brado(documents = ["cpf", "cnpj"])]
documento: String,

#[brado(document = "cpf", document = "cnpj")]
documento: String,

#[brado(document = "cpf")]
#[brado(document = "cnpj")]
documento: String,
```

A macro suporta apenas structs com campos nomeados. Um nome de documento não suportado ou uma lista vazia gera um erro de compilação apontando para o atributo.

## Exemplos

### Validar uma struct

```rust
use brado::Brado;

#[derive(Brado)]
struct Cadastro {
    #[brado(document = "cpf")]
    cpf: String,
    #[brado(document = "cnpj")]
    cnpj: String,
    observacao: String,
}

let cadastro = Cadastro {
    cpf: String::from("639.292.470-11"),
    cnpj: String::from("05.200.851/0001-00"),
    observacao: String::new(),
};
assert!(cadastro.validate());

let invalido = Cadastro {
    cpf: String::from("639.292.470-10"),
    cnpj: String::from("05.200.851/0001-00"),
    observacao: String::new(),
};
assert!(!invalido.validate());
```

### Validar um campo que aceita múltiplos documentos

```rust
use brado::Brado;

#[derive(Brado)]
struct Cadastro {
    #[brado(documents = ["cpf", "cnpj"])]
    documento: String,
}

let cpf = Cadastro { documento: String::from("639.292.470-11") };
let cnpj = Cadastro { documento: String::from("05.200.851/0001-00") };
let invalido = Cadastro { documento: String::from("639.292.470-10") };
assert!(cpf.validate());
assert!(cnpj.validate());
assert!(!invalido.validate());
```

### Validar todos os documentos

```rust
use brado::Brado;

#[derive(Brado)]
struct Documentos {
    #[brado(document = "cpf")]
    cpf: String,
    #[brado(document = "cnh")]
    cnh: String,
    #[brado(document = "cns")]
    cns: String,
    #[brado(document = "nis")]
    nis: String,
    #[brado(document = "eleitoral")]
    eleitoral: String,
    #[brado(document = "renavam")]
    renavam: String,
    #[brado(document = "certidao")]
    certidao: String,
}
```

## Documentação

A documentação completa está em [docs.rs/brado_derive](https://docs.rs/brado_derive) e exemplos executáveis em `examples/` no workspace.

## Desenvolvimento com IA

A versão 2 da biblioteca `brado`, que a torna uma fachada, e as demais crates do
workspace foram desenvolvidas com apoio do OpenCode com o modelo BigPickle.
O código, os testes e a documentação foram revisados pelos mantenedores do projeto.

## Licença

MIT
