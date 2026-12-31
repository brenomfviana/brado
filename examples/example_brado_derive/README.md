# Exemplo: `brado_derive`

Projeto de exemplo de `brado_derive`, usando `#[derive(Brado)]` e `#[brado(document = "...")]` diretamente.

A feature `derive` disponibiliza `brado::Brado`; o código gerado chama
`brado::<documento>::validate`, exigindo também as features dos documentos
usados nos campos.

## Executar

A partir da raiz do workspace:

```bash
cargo run -p example_brado_derive
```

Ou dentro desta pasta:

```bash
cargo run
```
