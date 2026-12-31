# Exemplo: `brado_cpf`

Projeto de exemplo de uso da crate `brado_cpf` para validação, mascaramento e geração de CPF.

## Feature do `brado`

Este exemplo usa `brado` com `default-features = false` e a feature `cpf`:

```toml
brado = { version = "2.0.0", default-features = false, features = ["cpf"] }
```

Os itens são acessados em `brado::cpf`.

## Executar

A partir da raiz do workspace:

```bash
cargo run -p example_brado_cpf
```

Ou dentro desta pasta:

```bash
cargo run
```
