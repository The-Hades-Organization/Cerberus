# Cerberus

**English** · [Português (Brasil)](README.pt-BR.md)

Cerberus: a Hades tool, rewritten in Rust.

## Crates

- `crates/cerberus-core`: business rules, no interface.
- `crates/cerberus-cli`: the `cerberus` binary (clap).
- `crates/cerberus-app`: exported gpui view and the `cerberus-app` binary.

## Status

- **CLI:** the `cerberus` binary covers the commands of the Cerberus in Hades. Parity with the TypeScript version runs
  in CI and blocks the merge when they diverge: CLI 78 cases, Porta (door) 66, Limiar (threshold) 106, Ensaio (dry run)
  3 and Vigília (watch) 105.
- **App:** `cerberus-app` has the 7 screens: Vereditos (verdicts), Cabeças (heads), Guardas (guards), Modos (modes),
  Exceções (exceptions), Testar guarda (test a guard) and Configurações (settings). It plugs into the Hades panel
  through the `FerramentaEmbutida` contract of Hades-UI v0.3.0. It covers what the Cerberus page of the web panel
  shows. The history filters by head and by effect, in pages of 50. The Cabeças screen has a card for each head (a
  trace of the last 48 verdicts, the last verdict, rules that are only written down, a shortcut to the mode), what
  Porta let out today (UTC), the last evaluation of each plugin in Limiar, the calibration of Vigília's executable
  guards and what each guard blocked. The Guardas screen shows the title, description, origin and maintainer of each
  rule. The head blocks supplied by plugins (`ui/cerberus/<head>.js`) do not run in the app: they are JavaScript for
  the web panel.
- **Enable it in Hades:** with `HADES_CERBERUS_IMPL=rust` (Configurações, Cerberus group), `hades cerberus …` calls the
  `cerberus` binary from `HADES_CERBERUS_BIN` or from PATH. The default `ts` keeps using the TypeScript version.

## Screenshots

`cerberus-app` in the light and dark themes. The data is fictional, set up in a sample HOME.

| Screen | Light | Dark |
| --- | --- | --- |
| Vereditos (verdicts), with the inspector open on a blocked one and the evidence masked | ![Vereditos, light theme](docs/identidade/cerberus-vereditos-claro.png) | ![Vereditos, dark theme](docs/identidade/cerberus-vereditos-escuro.png) |
| Guardas (guards), grouped by head | ![Guardas, light theme](docs/identidade/cerberus-guardas-claro.png) | ![Guardas, dark theme](docs/identidade/cerberus-guardas-escuro.png) |
| Modos (modes), with the effective value and its origin | ![Modos, light theme](docs/identidade/cerberus-modos-claro.png) | ![Modos, dark theme](docs/identidade/cerberus-modos-escuro.png) |
| Exceções (exceptions), with the opening form filled in | ![Exceções, light theme](docs/identidade/cerberus-excecoes-claro.png) | ![Exceções, dark theme](docs/identidade/cerberus-excecoes-escuro.png) |
| Testar guarda (test a guard), with the verdict of a dry run | ![Testar guarda, light theme](docs/identidade/cerberus-testar-claro.png) | ![Testar guarda, dark theme](docs/identidade/cerberus-testar-escuro.png) |
| Configurações (settings) | ![Configurações, light theme](docs/identidade/cerberus-configuracoes-claro.png) | ![Configurações, dark theme](docs/identidade/cerberus-configuracoes-escuro.png) |

## Relationship with Hades-Skill

This is part of the Rust rewrite of the [Hades-Skill](https://github.com/The-Hades-Organization/Hades-Skill) tools. Hades-Skill remains the source until the cutover, when it starts calling the binary.

## License

MIT. See `LICENSE`.
