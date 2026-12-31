//! Funções de API do módulo CNPJ.
//!
//! Cada função é um atalho para o método correspondente do trait
//! [`Document`](brado_core::Document) implementado por [`Cnpj`](crate::Cnpj).

use brado_core::Document;

use crate::Cnpj;

/// Realiza a validação de um CNPJ (numérico ou alfanumérico).
///
/// ## Argumentos
///
/// * `doc` - CNPJ a validar, com ou sem máscara.
///
/// ## Retorno
///
/// Retorna `true` se `doc` for um CNPJ válido; caso contrário, `false`.
///
/// ## Exemplos
///
/// CNPJs válidos:
/// ```
/// let result = brado_cnpj::validate("05200851000100"); // true
/// assert!(result);
///
/// let result = brado_cnpj::validate("05.200.851/0001-00"); // true
/// assert!(result);
///
/// let result = brado_cnpj::validate("E5200851000148"); // true (alfanumérico)
/// assert!(result);
/// ```
///
/// CNPJs inválidos:
/// ```
/// let result = brado_cnpj::validate("05200851000101"); // false
/// assert!(!result);
///
/// let result = brado_cnpj::validate("05.200.851/0001-01"); // false
/// assert!(!result);
///
/// let result = brado_cnpj::validate("05:200.851/0001-00"); // false
/// assert!(!result);
/// ```
pub fn validate(doc: &str) -> bool {
    Cnpj::validate(doc)
}

/// Verifica se um valor pode ser um CNPJ sem símbolos.
///
/// ## Argumentos
///
/// * `doc` - String a verificar.
///
/// ## Retorno
///
/// Retorna `true` se `doc` corresponder ao formato sem máscara (bare) de CNPJ;
/// caso contrário, `false`.
///
/// ## Exemplos
///
/// No formato sem máscara:
/// ```
/// let result = brado_cnpj::is_bare("05200851000100"); // true
/// assert!(result);
///
/// let result = brado_cnpj::is_bare("05.200.851/0001-00"); // false
/// assert!(!result);
/// ```
///
/// Fora do formato sem máscara:
/// ```
/// let result = brado_cnpj::is_bare("05200851000101"); // true
/// assert!(result);
/// ```
pub fn is_bare(doc: &str) -> bool {
    Cnpj::is_bare(doc)
}

/// Verifica se um valor pode ser um CNPJ com símbolos (mascarado).
///
/// ## Argumentos
///
/// * `doc` - String a verificar.
///
/// ## Retorno
///
/// Retorna `true` se `doc` corresponder ao formato mascarado de CNPJ; caso
/// contrário, `false`.
///
/// ## Exemplos
///
/// No formato mascarado:
/// ```
/// let result = brado_cnpj::is_masked("05.200.851/0001-00"); // true
/// assert!(result);
///
/// let result = brado_cnpj::is_masked("05200851000100"); // false
/// assert!(!result);
/// ```
///
/// Fora do formato mascarado:
/// ```
/// let result = brado_cnpj::is_masked("05.200.851/0001-01"); // true
/// assert!(result);
/// ```
pub fn is_masked(doc: &str) -> bool {
    Cnpj::is_masked(doc)
}

/// Aplica a máscara de CNPJ a um documento sem símbolos.
///
/// ## Argumentos
///
/// * `doc` - CNPJ sem máscara (14 caracteres: 12 alfanuméricos maiúsculos e
///   2 dígitos verificadores).
///
/// ## Retorno
///
/// Retorna `Ok(String)` com o CNPJ mascarado.
///
/// ## Erros
///
/// Retorna `Err(&'static str)` se `doc` não estiver no formato sem máscara
/// esperado.
///
/// ## Exemplos
///
/// Documento de 14 caracteres sem máscara:
/// ```
/// let result = match brado_cnpj::mask("05200851000100") { // Ok("05.200.851/0001-00")
///     Ok(doc) => doc,
///     Err(e) => panic!("{}", e),
/// };
/// assert!(brado_cnpj::is_masked(&result)); // true
/// ```
///
/// Documento de 14 caracteres com máscara:
/// ```should_panic
/// let result = match brado_cnpj::mask("05.200.851/0001-00") { // Entra em pânico ao converter o `Err`
///     Ok(doc) => doc,
///     Err(e) => panic!("{}", e),
/// };
/// ```
pub fn mask(doc: &str) -> Result<String, &'static str> {
    Cnpj::mask(doc)
}

/// Gera um CNPJ aleatório sem máscara.
///
/// ## Retorno
///
/// Retorna uma `String` com um CNPJ válido gerado, sem símbolos.
///
/// ## Exemplos
///
/// ```
/// let result = brado_cnpj::generate(); // "05200851000100"
/// assert!(brado_cnpj::is_bare(&result)); // true
/// ```
pub fn generate() -> String {
    Cnpj::generate()
}

/// Gera um CNPJ aleatório com máscara.
///
/// ## Retorno
///
/// Retorna uma `String` com um CNPJ válido gerado, no formato mascarado.
///
/// ## Exemplos
///
/// ```
/// let result = brado_cnpj::generate_masked(); // "05.200.851/0001-00"
/// assert!(brado_cnpj::is_masked(&result)); // true
/// ```
pub fn generate_masked() -> String {
    Cnpj::generate_masked()
}
