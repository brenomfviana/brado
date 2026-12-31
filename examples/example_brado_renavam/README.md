# Exemplo: `brado_renavam`

Projeto de exemplo de uso da crate `brado_renavam` para validação, mascaramento e geração de RENAVAM.

## Feature do `brado`

Este exemplo usa `brado` com `default-features = false` e a feature `renavam`:

```toml
brado = { version = "2.0.0", default-features = false, features = ["renavam"] }
```

Os itens são acessados em `brado::renavam`.

## Executar

A partir da raiz do workspace:

```bash
cargo run -p example_brado_renavam
```

Ou dentro desta pasta:

```bash
cargo run
```
