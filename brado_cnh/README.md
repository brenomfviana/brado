# brado_cnh

Validação, mascaramento e geração de **CNH (Carteira Nacional de Habilitação)** em Rust. Este crate faz parte do workspace [`brado`](https://github.com/brenomfviana/brado) e depende apenas de `brado_core`.

## Instalação

```toml
[dependencies]
brado_cnh = "1.0.0"
```

Ou, pela fachada `brado`, habilitando apenas a feature `cnh`:

```toml
[dependencies]
brado = { version = "2.0.0", default-features = false, features = ["cnh"] }
```

```rust
use brado::cnh;
```

## Formato

- Sem máscara: 11 dígitos (`84718735264`).
- Com máscara: `XXX XXX XXX XX` (`847 187 352 64`).
- Rejeita sequências de dígitos repetidos e dígitos verificadores inválidos.

## API

| Função | Descrição |
|--------|-----------|
| `validate(doc: &str) -> bool` | Valida a CNH, com ou sem máscara. |
| `is_bare(doc: &str) -> bool` | Verifica o formato sem máscara (11 dígitos). |
| `is_masked(doc: &str) -> bool` | Verifica o formato mascarado. |
| `mask(doc: &str) -> Result<String, &'static str>` | Aplica a máscara a uma CNH sem máscara. |
| `generate() -> String` | Gera uma CNH válida sem máscara. |
| `generate_masked() -> String` | Gera uma CNH válida com máscara. |

O marcador `Cnh` implementa `brado_core::Document`.

## Exemplos

### Validar

```rust
use brado_cnh::validate;

assert!(validate("84718735264"));
assert!(validate("847 187 352 64"));
assert!(!validate("84718735265"));
assert!(!validate("00000000000"));
```

### Verificar formato e mascarar

```rust
use brado_cnh::{is_bare, is_masked, mask};

assert!(is_bare("84718735264"));
assert!(!is_bare("847 187 352 64"));

assert!(is_masked("847 187 352 64"));
assert_eq!(mask("84718735264"), Ok(String::from("847 187 352 64")));
assert_eq!(
    mask("847 187 352 64"),
    Err("The given string cannot be masked as CNH!")
);
```

### Gerar

```rust
use brado_cnh::{generate, generate_masked, is_bare, is_masked, validate};

let cnh: String = generate();
assert!(is_bare(&cnh));
assert!(validate(&cnh));

let cnh_mascarada: String = generate_masked();
assert!(is_masked(&cnh_mascarada));
assert!(validate(&cnh_mascarada));
```

### Usar o trait `Document`

```rust
use brado_core::Document;
use brado_cnh::Cnh;

assert_eq!(Cnh::NAME, "CNH");
assert_eq!(Cnh::SIZE, 11);
assert!(Cnh::validate("84718735264"));
```

## Documentação

A documentação completa está em [docs.rs/brado_cnh](https://docs.rs/brado_cnh).

## Desenvolvimento com IA

A versão 2 da biblioteca `brado`, que a torna uma fachada, e as demais crates do
workspace foram desenvolvidas com apoio do OpenCode com o modelo BigPickle.
O código, os testes e a documentação foram revisados pelos mantenedores do projeto.

## Licença

MIT
