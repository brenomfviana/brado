//! Utilitários para validação de documentos brasileiros
//!
//! Brado fornece funções para identificação, validação e geração de documentos
//! brasileiros. O nome desta biblioteca (Brado) é um acronimo de BRAzilian
//! DOcs validator (validador de DOcumentos BRAsileiros).
//!
//! # Guia Rápido
//!
//! Para utilizar a biblioteca, basta importá-la no arquivo (`use brado`),
//! escolher o módulo correspondente ao documento e chamar a função desejada.
//! Por exemplo, para validar um CPF, basta utilizar o código a seguir:
//!
//! ```
//! # #[cfg(feature = "cpf")]
//! # {
//! use brado;
//! let result = brado::cpf::validate("639.292.470-11");
//! assert!(result);
//! # }
//! ```
//!
//! # Atalhos de identificação
//!
//! O módulo [`docs`] fornece funções de identificação [`is_cpf`], [`is_cnpj`],
//! [`is_cnh`], [`is_cns`], [`is_nis`], [`is_eleitoral`], [`is_renavam`] e
//! [`is_certidao`] para verificar rapidamente se um documento é válido.

#[cfg(feature = "certidao")]
use crate::certidao;
#[cfg(feature = "cnh")]
use crate::cnh;
#[cfg(feature = "cnpj")]
use crate::cnpj;
#[cfg(feature = "cns")]
use crate::cns;
#[cfg(feature = "cpf")]
use crate::cpf;
#[cfg(feature = "eleitoral")]
use crate::eleitoral;
#[cfg(feature = "nis")]
use crate::nis;
#[cfg(feature = "renavam")]
use crate::renavam;

/// Verifica se um documento `doc` é um CPF, máscarado ou não.
///
/// # Argumentos
///
/// * `doc` - Documento a verificar, com ou sem máscara.
///
/// # Retorno
///
/// Retorna `true` se `doc` for um CPF válido, caso contrário,
/// retorna `false`.
///
/// # Exemplos
///
/// CPFs válidos:
/// ```
/// use brado::docs;
///
/// let result = docs::is_cpf("63929247011"); // true
/// assert!(result);
///
/// let result = docs::is_cpf("639.292.470-11"); // true
/// assert!(result);
/// ```
///
/// CPFs inválidos:
/// ```
/// use brado::docs;
///
/// let result = docs::is_cpf("63929247010"); // false
/// assert!(!result);
///
/// let result = docs::is_cpf("639.292.470-10"); // false
/// assert!(!result);
/// ```
#[cfg(feature = "cpf")]
pub fn is_cpf(doc: &str) -> bool {
    cpf::validate(doc)
}

/// Verifica se um documento `doc` é um CNPJ, máscarado ou não.
///
/// # Argumentos
///
/// * `doc` - Documento a verificar, com ou sem máscara.
///
/// # Retorno
///
/// Retorna `true` se `doc` for um CNPJ válido, caso contrário,
/// retorna `false`.
///
/// # Exemplos
///
/// CNPJs válidos:
/// ```
/// use brado::docs;
///
/// let result = docs::is_cnpj("05200851000100"); // true
/// assert!(result);
///
/// let result = docs::is_cnpj("05.200.851/0001-00"); // true
/// assert!(result);
/// ```
///
/// CNPJs inválidos:
/// ```
/// use brado::docs;
///
/// let result = docs::is_cnpj("05200851000101"); // false
/// assert!(!result);
///
/// let result = docs::is_cnpj("05.200.851/0001-01"); // false
/// assert!(!result);
/// ```
#[cfg(feature = "cnpj")]
pub fn is_cnpj(doc: &str) -> bool {
    cnpj::validate(doc)
}

/// Verifica se um documento `doc` é uma CNH, máscarado ou não.
///
/// # Argumentos
///
/// * `doc` - Documento a verificar, com ou sem máscara.
///
/// # Retorno
///
/// Retorna `true` se `doc` for uma CNH válida, caso contrário,
/// retorna `false`.
///
/// # Exemplos
///
/// CNHs válidas:
/// ```
/// use brado::docs;
///
/// let result = docs::is_cnh("84718735264"); // true
/// assert!(result);
///
/// let result = docs::is_cnh("847 187 352 64"); // true
/// assert!(result);
/// ```
///
/// CNHs inválidas:
/// ```
/// use brado::docs;
///
/// let result = docs::is_cnh("84718735265"); // false
/// assert!(!result);
///
/// let result = docs::is_cnh("847 187 352 65"); // false
/// assert!(!result);
/// ```
#[cfg(feature = "cnh")]
pub fn is_cnh(doc: &str) -> bool {
    cnh::validate(doc)
}

