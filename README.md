![GlideBind — Mouse controls, one click away. A7 V2 Ultra+ overview and a tray icon showing 82 percent.](docs/images/glidebind.png)

# GlideBind

**Windows 11 x64 · Rust · Public alpha · [AGPL-3.0-only](LICENSE)**

Check your battery, switch profiles and tune your **MCHOSE A7 V2 Ultra+** from the Windows system tray. GlideBind runs as one native executable. Open the panel when you need it and press **Esc** to put it away.

[Download v0.8.1-alpha for Windows x64](https://github.com/AbidQayyumBaharuddin/glidebind/releases/tag/v0.8.1-alpha) · [Hardware compatibility](docs/compatibility.md)

[Help test a mouse](#help-test-a-mouse) · [Get started](#get-started) · [Controls](#controls) · [Backups and recovery](docs/guide.md#recovery) · [Build](#build) · [Testing](TESTING.md)

## Current limitations

**Only one mouse has been tested for configuration.** GlideBind verified the MCHOSE A7 V2 Ultra+ with its stock 2.4 GHz receiver and mouse firmware **5.46.2.4**. **A single click writes the selected setting to the mouse.** Export your profiles in M HUB before changing settings.

| Area | What to expect in v0.8.1-alpha |
| --- | --- |
| Other mice | Selected MCHOSE models have read-only detection. All non-A7 vendor readings are experimental and have only been tested with simulated responses. Battery, DPI or polling rate may be missing or incorrect. |
| Connections | No configuration over Bluetooth or a USB cable. Dock controls and firmware updates are unsupported. Shared receivers can hide the paired model. |
| Windows | The x64 executable is unsigned. Windows SmartScreen may warn on launch. Release packages are checked on Windows Server 2022. Independent testing on a fresh Windows 11 desktop is still pending. |
| Recovery | Backups depend on the Windows account, receiver path and firmware. Keep separate M HUB exports. |

## Help test a mouse

**New in v0.8.1-alpha** — Repeated sign-in launches leave the panel alone. DPI edits must start and end on the track. GlideBind retries a timed-out A7 pre-write read once without repeating a settings write.

**Experimental readers** provide battery queries for selected Pulsar, Endgame Gear, ZOWIE, Finalmouse and HyperX devices. Check **Devices → Scan again** for available DPI and polling-rate readings. ZOWIE and some HyperX models are battery-only. A **~** marks a voltage estimate. The tray shows a number without this marker. [Check coverage by connection](docs/compatibility.md#fps-mouse-discovery).

Have a mouse to test? A missing device is useful evidence too. Choose **Issues → New issue** and use one report per model and connection.

| What you checked | Where to report |
| --- | --- |
| Whether GlideBind finds and names your mouse, including missing or incorrect matches | [Mouse compatibility report](https://github.com/AbidQayyumBaharuddin/glidebind/issues/new?template=compatibility.yml) |
| Whether the readings agree with your vendor app, including partial results | [Read-only test results](https://github.com/AbidQayyumBaharuddin/glidebind/issues/new?template=validation.yml) |

1. Use the official prerelease or [build locally](#build). Keep the mouse awake and use one connection throughout. Leave settings and profiles unchanged.
2. For a readings check, note the battery, active DPI and configured polling rate in the vendor app. Close that app before opening GlideBind.
3. Open **Devices** and select **Scan again**. Record the mouse row, including its status. Use the row for the mouse you are testing. Repeat the scan once. Stay on Devices. Avoid mouse controls, restore and automatic profile rules.
4. Report each pair in vendor / GlideBind order, for example **1600 / 1600 DPI**. Mark missing values **unavailable** and skipped checks **untested**. A rate in Hz is the configured value, not measured throughput.

**Protect your privacy.** Issues are public. Share only the relevant short VID/PID if available. Omit serials, paths, personal details, screenshots, logs, profile exports and backups. [Report security concerns privately](SECURITY.md).

A matching reading helps validate that specific model, firmware and connection. It does not unlock settings changes. [See model coverage and limits](docs/compatibility.md).

## Get started

**Check your hardware first.** Only one A7 V2 Ultra+ has been tested, using its stock 2.4 GHz receiver and mouse firmware 5.46.2.4. Other models are limited to detection or experimental read-only queries. Bluetooth configuration, wired configuration, docks and firmware updates remain unsupported. [See the exact compatibility checks](docs/guide.md#compatibility-and-precautions).

1. Export each onboard profile from M HUB as a fallback. Close M HUB and any earlier GlideBind or M-Helper instance.
2. Use the matching v0.8.1-alpha ZIP and checksum for these features. Compare the SHA-256 hash with the checksum before extracting the ZIP. You can also [build locally](#build). Put the folder where you intend to keep it.
3. Run `GlideBind.exe` without administrator privileges. Wake the mouse and open **Devices** to check compatibility. For A7 configuration, connect just one A7 receiver.
4. On a supported A7, choose **Advanced → Back up** for each profile you use. **Settings take effect immediately.** Wait for verification before making another change or disconnecting.

## Controls

[View the full panel](docs/images/overview.png)

<img src="docs/images/battery.png" width="32" alt="82 percent battery" align="left">

Hover or tab to a setting for a hint in the status line. Use **DPI**, **Buttons** and **Devices** for the three detail views.

**Choose the battery shown in the tray.** Open **Devices → Tray battery** after a scan returns another percentage. The selected receiver or cable ID is saved locally. The A7 remains the only settings target. Identical IDs cannot be selected separately.

<img src="docs/images/multi.png" width="390" alt="Simulated battery source selection with a SteelSeries mouse selected">

**Start with Windows** is optional. Right-click the battery percentage in the system tray (check the hidden icons menu) and tick **Start with Windows**. At sign-in, GlideBind starts in the tray with the panel closed. Left-click the icon to open it. Untick the same option to disable startup. If you move the executable, enable startup again from the new location.

**The tray number is the battery percentage.** Left-click to open the panel. Right-click for automatic profiles, startup and Exit. The tray checks every five minutes and warns at 15% or below. Windows may suppress notifications.

| In the overview | What you can do |
| --- | --- |
| Title bar | Refresh the receiver, open Advanced with the gear or hide with ×. Hover or tab to see each label. |
| Onboard profile | Switch between three slots. Assign a profile to an app from the tray menu. GlideBind tries to restore the previous slot when you leave that app. |
| Sensitivity | Match the LED to red, blue, green, yellow, cyan or purple in level order. Selecting a stage changes both wired and wireless stage fields. |
| Wireless polling | Select a requested rate. The displayed value does not measure receiver throughput. |
| Sensor | Toggle motion sync, angle snapping and ripple control. |

### Check compatibility

Open **Devices** to scan locally. The scanner recognises selected IDs from the compatibility list. It shows Windows button counts and horizontal scroll support when reported. Experimental Logitech HID++ and Razer readers show battery, active DPI and polling rate when available. Select **Scan again** to refresh. These readings are simulated in the image below and await hardware validation. Shared receivers may hide a model. Only a registered driver can verify a receiver and mouse. Unrecognised devices receive no vendor commands. The A7 V2 Ultra+ remains the only configurable model.

<img src="docs/images/scanner.png" width="390" alt="Local scanner with a supported A7 and simulated read-only Logitech, Razer and MCHOSE devices">

[Model list and limits](docs/compatibility.md) · [Scan results and privacy](docs/guide.md#devices) · [Driver architecture](docs/drivers.md)

### Edit DPI levels

Select **DPI** in the bottom row. Choose how many levels the mouse button cycles through. Click a track to set a value or adjust it by 50 DPI with the minus and plus buttons. The first two thirds of each track cover 200–4,200 DPI for finer control. Click a numbered dot to select that level. Reducing the level count moves any higher active level to the last remaining one.

<img src="docs/images/dpi.png" width="390" alt="Six numbered DPI levels with LED colours, sensitivity tracks and fine adjustment buttons">

### Inside the panel

<table>
<tr><th width="50%">Advanced</th><th width="50%">Side buttons</th></tr>
<tr><td valign="top">
<img src="docs/images/advanced.png" alt="Light theme with a blue accent, recovery tools, performance mode, lift-off, DPI, sleep and debounce settings" width="100%">
</td><td valign="top">
<img src="docs/images/bindings.png" alt="Dark theme showing Forward and Back assignments, modifiers and key choices" width="100%">

**Forward and Back** can each use a letter or F1–F12 with Ctrl, Shift or Alt. Reset restores the factory action. Existing macros are protected.

**Appearance** follows Windows by default. Choose Light or Dark and a custom accent in Advanced. Windows transparency settings control the acrylic backdrop.

Under **Accent colour**, select **Custom** to preview 24 swatches or drag the RGB sliders. Tab to a slider and use the arrow keys for precise adjustments. Choose **Use colour** to save, **Cancel** or **Esc** to discard, or **Windows** to follow the system accent.

![Accent picker in dark and light mode](docs/images/picker.png)

**Recovery** saves an encrypted snapshot of the active slot. Restore checks the receiver and firmware, then verifies all 63 configuration bytes after writing.
</td></tr>
</table>

*The panels and tray number were rendered with GlideBind’s own drawing code using sample data and solid backgrounds. The gold [GlideBind logo](docs/images/logo.svg) identifies the app in Windows. The tray icon shows the battery percentage.*

## Privacy and recovery

GlideBind sends no telemetry. Diagnostics show a local preview before saving. Review it before sharing and keep backups, rules and device paths private. Backups depend on your Windows account, receiver path and firmware. Keep your M HUB exports too.

[User guide](docs/guide.md) · [Report a security concern](SECURITY.md) · [Contribute](CONTRIBUTING.md)

## Build

Install stable Rust for `x86_64-pc-windows-msvc`, Visual Studio C++ Build Tools and the Windows SDK. Run these commands from the repository root.

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release
```

Find the executable in `target/x86_64-pc-windows-msvc/release/`. The test suite runs without a mouse. See [validation and hardware limits](TESTING.md) and the [changelog](CHANGELOG.md).

## Credits and license

[OpenMouse protocol notes](https://github.com/OpenMouse-Project/mouse-protocol/blob/main/docs/mchose-protocol.md) informed the independent implementation. OpenMouse is AGPL-3.0 licensed. [G-Helper](https://github.com/seerge/g-helper) inspired the workflow. Developed with AI assistance. This is an independent project without manufacturer endorsement. Trademarks belong to their owners.

GNU Affero General Public License version 3 only. See [LICENSE](LICENSE). No warranty. Supply matching source, license and notices with binary distributions.
