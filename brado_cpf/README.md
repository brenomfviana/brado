# brado_cpf

Validação, mascaramento e geração de **CPF (Cadastro de Pessoa Física)** em Rust. Este crate faz parte do workspace [`brado`](https://github.com/brenomfviana/brado) e depende apenas de `brado_core`.

## Instalação

```toml
[dependencies]
brado_cpf = "1.0.0"
```

Ou, pela fachada `brado`, habilitando apenas a feature `cpf`:

```toml
[dependencies]
brado = { version = "2.0.0", default-features = false, features = ["cpf"] }
```

```rust
use brado::cpf;
```

## Formato

- Sem máscara: 11 dígitos (`63929247011`).
- Com máscara: `XXX.XXX.XXX-XX` (`639.292.470-11`).
- Rejeita sequências de dígitos repetidos e dígitos verificadores inválidos.

## API

| Função | Descrição |
|--------|-----------|
| `validate(doc: &str) -> bool` | Valida o CPF, com ou sem máscara. |
| `is_bare(doc: &str) -> bool` | Verifica o formato sem máscara (11 dígitos). |
| `is_masked(doc: &str) -> bool` | Verifica o formato mascarado. |
| `mask(doc: &str) -> Result<String, &'static str>` | Aplica a máscara a um CPF sem máscara. |
| `generate() -> String` | Gera um CPF válido sem máscara. |
| `generate_masked() -> String` | Gera um CPF válido com máscara. |

O marcador `Cpf` implementa `brado_core::Document`.

## Exemplos

### Validar

```rust
use brado_cpf::validate;

assert!(validate("63929247011"));
assert!(validate("639.292.470-11"));
assert!(!validate("63929247010"));
assert!(!validate("000.000.000-00"));
```

### Verificar formato e mascarar

```rust
use brado_cpf::{is_bare, is_masked, mask};

assert!(is_bare("63929247011"));
assert!(!is_bare("639.292.470-11"));

assert!(is_masked("639.292.470-11"));
assert_eq!(mask("63929247011"), Ok(String::from("639.292.470-11")));
assert_eq!(
    mask("639.292.470-11"),
    Err("The given string cannot be masked as CPF!")
);
```

### Gerar

```rust
use brado_cpf::{generate, generate_masked, is_bare, is_masked, validate};

let cpf: String = generate();
assert!(is_bare(&cpf));
assert!(validate(&cpf));

let cpf_mascarado: String = generate_masked();
assert!(is_masked(&cpf_mascarado));
assert!(validate(&cpf_mascarado));
```

### Usar o trait `Document`

```rust
use brado_core::Document;
use brado_cpf::Cpf;

assert_eq!(Cpf::NAME, "CPF");
assert_eq!(Cpf::SIZE, 11);
assert!(Cpf::validate("639.292.470-11"));
```

## Documentação

A documentação completa está em [docs.rs/brado_cpf](https://docs.rs/brado_cpf).

## Desenvolvimento com IA

A versão 2 da biblioteca `brado`, que a torna uma fachada, e as demais crates do
workspace foram desenvolvidas com apoio do OpenCode com o modelo BigPickle.
O código, os testes e a documentação foram revisados pelos mantenedores do projeto.

## Licença

MIT
