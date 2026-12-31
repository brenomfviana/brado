# Exemplo: `brado_nis`

Projeto de exemplo de uso da crate `brado_nis` para validação, mascaramento e geração de NIS/NIT/PIS/PASEP.

## Feature do `brado`

Este exemplo usa `brado` com `default-features = false` e a feature `nis`:

```toml
brado = { version = "2.0.0", default-features = false, features = ["nis"] }
```

Os itens são acessados em `brado::nis`.

## Executar

A partir da raiz do workspace:

```bash
cargo run -p example_brado_nis
```

Ou dentro desta pasta:

```bash
cargo run
```
