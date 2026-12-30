//! Estrutura que representa o documento CNPJ.

use brado_core::Document;
use brado_core::common::{
    get_digits, get_symbols, is_repeated, random_string_from_alphabet,
};

const CNPJ_SIZE: usize = 14;

/// Marcador que representa o documento CNPJ, implementando o trait
/// [`Document`](brado_core::Document).
///
/// ## Exemplos
///
/// ```
/// use brado_core::Document;
/// use brado_cnpj::Cnpj;
///
/// fn info<D: Document>() -> (&'static str, usize) {
///     (D::NAME, D::SIZE)
/// }
///
/// assert_eq!(info::<Cnpj>(), ("CNPJ", 14));
/// assert!(Cnpj::validate("05.200.851/0001-00"));
/// ```
pub struct Cnpj;

impl Document for Cnpj {
    const NAME: &'static str = "CNPJ";
    const SIZE: usize = CNPJ_SIZE;

    /// Verifica se um documento é um CNPJ válido.
    ///
    /// ## Argumentos
    ///
    /// * `doc` - Documento a validar, com ou sem máscara.
    ///
    /// ## Retorno
    ///
    /// Retorna `true` se `doc` for um CNPJ válido; caso contrário, `false`.
    fn validate(doc: &str) -> bool {
        let size: usize = doc.chars().count();

        if size != CNPJ_SIZE && !Self::is_masked(doc) {
            return false;
        }

        let digits: Vec<u16> = get_digits(doc, to_cnpj_digit);

        if digits.len() != CNPJ_SIZE || is_repeated(&digits) {
            return false;
        }

        let (d13, d14): (u16, u16) = generate_check_digits(&digits[..12]);

        (d13, d14) == (digits[12], digits[13])
    }

    /// Verifica se um documento está no formato sem máscara (bare) de CNPJ.
    ///
    /// ## Argumentos
    ///
    /// * `doc` - Documento a verificar.
    ///
    /// ## Retorno
    ///
    /// Retorna `true` se `doc` corresponder ao formato sem máscara (14
    /// caracteres, sendo dígitos `0-9` ou letras maiúsculas `A-Z` nos 12
    /// primeiros e dígitos `0-9` nos 2 últimos); caso contrário, `false`.
    fn is_bare(doc: &str) -> bool {
        if doc.chars().count() != CNPJ_SIZE {
            return false;
        }

        let digits: Vec<u16> = get_digits(doc, to_cnpj_digit);

        digits.len() == CNPJ_SIZE && digits[12] <= 9 && digits[13] <= 9
    }

    /// Verifica se um documento está no formato mascarado de CNPJ
    /// (`SS.SSS.SSS/SSSS-NN`, em que `S` é dígito ou letra maiúscula e `N` é
    /// dígito).
    ///
    /// ## Argumentos
    ///
    /// * `doc` - Documento a verificar.
    ///
    /// ## Retorno
    ///
    /// Retorna `true` se `doc` corresponder ao formato mascarado de CNPJ; caso contrário, `false`.
    fn is_masked(doc: &str) -> bool {
        let symbols: Vec<(usize, char)> = get_symbols(doc, to_cnpj_digit);
        let digits: Vec<u16> = get_digits(doc, to_cnpj_digit);

        if symbols.len() != 4
            || digits.len() != CNPJ_SIZE
            || digits[12] > 9
            || digits[13] > 9
        {
            return false;
        }

        symbols[0] == (2, '.')
            && symbols[1] == (6, '.')
            && symbols[2] == (10, '/')
            && symbols[3] == (15, '-')
    }

    /// Aplica a máscara de CNPJ a um documento sem máscara.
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
    /// Retorna `Err(&'static str)` se `doc` não estiver no formato sem máscara esperado.
    fn mask(doc: &str) -> Result<String, &'static str> {
        if !Self::is_bare(doc) {
            return Err("The given string cannot be masked as CNPJ!");
        }

        let masked_doc: String = format!(
            "{}.{}.{}/{}-{}",
            &doc[0..2],
            &doc[2..5],
            &doc[5..8],
            &doc[8..12],
            &doc[12..14],
        );

