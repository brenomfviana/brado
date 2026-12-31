//! Estrutura que representa o documento Título Eleitoral.

use brado_core::Document;
use brado_core::common::{
    get_digits, get_symbols, is_repeated, random_decimal_vector, to_decimal,
};
use rand::Rng;

const ELEITORAL_SIZE: usize = 12;

/// Marcador que representa o documento Título Eleitoral, implementando o
/// trait [`Document`](brado_core::Document).
///
/// ## Exemplos
///
/// ```
/// use brado_core::Document;
/// use brado_eleitoral::Eleitoral;
///
/// fn info<D: Document>() -> (&'static str, usize) {
///     (D::NAME, D::SIZE)
/// }
///
/// assert_eq!(info::<Eleitoral>(), ("Título Eleitoral", 12));
/// assert!(Eleitoral::validate("773537801651"));
/// ```
pub struct Eleitoral;

impl Document for Eleitoral {
    const NAME: &'static str = "Título Eleitoral";
    const SIZE: usize = ELEITORAL_SIZE;

    /// Verifica se um documento é um Título Eleitoral válido.
    ///
    /// Além dos dígitos verificadores, exige que o identificador de UF
    /// (2 dígitos) esteja no intervalo `01..=28` e rejeita sequências de
    /// dígitos repetidos.
    ///
    /// ## Argumentos
    ///
    /// * `doc` - Documento a validar, com ou sem máscara.
    ///
    /// ## Retorno
    ///
    /// Retorna `true` se `doc` for um Título Eleitoral válido; caso contrário, `false`.
    fn validate(doc: &str) -> bool {
        let size: usize = doc.chars().count();

        if size != ELEITORAL_SIZE && !Self::is_masked(doc) {
            return false;
        }

        let digits: Vec<u16> = get_digits(doc, to_decimal);

        if digits.len() != ELEITORAL_SIZE || is_repeated(&digits) {
            return false;
        }

        let uf: u16 = digits[8] * 10 + digits[9];

        if !(1..=28).contains(&uf) {
            return false;
        }

        let (d11, d12): (u16, u16) = generate_check_digits(&digits);

        (d11, d12) == (digits[10], digits[11])
    }

    /// Verifica se um documento está no formato sem máscara (bare) de Título Eleitoral.
    ///
    /// ## Argumentos
    ///
    /// * `doc` - Documento a verificar.
    ///
    /// ## Retorno
    ///
    /// Retorna `true` se `doc` corresponder ao formato sem máscara (12 dígitos); caso contrário, `false`.
    fn is_bare(doc: &str) -> bool {
        doc.chars().count() == ELEITORAL_SIZE
            && get_digits(doc, to_decimal).len() == ELEITORAL_SIZE
    }

    /// Verifica se um documento está no formato mascarado de Título Eleitoral (`XXXX XXXX XXXX`).
    ///
    /// ## Argumentos
    ///
    /// * `doc` - Documento a verificar.
    ///
    /// ## Retorno
    ///
    /// Retorna `true` se `doc` corresponder ao formato mascarado de Título Eleitoral; caso contrário, `false`.
    fn is_masked(doc: &str) -> bool {
        let symbols: Vec<(usize, char)> = get_symbols(doc, to_decimal);
        let digits: Vec<u16> = get_digits(doc, to_decimal);

        if symbols.len() != 2 || digits.len() != ELEITORAL_SIZE {
            return false;
        }

        symbols[0] == (4, ' ') && symbols[1] == (9, ' ')
    }

    /// Aplica a máscara de Título Eleitoral a um documento sem máscara.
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
                "The given string cannot be masked as Título Eleitoral!",
            );
        }

        let masked_doc: String =
            format!("{} {} {}", &doc[0..4], &doc[4..8], &doc[8..12]);

        Ok(masked_doc)
    }

    /// Gera um Título Eleitoral válido aleatório, sem máscara.
    ///
    /// ## Retorno
    ///
    /// Retorna uma `String` com o documento gerado, sem símbolos.
    fn generate() -> String {
        let mut eleitoral: Vec<u16> = random_decimal_vector(8);
        eleitoral.extend(generate_state_identifier());

        let d11: u16 = generate_first_digit(&eleitoral[0..8]);
        eleitoral.push(d11);
        let d12: u16 = generate_second_digit(&eleitoral[8..10], d11);
        eleitoral.push(d12);

        eleitoral
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<String>>()
            .concat()
    }

    /// Gera um Título Eleitoral válido aleatório, com máscara.
    ///
    /// ## Retorno
    ///
    /// Retorna uma `String` com o documento gerado, no formato mascarado.
    fn generate_masked() -> String {
        Self::mask(&Self::generate()).expect("Invalid Título Eleitoral!")
    }
}

