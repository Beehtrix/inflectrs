//! Port of upstream `SINGULARS` and `singularize`.

use std::sync::OnceLock;

use pyo3::prelude::*;
use pyo3::types::PyString;
use regex::Regex;

use crate::pluralize::{case_insensitive, python_ignorecase_i, Rule, IRREGULARS};

/// Upstream `SINGULARS` before the irregulars are inserted, in Python syntax.
const SINGULARS: [(&str, &str); 34] = [
    (r"(?i)(database)s$", r"\1"),
    (r"(?i)(quiz)zes$", r"\1"),
    (r"(?i)(matr)ices$", r"\1ix"),
    (r"(?i)(vert|ind)ices$", r"\1ex"),
    (r"(?i)(passer)sby$", r"\1by"),
    (r"(?i)^(ox)en", r"\1"),
    (r"(?i)(alias|status)(es)?$", r"\1"),
    (r"(?i)(octop|vir)(us|i)$", r"\1us"),
    (r"(?i)^(a)x[ie]s$", r"\1xis"),
    (r"(?i)(cris|test)(is|es)$", r"\1is"),
    (r"(?i)(shoe)s$", r"\1"),
    (r"(?i)(o)es$", r"\1"),
    (r"(?i)(bus)(es)?$", r"\1"),
    (r"(?i)(m|l)ice$", r"\1ouse"),
    (r"(?i)(x|ch|ss|sh)es$", r"\1"),
    (r"(?i)(m)ovies$", r"\1ovie"),
    (r"(?i)(s)eries$", r"\1eries"),
    // Upstream returns "specie" once "species" is no longer uncountable.
    (r"(?i)(s)pecies$", r"\1pecie"),
    (r"(?i)([^aeiouy]|qu)ies$", r"\1y"),
    (r"(?i)([lr])ves$", r"\1f"),
    (r"(?i)(tive)s$", r"\1"),
    (r"(?i)(hive)s$", r"\1"),
    (r"(?i)([^f])ves$", r"\1fe"),
    (r"(?i)(t)he(sis|ses)$", r"\1hesis"),
    (r"(?i)(s)ynop(sis|ses)$", r"\1ynopsis"),
    (r"(?i)(p)rogno(sis|ses)$", r"\1rognosis"),
    (r"(?i)(p)arenthe(sis|ses)$", r"\1arenthesis"),
    (r"(?i)(d)iagno(sis|ses)$", r"\1iagnosis"),
    (r"(?i)(b)a(sis|ses)$", r"\1asis"),
    (r"(?i)(a)naly(sis|ses)$", r"\1nalysis"),
    (r"(?i)([ti])a$", r"\1um"),
    (r"(?i)(n)ews$", r"\1ews"),
    (r"(?i)(ss)$", r"\1"),
    (r"(?i)s$", ""),
];

/// The singular rules one `_irregular(singular, plural)` call inserts, front first.
fn irregular_rules(singular: &str, plural: &str) -> Vec<Rule> {
    let (s0, s_rest) = singular.split_at(1);
    let (p0, p_rest) = plural.split_at(1);
    if s0.eq_ignore_ascii_case(p0) {
        return vec![Rule::new(
            &format!("(?i)({p0}){p_rest}$"),
            &format!(r"\1{s_rest}"),
        )];
    }
    let p_ci = case_insensitive(p_rest);
    let (lower, upper) = (p0.to_ascii_lowercase(), p0.to_ascii_uppercase());
    vec![
        Rule::new(
            &format!("{lower}{p_ci}$"),
            &format!("{}{s_rest}", s0.to_ascii_lowercase()),
        ),
        // Upstream keeps the plural's first letter here (e.g. "KINE" -> "Kow").
        Rule::new(&format!("{upper}{p_ci}$"), &format!("{upper}{s_rest}")),
    ]
}

/// Upstream `SINGULARS` after every irregular has been inserted at the front.
fn singulars() -> &'static [Rule] {
    static RULES: OnceLock<Vec<Rule>> = OnceLock::new();
    RULES.get_or_init(|| {
        let irregulars = IRREGULARS
            .iter()
            .rev()
            .flat_map(|(singular, plural)| irregular_rules(singular, plural));
        let regulars = SINGULARS.iter().map(|(rule, repl)| Rule::new(rule, repl));
        irregulars.chain(regulars).collect()
    })
}

/// Upstream `re.search(r'(?i)\b(%s)\Z' % inflection, word)`, with the
/// uncountable treated as a literal word.
fn ends_with_uncountable(word: &str, inflection: &str) -> bool {
    let literal: String = inflection
        .chars()
        .map(|c| python_ignorecase_i(&regex::escape(c.encode_utf8(&mut [0; 4]))))
        .collect();
    Regex::new(&format!(r"(?i)\b(?:{literal})\z")).is_ok_and(|regex| regex.is_match(word))
}

/// Whether any entry of the current `inflectrs.UNCOUNTABLES` ends the word.
fn is_uncountable(py: Python<'_>, word: &str) -> PyResult<bool> {
    let uncountables = PyModule::import(py, "inflectrs")?.getattr("UNCOUNTABLES")?;
    for inflection in uncountables.try_iter()? {
        let inflection = inflection?.str()?;
        if ends_with_uncountable(word, &inflection.to_cow()?) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Return the singular form of a word, the reverse of `pluralize`.
#[pyfunction]
pub fn singularize(word: &Bound<'_, PyString>) -> PyResult<String> {
    let py = word.py();
    let word = word.to_cow()?;
    if is_uncountable(py, &word)? {
        return Ok(word.into_owned());
    }
    let singular = singulars().iter().find_map(|rule| rule.substitute(&word));
    Ok(singular.unwrap_or_else(|| word.into_owned()))
}