        Ok(masked_doc)
    }

    /// Gera um CNPJ válido aleatório, sem máscara.
    ///
    /// Os 12 primeiros caracteres podem ser dígitos ou letras maiúsculas
    /// (CNPJ alfanumérico); os 2 últimos são os dígitos verificadores.
    ///
    /// ## Retorno
    ///
    /// Retorna uma `String` com o documento gerado, sem símbolos.
    fn generate() -> String {
        let cnpj: String = random_string_from_alphabet(12, &alphabet());
        let digits: Vec<u16> = get_digits(&cnpj, to_cnpj_digit);
        let (d13, d14): (u16, u16) = generate_check_digits(&digits);

        [cnpj, d13.to_string(), d14.to_string()].concat()
    }

    /// Gera um CNPJ válido aleatório, com máscara.
    ///
    /// ## Retorno
    ///
    /// Retorna uma `String` com o documento gerado, no formato mascarado.
    fn generate_masked() -> String {
        Self::mask(&Self::generate()).expect("Invalid CNPJ!")
    }
}

/// Retorna o alfabeto de caracteres válidos para os 12 primeiros caracteres
/// do CNPJ alfanumérico.
///
/// Inclui os dígitos `0-9` e as letras maiúsculas `A-Z`.
///
/// ## Retorno
///
/// Retorna um `Vec<char>` com os caracteres do alfabeto.
fn alphabet() -> Vec<char> {
    ('0'..='9').chain('A'..='Z').collect()
}

/// Converte um caractere no valor numérico usado no cálculo do CNPJ
/// alfanumérico.
///
/// CNPJ alfanumérico: `SS.SSS.SSS/SSSS-NN`, em que `S` é dígito ou letra
/// maiúscula e `N` é dígito. Para os caracteres aceitos, o valor é o código
/// ASCII menos 48: `'0'=0`, ..., `'9'=9`, `'A'=17`, ..., `'Z'=42`.
///
/// ## Argumentos
///
/// * `c` - Caractere a converter.
///
/// ## Retorno
///
/// Retorna `Some(valor)` com o valor numérico correspondente para `'0'..='9'`
/// ou `'A'..='Z'`; caso contrário, `None`.
fn to_cnpj_digit(c: char) -> Option<u16> {
    match c {
        '0'..='9' | 'A'..='Z' => Some(c as u16 - 48),
        _ => None,
    }
}

/// Gera os dois dígitos verificadores do CNPJ.
///
/// Calcula `d13` a partir dos 12 primeiros caracteres/valores e `d14` a partir
/// desses 12 acrescidos de `d13`, usando os pesos específicos do CNPJ.
///
/// ## Argumentos
///
/// * `doc_slice` - Fatia com os 12 primeiros valores do CNPJ (já convertidos).
///
/// ## Retorno
///
/// Retorna o par de dígitos verificadores `(d13, d14)`.
fn generate_check_digits(doc_slice: &[u16]) -> (u16, u16) {
    let weights: Vec<u16> = vec![5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    let d13: u16 = generate_digit(doc_slice, weights);

    let doc_slice: Vec<u16> = [doc_slice, &[d13]].concat();

    let weights: Vec<u16> = vec![6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    let d14: u16 = generate_digit(&doc_slice, weights);

    (d13, d14)
}

/// Calcula um dígito verificador do CNPJ pelo método módulo 11 com pesos.
///
/// Percorre `doc_slice` e `weights` em paralelo (por índice), acumulando a soma
/// ponderada:
///
/// - `soma = Σ (dígito_i * peso_i)`, para `i` de `0` até `doc_slice.len() - 1`;
/// - `resto = soma % 11`.
///
/// O dígito verificador retornado segue a regra do CNPJ:
/// - `0`, quando `resto < 2` (isto é, resto `0` ou `1`);
/// - `11 - resto`, quando `resto >= 2` (resultado no intervalo `2..=9`).
///
/// Esta função é usada por [`generate_check_digits`] com as sequências de
/// pesos do CNPJ (por exemplo, `[5,4,3,2,9,8,7,6,5,4,3,2]` para o 13º dígito
/// e `[6,5,4,3,2,9,8,7,6,5,4,3,2]` para o 14º, já incluindo o 13º).
///
/// ## Argumentos
///
/// * `doc_slice` - Fatia com os valores numéricos usados no cálculo, na ordem
///   do documento (`0..=9` para dígitos e `17..=42` para letras `A-Z`).
/// * `weights` - Pesos aplicados a cada posição correspondente de `doc_slice`.
///
/// ## Retorno
///
/// Retorna o dígito verificador calculado (`0` quando `resto < 2`; caso
/// contrário, `11 - resto`).
fn generate_digit(
    doc_slice: &[u16],
    weights: Vec<u16>,
) -> u16 {
    let sum: u16 = doc_slice
        .iter()
        .enumerate()
        .map(|(i, x)| x * weights[i])
        .sum();

    let rest: u16 = sum % 11;

    match rest < 2 {
        true => 0,
        false => 11 - rest,
    }
}
