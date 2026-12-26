# Contributing

Follow the [read-only validation guide](README.md#help-test-a-mouse). Search existing issues for the same model and connection first. Add matching results to an existing report or open the appropriate form. Include the build and firmware when known.

## Reviewing hardware reports

Track detection separately from battery, DPI and polling rate. Record each field as matching, mismatched, unavailable or untested for that firmware and transport. Request a repeat scan for discrepancies. Keep shared receiver results separate from direct USB results. Record reproducible findings in [compatibility notes](docs/compatibility.md) without tester identities or raw logs.

## Adding configuration support

A community report alone never enables writes. Start with read-only identification. Add a separate driver, model and firmware allowlist, synthetic fixtures, negative tests and documented hardware readback and recovery results before enabling writes. Do not widen the A7 matcher or reuse its writes for unrelated devices. Cite protocol research and licensing. Submit changes under AGPL-3.0-only.
