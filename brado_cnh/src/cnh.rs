//! Estrutura que representa o documento CNH.

use brado_core::Document;
use brado_core::common::{
    get_digits, get_symbols, is_repeated, random_decimal_vector, to_decimal,
};

const CNH_SIZE: usize = 11;

/// Marcador que representa o documento CNH, implementando o trait
/// [`Document`](brado_core::Document).
///
/// ## Exemplos
///
/// ```
/// use brado_core::Document;
/// use brado_cnh::Cnh;
///
/// fn info<D: Document>() -> (&'static str, usize) {
///     (D::NAME, D::SIZE)
/// }
///
/// assert_eq!(info::<Cnh>(), ("CNH", 11));
/// assert!(Cnh::validate("84718735264"));
/// ```
pub struct Cnh;

impl Document for Cnh {
    const NAME: &'static str = "CNH";
    const SIZE: usize = CNH_SIZE;

    /// Verifica se um documento é uma CNH válida.
    ///
    /// ## Argumentos
    ///
    /// * `doc` - Documento a validar, com ou sem máscara.
    ///
    /// ## Retorno
    ///
    /// Retorna `true` se `doc` for uma CNH válida; caso contrário, `false`.
    fn validate(doc: &str) -> bool {
        let size: usize = doc.chars().count();

        if size != CNH_SIZE && !Self::is_masked(doc) {
            return false;
        }

        let digits: Vec<u16> = get_digits(doc, to_decimal);

        if digits.len() != CNH_SIZE || is_repeated(&digits) {
            return false;
        }

        let (d10, d11): (u16, u16) = generate_check_digits(&digits[..9]);

        (d10, d11) == (digits[9], digits[10])
    }

    /// Verifica se um documento está no formato sem máscara (bare) de CNH.
    ///
    /// ## Argumentos
    ///
    /// * `doc` - Documento a verificar.
    ///
    /// ## Retorno
    ///
    /// Retorna `true` se `doc` corresponder ao formato sem máscara (11 dígitos); caso contrário, `false`.
    fn is_bare(doc: &str) -> bool {
        doc.chars().count() == CNH_SIZE
            && get_digits(doc, to_decimal).len() == CNH_SIZE
    }

    /// Verifica se um documento está no formato mascarado de CNH (`XXX XXX XXX XX`).
    ///
    /// ## Argumentos
    ///
    /// * `doc` - Documento a verificar.
    ///
    /// ## Retorno
    ///
    /// Retorna `true` se `doc` corresponder ao formato mascarado de CNH; caso contrário, `false`.
    fn is_masked(doc: &str) -> bool {
        let symbols: Vec<(usize, char)> = get_symbols(doc, to_decimal);
        let digits: Vec<u16> = get_digits(doc, to_decimal);

        if symbols.len() != 3 || digits.len() != CNH_SIZE {
            return false;
        }

        symbols[0] == (3, ' ')
            && symbols[1] == (7, ' ')
            && symbols[2] == (11, ' ')
    }

    /// Aplica a máscara de CNH a um documento sem máscara.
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
            return Err("The given string cannot be masked as CNH!");
        }

        let masked_doc: String = format!(
            "{} {} {} {}",
            &doc[0..3],
            &doc[3..6],
            &doc[6..9],
            &doc[9..11],
        );

        Ok(masked_doc)
    }

    /// Gera uma CNH válida aleatória, sem máscara.
    ///
    /// ## Retorno
    ///
    /// Retorna uma `String` com o documento gerado, sem símbolos.
    fn generate() -> String {
        let mut cnh: Vec<u16> = random_decimal_vector(9);
        let (d10, dsc): (u16, u16) = generate_first_digit(&cnh);
        cnh.push(d10);
        let d11: u16 = generate_second_digit(&cnh, dsc);
        cnh.push(d11);

        cnh.iter()
            .map(|d| d.to_string())
            .collect::<Vec<String>>()
            .concat()
    }

    /// Gera uma CNH válida aleatória, com máscara.
    ///
    /// ## Retorno
    ///
    /// Retorna uma `String` com o documento gerado, no formato mascarado.
    fn generate_masked() -> String {
        Self::mask(&Self::generate()).expect("Invalid CNH!")
    }
}

