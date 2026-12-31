# brado_cnpj

Validação, mascaramento e geração de **CNPJ (Cadastro Nacional da Pessoa Jurídica)**, numérico ou **alfanumérico**, em Rust. Este crate faz parte do workspace [`brado`](https://github.com/brenomfviana/brado) e depende apenas de `brado_core`.

## Instalação

```toml
[dependencies]
brado_cnpj = "1.0.0"
```

Ou, pela fachada `brado`, habilitando apenas a feature `cnpj`:

```toml
[dependencies]
brado = { version = "2.0.0", default-features = false, features = ["cnpj"] }
```

```rust
use brado::cnpj;
```

## Formato

- Sem máscara: 14 caracteres — 12 alfanuméricos maiúsculos (`0-9`, `A-Z`) seguidos de 2 dígitos verificadores (`05200851000100`, `E5200851000148`).
- Com máscara: `SS.SSS.SSS/SSSS-NN` (`05.200.851/0001-00`, `E5.200.851/0001-48`).
- Rejeita sequências de caracteres repetidos e dígitos verificadores inválidos.

## API

| Função | Descrição |
|--------|-----------|
| `validate(doc: &str) -> bool` | Valida o CNPJ, com ou sem máscara. |
| `is_bare(doc: &str) -> bool` | Verifica o formato sem máscara (14 caracteres válidos). |
| `is_masked(doc: &str) -> bool` | Verifica o formato mascarado. |
| `mask(doc: &str) -> Result<String, &'static str>` | Aplica a máscara a um CNPJ sem máscara. |
| `generate() -> String` | Gera um CNPJ válido sem máscara (numérico ou alfanumérico). |
| `generate_masked() -> String` | Gera um CNPJ válido com máscara. |

O marcador `Cnpj` implementa `brado_core::Document`.

## Exemplos

### Validar

```rust
use brado_cnpj::validate;

assert!(validate("05200851000100"));
assert!(validate("05.200.851/0001-00"));
assert!(validate("E5200851000148"));
assert!(validate("E5.200.851/0001-48"));
assert!(!validate("05200851000101"));
assert!(!validate("05:200.851/0001-00"));
```

### Verificar formato e mascarar

```rust
use brado_cnpj::{is_bare, is_masked, mask};

assert!(is_bare("05200851000100"));
assert!(is_bare("E5200851000148"));
assert!(!is_bare("05.200.851/0001-00"));

assert!(is_masked("05.200.851/0001-00"));
assert_eq!(mask("05200851000100"), Ok(String::from("05.200.851/0001-00")));
assert_eq!(mask("E5200851000148"), Ok(String::from("E5.200.851/0001-48")));
assert_eq!(
    mask("05.200.851/0001-00"),
    Err("The given string cannot be masked as CNPJ!")
);
```

### Gerar

```rust
use brado_cnpj::{generate, generate_masked, is_bare, is_masked, validate};

let cnpj: String = generate();
assert!(is_bare(&cnpj));
assert!(validate(&cnpj));

let cnpj_mascarado: String = generate_masked();
assert!(is_masked(&cnpj_mascarado));
assert!(validate(&cnpj_mascarado));
```

### Usar o trait `Document`

```rust
use brado_core::Document;
use brado_cnpj::Cnpj;

assert_eq!(Cnpj::NAME, "CNPJ");
assert_eq!(Cnpj::SIZE, 14);
assert!(Cnpj::validate("05.200.851/0001-00"));
```

## Documentação

A documentação completa está em [docs.rs/brado_cnpj](https://docs.rs/brado_cnpj).

## Desenvolvimento com IA

A versão 2 da biblioteca `brado`, que a torna uma fachada, e as demais crates do
workspace foram desenvolvidas com apoio do OpenCode com o modelo BigPickle.
O código, os testes e a documentação foram revisados pelos mantenedores do projeto.

## Licença

MIT
