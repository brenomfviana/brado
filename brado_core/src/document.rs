//! Trait que define a interface comum de todos os documentos brasileiros.

/// Interface comum a todos os documentos brasileiros.
///
/// O trait [`Document`] captura a API uniforme dos documentos: validação,
/// checagem de formato (com/sem máscara), mascaramento e geração. Cada crate
/// de documento expõe um marcador que o implementa.
///
/// ## Exemplos
///
/// ```
/// use brado_core::Document;
///
/// fn info<D: Document>() -> (&'static str, usize) {
///     (D::NAME, D::SIZE)
/// }
///
/// struct Exemplo;
/// impl Document for Exemplo {
///     const NAME: &'static str = "Exemplo";
///     const SIZE: usize = 3;
///     fn validate(doc: &str) -> bool { Self::is_bare(doc) }
///     fn is_bare(doc: &str) -> bool { doc.len() == Self::SIZE && doc.bytes().all(|b| b.is_ascii_digit()) }
///     fn is_masked(doc: &str) -> bool { doc == "XXX" }
///     fn mask(doc: &str) -> Result<String, &'static str> {
///         Self::is_bare(doc).then_some(doc.to_string()).ok_or("inválido")
///     }
///     fn generate() -> String { String::from("123") }
///     fn generate_masked() -> String { String::from("XXX") }
/// }
///
/// assert_eq!(info::<Exemplo>(), ("Exemplo", 3));
/// assert!(Exemplo::validate("123"));
/// assert!(!Exemplo::validate("12"));
/// ```
pub trait Document {
    /// Nome do documento (ex.: `"CPF"`).
    const NAME: &'static str;

    /// Tamanho do documento sem máscara (ex.: `11` para o CPF).
    const SIZE: usize;

    /// Verifica se um documento é válido.
    ///
    /// ## Argumentos
    ///
    /// * `doc` - Documento a validar, com ou sem máscara.
    ///
    /// ## Retorno
    ///
    /// Retorna `true` se `doc` for válido; caso contrário, `false`.
    fn validate(doc: &str) -> bool;

    /// Verifica se um documento está sem máscara (formato "bare").
    ///
    /// ## Argumentos
    ///
    /// * `doc` - Documento a verificar.
    ///
    /// ## Retorno
    ///
    /// Retorna `true` se `doc` estiver no formato sem máscara esperado (sem
    /// símbolos e com os caracteres válidos do documento); caso contrário,
    /// `false`.
    fn is_bare(doc: &str) -> bool;

    /// Verifica se um documento está no formato mascarado.
    ///
    /// ## Argumentos
    ///
    /// * `doc` - Documento a verificar.
    ///
    /// ## Retorno
    ///
    /// Retorna `true` se `doc` corresponder ao formato mascarado do
    /// documento; caso contrário, `false`.
    fn is_masked(doc: &str) -> bool;

    /// Aplica a máscara a um documento sem símbolos.
    ///
    /// ## Argumentos
    ///
    /// * `doc` - Documento sem máscara.
    ///
    /// ## Retorno
    ///
    /// Retorna `Ok(String)` com o documento mascarado.
    ///
    /// ## Erros
    ///
    /// Retorna `Err(&'static str)` se `doc` não puder ser mascarado (por
    /// exemplo, se não estiver no formato sem máscara esperado).
    fn mask(doc: &str) -> Result<String, &'static str>;

    /// Gera um novo documento válido sem máscara.
    ///
    /// ## Retorno
    ///
    /// Retorna uma `String` com o documento gerado, sem símbolos.
    fn generate() -> String;

    /// Gera um novo documento válido com máscara.
    ///
    /// ## Retorno
    ///
    /// Retorna uma `String` com o documento gerado, no formato mascarado.
    fn generate_masked() -> String;
}
