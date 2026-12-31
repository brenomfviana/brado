# brado_eleitoral

Validação, mascaramento e geração de **Título Eleitoral** em Rust. Este crate faz parte do workspace [`brado`](https://github.com/brenomfviana/brado) e depende de `brado_core` e `rand`.

## Instalação

```toml
[dependencies]
brado_eleitoral = "1.0.0"
```

Ou, pela fachada `brado`, habilitando apenas a feature `eleitoral`:

```toml
[dependencies]
brado = { version = "2.0.0", default-features = false, features = ["eleitoral"] }
```

```rust
use brado::eleitoral;
```

## Formato

- Sem máscara: 12 dígitos (`773537801651`), em que os dígitos 9 e 10 são o identificador da UF (`01..=28`).
- Com máscara: `XXXX XXXX XXXX` (`7735 3780 1651`).
- Rejeita sequências de dígitos repetidos, UF fora de `01..=28` e dígitos verificadores inválidos.

## API

| Função | Descrição |
|--------|-----------|
| `validate(doc: &str) -> bool` | Valida o Título Eleitoral, com ou sem máscara. |
| `is_bare(doc: &str) -> bool` | Verifica o formato sem máscara (12 dígitos). |
| `is_masked(doc: &str) -> bool` | Verifica o formato mascarado. |
| `mask(doc: &str) -> Result<String, &'static str>` | Aplica a máscara a um Título Eleitoral sem máscara. |
| `generate() -> String` | Gera um Título Eleitoral válido sem máscara. |
| `generate_masked() -> String` | Gera um Título Eleitoral válido com máscara. |

O marcador `Eleitoral` implementa `brado_core::Document`.

## Exemplos

### Validar

```rust
use brado_eleitoral::validate;

assert!(validate("773537801651"));
assert!(validate("7735 3780 1651"));
assert!(!validate("773537801650"));
assert!(!validate("773537800051")); // UF 00
assert!(!validate("000000000000"));
```

### Verificar formato e mascarar

```rust
use brado_eleitoral::{is_bare, is_masked, mask};

assert!(is_bare("773537801651"));
assert!(!is_bare("7735 3780 1651"));

assert!(is_masked("7735 3780 1651"));
assert_eq!(mask("773537801651"), Ok(String::from("7735 3780 1651")));
assert_eq!(
    mask("7735 3780 1651"),
    Err("The given string cannot be masked as Título Eleitoral!")
);
```

### Gerar

```rust
use brado_eleitoral::{generate, generate_masked, is_bare, is_masked, validate};

let titulo: String = generate();
assert!(is_bare(&titulo));
assert!(validate(&titulo));

let titulo_mascarado: String = generate_masked();
assert!(is_masked(&titulo_mascarado));
assert!(validate(&titulo_mascarado));
```

### Usar o trait `Document`

```rust
use brado_core::Document;
use brado_eleitoral::Eleitoral;

assert_eq!(Eleitoral::NAME, "Título Eleitoral");
assert_eq!(Eleitoral::SIZE, 12);
assert!(Eleitoral::validate("773537801651"));
```

## Documentação

A documentação completa está em [docs.rs/brado_eleitoral](https://docs.rs/brado_eleitoral).

## Desenvolvimento com IA

A versão 2 da biblioteca `brado`, que a torna uma fachada, e as demais crates do
workspace foram desenvolvidas com apoio do OpenCode com o modelo BigPickle.
O código, os testes e a documentação foram revisados pelos mantenedores do projeto.

## Licença

MIT
