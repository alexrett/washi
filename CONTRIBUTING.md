# Contributing

Thank you for helping with Washi. Bug reports, fixes, translations and
documentation are all welcome.

## Reporting bugs

Open an [issue](https://github.com/alexrett/washi/issues) with:

- the platform and Washi version (Washi → About Washi, or the release file
  name);
- what you did, what you expected, and what happened;
- a small Markdown file that shows the problem, if the problem is about a
  document.

If Washi crashes, run it from a terminal with `RUST_BACKTRACE=1` and attach
the output.

## Security issues

Do not report a vulnerability in a public issue: see
[SECURITY.md](SECURITY.md).

## Pull requests

1. Build and test as described in [docs/building.md](docs/building.md).
2. Keep a pull request to one change, and add a test when you fix a bug in
   a crate without a GUI (`note-core`, `note-export`, `note-render`,
   `washi-git`, `washi-ai`).
3. Follow the style of the code around your change. The code is not
   formatted with `cargo fmt`, so do not reformat files you are not changing.
4. Write commit messages in English: a short summary line, then the reason
   for the change if it is not obvious.

Changes to the patched crates in `vendor/` must be recorded in that crate's
`WASHI.md`.

## Translations

Interface texts are in `crates/l10n/locales/<lang>.json`, one flat file per
language. `en.json` is the source; a key missing from another language
falls back to English. Keep `{name}` placeholders unchanged.

Store texts and the demo notes used for screenshots are in
`store/content/<lang>/`, and the website's texts in `site/content/<lang>.json`.

## Documentation

Documentation is written in English, in `docs/`. Keep it short, describe
how things work now rather than their history, and use relative links.

## License

By contributing, you agree that your contribution is licensed under the
[Apache License 2.0](LICENSE).
