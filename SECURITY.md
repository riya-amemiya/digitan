# Security Policy

## Supported versions

The latest version of `digitan` on crates.io receives security updates.

## Reporting a vulnerability

Do not open a public GitHub issue for a security problem.

Report it through GitHub private vulnerability reporting:

https://github.com/riya-amemiya/digitan/security/advisories/new

If that form is unavailable, email riya-amemiya+github@tokidux.com.

Include a description of the issue, steps to reproduce, affected versions, and
a proof of concept when you have one.

Please wait for a maintainer response before any public disclosure.

## What to report

Report defects in this crate, including a wrong result of an operation, a panic
that the documentation of the crate does not describe, and time or memory that
grows out of proportion on crafted numbers or text.

The arithmetic does not run in constant time. The time of `modpow`, of a
division, or of a comparison depends on the numbers, so the crate is not meant
for secret keys, and that dependence is not a vulnerability.
