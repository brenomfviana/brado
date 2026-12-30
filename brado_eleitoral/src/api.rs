//! Funções de API do módulo Eleitoral.
//!
//! Cada função é um atalho para o método correspondente do trait
//! [`Document`](brado_core::Document) implementado por
//! [`Eleitoral`](crate::Eleitoral).

use brado_core::Document;

use crate::Eleitoral;

/// Realiza a validação de um Título Eleitoral.
///
/// ## Argumentos
///
/// * `doc` - Título Eleitoral a validar, com ou sem máscara.
///
/// ## Retorno
///
/// Retorna `true` se `doc` for um Título Eleitoral válido; caso contrário,
/// `false`.
///
/// ## Exemplos
///
/// Títulos Eleitorais válidos:
/// ```
/// let result = brado_eleitoral::validate("773537801651"); // true
/// assert!(result);
///
/// let result = brado_eleitoral::validate("7735 3780 1651"); // true
/// assert!(result);
/// ```
///
/// Títulos Eleitorais inválidos:
/// ```
/// let result = brado_eleitoral::validate("773537801650"); // false
/// assert!(!result);
///
/// let result = brado_eleitoral::validate("7735 3780 1650"); // false
/// assert!(!result);
///
/// let result = brado_eleitoral::validate("773537800051"); // UF 00
/// assert!(!result);
/// ```
pub fn validate(doc: &str) -> bool {
    Eleitoral::validate(doc)
}

/// Verifica se um valor pode ser um Título Eleitoral sem símbolos.
///
/// ## Argumentos
///
/// * `doc` - String a verificar.
///
/// ## Retorno
///
/// Retorna `true` se `doc` corresponder ao formato sem máscara (bare) de
/// Título Eleitoral; caso contrário, `false`.
///
/// ## Exemplos
///
/// No formato sem máscara:
/// ```
/// let result = brado_eleitoral::is_bare("773537801651"); // true
/// assert!(result);
///
/// let result = brado_eleitoral::is_bare("7735 3780 1651"); // false
/// assert!(!result);
/// ```
///
/// Fora do formato sem máscara:
/// ```
/// let result = brado_eleitoral::is_bare("773537801650"); // true
/// assert!(result);
/// ```
pub fn is_bare(doc: &str) -> bool {
    Eleitoral::is_bare(doc)
}

/// Verifica se um valor pode ser um Título Eleitoral com símbolos (mascarado).
///
/// ## Argumentos
///
/// * `doc` - String a verificar.
///
/// ## Retorno
///
/// Retorna `true` se `doc` corresponder ao formato mascarado de Título
/// Eleitoral; caso contrário, `false`.
///
/// ## Exemplos
///
/// No formato mascarado:
/// ```
/// let result = brado_eleitoral::is_masked("7735 3780 1651"); // true
/// assert!(result);
///
/// let result = brado_eleitoral::is_masked("773537801651"); // false
/// assert!(!result);
/// ```
///
/// Fora do formato mascarado:
/// ```
/// let result = brado_eleitoral::is_masked("7735 3780 1650"); // true
/// assert!(result);
/// ```
pub fn is_masked(doc: &str) -> bool {
    Eleitoral::is_masked(doc)
}

/// Aplica a máscara de Título Eleitoral a um documento sem símbolos.
///
/// ## Argumentos
///
/// * `doc` - Título Eleitoral sem máscara.
///
/// ## Retorno
///
/// Retorna `Ok(String)` com o Título Eleitoral mascarado.
///
/// ## Erros
///
/// Retorna `Err(&'static str)` se `doc` não estiver no formato sem máscara
/// esperado.
///
/// ## Exemplos
///
/// Documento de 12 dígitos sem máscara:
/// ```
/// let result = match brado_eleitoral::mask("773537801651") { // Ok("7735 3780 1651")
///     Ok(doc) => doc,
///     Err(e) => panic!("{}", e),
/// };
/// assert!(brado_eleitoral::is_masked(&result)); // true
/// ```
///
/// Documento de 12 dígitos com máscara:
/// ```should_panic
/// let result = match brado_eleitoral::mask("7735 3780 1651") { // Entra em pânico ao converter o `Err`
///     Ok(doc) => doc,
///     Err(e) => panic!("{}", e),
/// };
/// ```
pub fn mask(doc: &str) -> Result<String, &'static str> {
    Eleitoral::mask(doc)
}

/// Gera um Título Eleitoral aleatório sem máscara.
///
/// ## Retorno
///
/// Retorna uma `String` com um Título Eleitoral válido gerado, sem símbolos.
///
/// ## Exemplos
///
/// ```
/// let result = brado_eleitoral::generate(); // "773537801651"
/// assert!(brado_eleitoral::is_bare(&result)); // true
/// ```
pub fn generate() -> String {
    Eleitoral::generate()
}

/// Gera um Título Eleitoral aleatório com máscara.
///
/// ## Retorno
///
/// Retorna uma `String` com um Título Eleitoral válido gerado, no formato
/// mascarado.
///
/// ## Exemplos
///
/// ```
/// let result = brado_eleitoral::generate_masked(); // "7735 3780 1651"
/// assert!(brado_eleitoral::is_masked(&result)); // true
/// ```
pub fn generate_masked() -> String {
    Eleitoral::generate_masked()
}
