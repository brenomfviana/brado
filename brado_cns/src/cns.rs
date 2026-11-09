//! Estrutura que representa o documento CNS.

use brado_core::Document;
use brado_core::common::{
    get_digits, get_symbols, random_decimal_vector, random_element_from_vector,
    to_decimal,
};

const CNS_SIZE: usize = 15;

/// Marcador que representa o documento CNS, implementando o trait
/// [`Document`](brado_core::Document).
///
/// ## Exemplos
///
/// ```
/// use brado_core::Document;
/// use brado_cns::Cns;
///
/// fn info<D: Document>() -> (&'static str, usize) {
///     (D::NAME, D::SIZE)
/// }
///
/// assert_eq!(info::<Cns>(), ("CNS", 15));
/// assert!(Cns::validate("144082627260004"));
/// ```
pub struct Cns;

impl Document for Cns {
    const NAME: &'static str = "CNS";
    const SIZE: usize = CNS_SIZE;

    /// Verifica se um documento é um CNS válido.
    ///
    /// # Argumentos
    ///
    /// * `doc` - Documento a validar, com ou sem máscara.
    ///
    /// # Retorno
    ///
    /// Retorna `true` se `doc` for um CNS válido; caso contrário, `false`.
    fn validate(doc: &str) -> bool {
        let size: usize = doc.chars().count();

        if size != CNS_SIZE && !Self::is_masked(doc) {
            return false;
        }

        let digits: Vec<u16> = get_digits(doc, to_decimal);

        if digits.len() != CNS_SIZE || is_first_digit_invalid(&digits[0]) {
            return false;
        }

        validate_checksum(&digits)
    }

    /// Verifica se um documento está no formato sem máscara (bare) de CNS.
    ///
    /// # Argumentos
    ///
    /// * `doc` - Documento a verificar.
    ///
    /// # Retorno
    ///
    /// Retorna `true` se `doc` corresponder ao formato sem máscara (15 dígitos); caso contrário, `false`.
    fn is_bare(doc: &str) -> bool {
        doc.chars().count() == CNS_SIZE
            && get_digits(doc, to_decimal).len() == CNS_SIZE
    }

    /// Verifica se um documento está no formato mascarado de CNS (`XXX XXXX XXXX XXXX`).
    ///
    /// # Argumentos
    ///
    /// * `doc` - Documento a verificar.
    ///
    /// # Retorno
    ///
    /// Retorna `true` se `doc` corresponder ao formato mascarado de CNS; caso contrário, `false`.
    fn is_masked(doc: &str) -> bool {
        let symbols: Vec<(usize, char)> = get_symbols(doc, to_decimal);
        let digits: Vec<u16> = get_digits(doc, to_decimal);

        if symbols.len() != 3 || digits.len() != CNS_SIZE {
            return false;
        }

        symbols[0] == (3, ' ')
            && symbols[1] == (8, ' ')
            && symbols[2] == (13, ' ')
    }

    /// Aplica a máscara de CNS a um documento sem máscara.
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
            return Err("The given string cannot be masked as CNS!");
        }

        let masked_doc: String = format!(
            "{} {} {} {}",
            &doc[0..3],
            &doc[3..7],
            &doc[7..11],
            &doc[11..15],
        );

        Ok(masked_doc)
    }

    /// Gera um CNS válido aleatório, sem máscara.
    ///
    /// # Retorno
    ///
    /// Retorna uma `String` com o documento gerado, sem símbolos.
    fn generate() -> String {
        let first_digit: u16 =
            random_element_from_vector(&valid_first_digits());

        let cns: Vec<u16> = {
            if [1, 2].contains(&first_digit) {
                generate_first_case(first_digit)
            } else {
                generate_second_case(first_digit)
            }
        };

        cns.iter()
            .map(|d| d.to_string())
            .collect::<Vec<String>>()
            .concat()
    }

    /// Gera um CNS válido aleatório, com máscara.
    ///
    /// # Retorno
    ///
    /// Retorna uma `String` com o documento gerado, no formato mascarado.
    fn generate_masked() -> String {
        Self::mask(&Self::generate()).expect("Invalid CNS!")
    }
}

