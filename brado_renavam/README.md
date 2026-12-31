# brado_renavam

Validação, mascaramento e geração de **RENAVAM (Registro Nacional de Veículos Automotores)** em Rust. Este crate faz parte do workspace [`brado`](https://github.com/brenomfviana/brado) e depende apenas de `brado_core`.

## Instalação

```toml
[dependencies]
brado_renavam = "1.0.0"
```

Ou, pela fachada `brado`, habilitando apenas a feature `renavam`:

```toml
[dependencies]
brado = { version = "2.0.0", default-features = false, features = ["renavam"] }
```

```rust
use brado::renavam;
```

## Formato

- Sem máscara: 11 dígitos (`79072338363`).
- Com máscara: `XXXXXXXXXX-X` (`7907233836-3`).
- Rejeita sequências de dígitos repetidos e dígito verificador inválido.

## API

| Função | Descrição |
|--------|-----------|
| `validate(doc: &str) -> bool` | Valida o RENAVAM, com ou sem máscara. |
| `is_bare(doc: &str) -> bool` | Verifica o formato sem máscara (11 dígitos). |
| `is_masked(doc: &str) -> bool` | Verifica o formato mascarado. |
| `mask(doc: &str) -> Result<String, &'static str>` | Aplica a máscara a um RENAVAM sem máscara. |
| `generate() -> String` | Gera um RENAVAM válido sem máscara. |
| `generate_masked() -> String` | Gera um RENAVAM válido com máscara. |

O marcador `Renavam` implementa `brado_core::Document`.

## Exemplos

### Validar

```rust
use brado_renavam::validate;

assert!(validate("79072338363"));
assert!(validate("7907233836-3"));
assert!(!validate("79072338362"));
assert!(!validate("00000000000"));
```

### Verificar formato e mascarar

```rust
use brado_renavam::{is_bare, is_masked, mask};

assert!(is_bare("79072338363"));
assert!(!is_bare("7907233836-3"));

assert!(is_masked("7907233836-3"));
assert_eq!(mask("79072338363"), Ok(String::from("7907233836-3")));
assert_eq!(
    mask("7907233836-3"),
    Err("The given string cannot be masked as RENAVAM!")
);
```

### Gerar

```rust
use brado_renavam::{generate, generate_masked, is_bare, is_masked, validate};

let renavam: String = generate();
assert!(is_bare(&renavam));
assert!(validate(&renavam));

let renavam_mascarado: String = generate_masked();
assert!(is_masked(&renavam_mascarado));
assert!(validate(&renavam_mascarado));
```

### Usar o trait `Document`

```rust
use brado_core::Document;
use brado_renavam::Renavam;

assert_eq!(Renavam::NAME, "RENAVAM");
assert_eq!(Renavam::SIZE, 11);
assert!(Renavam::validate("7907233836-3"));
```

## Documentação

A documentação completa está em [docs.rs/brado_renavam](https://docs.rs/brado_renavam).

## Desenvolvimento com IA

A versão 2 da biblioteca `brado`, que a torna uma fachada, e as demais crates do
workspace foram desenvolvidas com apoio do OpenCode com o modelo BigPickle.
O código, os testes e a documentação foram revisados pelos mantenedores do projeto.

## Licença

MIT
