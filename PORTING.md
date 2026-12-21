# Porting plan

Each item is one lightsOff work item. The request for each gives the upstream Python source of the functions it
ports, as the reference. Upstream's tests are not in this repo: they are the hidden acceptance tests (517 cases),
run after each item is merged.

| # | Functions | Size | Needs |
|---|---|---|---|
| 1 | `ordinal`, `ordinalize` | XS | |
| 2 | `underscore`, `dasherize`, `humanize` | S | |
| 3 | `camelize` | S | |
| 4 | `titleize` | S | 2 |
| 5 | `transliterate`, `parameterize` | S | |
| 6 | `UNCOUNTABLES`, irregular words, `pluralize` | S | |
| 7 | `singularize` | S | 6 |
| 8 | `tableize` | XS | 2, 6 |

Rules for every item:

* Same results as upstream for every input, including empty strings and Unicode.
* `UNCOUNTABLES` is a Python `set` on the module, and `pluralize` and `singularize` read it on every call, so a
  caller can add or remove words at runtime.
* No new dependencies: `pyo3`, `regex` and `unicode-normalization` are already there.
* Tests are Python tests in `tests/`, run with pytest against the built module.
