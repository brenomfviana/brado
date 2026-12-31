# brado_nis

Validação, mascaramento e geração de **NIS/NIT/PIS/PASEP (Número de Identificação Social)** em Rust. Este crate faz parte do workspace [`brado`](https://github.com/brenomfviana/brado) e depende apenas de `brado_core`.

## Instalação

```toml
[dependencies]
brado_nis = "1.0.0"
```

Ou, pela fachada `brado`, habilitando apenas a feature `nis`:

```toml
[dependencies]
brado = { version = "2.0.0", default-features = false, features = ["nis"] }
```

```rust
use brado::nis;
```

## Formato

- Sem máscara: 11 dígitos (`40865658047`).
- Com máscara: `XXX.XXXXX.XX-X` (`408.65658.04-7`).
- Rejeita sequências de dígitos repetidos e dígito verificador inválido.

## API

| Função | Descrição |
|--------|-----------|
| `validate(doc: &str) -> bool` | Valida o NIS, com ou sem máscara. |
| `is_bare(doc: &str) -> bool` | Verifica o formato sem máscara (11 dígitos). |
| `is_masked(doc: &str) -> bool` | Verifica o formato mascarado. |
| `mask(doc: &str) -> Result<String, &'static str>` | Aplica a máscara a um NIS sem máscara. |
| `generate() -> String` | Gera um NIS válido sem máscara. |
| `generate_masked() -> String` | Gera um NIS válido com máscara. |

O marcador `Nis` implementa `brado_core::Document`.

## Exemplos

### Validar

```rust
use brado_nis::validate;

assert!(validate("40865658047"));
assert!(validate("408.65658.04-7"));
assert!(!validate("40865658046"));
assert!(!validate("00000000000"));
```

### Verificar formato e mascarar

```rust
use brado_nis::{is_bare, is_masked, mask};

assert!(is_bare("40865658047"));
assert!(!is_bare("408.65658.04-7"));

assert!(is_masked("408.65658.04-7"));
assert_eq!(mask("40865658047"), Ok(String::from("408.65658.04-7")));
assert_eq!(
    mask("408.65658.04-7"),
    Err("The given string cannot be masked as NIS/NIT/PIS/PASEP!")
);
```

### Gerar

```rust
use brado_nis::{generate, generate_masked, is_bare, is_masked, validate};

let nis: String = generate();
assert!(is_bare(&nis));
assert!(validate(&nis));

let nis_mascarado: String = generate_masked();
assert!(is_masked(&nis_mascarado));
assert!(validate(&nis_mascarado));
```

### Usar o trait `Document`

```rust
use brado_core::Document;
use brado_nis::Nis;

assert_eq!(Nis::NAME, "NIS");
assert_eq!(Nis::SIZE, 11);
assert!(Nis::validate("408.65658.04-7"));
```

## Documentação

A documentação completa está em [docs.rs/brado_nis](https://docs.rs/brado_nis).

## Desenvolvimento com IA

A versão 2 da biblioteca `brado`, que a torna uma fachada, e as demais crates do
workspace foram desenvolvidas com apoio do OpenCode com o modelo BigPickle.
O código, os testes e a documentação foram revisados pelos mantenedores do projeto.

## Licença

MIT
