# Security Policy

## Supported versions

Security fixes are applied to the latest release on crates.io and to the
`master` branch.

| Version | Support |
| --- | --- |
| Latest release | Security fixes |
| Older releases | Upgrade to the latest release |

## Report a vulnerability

Use [GitHub private vulnerability reporting](https://github.com/danielundeutsch/at-uid-check/security/advisories/new)
to send a private report. Do not use a public issue or pull request for an
unfixed vulnerability.

Include this information when possible:

- The affected package version or commit.
- A description of the security impact.
- A minimal input or code example that demonstrates the problem.
- The expected result and the actual result.
- Relevant operating systems and Rust versions.

The maintainer will review the report, confirm the affected versions, and
coordinate a fix and disclosure with the reporter.

## Security scope

This package validates the syntax and check digit of Austrian UID numbers. It
does not contact a registration service. Reports about incorrect validation,
unexpected panics, resource exhaustion, or unsafe processing are in scope.
Reports that a correctly constructed UID is not registered should use VIES or
FinanzOnline instead.

## Automated security checks

The repository uses:

- GitHub private vulnerability reporting.
- Dependabot vulnerability alerts and security updates.
- Dependabot version updates for Cargo and GitHub Actions.
- CodeQL analysis with the `security-extended` query suite.
- Secret scanning and secret-scanning push protection.
