//! Estrutura que representa o documento NIS/NIT/PIS/PASEP.

use brado_core::Document;
use brado_core::common::{
    get_digits, get_symbols, is_repeated, random_decimal_vector, to_decimal,
};

const NIS_SIZE: usize = 11;

/// Marcador que representa o documento NIS/NIT/PIS/PASEP, implementando o
/// trait [`Document`](brado_core::Document).
///
/// ## Exemplos
///
/// ```
/// use brado_core::Document;
/// use brado_nis::Nis;
///
/// fn info<D: Document>() -> (&'static str, usize) {
///     (D::NAME, D::SIZE)
/// }
///
/// assert_eq!(info::<Nis>(), ("NIS", 11));
/// assert!(Nis::validate("408.65658.04-7"));
/// ```
pub struct Nis;

impl Document for Nis {
    const NAME: &'static str = "NIS";
    const SIZE: usize = NIS_SIZE;

    /// Verifica se um documento é um NIS/NIT/PIS/PASEP válido.
    ///
    /// ## Argumentos
    ///
    /// * `doc` - Documento a validar, com ou sem máscara.
    ///
    /// ## Retorno
    ///
    /// Retorna `true` se `doc` for um NIS/NIT/PIS/PASEP válido; caso contrário, `false`.
    fn validate(doc: &str) -> bool {
        let size: usize = doc.chars().count();

        if size != NIS_SIZE && !Self::is_masked(doc) {
            return false;
        }

        let digits: Vec<u16> = get_digits(doc, to_decimal);

        if digits.len() != NIS_SIZE || is_repeated(&digits) {
            return false;
        }

        let d11: u16 = generate_check_digit(&digits[..10]);

        d11 == digits[10]
    }

    /// Verifica se um documento está no formato sem máscara (bare) de NIS/NIT/PIS/PASEP.
    ///
    /// ## Argumentos
    ///
    /// * `doc` - Documento a verificar.
    ///
    /// ## Retorno
    ///
    /// Retorna `true` se `doc` corresponder ao formato sem máscara (11 dígitos); caso contrário, `false`.
    fn is_bare(doc: &str) -> bool {
        doc.chars().count() == NIS_SIZE
            && get_digits(doc, to_decimal).len() == NIS_SIZE
    }

    /// Verifica se um documento está no formato mascarado de NIS/NIT/PIS/PASEP (`XXX.XXXXX.XX-X`).
    ///
    /// ## Argumentos
    ///
    /// * `doc` - Documento a verificar.
    ///
    /// ## Retorno
    ///
    /// Retorna `true` se `doc` corresponder ao formato mascarado de NIS/NIT/PIS/PASEP; caso contrário, `false`.
    fn is_masked(doc: &str) -> bool {
        let symbols: Vec<(usize, char)> = get_symbols(doc, to_decimal);
        let digits: Vec<u16> = get_digits(doc, to_decimal);

        if symbols.len() != 3 || digits.len() != NIS_SIZE {
            return false;
        }

        symbols[0] == (3, '.')
            && symbols[1] == (9, '.')
            && symbols[2] == (12, '-')
    }

    /// Aplica a máscara de NIS/NIT/PIS/PASEP a um documento sem máscara.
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
            return Err(
                "The given string cannot be masked as NIS/NIT/PIS/PASEP!",
            );
        }

        let masked_doc: String = format!(
            "{}.{}.{}-{}",
            &doc[0..3],
            &doc[3..8],
            &doc[8..10],
            &doc[10..11],
        );

        Ok(masked_doc)
    }

    /// Gera um NIS/NIT/PIS/PASEP válido aleatório, sem máscara.
    ///
    /// ## Retorno
    ///
    /// Retorna uma `String` com o documento gerado, sem símbolos.
    fn generate() -> String {
        let mut nis: Vec<u16> = random_decimal_vector(10);
        nis.push(generate_check_digit(&nis));

        nis.iter()
            .map(|d| d.to_string())
            .collect::<Vec<String>>()
            .concat()
    }

    /// Gera um NIS/NIT/PIS/PASEP válido aleatório, com máscara.
    ///
    /// ## Retorno
    ///
    /// Retorna uma `String` com o documento gerado, no formato mascarado.
    fn generate_masked() -> String {
        Self::mask(&Self::generate()).expect("Invalid NIS/NIT/PIS/PASEP!")
    }
}

/// Calcula o dígito verificador do NIS/NIT/PIS/PASEP pelo método módulo 11.
///
/// A partir dos 10 primeiros dígitos (`doc_slice[0..10]`), aplica-se uma soma
/// ponderada com multiplicadores fixos, na ordem das posições:
///
/// - multiplicadores: `[3, 2, 9, 8, 7, 6, 5, 4, 3, 2]`;
/// - `soma = Σ (dígito_i * multiplicador_i)`;
/// - `resto = soma % 11`.
///
/// O dígito verificador retornado é:
/// - `11 - resto`, quando `resto >= 2` (resultado no intervalo `1..=9`);
/// - `0`, quando `resto < 2` (isto é, resto `0` ou `1`).
///
/// ## Argumentos
///
/// * `doc_slice` - Fatia com os 10 primeiros dígitos do NIS/NIT/PIS/PASEP.
///
/// ## Retorno
///
/// Retorna o dígito verificador calculado (`11 - resto` quando `resto >= 2`;
/// caso contrário, `0`).
fn generate_check_digit(doc_slice: &[u16]) -> u16 {
    let multipliers: Vec<u16> = vec![3, 2, 9, 8, 7, 6, 5, 4, 3, 2];

    let sum: u16 = doc_slice
        .iter()
        .enumerate()
        .map(|(i, x)| x * multipliers[i])
        .sum();

    let rest: u16 = sum % 11;

    match rest >= 2 {
        true => 11 - rest,
        false => 0,
    }
}