/// Gera os dois dígitos verificadores da CNH.
///
/// Calcula `d10` e o fator de desconto (`dsc`) a partir dos 9 primeiros
/// dígitos e, em seguida, calcula `d11` usando o mesmo prefixo e `dsc`.
///
/// ## Argumentos
///
/// * `doc_slice` - Fatia com os 9 primeiros dígitos da CNH.
///
/// ## Retorno
///
/// Retorna o par de dígitos verificadores `(d10, d11)`.
fn generate_check_digits(doc_slice: &[u16]) -> (u16, u16) {
    let (d10, dsc): (u16, u16) = generate_first_digit(doc_slice);
    let d11: u16 = generate_second_digit(doc_slice, dsc);

    (d10, d11)
}

/// Calcula o primeiro dígito verificador da CNH (`d10`) e o fator de desconto (`dsc`).
///
/// A partir dos 9 primeiros dígitos (`doc_slice[0..9]`), calcula-se a soma
/// ponderada com pesos decrescentes de `9` a `1`, conforme a posição (índice
/// `i` de 0 a 8):
///
/// - peso da posição `i`: `9 - i` (ou seja, `9, 8, 7, 6, 5, 4, 3, 2, 1`);
/// - `soma = Σ (dígito_i * (9 - i))`;
/// - `resto = soma % 11`.
///
/// O resultado é definido a partir de `resto`:
/// - se `resto >= 10`: retorna `(d10, dsc) = (0, 2)`;
/// - caso contrário: retorna `(d10, dsc) = (resto, 0)`.
///
/// O fator `dsc` (desconto) não faz parte do número da CNH; ele é usado apenas
/// no cálculo do segundo dígito verificador.
///
/// ## Argumentos
///
/// * `doc_slice` - Fatia com os 9 primeiros dígitos da CNH.
///
/// ## Retorno
///
/// Retorna `(d10, dsc)`, onde `d10` é o primeiro dígito verificador e `dsc`
/// é o fator de desconto usado no cálculo de `d11`.
fn generate_first_digit(doc_slice: &[u16]) -> (u16, u16) {
    let sum: u16 = doc_slice
        .iter()
        .enumerate()
        .map(|(i, x)| x * (9 - i) as u16)
        .sum();

    let rest: u16 = sum % 11;

    match rest >= 10 {
        true => (0, 2),
        false => (rest, 0),
    }
}

/// Calcula o segundo dígito verificador da CNH (`d11`).
///
/// A partir dos 9 primeiros dígitos (`doc_slice[0..9]`) e do fator de
/// desconto `dsc` obtido em [`generate_first_digit`], calcula-se a soma
/// ponderada com pesos crescentes de `1` a `9`:
///
/// - peso da posição `i` (1-based, de 1 a 9): `i`
///   (ou seja, `1, 2, 3, 4, 5, 6, 7, 8, 9` sobre `doc_slice[0..9]`);
/// - `soma = Σ (dígito_(i-1) * i)`;
/// - `resto = soma % 11`.
///
/// Em seguida aplica-se o desconto `dsc` ao resto:
/// - se `resto >= dsc`: `valor = resto - dsc`;
/// - caso contrário: `valor = 11 + resto - dsc` (ajuste para evitar valor
///   negativo).
///
/// O dígito verificador retornado é:
/// - `0`, quando `valor >= 10`;
/// - `valor`, caso contrário.
///
/// ## Argumentos
///
/// * `doc_slice` - Fatia com os 9 primeiros dígitos da CNH.
/// * `dsc` - Fator de desconto produzido por [`generate_first_digit`].
///
/// ## Retorno
///
/// Retorna o segundo dígito verificador `d11` (`0` quando o valor ajustado é
/// >= 10; caso contrário, o valor ajustado).
fn generate_second_digit(
    doc_slice: &[u16],
    dsc: u16,
) -> u16 {
    let mut sum: u16 = 0;

    for i in 1..=9 {
        sum += doc_slice[i - 1] * (i as u16);
    }

    let rest: u16 = sum % 11;
    let second: u16 = match rest >= dsc {
        true => rest - dsc,
        false => 11 + rest - dsc,
    };

    match second >= 10 {
        true => 0,
        false => second,
    }
}
