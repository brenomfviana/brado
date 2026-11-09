//! Estrutura que representa o documento Certidão de Nascimento, Casamento ou Óbito.

use brado_core::Document;
use brado_core::common::{
    get_digits, get_symbols, random_decimal_vector, to_decimal,
};

const CERTIDAO_SIZE: usize = 32;

/// Marcador que representa o documento Certidão (Nascimento, Casamento e
/// Óbito), implementando o trait [`Document`](brado_core::Document).
///
/// ## Exemplos
///
/// ```
/// use brado_core::Document;
/// use brado_certidao::Certidao;
///
/// fn info<D: Document>() -> (&'static str, usize) {
///     (D::NAME, D::SIZE)
/// }
///
/// assert_eq!(info::<Certidao>(), ("Certidão", 32));
/// assert!(Certidao::validate("21924201552023106304243115818536"));
/// ```
pub struct Certidao;

impl Document for Certidao {
    const NAME: &'static str = "Certidão";
    const SIZE: usize = CERTIDAO_SIZE;

    /// Verifica se `doc` é uma Certidão válida, com ou sem máscara.
    ///
    /// Retorna `false` para formatos inválidos ou dígitos verificadores incorretos.
    fn validate(doc: &str) -> bool {
        let size: usize = doc.chars().count();

        if size != CERTIDAO_SIZE && !Self::is_masked(doc) {
            return false;
        }

        let digits: Vec<u16> = get_digits(doc, to_decimal);

        if digits.len() != CERTIDAO_SIZE {
            return false;
        }

        let (d30, d31): (u16, u16) = generate_check_digits(&digits[..30]);

        (d30, d31) == (digits[30], digits[31])
    }

    /// Verifica se `doc` é uma Certidão sem máscara (32 dígitos).
    fn is_bare(doc: &str) -> bool {
        doc.chars().count() == CERTIDAO_SIZE
            && get_digits(doc, to_decimal).len() == CERTIDAO_SIZE
    }

    /// Verifica se `doc` está no formato mascarado de Certidão.
    fn is_masked(doc: &str) -> bool {
        let symbols: Vec<(usize, char)> = get_symbols(doc, to_decimal);
        let digits: Vec<u16> = get_digits(doc, to_decimal);

        if symbols.len() != 8 || digits.len() != CERTIDAO_SIZE {
            return false;
        }

        symbols[0] == (6, ' ')
            && symbols[1] == (9, ' ')
            && symbols[2] == (12, ' ')
            && symbols[3] == (17, ' ')
            && symbols[4] == (19, ' ')
            && symbols[5] == (25, ' ')
            && symbols[6] == (29, ' ')
            && symbols[7] == (37, '-')
    }

    /// Aplica a máscara de Certidão a um documento sem máscara.
    ///
    /// Retorna `Err` se `doc` não estiver no formato sem máscara esperado.
    fn mask(doc: &str) -> Result<String, &'static str> {
        if !Self::is_bare(doc) {
            return Err("The given string cannot be masked as Certidão!");
        }

        let masked_doc: String = format!(
            "{} {} {} {} {} {} {} {}-{}",
            &doc[0..6],
            &doc[6..8],
            &doc[8..10],
            &doc[10..14],
            &doc[14..15],
            &doc[15..20],
            &doc[20..23],
            &doc[23..30],
            &doc[30..32],
        );

        Ok(masked_doc)
    }

    /// Gera uma Certidão válida aleatória, sem máscara.
    fn generate() -> String {
        let mut certidao: Vec<u16> = random_decimal_vector(30);
        certidao.push(generate_digit(&certidao));
        certidao.push(generate_digit(&certidao));

        certidao
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<String>>()
            .concat()
    }

    /// Gera uma Certidão válida aleatória, com máscara.
    fn generate_masked() -> String {
        Self::mask(&Self::generate()).expect("Invalid Certidão!")
    }
}

/// Gera os dois dígitos verificadores da Certidão.
///
/// O primeiro dígito é gerado a partir dos 30 primeiros dígitos do documento e
/// em seguida o segundo dígito é gerado a partir dos 31 primeiros dígitos do
/// documento.
///
/// Retorna o par de dígitos verificadores `(d30, d31)`.
fn generate_check_digits(doc_slice: &[u16]) -> (u16, u16) {
    let d30: u16 = generate_digit(doc_slice);
    let d31: u16 = generate_digit(&[doc_slice, &[d30]].concat());

    (d30, d31)
}

/// Calcula um dígito verificador da Certidão pelo método de pesos variáveis (módulo 11).
///
/// O cálculo percorre `doc_slice` da esquerda para a direita, acumulando
/// `dígito * multiplicador` para cada posição:
///
/// - **Multiplicador inicial:** `32 - doc_slice.len()` (em `u16`). Na prática:
///   - para os 30 primeiros dígitos (cálculo de `d30`), inicia em `2`;
///   - para 31 dígitos (cálculo de `d31`, já incluindo `d30`), inicia em `1`.
/// - **Evolução do multiplicador:** após cada dígito, soma-se 1. Se o valor
///   resultante for maior que `10`, ele é reiniciado para `0`. Assim, a
///   sequência segue o ciclo `..., 8, 9, 10, 0, 1, 2, ..., 10, 0, ...`.
///
/// Após somar todos os produtos, calcula-se `resto = soma % 11`. O dígito
/// verificador retornado é:
/// - `1`, quando `resto > 9` (ou seja, quando o resto é `10`);
/// - `resto`, nos demais casos (`0..=9`).
///
/// # Argumentos
///
/// * `doc_slice` - Fatia com os dígitos base usados no cálculo (por exemplo,
///   os 30 dígitos iniciais da certidão, ou esses 30 acrescidos de `d30`).
fn generate_digit(doc_slice: &[u16]) -> u16 {
    let mut multiplier: u16 = 32 - (doc_slice.len() as u16);

    let d: u16 = doc_slice
        .iter()
        .map(|x| {
            let result: u16 = x * multiplier;

            multiplier += 1;
            multiplier = match multiplier > 10 {
                true => 0,
                false => multiplier,
            };

            result
        })
        .sum();

    let rest: u16 = d % 11;

    match rest > 9 {
        true => 1,
        false => rest,
    }
}
