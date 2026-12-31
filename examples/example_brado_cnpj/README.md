# Exemplo: `brado_cnpj`

Projeto de exemplo de uso da crate `brado_cnpj` para validação, mascaramento e geração de CNPJ.

## Feature do `brado`

Este exemplo usa `brado` com `default-features = false` e a feature `cnpj`:

```toml
brado = { version = "2.0.0", default-features = false, features = ["cnpj"] }
```

Os itens são acessados em `brado::cnpj`.

## Executar

A partir da raiz do workspace:

```bash
cargo run -p example_brado_cnpj
```

Ou dentro desta pasta:

```bash
cargo run
```
