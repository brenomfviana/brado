# Exemplo: `brado_cns`

Projeto de exemplo de uso da crate `brado_cns` para validação, mascaramento e geração de CNS.

## Feature do `brado`

Este exemplo usa `brado` com `default-features = false` e a feature `cns`:

```toml
brado = { version = "2.0.0", default-features = false, features = ["cns"] }
```

Os itens são acessados em `brado::cns`.

## Executar

A partir da raiz do workspace:

```bash
cargo run -p example_brado_cns
```

Ou dentro desta pasta:

```bash
cargo run
```
