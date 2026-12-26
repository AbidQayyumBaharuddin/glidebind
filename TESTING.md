# Rust validation

Automated tests use synthetic profiles only. Run cargo test --locked on Windows for bounds, field preservation, keyboard encoding, read-only controls, accent conversion, layout, battery thresholds, diagnostic ID filtering and DPAPI recovery failures.

Local hardware checks exercised one A7 V2 Ultra+ through its 2.4 GHz receiver. The Rust transport verified an earlier encrypted snapshot, applied temporary edits and returned the active profile configuration to its original 63 bytes after each case. The cases included stage selection, polling, DPI, debounce, sleep, three processing toggles, performance mode, lift-off, two side buttons and switching to the other two slots. Readback does not establish measured sensor performance, emitted key events or polling frequency.

Before a public release, repeat with additional users, independent Windows accounts and a signing workflow. Test cold sign-in, sleep, reconnect, real battery discharge and notification delivery. Never commit personal configuration, backups, machine paths, diagnostic exports or raw hardware traffic.

## Alpha 2 checks

On a supported receiver the live trials changed one DPI value, lowered the enabled count and separately enabled six levels. Each trial restored a verified local snapshot and checked all 63 configuration bytes. No personal profile is included.

The synthetic tests exercise each stage, invalid edits, count reduction, track conversion and layout bounds. Physical monitor changes, sleep and power loss are separate manual tests. To exercise reconnect, unplug only while idle, verify offline mode, then reconnect and refresh. Never disconnect during a write.

## 0.5.0-alpha

Tested scanner classification, ambiguous and unknown interfaces, read-only controls, scanner actions and non-overlapping overview targets at all six stage counts. On one A7, readback covered DPI, count, stage, polling, all three sensor filters, mode, lift-off, debounce, sleep, both side buttons and switching to both other slots. All 63 original profile bytes were compared after each trial. A stage check initially failed and a later read timed out. With the mouse awake, both alternate stage checks passed. A missing or stale post-write response now gets one identity check and reread without resending the write.

## 0.5.1-alpha

Every catalogue ID was tested for exclusion from the command registry. Synthetic tests cover mixed devices, receiver ambiguity, malformed IDs and V2 identity parsing. On one A7 V2 Ultra+ the scanner returned the expected model, firmware, battery and Windows button information. The receiver identity-only path was checked separately. Fifteen temporary settings trials covered DPI value, count, rate, three filters, mode, lift-off, debounce, sleep, stage, both side buttons and both alternate profile slots. The original 63 bytes were verified after each trial and again against the pre-test backup after restart. Other models remain untested on hardware.

## 0.6.0-alpha

23 tests passed. Synthetic exchanges cover HID++ feature lookup, mouse type, legacy and extended readings, malformed replies, Razer transaction and checksum checks and both rate formats. No Logitech or Razer hardware was available. Validate Windows collection access and compare each reading with the vendor app on the same connection before claiming model support.

The A7 V2 Ultra+ passed all 15 trials described above. One filter trial returned a wake prompt. Restoration was verified before retrying successfully. Four panel cycles passed, and the final profile matched the encrypted backup byte for byte after restart.

## 0.6.1-alpha

The clean-package job uses a separate Windows Server 2022 runner with no checkout. It verifies the archive checksum and contents, starts the extracted executable in tray mode, opens the panel via a second launch, hides and reopens it, and checks graceful exit. This covers the portable package without hardware. Windows 11 shell integration, SmartScreen and sign-in behaviour still need desktop checks.

## 0.7.0-alpha

Synthetic tests cover report boundaries, getter commands, rejection of invalid levels and checksums, differing USB transports, registry exclusion and tray source selection. Only the A7 was available physically. It passed all 15 temporary edit trials with restoration verified after each trial. Four panel cycles passed and a fresh read matched the encrypted snapshot after restart.

For multi-mouse validation, compare percentages to the vendor utility with each device awake. Select a source under Devices, restart and rescan. Disconnect the selected receiver while idle. Its tray reading should clear after a scan or scheduled check. Reconnect, rescan and return to the A7 default. Identical IDs are grouped. No settings writes are needed.

## 0.8.0-alpha

39 automated tests passed. New synthetic cases exercise HID collection routing, Pulsar and XM2we checksums, battery-only polling, HyperX settings reports, Finalmouse status bursts, ZOWIE voltage estimates and Endgame Gear 4K profile decoding. These are simulated replies. None of the five new families was physically available.

On the A7 V2 Ultra+, the scanner and encrypted backup passed, all 15 temporary settings trials were restored byte for byte, and four panel cycles passed. A post-restart read matched the encrypted backup. This local build has not undergone a fresh Windows runner test.

## Immediate-apply follow-up

A local Windows harness sent press and release events through an isolated panel using the A7 receiver. It compared the panel result with an independent device read and restored the original 63 bytes after each trial. The 42 passing cases covered alternate polling presets, all three filters, mode, lift-off, sleep, debounce, level counts, stage selection on both pages, DPI steps and track, both side buttons (reset, letter and modified function key) and both alternate profiles. One stage change timed out on the first attempt. The original state was verified before repeating it successfully. A press starting on the DPI number and ending on the track also left the settings unchanged.

The 42 automated tests run without hardware. They include single-click dispatch, duplicate input during writes, DPI label boundaries and a bounded retry for timed-out reads. Live results verify configuration readback only. They do not measure USB frequency, tracking, sleep timing or emitted shortcuts.