/// Gera os dois dígitos verificadores do Título Eleitoral.
///
/// Calcula `d11` a partir dos 8 dígitos do número sequencial e `d12` a partir
/// do identificador de UF (2 dígitos) combinado com `d11`.
///
/// ## Argumentos
///
/// * `doc_slice` - Fatia com os 10 primeiros dígitos do título (sequencial + UF).
///
/// ## Retorno
///
/// Retorna o par de dígitos verificadores `(d11, d12)`.
fn generate_check_digits(doc_slice: &[u16]) -> (u16, u16) {
    let d11: u16 = generate_first_digit(&doc_slice[0..8]);
    let d12: u16 = generate_second_digit(&doc_slice[8..10], d11);

    (d11, d12)
}

/// Calcula o primeiro dígito verificador do Título Eleitoral (`d11`).
///
/// Recebe os 8 dígitos do número sequencial (conforme uso em
/// [`generate_check_digits`], `doc_slice[0..8]` do documento) e aplica uma
/// soma ponderada com pesos crescentes de `2` a `9`:
///
/// - multiplicadores: `2, 3, 4, 5, 6, 7, 8, 9` (um por dígito, na ordem);
/// - `soma = Σ (dígito_i * multiplicador_i)`;
/// - `resto = soma % 11`.
///
/// O dígito verificador retornado é:
/// - `0`, quando `resto == 10`;
/// - `resto`, nos demais casos.
///
/// ## Argumentos
///
/// * `doc_slice` - Fatia com os 8 dígitos do número sequencial do título.
///
/// ## Retorno
///
/// Retorna o primeiro dígito verificador `d11` (`0` quando o resto é 10; caso
/// contrário, o resto).
fn generate_first_digit(doc_slice: &[u16]) -> u16 {
    let multipliers: Vec<u16> = (2..10).collect();

    let sum: u16 = doc_slice
        .iter()
        .enumerate()
        .map(|(i, x)| x * multipliers[i])
        .sum();

    let rest: u16 = sum % 11;

    match rest {
        10 => 0,
        _ => rest,
    }
}

/// Calcula o segundo dígito verificador do Título Eleitoral (`d12`).
///
/// Recebe o identificador de UF (2 dígitos) e o primeiro dígito verificador
/// (`d11`), monta a sequência de cálculo `[UF1, UF2, d11]` e aplica uma soma
/// ponderada com pesos `7, 8, 9`:
///
/// - multiplicadores: `7, 8, 9` (na ordem dos 3 elementos);
/// - `soma = Σ (elemento_i * multiplicador_i)`;
/// - `resto = soma % 11`.
///
/// O dígito verificador retornado é:
/// - `0`, quando `resto == 10`;
/// - `resto`, nos demais casos.
///
/// Conforme [`generate_check_digits`], `doc_slice` corresponde a
/// `doc_slice[8..10]` do documento (UF).
///
/// ## Argumentos
///
/// * `doc_slice` - Fatia com os 2 dígitos do identificador de UF.
/// * `first_digit` - Primeiro dígito verificador (`d11`).
///
/// ## Retorno
///
/// Retorna o segundo dígito verificador `d12` (`0` quando o resto é 10; caso
/// contrário, o resto).
fn generate_second_digit(
    doc_slice: &[u16],
    first_digit: u16,
) -> u16 {
    let multipliers: Vec<u16> = (7..10).collect();

    let mut doc_slice: Vec<u16> = doc_slice.to_vec();
    doc_slice.extend(vec![first_digit]);

    let sum: u16 = doc_slice
        .iter()
        .enumerate()
        .map(|(i, x)| x * multipliers[i])
        .sum();

    let rest: u16 = sum % 11;

    match rest {
        10 => 0,
        _ => rest,
    }
}

/// Gera um identificador de UF aleatório para o Título Eleitoral.
///
/// O código da UF está no intervalo `01..=28`, conforme a tabela do TSE.
///
/// ## Retorno
///
/// Retorna um `Vec<u16>` com os 2 dígitos do identificador de UF.
fn generate_state_identifier() -> Vec<u16> {
    let mut rng = rand::thread_rng();
    let uf: u16 = rng.gen_range(1..=28);

    vec![uf / 10, uf % 10]
}
