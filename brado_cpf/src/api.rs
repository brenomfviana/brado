//! Funções de API do módulo CPF.
//!
//! Cada função é um atalho para o método correspondente do trait
//! [`Document`](brado_core::Document) implementado por [`Cpf`](crate::Cpf).

use brado_core::Document;

use crate::Cpf;

/// Realiza a validação de um CPF.
///
/// ## Argumentos
///
/// * `doc` - CPF a validar, com ou sem máscara.
///
/// ## Retorno
///
/// Retorna `true` se `doc` for um CPF válido; caso contrário, `false`.
///
/// ## Exemplos
///
/// CPFs válidos:
/// ```
/// let result = brado_cpf::validate("63929247011"); // true
/// assert!(result);
///
/// let result = brado_cpf::validate("639.292.470-11"); // true
/// assert!(result);
/// ```
///
/// CPFs inválidos:
/// ```
/// let result = brado_cpf::validate("63929247010"); // false
/// assert!(!result);
///
/// let result = brado_cpf::validate("639.292.470-10"); // false
/// assert!(!result);
/// ```
pub fn validate(doc: &str) -> bool {
    Cpf::validate(doc)
}

/// Verifica se um valor pode ser um CPF sem símbolos.
///
/// ## Argumentos
///
/// * `doc` - String a verificar.
///
/// ## Retorno
///
/// Retorna `true` se `doc` corresponder ao formato sem máscara (bare) de CPF;
/// caso contrário, `false`.
///
/// ## Exemplos
///
/// No formato sem máscara:
/// ```
/// let result = brado_cpf::is_bare("63929247011"); // true
/// assert!(result);
///
/// let result = brado_cpf::is_bare("639.292.470-11"); // false
/// assert!(!result);
/// ```
///
/// Fora do formato sem máscara:
/// ```
/// let result = brado_cpf::is_bare("63929247010"); // true
/// assert!(result);
/// ```
pub fn is_bare(doc: &str) -> bool {
    Cpf::is_bare(doc)
}

/// Verifica se um valor pode ser um CPF com símbolos (mascarado).
///
/// ## Argumentos
///
/// * `doc` - String a verificar.
///
/// ## Retorno
///
/// Retorna `true` se `doc` corresponder ao formato mascarado de CPF; caso
/// contrário, `false`.
///
/// ## Exemplos
///
/// No formato mascarado:
/// ```
/// let result = brado_cpf::is_masked("639.292.470-11"); // true
/// assert!(result);
///
/// let result = brado_cpf::is_masked("63929247011"); // false
/// assert!(!result);
/// ```
///
/// Fora do formato mascarado:
/// ```
/// let result = brado_cpf::is_masked("639.292.470-10"); // true
/// assert!(result);
/// ```
pub fn is_masked(doc: &str) -> bool {
    Cpf::is_masked(doc)
}

/// Aplica a máscara de CPF a um documento sem símbolos.
///
/// ## Argumentos
///
/// * `doc` - CPF sem máscara (apenas os 11 dígitos).
///
/// ## Retorno
///
/// Retorna `Ok(String)` com o CPF mascarado.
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
/// let result = match brado_cpf::mask("63929247011") { // Ok("639.292.470-11")
///     Ok(doc) => doc,
///     Err(e) => panic!("{}", e),
/// };
/// assert!(brado_cpf::is_masked(&result)); // true
/// ```
///
/// Documento de 11 dígitos com máscara:
/// ```should_panic
/// let result = match brado_cpf::mask("639.292.470-11") { // Entra em pânico ao converter o `Err`
///     Ok(doc) => doc,
///     Err(e) => panic!("{}", e),
/// };
/// ```
pub fn mask(doc: &str) -> Result<String, &'static str> {
    Cpf::mask(doc)
}

/// Gera um CPF aleatório sem máscara.
///
/// ## Retorno
///
/// Retorna uma `String` com um CPF válido gerado, sem símbolos.
///
/// ## Exemplos
///
/// ```
/// let result = brado_cpf::generate(); // "63929247011"
/// assert!(brado_cpf::is_bare(&result)); // true
/// ```
pub fn generate() -> String {
    Cpf::generate()
}

/// Gera um CPF aleatório com máscara.
///
/// ## Retorno
///
/// Retorna uma `String` com um CPF válido gerado, no formato mascarado.
///
/// ## Exemplos
///
/// ```
/// let result = brado_cpf::generate_masked(); // "639.292.470-11"
/// assert!(brado_cpf::is_masked(&result)); // true
/// ```
pub fn generate_masked() -> String {
    Cpf::generate_masked()
}
