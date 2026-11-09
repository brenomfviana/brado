//! Estrutura que representa o documento CPF.

use brado_core::Document;
use brado_core::common::{
    get_digits, get_symbols, is_repeated, random_decimal_vector, to_decimal,
};

const CPF_SIZE: usize = 11;

/// Marcador que representa o documento CPF, implementando o trait
/// [`Document`](brado_core::Document).
///
/// ## Exemplos
///
/// ```
/// use brado_core::Document;
/// use brado_cpf::Cpf;
///
/// fn info<D: Document>() -> (&'static str, usize) {
///     (D::NAME, D::SIZE)
/// }
///
/// assert_eq!(info::<Cpf>(), ("CPF", 11));
/// assert!(Cpf::validate("639.292.470-11"));
/// ```
pub struct Cpf;

impl Document for Cpf {
    const NAME: &'static str = "CPF";
    const SIZE: usize = CPF_SIZE;

    /// Verifica se um documento é um CPF válido.
    ///
    /// # Argumentos
    ///
    /// * `doc` - Documento a validar, com ou sem máscara.
    ///
    /// # Retorno
    ///
    /// Retorna `true` se `doc` for um CPF válido; caso contrário, `false`.
    fn validate(doc: &str) -> bool {
        let size: usize = doc.chars().count();

        if size != CPF_SIZE && !Self::is_masked(doc) {
            return false;
        }

        let digits: Vec<u16> = get_digits(doc, to_decimal);

        if digits.len() != CPF_SIZE || is_repeated(&digits) {
            return false;
        }

        let (d10, d11): (u16, u16) = generate_check_digits(&digits[..9]);

        (d10, d11) == (digits[9], digits[10])
    }

    /// Verifica se um documento está no formato sem máscara (bare) de CPF.
    ///
    /// # Argumentos
    ///
    /// * `doc` - Documento a verificar.
    ///
    /// # Retorno
    ///
    /// Retorna `true` se `doc` corresponder ao formato sem máscara (11 dígitos); caso contrário, `false`.
    fn is_bare(doc: &str) -> bool {
        doc.chars().count() == CPF_SIZE
            && get_digits(doc, to_decimal).len() == CPF_SIZE
    }

    /// Verifica se um documento está no formato mascarado de CPF (`XXX.XXX.XXX-XX`).
    ///
    /// # Argumentos
    ///
    /// * `doc` - Documento a verificar.
    ///
    /// # Retorno
    ///
    /// Retorna `true` se `doc` corresponder ao formato mascarado de CPF; caso contrário, `false`.
    fn is_masked(doc: &str) -> bool {
        let symbols: Vec<(usize, char)> = get_symbols(doc, to_decimal);
        let digits: Vec<u16> = get_digits(doc, to_decimal);

        if symbols.len() != 3 || digits.len() != CPF_SIZE {
            return false;
        }

        symbols[0] == (3, '.')
            && symbols[1] == (7, '.')
            && symbols[2] == (11, '-')
    }

    /// Aplica a máscara de CPF a um documento sem máscara.
    ///
    /// # Argumentos
    ///
    /// * `doc` - Documento sem máscara.
    ///
    /// # Retorno
    ///
    /// Retorna `Ok(String)` com o documento mascarado.
    ///
    /// # Erros
    ///
    /// Retorna `Err(&'static str)` se `doc` não estiver no formato sem máscara esperado.
    fn mask(doc: &str) -> Result<String, &'static str> {
        if !Self::is_bare(doc) {
            return Err("The given string cannot be masked as CPF!");
        }

        let masked_doc: String = format!(
            "{}.{}.{}-{}",
            &doc[0..3],
            &doc[3..6],
            &doc[6..9],
            &doc[9..11],
        );

        Ok(masked_doc)
    }

    /// Gera um CPF válido aleatório, sem máscara.
    ///
    /// # Retorno
    ///
    /// Retorna uma `String` com o documento gerado, sem símbolos.
    fn generate() -> String {
        let mut cpf: Vec<u16> = random_decimal_vector(9);
        cpf.push(generate_digit(&cpf));
        cpf.push(generate_digit(&cpf));

        cpf.iter()
            .map(|d| d.to_string())
            .collect::<Vec<String>>()
            .concat()
    }

    /// Gera um CPF válido aleatório, com máscara.
    ///
    /// # Retorno
    ///
    /// Retorna uma `String` com o documento gerado, no formato mascarado.
    fn generate_masked() -> String {
        Self::mask(&Self::generate()).expect("Invalid CPF!")
    }
}

/// Gera os dois dígitos verificadores do CPF.
///
/// O primeiro dígito (`d10`) é calculado a partir dos 9 primeiros dígitos do
/// documento; o segundo (`d11`) é calculado a partir desses 9 dígitos
/// acrescidos de `d10`.
///
/// # Argumentos
///
/// * `doc_slice` - Fatia com os 9 primeiros dígitos do CPF.
///
/// # Retorno
///
/// Retorna o par de dígitos verificadores `(d10, d11)`.
fn generate_check_digits(doc_slice: &[u16]) -> (u16, u16) {
    let d10: u16 = generate_digit(doc_slice);
    let d11: u16 = generate_digit(&[doc_slice, &[d10]].concat());

    (d10, d11)
}

/// Calcula um dígito verificador do CPF pelo método módulo 11.
///
/// Percorre `doc_slice` acumulando uma soma ponderada com pesos decrescentes,
/// definidos a partir do tamanho da fatia:
///
/// - `max = doc_slice.len() + 1`;
/// - peso da posição `i` (0-based): `max - i` (sequência decrescente até `2`);
/// - `soma = Σ (dígito_i * (max - i))`.
///
/// Exemplos de pesos conforme o uso em [`generate_check_digits`]:
/// - para os 9 primeiros dígitos (`d10`): pesos `10, 9, 8, 7, 6, 5, 4, 3, 2`;
/// - para 10 dígitos (9 iniciais + `d10`, cálculo de `d11`): pesos
///   `11, 10, 9, 8, 7, 6, 5, 4, 3, 2`.
///
/// Após a soma, calcula-se `resto = (soma * 10) % 11`. O dígito verificador
/// retornado é:
/// - `0`, quando `resto == 10`;
/// - `resto`, nos demais casos (`0..=9`, exceto o mapeamento acima).
///
/// # Argumentos
///
/// * `doc_slice` - Fatia com os dígitos base usados no cálculo (por exemplo,
///   os 9 dígitos iniciais do CPF, ou esses 9 acrescidos de `d10`).
///
/// # Retorno
///
/// Retorna o dígito verificador calculado (`0` quando o resto é 10; caso
/// contrário, o resto `0..=9`).
fn generate_digit(doc_slice: &[u16]) -> u16 {
    let max: usize = doc_slice.len() + 1;

    let sum: u16 = doc_slice
        .iter()
        .enumerate()
        .map(|(i, d)| d * (max - i) as u16)
        .sum();

    let rest: u16 = (sum * 10) % 11;

    match rest {
        10 => 0,
        _ => rest,
    }
}
