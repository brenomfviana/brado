# brado_core

Núcleo compartilhado do workspace [`brado`](https://github.com/brenomfviana/brado), uma biblioteca Rust para validação, mascaramento e geração de documentos brasileiros.

`brado_core` define o trait [`Document`], que captura a API uniforme de todos os documentos, e reúne em `common` os auxiliares genéricos usados na validação e geração (`get_digits`, `get_symbols`, `unmask`, `is_repeated`, `to_decimal` e funções aleatórias). Não depende de nenhuma crate de documento.

Normalmente, quem consome a biblioteca interage com a fachada `brado`; este crate é voltado a quem implementa uma nova crate de documento ou usa os auxiliares diretamente.

## Instalação

```toml
[dependencies]
brado_core = "1.0.0"
```

## Trait `Document`

```text
pub trait Document {
    const NAME: &'static str;
    const SIZE: usize;

    fn validate(doc: &str) -> bool;
    fn is_bare(doc: &str) -> bool;
    fn is_masked(doc: &str) -> bool;
    fn mask(doc: &str) -> Result<String, &'static str>;
    fn generate() -> String;
    fn generate_masked() -> String;
}
```

## Exemplos

### Implementar `Document` para um novo documento

```rust
use brado_core::{Document, common::{get_digits, to_decimal}};

struct Registro;

impl Document for Registro {
    const NAME: &'static str = "Registro";
    const SIZE: usize = 3;

    fn validate(doc: &str) -> bool {
        Self::is_bare(doc) && doc != "000"
    }

    fn is_bare(doc: &str) -> bool {
        doc.chars().count() == Self::SIZE
            && get_digits(doc, to_decimal).len() == Self::SIZE
    }

    fn is_masked(doc: &str) -> bool {
        doc == "000-0"
    }

    fn mask(doc: &str) -> Result<String, &'static str> {
        if Self::is_bare(doc) {
            Ok(format!("{doc}-0"))
        } else {
            Err("The given string cannot be masked as Registro!")
        }
    }

    fn generate() -> String {
        String::from("123")
    }

    fn generate_masked() -> String {
        Self::mask(&Self::generate()).expect("Registro inválido")
    }
}

assert_eq!(Registro::NAME, "Registro");
assert_eq!(Registro::SIZE, 3);
assert!(Registro::validate("123"));
assert!(!Registro::validate("000"));
assert_eq!(Registro::mask("123"), Ok(String::from("123-0")));
```

### Usar os auxiliares de `common`

```rust
use brado_core::common::{get_digits, get_symbols, is_repeated, to_decimal, unmask};

assert_eq!(get_digits("639.292.470-11", to_decimal), vec![6, 3, 9, 2, 9, 2, 4, 7, 0, 1, 1]);
assert_eq!(get_symbols("639.292.470-11", to_decimal), vec![(3, '.'), (7, '.'), (11, '-')]);
assert_eq!(unmask("639.292.470-11", to_decimal), "63929247011");
assert!(is_repeated(&[1, 1, 1]));
assert!(!is_repeated(&[1, 2, 1]));
```

## Documentação

A documentação completa está em [docs.rs/brado_core](https://docs.rs/brado_core).

## Desenvolvimento com IA

A versão 2 da biblioteca `brado`, que a torna uma fachada, e as demais crates do
workspace foram desenvolvidas com apoio do OpenCode com o modelo BigPickle.
O código, os testes e a documentação foram revisados pelos mantenedores do projeto.

## Licença

MIT
