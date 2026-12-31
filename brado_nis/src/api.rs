//! Funções de API do módulo NIS.
//!
//! Cada função é um atalho para o método correspondente do trait
//! [`Document`](brado_core::Document) implementado por [`Nis`](crate::Nis).

use brado_core::Document;

use crate::Nis;

/// Realiza a validação de um NIS/NIT/PIS/PASEP.
///
/// ## Argumentos
///
/// * `doc` - NIS/NIT/PIS/PASEP a validar, com ou sem máscara.
///
/// ## Retorno
///
/// Retorna `true` se `doc` for um NIS/NIT/PIS/PASEP válido; caso contrário,
/// `false`.
///
/// ## Exemplos
///
/// Números NIS/NIT/PIS/PASEP válidos:
/// ```
/// let result = brado_nis::validate("40865658047"); // true
/// assert!(result);
///
/// let result = brado_nis::validate("408.65658.04-7"); // true
/// assert!(result);
/// ```
///
/// Números NIS/NIT/PIS/PASEP inválidos:
/// ```
/// let result = brado_nis::validate("40865658046"); // false
/// assert!(!result);
///
/// let result = brado_nis::validate("408.65658.04-6"); // false
/// assert!(!result);
/// ```
pub fn validate(doc: &str) -> bool {
    Nis::validate(doc)
}

/// Verifica se um valor pode ser um NIS/NIT/PIS/PASEP sem símbolos.
///
/// ## Argumentos
///
/// * `doc` - String a verificar.
///
/// ## Retorno
///
/// Retorna `true` se `doc` corresponder ao formato sem máscara (bare) de
/// NIS/NIT/PIS/PASEP; caso contrário, `false`.
///
/// ## Exemplos
///
/// No formato sem máscara:
/// ```
/// let result = brado_nis::is_bare("40865658047"); // true
/// assert!(result);
///
/// let result = brado_nis::is_bare("408.65658.04-7"); // false
/// assert!(!result);
/// ```
///
/// Fora do formato sem máscara:
/// ```
/// let result = brado_nis::is_bare("40865658046"); // true
/// assert!(result);
/// ```
pub fn is_bare(doc: &str) -> bool {
    Nis::is_bare(doc)
}

/// Verifica se um valor pode ser um NIS/NIT/PIS/PASEP com símbolos (mascarado).
///
/// ## Argumentos
///
/// * `doc` - String a verificar.
///
/// ## Retorno
///
/// Retorna `true` se `doc` corresponder ao formato mascarado de
/// NIS/NIT/PIS/PASEP; caso contrário, `false`.
///
/// ## Exemplos
///
/// No formato mascarado:
/// ```
/// let result = brado_nis::is_masked("408.65658.04-7"); // true
/// assert!(result);
///
/// let result = brado_nis::is_masked("40865658047"); // false
/// assert!(!result);
/// ```
///
/// Fora do formato mascarado:
/// ```
/// let result = brado_nis::is_masked("408.65658.04-6"); // true
/// assert!(result);
/// ```
pub fn is_masked(doc: &str) -> bool {
    Nis::is_masked(doc)
}

/// Aplica a máscara de NIS/NIT/PIS/PASEP a um documento sem símbolos.
///
/// ## Argumentos
///
/// * `doc` - NIS/NIT/PIS/PASEP sem máscara.
///
/// ## Retorno
///
/// Retorna `Ok(String)` com o NIS/NIT/PIS/PASEP mascarado.
///
/// ## Erros
///
/// Retorna `Err(&'static str)` se `doc` não estiver no formato sem máscara
/// esperado.
///
/// ## Exemplos
///
/// Documento de 11 dígitos sem máscara:
/// ```
/// let result = match brado_nis::mask("40865658047") { // Ok("408.65658.04-7")
///     Ok(doc) => doc,
///     Err(e) => panic!("{}", e),
/// };
/// assert!(brado_nis::is_masked(&result)); // true
/// ```
///
/// Documento de 11 dígitos com máscara:
/// ```should_panic
/// let result = match brado_nis::mask("408.65658.04-7") { // Entra em pânico ao converter o `Err`
///     Ok(doc) => doc,
///     Err(e) => panic!("{}", e),
/// };
/// ```
pub fn mask(doc: &str) -> Result<String, &'static str> {
    Nis::mask(doc)
}

/// Gera um NIS/NIT/PIS/PASEP aleatório sem máscara.
///
/// ## Retorno
///
/// Retorna uma `String` com um NIS/NIT/PIS/PASEP válido gerado, sem símbolos.
///
/// ## Exemplos
///
/// ```
/// let result = brado_nis::generate(); // "40865658047"
/// assert!(brado_nis::is_bare(&result)); // true
/// ```
pub fn generate() -> String {
    Nis::generate()
}

/// Gera um NIS/NIT/PIS/PASEP aleatório com máscara.
///
/// ## Retorno
///
/// Retorna uma `String` com um NIS/NIT/PIS/PASEP válido gerado, no formato
/// mascarado.
///
/// ## Exemplos
///
/// ```
/// let result = brado_nis::generate_masked(); // "408.65658.04-7"
/// assert!(brado_nis::is_masked(&result)); // true
/// ```
pub fn generate_masked() -> String {
    Nis::generate_masked()
}
