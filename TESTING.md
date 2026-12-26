# Rust validation

Automated tests use synthetic profiles only. Run cargo test --locked on Windows for bounds, field preservation, keyboard encoding, read-only controls, accent conversion, layout, battery thresholds, diagnostic ID filtering and DPAPI recovery failures.

Local hardware checks exercised one A7 V2 Ultra+ through its 2.4 GHz receiver. The Rust transport verified an earlier encrypted snapshot, applied temporary edits and returned the active profile configuration to its original 63 bytes after each case. The cases included stage selection, polling, DPI, debounce, sleep, three processing toggles, performance mode, lift-off, two side buttons and switching to the other two slots. Readback does not establish measured sensor performance, emitted key events or polling frequency.

Before a public release, repeat with additional users, independent Windows accounts and a signing workflow. Test cold sign-in, sleep, reconnect, real battery discharge and notification delivery. Never commit personal configuration, backups, machine paths, diagnostic exports or raw hardware traffic.
