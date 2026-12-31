# Exemplo: `brado_eleitoral`

Projeto de exemplo de uso da crate `brado_eleitoral` para validação, mascaramento e geração de Título Eleitoral.

## Feature do `brado`

Este exemplo usa `brado` com `default-features = false` e a feature `eleitoral`:

```toml
brado = { version = "2.0.0", default-features = false, features = ["eleitoral"] }
```

Os itens são acessados em `brado::eleitoral`.

## Executar

A partir da raiz do workspace:

```bash
cargo run -p example_brado_eleitoral
```

Ou dentro desta pasta:

```bash
cargo run
```
