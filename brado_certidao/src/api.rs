//! Funções de API do módulo Certidão.
//!
//! Cada função é um atalho para o método correspondente do trait
//! [`Document`](brado_core::Document) implementado por
//! [`Certidao`](crate::Certidao).

use brado_core::Document;

use crate::Certidao;

/// Realiza a validação de uma Certidão.
///
/// ## Argumentos
///
/// * `doc` - Certidão a validar, com ou sem máscara.
///
/// ## Retorno
///
/// Retorna `true` se `doc` for uma Certidão válida; caso contrário, `false`.
///
/// ## Exemplos
///
/// Certidões válidas:
/// ```
/// let result = brado_certidao::validate("21924201552023106304243115818536"); // true
/// assert!(result);
///
/// let result = brado_certidao::validate("219242 01 55 2023 1 06304 243 1158185-36"); // true
/// assert!(result);
/// ```
///
/// Certidões inválidas:
/// ```
/// let result = brado_certidao::validate("21924201552023106304243115818535"); // false
/// assert!(!result);
///
/// let result = brado_certidao::validate("219242 01 55 2023 1 06304 243 1158185-35"); // false
/// assert!(!result);
/// ```
pub fn validate(doc: &str) -> bool {
    Certidao::validate(doc)
}

/// Verifica se um valor pode ser uma Certidão sem símbolos.
///
/// ## Argumentos
///
/// * `doc` - String a verificar.
///
/// ## Retorno
///
/// Retorna `true` se `doc` corresponder ao formato sem máscara (bare) de
/// Certidão; caso contrário, `false`.
///
/// ## Exemplos
///
/// No formato sem máscara:
/// ```
/// let result = brado_certidao::is_bare("21924201552023106304243115818536"); // true
/// assert!(result);
///
/// let result = brado_certidao::is_bare("219242 01 55 2023 1 06304 243 1158185-36"); // false
/// assert!(!result);
/// ```
///
/// Fora do formato sem máscara:
/// ```
/// let result = brado_certidao::is_bare("21924201552023106304243115818535"); // true
/// assert!(result);
/// ```
pub fn is_bare(doc: &str) -> bool {
    Certidao::is_bare(doc)
}

/// Verifica se um valor pode ser uma Certidão com símbolos (mascarada).
///
/// ## Argumentos
///
/// * `doc` - String a verificar.
///
/// ## Retorno
///
/// Retorna `true` se `doc` corresponder ao formato mascarado de Certidão; caso
/// contrário, `false`.
///
/// ## Exemplos
///
/// No formato mascarado:
/// ```
/// let result = brado_certidao::is_masked("219242 01 55 2023 1 06304 243 1158185-36"); // true
/// assert!(result);
///
/// let result = brado_certidao::is_masked("21924201552023106304243115818536"); // false
/// assert!(!result);
/// ```
///
/// Fora do formato mascarado:
/// ```
/// let result = brado_certidao::is_masked("219242 01 55 2023 1 06304 243 1158185-35"); // true
/// assert!(result);
/// ```
pub fn is_masked(doc: &str) -> bool {
    Certidao::is_masked(doc)
}

/// Aplica a máscara de Certidão a um documento sem símbolos.
///
/// ## Argumentos
///
/// * `doc` - Certidão sem máscara.
///
/// ## Retorno
///
/// Retorna `Ok(String)` com a Certidão mascarada.
///
/// ## Erros
///
/// Retorna `Err(&'static str)` se `doc` não estiver no formato sem máscara
/// esperado.
///
/// ## Exemplos
///
/// Documento de 32 dígitos sem máscara:
/// ```
/// let result = match brado_certidao::mask("21924201552023106304243115818536") { // Ok("219242 01 55 2023 1 06304 243 1158185-36")
///     Ok(doc) => doc,
///     Err(e) => panic!("{}", e),
/// };
/// assert!(brado_certidao::is_masked(&result)); // true
/// ```
///
/// Documento de 32 dígitos com máscara:
/// ```should_panic
/// let result = match brado_certidao::mask("219242 01 55 2023 1 06304 243 1158185-36") { // Entra em pânico ao converter o `Err`
///     Ok(doc) => doc,
///     Err(e) => panic!("{}", e),
/// };
/// ```
pub fn mask(doc: &str) -> Result<String, &'static str> {
    Certidao::mask(doc)
}

/// Gera uma Certidão aleatória sem máscara.
///
/// ## Retorno
///
/// Retorna uma `String` com uma Certidão válida gerada, sem símbolos.
///
/// ## Exemplos
///
/// ```
/// let result = brado_certidao::generate(); // "21924201552023106304243115818536"
/// assert!(brado_certidao::is_bare(&result)); // true
/// ```
pub fn generate() -> String {
    Certidao::generate()
}

/// Gera uma Certidão aleatória com máscara.
///
/// ## Retorno
///
/// Retorna uma `String` com uma Certidão válida gerada, no formato mascarado.
///
/// ## Exemplos
///
/// ```
/// let result = brado_certidao::generate_masked(); // "219242 01 55 2023 1 06304 243 1158185-36"
/// assert!(brado_certidao::is_masked(&result)); // true
/// ```
pub fn generate_masked() -> String {
    Certidao::generate_masked()
}
