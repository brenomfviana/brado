# Exemplo: `brado_certidao`

Projeto de exemplo de uso da crate `brado_certidao` para validação, mascaramento e geração de Certidão.

## Feature do `brado`

Este exemplo usa `brado` com `default-features = false` e a feature `certidao`:

```toml
brado = { version = "2.0.0", default-features = false, features = ["certidao"] }
```

Os itens são acessados em `brado::certidao`.

## Executar

A partir da raiz do workspace:

```bash
cargo run -p example_brado_certidao
```

Ou dentro desta pasta:

```bash
cargo run
```
