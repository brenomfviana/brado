//! Funções de API do módulo CNH.
//!
//! Cada função é um atalho para o método correspondente do trait
//! [`Document`](brado_core::Document) implementado por [`Cnh`](crate::Cnh).

use brado_core::Document;

use crate::Cnh;

/// Realiza a validação de uma CNH.
///
/// ## Argumentos
///
/// * `doc` - CNH a validar, com ou sem máscara.
///
/// ## Retorno
///
/// Retorna `true` se `doc` for uma CNH válida; caso contrário, `false`.
///
/// ## Exemplos
///
/// CNHs válidas:
/// ```
/// let result = brado_cnh::validate("84718735264"); // true
/// assert!(result);
///
/// let result = brado_cnh::validate("847 187 352 64"); // true
/// assert!(result);
/// ```
///
/// CNHs inválidas:
/// ```
/// let result = brado_cnh::validate("84718735265"); // false
/// assert!(!result);
///
/// let result = brado_cnh::validate("847 187 352 65"); // false
/// assert!(!result);
/// ```
pub fn validate(doc: &str) -> bool {
    Cnh::validate(doc)
}

/// Verifica se um valor pode ser uma CNH sem símbolos.
///
/// ## Argumentos
///
/// * `doc` - String a verificar.
///
/// ## Retorno
///
/// Retorna `true` se `doc` corresponder ao formato sem máscara (bare) de CNH;
/// caso contrário, `false`.
///
/// ## Exemplos
///
/// No formato sem máscara:
/// ```
/// let result = brado_cnh::is_bare("84718735264"); // true
/// assert!(result);
///
/// let result = brado_cnh::is_bare("847 187 352 64"); // false
/// assert!(!result);
/// ```
///
/// Fora do formato sem máscara:
/// ```
/// let result = brado_cnh::is_bare("84718735265"); // true
/// assert!(result);
/// ```
pub fn is_bare(doc: &str) -> bool {
    Cnh::is_bare(doc)
}

/// Verifica se um valor pode ser uma CNH com símbolos (mascarada).
///
/// ## Argumentos
///
/// * `doc` - String a verificar.
///
/// ## Retorno
///
/// Retorna `true` se `doc` corresponder ao formato mascarado de CNH; caso
/// contrário, `false`.
///
/// ## Exemplos
///
/// No formato mascarado:
/// ```
/// let result = brado_cnh::is_masked("847 187 352 64"); // true
/// assert!(result);
///
/// let result = brado_cnh::is_masked("84718735264"); // false
/// assert!(!result);
/// ```
///
/// Fora do formato mascarado:
/// ```
/// let result = brado_cnh::is_masked("847 187 352 65"); // true
/// assert!(result);
/// ```
pub fn is_masked(doc: &str) -> bool {
    Cnh::is_masked(doc)
}

/// Aplica a máscara de CNH a um documento sem símbolos.
///
/// ## Argumentos
///
/// * `doc` - CNH sem máscara.
///
/// ## Retorno
///
/// Retorna `Ok(String)` com a CNH mascarada.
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
/// let result = match brado_cnh::mask("84718735264") { // Ok("847 187 352 64")
///     Ok(doc) => doc,
///     Err(e) => panic!("{}", e),
/// };
/// assert!(brado_cnh::is_masked(&result)); // true
/// ```
///
/// Documento de 11 dígitos com máscara:
/// ```should_panic
/// let result = match brado_cnh::mask("847 187 352 64") { // Entra em pânico ao converter o `Err`
///     Ok(doc) => doc,
///     Err(e) => panic!("{}", e),
/// };
/// ```
pub fn mask(doc: &str) -> Result<String, &'static str> {
    Cnh::mask(doc)
}

/// Gera uma CNH aleatória sem máscara.
///
/// ## Retorno
///
/// Retorna uma `String` com uma CNH válida gerada, sem símbolos.
///
/// ## Exemplos
///
/// ```
/// let result = brado_cnh::generate(); // "84718735264"
/// assert!(brado_cnh::is_bare(&result)); // true
/// ```
pub fn generate() -> String {
    Cnh::generate()
}

/// Gera uma CNH aleatória com máscara.
///
/// ## Retorno
///
/// Retorna uma `String` com uma CNH válida gerada, no formato mascarado.
///
/// ## Exemplos
///
/// ```
/// let result = brado_cnh::generate_masked(); // "847 187 352 64"
/// assert!(brado_cnh::is_masked(&result)); // true
/// ```
pub fn generate_masked() -> String {
    Cnh::generate_masked()
}
