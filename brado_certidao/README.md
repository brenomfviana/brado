# brado_certidao

Validação, mascaramento e geração de **Certidão de Nascimento, Casamento ou Óbito** em Rust. Este crate faz parte do workspace [`brado`](https://github.com/brenomfviana/brado) e depende apenas de `brado_core`.

## Instalação

```toml
[dependencies]
brado_certidao = "1.0.0"
```

Ou, pela fachada `brado`, habilitando apenas a feature `certidao`:

```toml
[dependencies]
brado = { version = "2.0.0", default-features = false, features = ["certidao"] }
```

```rust
use brado::certidao;
```

## Formato

- Sem máscara: 32 dígitos (`21924201552023106304243115818536`), sendo os 2 últimos verificadores.
- Com máscara: `XXXXXX XX XX XXXX X XXXXX XXX XXXXXXX-XX` (`219242 01 55 2023 1 06304 243 1158185-36`).
- Rejeita sequências de dígitos repetidos e dígitos verificadores inválidos.

## API

| Função | Descrição |
|--------|-----------|
| `validate(doc: &str) -> bool` | Valida a Certidão, com ou sem máscara. |
| `is_bare(doc: &str) -> bool` | Verifica o formato sem máscara (32 dígitos). |
| `is_masked(doc: &str) -> bool` | Verifica o formato mascarado. |
| `mask(doc: &str) -> Result<String, &'static str>` | Aplica a máscara a uma Certidão sem máscara. |
| `generate() -> String` | Gera uma Certidão válida sem máscara. |
| `generate_masked() -> String` | Gera uma Certidão válida com máscara. |

O marcador `Certidao` implementa `brado_core::Document`.

## Exemplos

### Validar

```rust
use brado_certidao::validate;

assert!(validate("21924201552023106304243115818536"));
assert!(validate("219242 01 55 2023 1 06304 243 1158185-36"));
assert!(!validate("21924201552023106304243115818535"));
assert!(!validate("00000000000000000000000000000000"));
```

### Verificar formato e mascarar

```rust
use brado_certidao::{is_bare, is_masked, mask};

let bare: &str = "21924201552023106304243115818536";
let masked: &str = "219242 01 55 2023 1 06304 243 1158185-36";

assert!(is_bare(bare));
assert!(!is_bare(masked));

assert!(is_masked(masked));
assert_eq!(mask(bare), Ok(String::from(masked)));
assert_eq!(
    mask(masked),
    Err("The given string cannot be masked as Certidão!")
);
```

### Gerar

```rust
use brado_certidao::{generate, generate_masked, is_bare, is_masked, validate};

let certidao: String = generate();
assert!(is_bare(&certidao));
assert!(validate(&certidao));

let certidao_mascarada: String = generate_masked();
assert!(is_masked(&certidao_mascarada));
assert!(validate(&certidao_mascarada));
```

### Usar o trait `Document`

```rust
use brado_core::Document;
use brado_certidao::Certidao;

assert_eq!(Certidao::NAME, "Certidão");
assert_eq!(Certidao::SIZE, 32);
assert!(Certidao::validate("21924201552023106304243115818536"));
```

## Documentação

A documentação completa está em [docs.rs/brado_certidao](https://docs.rs/brado_certidao).

## Desenvolvimento com IA

A versão 2 da biblioteca `brado`, que a torna uma fachada, e as demais crates do
workspace foram desenvolvidas com apoio do OpenCode com o modelo BigPickle.
O código, os testes e a documentação foram revisados pelos mantenedores do projeto.

## Licença

MIT
