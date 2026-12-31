# Exemplo: `brado_core`

Projeto de exemplo de `brado_core`, mostrando como implementar o trait `Document` e usar os auxiliares de `common`.

## Importação

Como `brado_core` não possui uma feature própria na fachada, este exemplo
importa `Document` e `common` diretamente de `brado_core`:

```rust
use brado_core::{Document, common::{get_digits, to_decimal}};
```

## Executar

A partir da raiz do workspace:

```bash
cargo run -p example_brado_core
```

Ou dentro desta pasta:

```bash
cargo run
```
