# Security

## Supported versions

Security fixes go into the next release only. Update to the latest
version: the [GitHub release](https://github.com/alexrett/washi/releases/latest),
the Microsoft Store, the App Store or Google Play.

## Reporting a vulnerability

Do not open a public issue. Report the problem privately on GitHub:
[Security → Report a vulnerability](https://github.com/alexrett/washi/security/advisories/new).

Include:

- the platform and Washi version;
- what an attacker can do, and what they need for it (a crafted note, a
  repository to sync with, access to the computer, ...);
- the steps or a file that reproduce it.

You will get an answer within 7 days. Once a fix is released, the report is
published as a GitHub security advisory, with credit to you if you want it.

## Scope

In scope:

- the apps built from this repository: opening, rendering and exporting
  notes, git sync, the AI features, the installers and packages;
- the build and release workflows in `.github/workflows/`;
- the website, washi.malikov.tech.

Out of scope: problems in services Washi talks to (GitHub, git hosts, AI
providers, the app stores), unless Washi uses them unsafely.

## Verifying a download

Every file of a GitHub release has a build provenance attestation: a
signed record of the commit and workflow run that built it. Check a file
with the [GitHub CLI](https://cli.github.com/):

```sh
gh attestation verify Washi.dmg -R alexrett/washi
```
