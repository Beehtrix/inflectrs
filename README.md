# inflectrs

A Rust port of [inflection](https://github.com/jpvanhal/inflection), a port of the Ruby on Rails inflector to Python.
It is meant as a drop-in replacement: the same functions, with the same results.

Status: in progress, built by the [lightsOff](https://github.com/daneb/lightsOff) factory. See [PORTING.md](PORTING.md).

## Development

```bash
uv sync --locked --no-install-project
cargo fetch --locked
.venv/bin/maturin develop --uv
.venv/bin/python -m pytest -q
```
