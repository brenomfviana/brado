//! Testes da expansão do derive `Brado`.

use super::*;

fn compact(tokens: TokenStream2) -> String {
    tokens
        .to_string()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect()
}

fn expand(source: &str) -> syn::Result<String> {
    let input: DeriveInput = syn::parse_str(source)?;
    expand_brado(&input).map(compact)
}

#[test]
fn brado_derive_single_document() {
    let expanded = expand(
        r#"
        struct Cadastro {
            #[brado(document = "cpf")]
            doc: String,
        }
        "#,
    )
    .unwrap();

    assert!(
        expanded.contains("if!(brado::cpf::validate(&self.doc)){returnfalse;}")
    );
}

#[test]
fn brado_derive_documents_array() {
    let expanded = expand(
        r#"
        struct Cadastro {
            #[brado(documents = ["cpf", "cnpj"])]
            documento: String,
        }
        "#,
    )
    .unwrap();

    assert!(expanded.contains(
        "if!(brado::cpf::validate(&self.documento)||brado::cnpj::validate(&self.documento)){returnfalse;}"
    ));
}

#[test]
fn brado_derive_repeated_document_key() {
    let expanded = expand(
        r#"
        struct Cadastro {
            #[brado(document = "cpf", document = "cnpj")]
            documento: String,
        }
        "#,
    )
    .unwrap();

    assert!(expanded.contains(
        "if!(brado::cpf::validate(&self.documento)||brado::cnpj::validate(&self.documento)){returnfalse;}"
    ));
}

#[test]
fn brado_derive_multiple_attributes() {
    let expanded = expand(
        r#"
        struct Cadastro {
            #[brado(document = "cpf")]
            #[brado(document = "cnpj")]
            documento: String,
        }
        "#,
    )
    .unwrap();

    assert!(expanded.contains(
        "if!(brado::cpf::validate(&self.documento)||brado::cnpj::validate(&self.documento)){returnfalse;}"
    ));
}

#[test]
fn brado_derive_multiple_fields_and_ignored_fields() {
    let expanded = expand(
        r#"
        struct Cadastro {
            #[brado(documents = ["cpf", "cnpj"])]
            documento: String,
            #[brado(document = "cnh")]
            cnh: String,
            observacao: String,
        }
        "#,
    )
    .unwrap();

    assert!(expanded.contains(
        "if!(brado::cpf::validate(&self.documento)||brado::cnpj::validate(&self.documento)){returnfalse;}"
    ));
    assert!(
        expanded.contains("if!(brado::cnh::validate(&self.cnh)){returnfalse;}")
    );
    assert!(!expanded.contains("self.observacao"));
}

#[test]
fn brado_derive_unsupported_document_error() {
    let err = expand(
        r#"
        struct Cadastro {
            #[brado(documents = ["cpf", "inexistente"])]
            documento: String,
        }
        "#,
    )
    .unwrap_err();

    assert_eq!(err.to_string(), "documento não suportado: inexistente");
}

#[test]
fn brado_derive_unknown_attribute_error() {
    let err = expand(
        r#"
        struct Cadastro {
            #[brado(doc = "cpf")]
            documento: String,
        }
        "#,
    )
    .unwrap_err();

    assert!(err.to_string().contains("atributo `brado` desconhecido"));
}

#[test]
fn brado_derive_non_string_document_error() {
    let err = expand(
        r#"
        struct Cadastro {
            #[brado(documents = [123])]
            documento: String,
        }
        "#,
    )
    .unwrap_err();

    assert!(
        err.to_string()
            .contains("esperado uma lista de literais de string")
    );
}

#[test]
fn brado_derive_empty_documents_error() {
    let err = expand(
        r#"
        struct Cadastro {
            #[brado(documents = [])]
            documento: String,
        }
        "#,
    )
    .unwrap_err();

    assert_eq!(
        err.to_string(),
        "a lista de documentos não pode estar vazia"
    );
}

#[test]
fn brado_derive_tuple_struct_error() {
    let err = expand("struct Cadastro(String);").unwrap_err();

    assert_eq!(
        err.to_string(),
        "brado_derive apenas suporta structs com campos nomeados"
    );
}
