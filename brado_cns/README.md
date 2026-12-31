# brado_cns

Validação, mascaramento e geração de **CNS (Cartão Nacional de Saúde)** em Rust. Este crate faz parte do workspace [`brado`](https://github.com/brenomfviana/brado) e depende apenas de `brado_core`.

## Instalação

```toml
[dependencies]
brado_cns = "1.0.0"
```

Ou, pela fachada `brado`, habilitando apenas a feature `cns`:

```toml
[dependencies]
brado = { version = "2.0.0", default-features = false, features = ["cns"] }
```

```rust
use brado::cns;
```

## Formato

- Sem máscara: 15 dígitos (`144082627260004`).
- Com máscara: `XXX XXXX XXXX XXXX` (`144 0826 2726 0004`).
- O primeiro dígito deve ser `1`, `2`, `7`, `8` ou `9`. Os números iniciados em `1` ou `2` usam 4 dígitos verificadores derivados dos 11 primeiros; os iniciados em `7`, `8` ou `9` têm a soma ponderada dos 15 dígitos múltipla de 11.

## API

| Função | Descrição |
|--------|-----------|
| `validate(doc: &str) -> bool` | Valida o CNS, com ou sem máscara. |
| `is_bare(doc: &str) -> bool` | Verifica o formato sem máscara (15 dígitos). |
| `is_masked(doc: &str) -> bool` | Verifica o formato mascarado. |
| `mask(doc: &str) -> Result<String, &'static str>` | Aplica a máscara a um CNS sem máscara. |
| `generate() -> String` | Gera um CNS válido sem máscara (primeiro e segundo casos). |
| `generate_masked() -> String` | Gera um CNS válido com máscara. |

O marcador `Cns` implementa `brado_core::Document`.

## Exemplos

### Validar

```rust
use brado_cns::validate;

assert!(validate("144082627260004")); // primeiro caso
assert!(validate("144 0826 2726 0004"));
assert!(validate("812297346500000")); // segundo caso
assert!(!validate("144082627260005"));
assert!(!validate("000000000000000"));
```

### Verificar formato e mascarar

```rust
use brado_cns::{is_bare, is_masked, mask};

assert!(is_bare("144082627260004"));
assert!(!is_bare("144 0826 2726 0004"));

assert!(is_masked("144 0826 2726 0004"));
assert_eq!(mask("144082627260004"), Ok(String::from("144 0826 2726 0004")));
assert_eq!(
    mask("144 0826 2726 0004"),
    Err("The given string cannot be masked as CNS!")
);
```

### Gerar

```rust
use brado_cns::{generate, generate_masked, is_bare, is_masked, validate};

let cns: String = generate();
assert!(is_bare(&cns));
assert!(validate(&cns));

let cns_mascarado: String = generate_masked();
assert!(is_masked(&cns_mascarado));
assert!(validate(&cns_mascarado));
```

### Usar o trait `Document`

```rust
use brado_core::Document;
use brado_cns::Cns;

assert_eq!(Cns::NAME, "CNS");
assert_eq!(Cns::SIZE, 15);
assert!(Cns::validate("144082627260004"));
```

## Documentação

A documentação completa está em [docs.rs/brado_cns](https://docs.rs/brado_cns).

## Desenvolvimento com IA

A versão 2 da biblioteca `brado`, que a torna uma fachada, e as demais crates do
workspace foram desenvolvidas com apoio do OpenCode com o modelo BigPickle.
O código, os testes e a documentação foram revisados pelos mantenedores do projeto.

## Licença

MIT
