//! Estrutura que representa o documento RENAVAM.

use brado_core::Document;
use brado_core::common::{
    get_digits, get_symbols, random_decimal_vector, to_decimal,
};

const RENAVAM_SIZE: usize = 11;

/// Marcador que representa o documento RENAVAM, implementando o trait
/// [`Document`](brado_core::Document).
///
/// ## Exemplos
///
/// ```
/// use brado_core::Document;
/// use brado_renavam::Renavam;
///
/// fn info<D: Document>() -> (&'static str, usize) {
///     (D::NAME, D::SIZE)
/// }
///
/// assert_eq!(info::<Renavam>(), ("RENAVAM", 11));
/// assert!(Renavam::validate("79072338363"));
/// ```
pub struct Renavam;

impl Document for Renavam {
    const NAME: &'static str = "RENAVAM";
    const SIZE: usize = RENAVAM_SIZE;

    /// Verifica se `doc` é um RENAVAM válido, com ou sem máscara.
    ///
    /// Retorna `false` para formatos inválidos ou dígito verificador incorreto.
    fn validate(doc: &str) -> bool {
        let size: usize = doc.chars().count();

        if size != RENAVAM_SIZE && !Self::is_masked(doc) {
            return false;
        }

        let digits: Vec<u16> = get_digits(doc, to_decimal);

        if digits.len() != RENAVAM_SIZE {
            return false;
        }

        let d11: u16 = generate_check_digit(&digits[..10]);

        d11 == digits[10]
    }

    /// Verifica se `doc` é um RENAVAM sem máscara (11 dígitos).
    fn is_bare(doc: &str) -> bool {
        doc.chars().count() == RENAVAM_SIZE
            && get_digits(doc, to_decimal).len() == RENAVAM_SIZE
    }

    /// Verifica se `doc` está no formato mascarado de RENAVAM (`XXXXXXXXXX-X`).
    fn is_masked(doc: &str) -> bool {
        let symbols: Vec<(usize, char)> = get_symbols(doc, to_decimal);
        let digits: Vec<u16> = get_digits(doc, to_decimal);

        if symbols.len() != 1 || digits.len() != RENAVAM_SIZE {
            return false;
        }

        symbols[0] == (10, '-')
    }

    /// Aplica a máscara de RENAVAM (`XXXXXXXXXX-X`) a um documento sem máscara.
    ///
    /// Retorna `Err` se `doc` não estiver no formato sem máscara esperado.
    fn mask(doc: &str) -> Result<String, &'static str> {
        if !Self::is_bare(doc) {
            return Err("The given string cannot be masked as RENAVAM!");
        }

        let masked_doc: String = format!("{}-{}", &doc[0..10], &doc[10..11]);

        Ok(masked_doc)
    }

    /// Gera um RENAVAM válido aleatório, sem máscara.
    fn generate() -> String {
        let mut renavam: Vec<u16> = random_decimal_vector(10);
        renavam.push(generate_check_digit(&renavam));

        renavam
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<String>>()
            .concat()
    }

    /// Gera um RENAVAM válido aleatório, com máscara.
    fn generate_masked() -> String {
        Self::mask(&Self::generate()).expect("Invalid RENAVAM!")
    }
}

/// Calcula o dígito verificador do RENAVAM pelo método módulo 11.
///
/// A partir dos 10 primeiros dígitos (`doc_slice[0..10]`), aplica-se uma soma
/// ponderada com multiplicadores fixos, na ordem das posições:
///
/// - multiplicadores: `[3, 2, 9, 8, 7, 6, 5, 4, 3, 2]`;
/// - `soma = Σ (dígito_i * multiplicador_i)`;
/// - `resto = (soma * 10) % 11`.
///
/// O dígito verificador retornado é:
/// - `0`, quando `resto == 10`;
/// - `resto`, nos demais casos.
///
/// # Argumentos
///
/// * `doc_slice` - Fatia com os 10 primeiros dígitos do RENAVAM.
fn generate_check_digit(doc_slice: &[u16]) -> u16 {
    let multipliers: [u16; 10] = [3, 2, 9, 8, 7, 6, 5, 4, 3, 2];

    let sum: u16 = doc_slice
        .iter()
        .enumerate()
        .map(|(i, x)| x * multipliers[i])
        .sum();

    let rest: u16 = (sum * 10) % 11;

    match rest {
        10 => 0,
        _ => rest,
    }
}
