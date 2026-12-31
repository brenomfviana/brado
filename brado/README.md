# brado

Fachada da biblioteca Rust para **validação, mascaramento e geração de documentos brasileiros**. `brado` re-exporta, como módulos, as crates de cada documento: `cpf`, `cnpj`, `cnh`, `cns`, `nis`, `eleitoral`, `renavam` e `certidao`. O nome é um acrônimo de *BRAzilian DOcs validator* (validador de DOcumentos BRAsileiros).

Todos os módulos de documento expõem a mesma API: `validate`, `is_bare`, `is_masked`, `mask`, `generate` e `generate_masked`. O módulo `docs` reúne atalhos de identificação por tipo de documento.

## Instalação

```toml
[dependencies]
brado = "2.0.0"
```

Por padrão, todos os documentos estão habilitados. Para incluir apenas os documentos necessários, desative os recursos padrão e ative as features correspondentes:

```toml
[dependencies]
brado = { version = "2.0.0", default-features = false, features = ["cpf", "cnpj"] }
```

A feature `derive`, que disponibiliza `#[derive(Brado)]`, fica fora de `default`:

```toml
[dependencies]
brado = { version = "2.0.0", features = ["derive"] }
```

### Features

| Feature | Módulo | Documento |
|---------|--------|-----------|
| `cpf` | `brado::cpf` | CPF (Cadastro de Pessoa Física) |
| `cnpj` | `brado::cnpj` | CNPJ (Cadastro Nacional da Pessoa Jurídica, numérico ou alfanumérico) |
| `cnh` | `brado::cnh` | CNH (Carteira Nacional de Habilitação) |
| `cns` | `brado::cns` | CNS (Cartão Nacional de Saúde) |
| `nis` | `brado::nis` | NIS/NIT/PIS/PASEP |
| `eleitoral` | `brado::eleitoral` | Título Eleitoral |
| `renavam` | `brado::renavam` | RENAVAM (Registro Nacional de Veículos Automotores) |
| `certidao` | `brado::certidao` | Certidão de Nascimento, Casamento ou Óbito |
| `derive` | `brado::Brado` | Macro `#[derive(Brado)]` |

## Exemplos

### Validar, mascarar e gerar

```rust
use brado::cpf;

assert!(cpf::validate("639.292.470-11"));
assert!(!cpf::validate("639.292.470-10"));

assert_eq!(cpf::mask("63929247011"), Ok(String::from("639.292.470-11")));
assert!(cpf::is_bare("63929247011"));
assert!(cpf::is_masked("639.292.470-11"));

let bare: String = cpf::generate();
assert!(cpf::validate(&bare));

let masked: String = cpf::generate_masked();
assert!(cpf::is_masked(&masked));
```

### CNPJ alfanumérico

```rust
use brado::cnpj;

assert!(cnpj::validate("E5.200.851/0001-48"));
assert_eq!(
    cnpj::mask("E5200851000148"),
    Ok(String::from("E5.200.851/0001-48"))
);
```

### Identificar o tipo de documento

Os atalhos em `brado::docs` verificam se uma string é um documento válido daquele tipo:

```rust
use brado::docs;

assert!(docs::is_cpf("639.292.470-11"));
assert!(!docs::is_cnpj("639.292.470-11"));

// Também disponíveis: is_cnh, is_cns, is_nis, is_eleitoral,
// is_renavam e is_certidao.
```

### Validar uma struct com `#[derive(Brado)]`

Requer a feature `derive` e as features dos documentos usados nos campos:

```rust
use brado::Brado;

#[derive(Brado)]
struct Cadastro {
    #[brado(document = "cpf")]
    cpf: String,
    #[brado(document = "cnpj")]
    cnpj: String,
}

let cadastro = Cadastro {
    cpf: String::from("639.292.470-11"),
    cnpj: String::from("05.200.851/0001-00"),
};
assert!(cadastro.validate());
```

### Validar um campo que aceita mais de um documento

Um mesmo campo pode ser validado como qualquer um dos documentos listados (`documents = ["cpf", "cnpj"]`, ou `document` repetido):

```rust
use brado::Brado;

#[derive(Brado)]
struct Cadastro {
    #[brado(documents = ["cpf", "cnpj"])]
    documento: String,
}

assert!(Cadastro { documento: String::from("639.292.470-11") }.validate());
assert!(Cadastro { documento: String::from("05.200.851/0001-00") }.validate());
assert!(!Cadastro { documento: String::from("639.292.470-10") }.validate());
```

## Documentação

A documentação completa da API está em [docs.rs/brado](https://docs.rs/brado). Para detalhes de cada documento, consulte o `README.md` da crate correspondente no workspace.

## Desenvolvimento com IA

A versão 2 da biblioteca `brado`, que a torna uma fachada, e as demais crates do
workspace foram desenvolvidas com apoio do OpenCode com o modelo BigPickle.
O código, os testes e a documentação foram revisados pelos mantenedores do projeto.

## Licença

MIT
