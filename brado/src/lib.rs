// Copyright 2024 Developers of the Brado project.
//
// Licensed under the MIT license <LICENSE or https://opensource.org/licenses/MIT>.
// This file may not be copied, modified, or distributed except according to
// those terms.

//! Validação, mascaramento e geração de documentos brasileiros.
//!
//! `brado` é uma fachada que re-exporta, como módulos, as crates de cada
//! documento: `cpf`, `cnpj`, `cnh`, `cns`, `nis`, `eleitoral`, `renavam` e
//! `certidao`. Todos os módulos expõem a mesma API:
//! `validate`, `is_bare`, `is_masked`, `mask`, `generate` e `generate_masked`.
//! O módulo [`docs`] reúne atalhos de identificação por tipo de documento.
//! O trait [`Document`] e os auxiliares de [`common`] também são re-exportados.
//!
//! Por padrão, todos os documentos estão habilitados. É possível reduzir o
//! tamanho da dependência desativando os recursos padrão e ativando apenas os
//! documentos necessários (por exemplo, `features = ["cpf"]`). A feature
//! `derive` disponibiliza `#[derive(Brado)]` e fica fora de `default`.
//!
//! ## Exemplos
//!
//! Validação e mascaramento de um CPF:
//!
//! ```
//! # #[cfg(all(feature = "cpf", feature = "cnpj"))]
//! # {
//! use brado::cpf;
//!
//! assert!(cpf::validate("639.292.470-11"));
//! assert_eq!(cpf::mask("63929247011"), Ok(String::from("639.292.470-11")));
//! assert!(brado::docs::is_cpf("639.292.470-11"));
//! assert!(!brado::docs::is_cnpj("639.292.470-11"));
//! # }
//! ```
//!
//! Validação de um CNPJ alfanumérico:
//!
//! ```
//! # #[cfg(feature = "cnpj")]
//! # {
//! use brado::cnpj;
//!
//! assert!(cnpj::validate("E5.200.851/0001-48"));
//! # }
//! ```
//!
//! Validação de uma struct com `#[derive(Brado)]` (requer as features `derive`
//! e `cpf`):
//!
//! ```
//! # #[cfg(all(feature = "derive", feature = "cpf"))]
//! # {
//! use brado::Brado;
//!
//! #[derive(Brado)]
//! struct Cadastro {
//!     #[brado(document = "cpf")]
//!     cpf: String,
//! }
//!
//! let cadastro = Cadastro { cpf: String::from("639.292.470-11") };
//! assert!(cadastro.validate());
//! # }
//! ```
//!
//! Validação de um campo que aceita mais de um documento (CPF ou CNPJ; requer
//! as features `derive`, `cpf` e `cnpj`):
//!
//! ```
//! # #[cfg(all(feature = "derive", feature = "cpf", feature = "cnpj"))]
//! # {
//! use brado::Brado;
//!
//! #[derive(Brado)]
//! struct Cadastro {
//!     #[brado(documents = ["cpf", "cnpj"])]
//!     documento: String,
//! }
//!
//! let cpf = Cadastro { documento: String::from("639.292.470-11") };
//! let cnpj = Cadastro { documento: String::from("05.200.851/0001-00") };
//! assert!(cpf.validate());
//! assert!(cnpj.validate());
//! # }
//! ```

// Permite que o código gerado por `#[derive(Brado)]` (que referencia
// `brado::<doc>::validate`) também compile nos testes internos desta crate.
extern crate self as brado;

#[cfg(feature = "derive")]
pub use brado_derive::*;

#[cfg(feature = "certidao")]
pub use brado_certidao as certidao;

#[cfg(feature = "cnh")]
pub use brado_cnh as cnh;

#[cfg(feature = "cnpj")]
pub use brado_cnpj as cnpj;

#[cfg(feature = "cns")]
pub use brado_cns as cns;

#[cfg(feature = "cpf")]
pub use brado_cpf as cpf;

#[cfg(feature = "eleitoral")]
pub use brado_eleitoral as eleitoral;

#[cfg(feature = "nis")]
pub use brado_nis as nis;

#[cfg(feature = "renavam")]
pub use brado_renavam as renavam;

pub use brado_core::{Document, common};

pub mod docs;

#[cfg(test)]
mod tests;
