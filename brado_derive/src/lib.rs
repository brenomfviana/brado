// Copyright 2024 Developers of the Brado project.
//
// Licensed under the MIT license <LICENSE or https://opensource.org/licenses/MIT>.
// This file may not be copied, modified, or distributed except according to
// those terms.

//! Macros procedurais da biblioteca brado.
//!
//! Disponibiliza o derive `#[derive(Brado)]` para validação de structs cujos
//! campos são documentos brasileiros.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::{
    Attribute, Data, DeriveInput, Expr, ExprArray, ExprLit, Lit, LitStr,
    parse_macro_input,
};

/// Deriva validação para structs com campos anotados como documentos Brado.
///
/// Gera um método `pub fn validate(&self) -> bool` que valida cada campo
/// marcado com `#[brado(document = "...")]` ou
/// `#[brado(documents = ["...", ...])]` usando as funções de validação dos
/// módulos correspondentes da fachada `brado`. Os nomes de documentos aceitos
/// são `"cpf"`, `"cnpj"`, `"cnh"`, `"cns"`, `"nis"`, `"eleitoral"`, `"renavam"`
/// e `"certidao"`, com a feature correspondente habilitada em `brado`.
///
/// Um campo pode aceitar mais de um documento: nesse caso, o campo é válido
/// quando corresponde a **qualquer um** dos documentos listados (ou lógico).
/// É possível listar vários documentos de três formas equivalentes:
///
/// - `#[brado(documents = ["cpf", "cnpj"])]`;
/// - `#[brado(document = "cpf", document = "cnpj")]`;
/// - atributos separados `#[brado(document = "cpf")]` e
///   `#[brado(document = "cnpj")]`.
///
/// Todos os campos anotados devem ser válidos (e lógico entre campos). Campos
/// sem atributo `brado` são ignorados.
///
/// ## Argumentos
///
/// * `input` - Token stream da definição da struct anotada com
///   `#[derive(Brado)]`.
///
/// ## Retorno
///
/// Retorna um `TokenStream` com a implementação gerada ou erros de compilação
/// quando a entrada/atributos são inválidos ou o documento não é suportado.
///
/// Para um exemplo executável de uso, consulte a documentação da fachada
/// `brado` (`brado::Brado`).
#[proc_macro_derive(Brado, attributes(brado))]
pub fn derive_brado(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match expand_brado(&input) {
        Ok(expanded) => expanded.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

/// Expande o derive `Brado` para a definição `input`.
fn expand_brado(input: &DeriveInput) -> syn::Result<TokenStream2> {
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) =
        input.generics.split_for_impl();

    let fields = match &input.data {
        Data::Struct(data) => match &data.fields {
            syn::Fields::Named(fields_named) => &fields_named.named,
            _ => {
                return Err(syn::Error::new_spanned(
                    input,
                    "brado_derive apenas suporta structs com campos nomeados",
                ));
            }
        },
        _ => {
            return Err(syn::Error::new_spanned(
                input,
                "brado_derive apenas suporta structs",
            ));
        }
    };

    let mut validations = Vec::new();

    for field in fields {
        let field_name = field.ident.as_ref().unwrap();
        let documents = parse_field_documents(&field.attrs)?;

        if documents.is_empty() {
            continue;
        }

        let validators = documents
            .iter()
            .map(|(doc, lit)| document_validator(doc, lit))
            .collect::<syn::Result<Vec<_>>>()?;

        validations.push(quote! {
            if !(#(#validators(&self.#field_name))||*) {
                return false;
            }
        });
    }

    Ok(quote! {
        impl #impl_generics #name #ty_generics #where_clause {
            /// Valida todos os campos marcados com `#[brado(document = "...")]`
            /// ou `#[brado(documents = ["...", ...])]`.
            pub fn validate(&self) -> bool {
                #(#validations)*
                true
            }
        }
    })
}

/// Coleta os nomes de documentos declarados nos atributos `#[brado(...)]` de
/// um campo, preservando o literal de cada nome para mensagens de erro.
fn parse_field_documents(
    attrs: &[Attribute]
) -> syn::Result<Vec<(String, LitStr)>> {
    let mut documents: Vec<(String, LitStr)> = Vec::new();

    for attr in attrs {
        if !attr.path().is_ident("brado") {
            continue;
        }

        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("document") {
                let s: LitStr = meta.value()?.parse()?;
                documents.push((s.value(), s));
                Ok(())
            } else if meta.path.is_ident("documents") {
                let array: ExprArray = meta.value()?.parse()?;
                if array.elems.is_empty() {
                    return Err(syn::Error::new_spanned(
                        array,
                        "a lista de documentos não pode estar vazia",
                    ));
                }
                for element in array.elems {
                    match element {
                        Expr::Lit(ExprLit {
                            lit: Lit::Str(s), ..
                        }) => documents.push((s.value(), s)),
                        other => {
                            return Err(syn::Error::new_spanned(
                                other,
                                "esperado uma lista de literais de string com nomes de documentos",
                            ));
                        }
                    }
                }
                Ok(())
            } else {
                Err(meta.error(
                    "atributo `brado` desconhecido; use `document = \"...\"` ou `documents = [\"...\", ...]`",
                ))
            }
        })?;
    }

    Ok(documents)
}

/// Retorna o caminho da função `validate` do módulo `brado::<doc>`.
fn document_validator(
    doc: &str,
    lit: &LitStr,
) -> syn::Result<TokenStream2> {
    Ok(match doc {
        "cpf" => quote! { brado::cpf::validate },
        "cnpj" => quote! { brado::cnpj::validate },
        "cnh" => quote! { brado::cnh::validate },
        "cns" => quote! { brado::cns::validate },
        "nis" => quote! { brado::nis::validate },
        "eleitoral" => quote! { brado::eleitoral::validate },
        "renavam" => quote! { brado::renavam::validate },
        "certidao" => quote! { brado::certidao::validate },
        other => {
            return Err(syn::Error::new_spanned(
                lit,
                format!("documento não suportado: {}", other),
            ));
        }
    })
}

#[cfg(test)]
mod tests;