/// Verifica se um documento `doc` é um CNS, máscarado ou não.
///
/// # Argumentos
///
/// * `doc` - Documento a verificar, com ou sem máscara.
///
/// # Retorno
///
/// Retorna `true` se `doc` for um CNS válido, caso contrário,
/// retorna `false`.
///
/// # Exemplos
///
/// CNSs válidos:
/// ```
/// use brado::docs;
///
/// let result = docs::is_cns("144082627260004"); // true
/// assert!(result);
///
/// let result = docs::is_cns("144 0826 2726 0004"); // true
/// assert!(result);
/// ```
///
/// CNSs inválidos:
/// ```
/// use brado::docs;
///
/// let result = docs::is_cns("144082627260005"); // false
/// assert!(!result);
///
/// let result = docs::is_cns("144 0826 2726 0005"); // false
/// assert!(!result);
/// ```
#[cfg(feature = "cns")]
pub fn is_cns(doc: &str) -> bool {
    cns::validate(doc)
}

/// Verifica se um documento `doc` é um NIS/NIT/PIS/PASEP, máscarado ou não.
/// Retorna `true` se o argumento `doc` for um NIS/NIT/PIS/PASEP válido, caso
/// contrário, retorna `false`.
///
///
/// # Argumentos
///
/// * `doc` - Documento a verificar, com ou sem máscara.
///
/// # Retorno
///
/// Retorna `true` se o documento for válido; caso contrário, `false`.
///
/// # Exemplos
///
/// Números NIS/NIT/PIS/PASEP válidos:
/// ```
/// use brado::docs;
///
/// let result = docs::is_nis("40865658047"); // true
/// assert!(result);
///
/// let result = docs::is_nis("408.65658.04-7"); // true
/// assert!(result);
/// ```
///
/// Números NIS/NIT/PIS/PASEP inválidos:
/// ```
/// use brado::docs;
///
/// let result = docs::is_nis("40865658046"); // false
/// assert!(!result);
///
/// let result = docs::is_nis("408.65658.04-6"); // false
/// assert!(!result);
/// ```
#[cfg(feature = "nis")]
pub fn is_nis(doc: &str) -> bool {
    nis::validate(doc)
}

/// Verifica se um documento `doc` é um Título Eleitoral, máscarado ou não.
/// Retorna `true` se o argumento `doc` for um Título Eleitoral válido, caso
/// contrário, retorna `false`.
///
///
/// # Argumentos
///
/// * `doc` - Documento a verificar, com ou sem máscara.
///
/// # Retorno
///
/// Retorna `true` se o documento for válido; caso contrário, `false`.
///
/// # Exemplos
///
/// Títulos Eleitorais válidos:
/// ```
/// use brado::docs;
///
/// let result = docs::is_eleitoral("773537801651"); // true
/// assert!(result);
///
/// let result = docs::is_eleitoral("7735 3780 1651"); // true
/// assert!(result);
/// ```
///
/// Títulos Eleitorais inválidos:
/// ```
/// use brado::docs;
///
/// let result = docs::is_eleitoral("773537801650"); // false
/// assert!(!result);
///
/// let result = docs::is_eleitoral("7735 3780 1650"); // false
/// assert!(!result);
/// ```
#[cfg(feature = "eleitoral")]
pub fn is_eleitoral(doc: &str) -> bool {
    eleitoral::validate(doc)
}

/// Verifica se um documento `doc` é um RENAVAM, máscarado ou não.
///
/// # Argumentos
///
/// * `doc` - Documento a verificar, com ou sem máscara.
///
/// # Retorno
///
/// Retorna `true` se `doc` for um RENAVAM válido, caso contrário,
/// retorna `false`.
///
/// # Exemplos
///
/// RENAVAMs válidos:
/// ```
/// use brado::docs;
///
/// let result = docs::is_renavam("79072338363"); // true
/// assert!(result);
///
/// let result = docs::is_renavam("7907233836-3"); // true
/// assert!(result);
/// ```
///
/// RENAVAMs inválidos:
/// ```
/// use brado::docs;
///
/// let result = docs::is_renavam("79072338362"); // false
/// assert!(!result);
///
/// let result = docs::is_renavam("7907233836-2"); // false
/// assert!(!result);
/// ```
#[cfg(feature = "renavam")]
pub fn is_renavam(doc: &str) -> bool {
    renavam::validate(doc)
}

/// Verifica se um documento `doc` é uma Certidão, máscarado ou não.
///
/// # Argumentos
///
/// * `doc` - Documento a verificar, com ou sem máscara.
///
/// # Retorno
///
/// Retorna `true` se `doc` for uma Certidão válido, caso contrário,
/// retorna `false`.
///
/// # Exemplos
///
/// Certidões válidas:
/// ```
/// use brado::docs;
///
/// let result = docs::is_certidao("21924201552023106304243115818536"); // true
/// assert!(result);
///
/// let result = docs::is_certidao("219242 01 55 2023 1 06304 243 1158185-36"); // true
/// assert!(result);
/// ```
///
/// Certidões inválidas:
/// ```
/// use brado::docs;
///
/// let result = docs::is_certidao("21924201552023106304243115818535"); // false
/// assert!(!result);
///
/// let result = docs::is_certidao("219242 01 55 2023 1 06304 243 1158185-35"); // false
/// assert!(!result);
/// ```
#[cfg(feature = "certidao")]
pub fn is_certidao(doc: &str) -> bool {
    certidao::validate(doc)
}
