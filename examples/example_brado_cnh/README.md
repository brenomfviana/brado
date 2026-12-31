# Exemplo: `brado_cnh`

Projeto de exemplo de uso da crate `brado_cnh` para validação, mascaramento e geração de CNH.

## Feature do `brado`

Este exemplo usa `brado` com `default-features = false` e a feature `cnh`:

```toml
brado = { version = "2.0.0", default-features = false, features = ["cnh"] }
```

Os itens são acessados em `brado::cnh`.

## Executar

A partir da raiz do workspace:

```bash
cargo run -p example_brado_cnh
```

Ou dentro desta pasta:

```bash
cargo run
```