/// Retorna a lista de primeiros dígitos válidos para um CNS.
///
/// Os CNS válidos começam com `1`, `2`, `7`, `8` ou `9`. Os valores `1` e `2`
/// correspondem ao primeiro caso de validação/geração (com 4 dígitos
/// verificadores derivados); `7`, `8` e `9` correspondem ao segundo caso
/// (checksum global múltiplo de 11).
///
/// # Retorno
///
/// Retorna um `Vec<u16>` com os primeiros dígitos válidos.
fn valid_first_digits() -> Vec<u16> {
    vec![1, 2, 7, 8, 9]
}

/// Indica se o primeiro dígito informado é válido para um CNS.
///
/// # Argumentos
///
/// * `digit` - Referência ao primeiro dígito do CNS.
///
/// # Retorno
///
/// Retorna `true` quando `digit` pertence a [`valid_first_digits`]
/// (`1, 2, 7, 8, 9`); caso contrário, `false`.
fn is_first_digit_valid(digit: &u16) -> bool {
    valid_first_digits().contains(digit)
}

/// Indica se o primeiro dígito informado é inválido para um CNS.
///
/// É a negação de [`is_first_digit_valid`].
///
/// # Argumentos
///
/// * `digit` - Referência ao primeiro dígito do CNS.
///
/// # Retorno
///
/// Retorna `true` quando `digit` não pertence ao conjunto de primeiros
/// dígitos válidos; caso contrário, `false`.
fn is_first_digit_invalid(digit: &u16) -> bool {
    !is_first_digit_valid(digit)
}

/// Valida o checksum de um CNS conforme o caso definido pelo primeiro dígito.
///
/// O CNS (15 dígitos) possui duas regras de verificação:
///
/// - **Primeiro caso** (`doc_slice[0]` é `1` ou `2`): os 4 últimos dígitos
///   (`doc_slice[11..15]`) são dígitos verificadores. A validação gera os 4
///   dígitos esperados com [`generate_last_four_digits`] a partir dos 11
///   primeiros (`doc_slice[..11]`) e compara com os dígitos presentes.
/// - **Segundo caso** (demais primeiros dígitos válidos, ex.: `7`, `8`, `9`):
///   o CNS inteiro é válido quando a soma ponderada [`cns_sum`] de todos os 15
///   dígitos é múltipla de 11.
///
/// Retorna `true` se o checksum é válido; caso contrário, `false`.
///
/// # Argumentos
///
/// * `doc_slice` - Fatia com os 15 dígitos do CNS.
///
/// # Retorno
///
/// Retorna `true` se o checksum do CNS for válido; caso contrário, `false`.
fn validate_checksum(doc_slice: &[u16]) -> bool {
    if [1, 2].contains(&doc_slice[0]) {
        let check_digits: Vec<u16> =
            generate_last_four_digits(&doc_slice[..11]);

        doc_slice[11..] == check_digits
    } else {
        let checksum: u16 = cns_sum(doc_slice);

        checksum.is_multiple_of(11)
    }
}

/// Calcula a soma ponderada do CNS usada na validação e geração do checksum.
///
/// Percorre os dígitos de `doc_slice` por índice (`i`, 0-based) e acumula:
///
/// - peso da posição `i`: `15 - i`;
/// - `soma = Σ (dígito_i * (15 - i))`.
///
/// Para um CNS completo (15 dígitos), os pesos vão de `15` (índice 0) até
/// `1` (índice 14). A função também é usada sobre prefixos (por exemplo, os
/// 11 primeiros dígitos no primeiro caso).
///
/// # Argumentos
///
/// * `doc_slice` - Fatia de dígitos do CNS (prefixo ou documento completo).
///
/// # Retorno
///
/// Retorna a soma ponderada `Σ (dígito_i * (15 - i))`.
fn cns_sum(doc_slice: &[u16]) -> u16 {
    doc_slice
        .iter()
        .enumerate()
        .map(|(i, x)| x * (15 - i as u16))
        .sum()
}

