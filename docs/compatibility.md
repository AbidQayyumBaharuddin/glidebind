# Read-only detection

Open **Devices** and select **Scan again**. All entries below are experimental. Only the separately verified stock A7 V2 Ultra+ receiver path can change settings.

| Vendor | Models or variants in the ID catalogue |
| --- | --- |
| MCHOSE | A7 V2 Pro, Pro+, Ultra and Ultra+ · L7 Pro+, Ultra and Ultra+ · A5 V3 Pro and Ultra+ including 3955 · K7 V2 Pro+ and Ultra+ · A7 V3 and V3 Ultra+ · K5 Pro and Ultra · R7 Ultra · V7 · G3 V3 |
| Logitech | G305 · G502 HERO, Wireless and X Plus · G PRO Wireless · PRO X Superlight |
| Razer | Viper Ultimate, V2 Pro, V3 HyperSpeed and V3 Pro · DeathAdder V3, V3 HyperSpeed, V3 Pro and V4 Pro |

The [catalogue](../src/drivers/catalog.rs) maps 45 VID/PID pairs. Several IDs can describe the same model. A name indicates an ID match only. Windows may expose a shared receiver instead of the paired mouse, especially with wireless devices. Where possible, try a direct USB data connection and rescan.

Windows Raw Input supplies mouse IDs, button counts and horizontal wheel flags. These describe the logical interface and can differ from the physical controls. Matching IDs are combined. The scanner retains the maximum button count and any positive wheel flag. No vendor commands are sent to Logitech or Razer devices. Their battery, firmware, DPI, polling and remapping remain unavailable.

On the shared MCHOSE 3837:100B receiver the V2 identity request can also return a recognised paired mouse, firmware and charge. This is a read request on the configuration interface. A failed or unexpected response never grants write access. Direct ID matches use Windows data only. Read-only entries do not control the tray number or automatic profiles.

## Evidence

- [OpenMouse MCHOSE protocol notes](https://github.com/OpenMouse-Project/mouse-protocol/blob/main/docs/mchose-protocol.md) for model IDs and V2 identity fields.
- [OpenRazer device list](https://openrazer.github.io/) for Razer product IDs.
- libratbag device records for [G305](https://github.com/libratbag/libratbag/blob/master/data/devices/logitech-g305.device), [G502 HERO](https://github.com/libratbag/libratbag/blob/master/data/devices/logitech-g502-hero.device), [G502 Wireless](https://github.com/libratbag/libratbag/blob/master/data/devices/logitech-g502-hero-wireless.device), [G502 X Plus](https://github.com/libratbag/libratbag/blob/master/data/devices/logitech-g502-x-plus.device), [G PRO Wireless](https://github.com/libratbag/libratbag/blob/master/data/devices/logitech-g-pro-wireless.device) and [PRO X Superlight](https://github.com/libratbag/libratbag/blob/master/data/devices/logitech-g-pro-x-wireless-superlight.device).

Only the A7 V2 Ultra+ has been physically tested here. To report a mismatch, share the model, connection type and relevant VID/PID only. Omit serials, paths and exported profiles.
