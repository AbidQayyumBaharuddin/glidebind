# 0.8.1-alpha

- Keep the panel closed at sign-in even when Windows launches GlideBind twice. A duplicate tray launch also leaves an open panel undisturbed.
- Ignore DPI gestures that start or end on the numeric label.
- Retry a missed A7 pre-write read once. Never resend a settings write automatically.

# 0.8.0-alpha

- Apply mouse settings immediately on selection. GlideBind still checks the device revision and verifies the result.
- Added experimental read-only battery queries for selected Pulsar, Endgame Gear, ZOWIE, Finalmouse and HyperX devices. See [connection-specific limits](docs/compatibility.md) for DPI and polling-rate availability.
- Added four direct USB IDs for OP1w and XM2w 4K mice. The catalogue now contains 124 IDs.
- Mark voltage-derived charge estimates in Devices. Scheduled battery refresh skips separate profile queries for these families.

# 0.7.0-alpha

- Select the tray battery under Devices. A percentage from a unique receiver or cable ID is required for external sources. Only the verified A7 can change profiles or settings.
- Expand the catalogue to 120 USB IDs, including Pulsar, Lamzu, Endgame Gear, ZOWIE, Finalmouse and HyperX.
- Add experimental SteelSeries battery and wired polling queries, shared ATK/VXE/VGN readers, Lamzu battery queries and passive Attack Shark model detection. See [coverage](docs/compatibility.md) for limits.

# 0.6.1-alpha

- Pick an accent from 24 swatches or tune RGB with the mouse or arrow keys. Preview the hex value and contrast in light and dark mode before saving.
- Added compatibility and validation forms for read-only hardware testing.
- Verify the packaged build on a separate Windows runner before preparing a draft release.

# 0.6.0-alpha

- Added experimental on-demand Logitech HID++ and Razer readings to Devices. Battery, active DPI and polling rate appear independently when available.
- Recognise eight LIGHTSPEED receiver IDs. All new paths remain read-only and separate from profile management.

# 0.5.1-alpha

- Added 45 read-only hardware ID entries across MCHOSE, Logitech and Razer. Only the verified A7 receiver and firmware allow writes.
- Added Windows-reported button counts and horizontal scrolling, plus identity and battery readout for matching MCHOSE V2 receiver responses.
- Distinguish an unverified vendor or receiver from a supported device.

# 0.5.0-alpha

- Condensed the overview into a profile strip, DPI and polling selectors, sensor tiles and three navigation shortcuts.
- Moved explanations to hover and keyboard focus. Added a local compatibility scan with explicit read-only and unverified states.
- Isolated the A7 transport and profile decoder behind a driver registry. No new mouse model is write-enabled.
- Recheck identity and read back once more after a missing or stale post-write response.

# 0.4.0-alpha.2

- Added a six-level DPI editor, matching LED indicators and brief setting descriptions.
- Fixed physical stage refresh in the editor and limited confirmation mode to Apply and Cancel.
- Added tagged draft prereleases with a Windows archive, matching source and SHA-256 checksum.

# 0.4.0-alpha.1

Rust rewrite for Windows x64. Native single-process tray and acrylic panel, existing registry preferences, DPAPI v1 snapshots and A7 V2 Ultra+ protocol support. Private preview.
