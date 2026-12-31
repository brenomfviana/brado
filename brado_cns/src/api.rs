//! Funções de API do módulo CNS.
//!
//! Cada função é um atalho para o método correspondente do trait
//! [`Document`](brado_core::Document) implementado por [`Cns`](crate::Cns).

use brado_core::Document;

use crate::Cns;

/// Realiza a validação de um CNS.
///
/// ## Argumentos
///
/// * `doc` - CNS a validar, com ou sem máscara.
///
/// ## Retorno
///
/// Retorna `true` se `doc` for um CNS válido; caso contrário, `false`.
///
/// ## Exemplos
///
/// CNSs válidos:
/// ```
/// let result = brado_cns::validate("144082627260004"); // true
/// assert!(result);
///
/// let result = brado_cns::validate("144 0826 2726 0004"); // true
/// assert!(result);
/// ```
///
/// CNSs inválidos:
/// ```
/// let result = brado_cns::validate("144082627260005"); // false
/// assert!(!result);
///
/// let result = brado_cns::validate("144 0826 2726 0005"); // false
/// assert!(!result);
/// ```
pub fn validate(doc: &str) -> bool {
    Cns::validate(doc)
}

/// Verifica se um valor pode ser um CNS sem símbolos.
///
/// ## Argumentos
///
/// * `doc` - String a verificar.
///
/// ## Retorno
///
/// Retorna `true` se `doc` corresponder ao formato sem máscara (bare) de CNS;
/// caso contrário, `false`.
///
/// ## Exemplos
///
/// No formato sem máscara:
/// ```
/// let result = brado_cns::is_bare("144082627260004"); // true
/// assert!(result);
///
/// let result = brado_cns::is_bare("144 0826 2726 0004"); // false
/// assert!(!result);
/// ```
///
/// Fora do formato sem máscara:
/// ```
/// let result = brado_cns::is_bare("144082627260005"); // true
/// assert!(result);
/// ```
pub fn is_bare(doc: &str) -> bool {
    Cns::is_bare(doc)
}

/// Verifica se um valor pode ser um CNS com símbolos (mascarado).
///
/// ## Argumentos
///
/// * `doc` - String a verificar.
///
/// ## Retorno
///
/// Retorna `true` se `doc` corresponder ao formato mascarado de CNS; caso
/// contrário, `false`.
///
/// ## Exemplos
///
/// No formato mascarado:
/// ```
/// let result = brado_cns::is_masked("144 0826 2726 0004"); // true
/// assert!(result);
///
/// let result = brado_cns::is_masked("144082627260004"); // false
/// assert!(!result);
/// ```
///
/// Fora do formato mascarado:
/// ```
/// let result = brado_cns::is_masked("144 0826 2726 0005"); // true
/// assert!(result);
/// ```
pub fn is_masked(doc: &str) -> bool {
    Cns::is_masked(doc)
}

/// Aplica a máscara de CNS a um documento sem símbolos.
///
/// ## Argumentos
///
/// * `doc` - CNS sem máscara.
///
/// ## Retorno
///
/// Retorna `Ok(String)` com o CNS mascarado.
///
/// ## Erros
///
/// Retorna `Err(&'static str)` se `doc` não estiver no formato sem máscara
/// esperado.
///
/// ## Exemplos
///
/// Documento de 15 dígitos sem máscara:
/// ```
/// let result = match brado_cns::mask("144082627260004") { // Ok("144 0826 2726 0004")
///     Ok(doc) => doc,
///     Err(e) => panic!("{}", e),
/// };
/// assert!(brado_cns::is_masked(&result)); // true
/// ```
///
/// Documento de 15 dígitos com máscara:
/// ```should_panic
/// let result = match brado_cns::mask("144 0826 2726 0004") { // Entra em pânico ao converter o `Err`
///     Ok(doc) => doc,
///     Err(e) => panic!("{}", e),
/// };
/// ```
pub fn mask(doc: &str) -> Result<String, &'static str> {
    Cns::mask(doc)
}

/// Gera um CNS aleatório sem máscara.
///
/// ## Retorno
///
/// Retorna uma `String` com um CNS válido gerado, sem símbolos.
///
/// ## Exemplos
///
/// ```
/// let result = brado_cns::generate(); // "144082627260004"
/// assert!(brado_cns::is_bare(&result)); // true
/// ```
pub fn generate() -> String {
    Cns::generate()
}

/// Gera um CNS aleatório com máscara.
///
/// ## Retorno
///
/// Retorna uma `String` com um CNS válido gerado, no formato mascarado.
///
/// ## Exemplos
///
/// ```
/// let result = brado_cns::generate_masked(); // "144 0826 2726 0004"
/// assert!(brado_cns::is_masked(&result)); // true
/// ```
pub fn generate_masked() -> String {
    Cns::generate_masked()
}
