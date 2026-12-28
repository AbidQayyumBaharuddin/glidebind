# GlideBind user guide

[Back to GlideBind](../README.md)

## Run

Exit the earlier GlideBind or M-Helper tray first. Extract the package and run GlideBind.exe without elevation. The single executable contains the panel and the background monitor. A second launch toggles the existing panel. Use the tray menu for automatic profiles, startup and Exit. Move the executable to its permanent location before enabling startup.

**Start with Windows** is optional. Right-click the battery percentage in the system tray (check the hidden icons menu) and tick **Start with Windows**. At sign-in, GlideBind starts in the tray with the panel closed. Left-click the icon to open it. Untick the same option to disable startup. If you move the executable, enable startup again from the new location.

Existing appearance settings, automatic profile rules and compatible local backups are shared with the earlier build. If an old startup shortcut is enabled, disable it in the old app before switching builds.

## Tray memory

Closing the panel releases its renderer and disables the window blur. After the first uninterrupted 1.5 seconds hidden with the worker idle, GlideBind asks Windows to trim the process working set once. Reopening cancels the pending request. Later closes leave frequently used pages resident. Windows may need to reload pages on the first reopen, especially under memory pressure.

Compare working set and private bytes separately after several reopenings. The trim affects page residency and does not free committed allocations or impose a RAM limit.

## Compatibility and precautions

Only one A7 V2 Ultra+ has been tested. Configuration requires the stock 3837:100B receiver, interface 02, collection 02, mouse ID 3837:4021 and mouse firmware 5.46.2.4. A shared receiver ID alone is insufficient. Other mouse firmware is read-only when replies are compatible. USB cable configuration, Bluetooth configuration, configuration of other models, docks and firmware updates are unsupported.

Export each profile from M HUB as an independent fallback and close it before editing. Connect only one receiver. Applying settings changes persistent device state. Wait for verification before disconnecting. If the mouse sleeps, wake it and refresh. An unconfirmed operation could have reached the mouse.

## Controls

The title bar has Refresh, Advanced and Hide to tray (×). In Advanced, the back arrow returns to the overview. Hover or tab to an icon for its label. To quit completely, choose Exit from the tray menu.

- Left-click the battery icon for the overview. Selecting a mouse setting applies it immediately. Wait for verification before the next change. Escape, Hide and clicking outside dismiss the panel. Tab, Shift+Tab, Space, Enter and the mouse wheel are supported.
- Stages 1–6 use red, blue, green, yellow, cyan and purple. Hover for the LED label. Selecting a stage affects both wired and wireless stage fields. Polling values represent requested settings, not measured throughput.
- Side buttons support A–Z and F1–F12 with Ctrl, Alt and Shift. Reset restores the factory action. Macro assignments are protected.
- Advanced contains Windows, Light and Dark themes, Windows or custom accent, performance mode, lift-off, active DPI adjustments, sleep, debounce, backup, restore and diagnostics. Transparency follows Windows settings with a solid fallback.
- An optional application rule selects one of three onboard profiles when an executable gains focus. The previous profile is restored when leaving mapped apps if the receiver responds. Verify the active profile after interrupted switches.
- Choose a percentage source under **Devices → Tray battery**. The default is the A7. The selection follows the USB VID/PID, including a replacement with the same ID. Changing from a cable to a receiver may require a new selection. Unavailable readings clear the tray number. Rescan to refresh the panel. The tray checks the selected source every five minutes. A warning at 15% or below rearms above 20%. Windows may suppress alerts. The overview refreshes at 1.5-second intervals.

## Devices

Open **Devices** from the overview or offline panel. **Scan again** refreshes the snapshot. Scanning runs locally on demand. No scan data is uploaded. Identical VID/PID pairs appear once and some virtual or Bluetooth interfaces may lack a usable ID.

| Result | Meaning |
| --- | --- |
| Supported | The driver verified a known mouse, receiver interface, firmware and readable profile. |
| Read only | A catalogue ID matched or firmware is outside the write allowlist. No settings changes. |
| Unverified | A vendor or receiver matched but the model could not be identified. Wake it, check for duplicate receivers and scan again. |
| Unsupported | No driver recognises this mouse ID. |
| Scan failed | Windows could not return the device list. Retry after plugging devices in. |

See the [compatibility list](compatibility.md) for IDs and read-only data. A scan does not modify profiles. Diagnostics are a separate preview. Review identifiers before sharing anything.

## DPI editor

Open **DPI**. The count controls how many values the physical DPI button cycles through. Reducing the count can move the active stage to the last enabled level. Increasing it reuses stored values. Configure uninitialised levels in M HUB first.

Click a track to set a value between 200 and 42,000 DPI. Use + and − for exact 50 DPI steps. Selecting a stage and changing its value are separate operations. The editor changes both axes together. Use M HUB for independent X/Y or factory defaults.

## Recovery

Use Advanced → Back up for each active onboard slot separately. Before changing settings the app verifies a local rollback snapshot. Identical automatic snapshots can be reused. Backups are kept in %LOCALAPPDATA%\GlideBind\Backups. Manual snapshots begin with Saved, automatic snapshots with Auto. P1, P2 and P3 identify slots.

To recover, select the original slot, open Advanced → Restore, choose your own .gbak file and confirm. The app reads back all 63 configuration bytes. If a write cannot be verified, inspect the actual state with Refresh and recover from an earlier snapshot if necessary. No automatic deletion or blind rollback is performed.

Windows DPAPI protects files under the current account. The receiver path and firmware must match. Moving USB ports, changing Windows accounts or updating firmware may invalidate a snapshot. The path is not a physical serial number. These snapshots exclude inactive slots, macro contents, firmware and Windows preferences. Use M HUB for its own export format.

## Privacy

The app does not send telemetry or upload diagnostics. The local diagnostic preview includes Windows mouse VID/PID pairs and, if available, firmware and limited configuration metadata. Review it before saving or sharing. Do not post backups, mappings, full paths or serial numbers. Application rules store local executable paths in the current user's GlideBind registry key.

## Design

The native Windows message loop owns the user interface. A serial worker handles HID I/O and snapshots. The renderer draws a premultiplied GDI+ surface over the Windows acrylic backdrop. A foreground event hook runs only when rules exist.
