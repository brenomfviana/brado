# Exemplo: múltiplos documentos em um campo com `#[derive(Brado)]`

Exemplo demonstrando um campo que pode ser validado como CPF **ou** CNPJ, usando `#[brado(documents = ["cpf", "cnpj"])]` e `#[brado(document = "...")]` repetido.

## Executar

```bash
cargo run
```
