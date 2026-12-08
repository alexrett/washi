# docx-rs, Washi's copy

`docx-rs` 0.4.22 from crates.io (MIT, see `LICENSE`, taken from the upstream
repository because the crate doesn't include one). It is the DOCX writer
behind `note-export`, and the workspace `Cargo.toml` uses it through
`[patch.crates-io]`. The examples, tests, benches and dev-dependencies were
left out.

One change, in `Cargo.toml`: `zip` is required at 9.0.5 instead of 8.6.0.
zip 8 has five security advisories, all fixed by 9.0.5: GHSA-m665-v7pm-7grj,
GHSA-9hj8-73fh-9963, GHSA-hjqx-j4rw-g7xv, GHSA-q7v9-x93c-xqv3 and
GHSA-8hxf-qr8p-62x4. They are all in zip's reading and extraction code.
Washi only writes archives, but zip 8 kept them as open Dependabot alerts.
The library builds against zip 9 without any change. One of its unit tests
names zip 8's `FileOptions` type, but the unit tests aren't built here.

Upstream `main` already requires zip 9.0.5 (bokuweb/docx-rs pull requests
#944, #948 and #952), but no release includes it yet. Once docx-rs 0.4.23 or
later is on crates.io and requires zip 9.0.5 or newer, delete this copy and
its line in `[patch.crates-io]`.
