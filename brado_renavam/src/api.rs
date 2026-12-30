//! Funções de API do módulo RENAVAM.
//!
//! Cada função é um atalho para o método correspondente do trait
//! [`Document`](brado_core::Document) implementado por
//! [`Renavam`](crate::Renavam).

use brado_core::Document;

use crate::Renavam;

/// Realiza a validação de um RENAVAM.
///
/// ## Argumentos
///
/// * `doc` - RENAVAM a validar, com ou sem máscara.
///
/// ## Retorno
///
/// Retorna `true` se `doc` for um RENAVAM válido; caso contrário, `false`.
///
/// ## Exemplos
///
/// RENAVAMs válidos:
/// ```
/// let result = brado_renavam::validate("79072338363"); // true
/// assert!(result);
///
/// let result = brado_renavam::validate("7907233836-3"); // true
/// assert!(result);
/// ```
///
/// RENAVAMs inválidos:
/// ```
/// let result = brado_renavam::validate("79072338362"); // false
/// assert!(!result);
///
/// let result = brado_renavam::validate("7907233836-2"); // false
/// assert!(!result);
/// ```
pub fn validate(doc: &str) -> bool {
    Renavam::validate(doc)
}

/// Verifica se um valor pode ser um RENAVAM sem símbolos.
///
/// ## Argumentos
///
/// * `doc` - String a verificar.
///
/// ## Retorno
///
/// Retorna `true` se `doc` corresponder ao formato sem máscara (bare) de
/// RENAVAM; caso contrário, `false`.
///
/// ## Exemplos
///
/// No formato sem máscara:
/// ```
/// let result = brado_renavam::is_bare("79072338363"); // true
/// assert!(result);
///
/// let result = brado_renavam::is_bare("7907233836-3"); // false
/// assert!(!result);
/// ```
///
/// Fora do formato sem máscara:
/// ```
/// let result = brado_renavam::is_bare("79072338362"); // true
/// assert!(result);
/// ```
pub fn is_bare(doc: &str) -> bool {
    Renavam::is_bare(doc)
}

/// Verifica se um valor pode ser um RENAVAM com símbolos (mascarado).
///
/// ## Argumentos
///
/// * `doc` - String a verificar.
///
/// ## Retorno
///
/// Retorna `true` se `doc` corresponder ao formato mascarado de RENAVAM; caso
/// contrário, `false`.
///
/// ## Exemplos
///
/// No formato mascarado:
/// ```
/// let result = brado_renavam::is_masked("7907233836-3"); // true
/// assert!(result);
///
/// let result = brado_renavam::is_masked("79072338363"); // false
/// assert!(!result);
/// ```
///
/// Fora do formato mascarado:
/// ```
/// let result = brado_renavam::is_masked("7907233836-2"); // true
/// assert!(result);
/// ```
pub fn is_masked(doc: &str) -> bool {
    Renavam::is_masked(doc)
}

/// Aplica a máscara de RENAVAM a um documento sem símbolos.
///
/// ## Argumentos
///
/// * `doc` - RENAVAM sem máscara.
///
/// ## Retorno
///
/// Retorna `Ok(String)` com o RENAVAM mascarado.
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
/// let result = match brado_renavam::mask("79072338363") { // Ok("7907233836-3")
///     Ok(doc) => doc,
///     Err(e) => panic!("{}", e),
/// };
/// assert!(brado_renavam::is_masked(&result)); // true
/// ```
///
/// Documento de 11 dígitos com máscara:
/// ```should_panic
/// let result = match brado_renavam::mask("7907233836-3") { // Entra em pânico ao converter o `Err`
///     Ok(doc) => doc,
///     Err(e) => panic!("{}", e),
/// };
/// ```
pub fn mask(doc: &str) -> Result<String, &'static str> {
    Renavam::mask(doc)
}

/// Gera um RENAVAM aleatório sem máscara.
///
/// ## Retorno
///
/// Retorna uma `String` com um RENAVAM válido gerado, sem símbolos.
///
/// ## Exemplos
///
/// ```
/// let result = brado_renavam::generate(); // "79072338363"
/// assert!(brado_renavam::is_bare(&result)); // true
/// ```
pub fn generate() -> String {
    Renavam::generate()
}

/// Gera um RENAVAM aleatório com máscara.
///
/// ## Retorno
///
/// Retorna uma `String` com um RENAVAM válido gerado, no formato mascarado.
///
/// ## Exemplos
///
/// ```
/// let result = brado_renavam::generate_masked(); // "7907233836-3"
/// assert!(brado_renavam::is_masked(&result)); // true
/// ```
pub fn generate_masked() -> String {
    Renavam::generate_masked()
}