/// Gera os 4 dígitos verificadores finais de um CNS do primeiro caso.
///
/// Usado quando o CNS inicia em `1` ou `2`. A partir de um prefixo de 11
/// dígitos (`doc_slice[..11]`), calcula-se o dígito de controle com base na
/// soma ponderada [`cns_sum`]:
///
/// - `checksum = cns_sum(doc_slice)`;
/// - `check_digit = 11 - (checksum % 11)`;
/// - se `check_digit == 11`, torna-se `0`.
///
/// O resultado padrão é `[0, 0, 0, check_digit]`. No caso especial em que
/// `check_digit == 10` (ajuste necessário), soma-se `2` ao `checksum`,
/// recalcula-se `check_digit = 11 - (checksum % 11)` e retorna-se
/// `[0, 0, 1, check_digit]`.
///
/// # Argumentos
///
/// * `doc_slice` - Prefixo de 11 dígitos do CNS (primeiro dígito + 10 dígitos).
///
/// # Retorno
///
/// Retorna um vetor com os 4 dígitos verificadores finais do CNS (primeiro caso).
fn generate_last_four_digits(doc_slice: &[u16]) -> Vec<u16> {
    let mut checksum: u16 = cns_sum(doc_slice);

    let mut check_digit: u16 = 11 - (checksum % 11);

    if check_digit == 11 {
        check_digit = 0;
    }

    let check_digits: Vec<u16> = {
        if check_digit == 10 {
            checksum += 2;
            check_digit = 11 - (checksum % 11);
            vec![0, 0, 1, check_digit]
        } else {
            vec![0, 0, 0, check_digit]
        }
    };

    check_digits
}

/// Gera um CNS válido do primeiro caso (números iniciados em `1` ou `2`).
///
/// A composição do CNS (15 dígitos) é:
/// - 1 dígito inicial (`first_digit`, `1` ou `2`);
/// - 10 dígitos decimais aleatórios;
/// - 4 dígitos verificadores calculados por [`generate_last_four_digits`]
///   sobre os 11 dígitos anteriores.
///
/// Retorna o vetor completo com 15 dígitos.
///
/// # Argumentos
///
/// * `first_digit` - Primeiro dígito do CNS (`1` ou `2`).
///
/// # Retorno
///
/// Retorna um `Vec<u16>` com os 15 dígitos de um CNS válido do primeiro caso.
fn generate_first_case(first_digit: u16) -> Vec<u16> {
    let mut cns: Vec<u16> = vec![first_digit];
    cns.extend_from_slice(&random_decimal_vector(10));
    cns.extend_from_slice(&generate_last_four_digits(&cns));

    cns
}

/// Gera um CNS válido do segundo caso (números iniciados em `7`, `8` ou `9`).
///
/// A composição inicial tem 15 dígitos:
/// - 1 dígito inicial (`first_digit`, `7`, `8` ou `9`);
/// - 14 dígitos decimais aleatórios.
///
/// A validade exige que a soma ponderada [`cns_sum`] do CNS completo seja
/// múltipla de 11. Se `checksum % 11 == 0`, o CNS já é retornado. Caso
/// contrário, calcula-se `diff = 11 - (checksum % 11)` e aplica-se um laço de
/// ajuste iterativo que incrementa/decrementa dígitos (respeitando os limites
/// `0..=9`) e reposiciona o índice conforme o saldo restante, até que
/// [`validate_checksum`] confirme a validade (recalculando o ajuste quando
/// necessário).
///
/// Retorna o vetor completo com 15 dígitos válidos.
///
/// # Argumentos
///
/// * `first_digit` - Primeiro dígito do CNS (`7`, `8` ou `9`).
///
/// # Retorno
///
/// Retorna um `Vec<u16>` com os 15 dígitos de um CNS válido do segundo caso.
fn generate_second_case(first_digit: u16) -> Vec<u16> {
    let mut cns: Vec<u16> = vec![first_digit];
    cns.extend_from_slice(&random_decimal_vector(14));

    let checksum: u16 = cns_sum(&cns);
    let rest: u16 = checksum % 11;
    if rest == 0 {
        return cns;
    }

    let diff: u16 = 11 - rest;

    let mut val: usize = diff as usize;
    let mut idx: usize = 15 - val;

    loop {
        if val == 0 {
            if validate_checksum(&cns) {
                return cns;
            } else {
                let checksum: u16 = cns_sum(&cns);

                let diff: u16 = 15 - (checksum % 11);

                val = diff as usize;
                idx = 15 - diff as usize;
                continue;
            }
        }

        if 15 - idx > val {
            idx += 1;
            continue;
        }

        if cns[idx] != 9 {
            cns[idx] += 1;
            val -= 15 - idx;
        } else {
            cns[idx] -= 1;
            val += 15 - idx;
            idx -= 1;
        }
    }
}
