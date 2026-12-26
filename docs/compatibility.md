# Read-only detection

Open **Devices** and select **Scan again**. All entries below are experimental. Only the separately verified stock A7 V2 Ultra+ receiver path can change settings.

| Vendor | Models or variants in the ID catalogue |
| --- | --- |
| MCHOSE | A7 V2 Pro, Pro+, Ultra and Ultra+ · L7 Pro+, Ultra and Ultra+ · A5 V3 Pro and Ultra+ including 3955 · K7 V2 Pro+ and Ultra+ · A7 V3 and V3 Ultra+ · K5 Pro and Ultra · R7 Ultra · V7 · G3 V3 |
| Logitech | G305 · G502 HERO, Wireless and X Plus · G PRO Wireless · PRO X Superlight |
| Razer | Viper Ultimate, V2 Pro, V3 HyperSpeed and V3 Pro · DeathAdder V3, V3 HyperSpeed, V3 Pro and V4 Pro |
| SteelSeries | Aerox 3, 5 and 9 families · Prime, Prime+, Prime Mini · Rival 3, Rival 5 · Sensei Ten |
| ATK | Zero · A9 series and Fire X receivers · shared ATK / VXE 1K and NK receivers |
| VXE / VGN | R1 series, including shared receiver IDs · VGN / VXE 4K receiver |
| Attack Shark | X3 and G3 Pro cable IDs · shared Beken receiver family |

### FPS mouse discovery (development build)

These 47 additional USB IDs use **Windows inventory only**. The scanner can show an ID match, button count and horizontal wheel support. Battery, DPI, polling and configuration are unavailable for these entries. None has been physically verified here. The v0.6.1-alpha download predates this expansion.

A shared receiver can appear while the mouse is asleep or absent. For example, 1D57:FA60 can appear with an Attack Shark X3, G3 Pro or unrelated mouse. Report the model printed on the mouse and test its cable and receiver separately. Never infer the paired model or actual polling rate from a receiver label.

The [catalogue](../src/drivers/catalog.rs) maps 92 VID/PID pairs. Several IDs can describe the same model. A name indicates an ID match only. Windows may expose a shared receiver instead of the paired mouse, especially with wireless devices. Where possible, try a direct USB data connection and rescan.

Windows Raw Input supplies mouse IDs, button counts and horizontal wheel flags. These describe the logical interface and can differ from the physical controls. Matching IDs are combined. The scanner retains the maximum button count and any positive wheel flag. On each explicit scan, selected Logitech and Razer devices can also report battery, current DPI (X/Y when different) and polling rate. Missing fields are omitted. **Readings unavailable** means no validated readings arrived. Wake the mouse and rescan. Busy drivers, multiple identical interfaces and unsupported Windows report layouts can prevent access.

- Logitech HID++ 2.0 uses long reports on a vendor collection. Eight additional LIGHTSPEED receiver IDs are recognised. Only slot 1 is queried, and its type must be mouse. A receiver name does not identify the paired model. Battery may be a charge band or millivolts when percentage is unavailable.
- Razer uses getter commands on a vendor collection exposing 91-byte Windows feature reports. Battery readings are skipped on the wired DeathAdder V3. Devices requiring a different USB transport stay detection-only.
- Both protocols require sending a request to receive a response. No settings commands, profile changes, remapping or background polling are enabled for these devices. The example scanner image uses simulated values.

Protocol references include [Solaar](https://github.com/pwr-Solaar/Solaar/blob/master/lib/logitech_receiver/hidpp20.py), [receiver IDs](https://github.com/pwr-Solaar/Solaar/blob/master/lib/logitech_receiver/base_usb.py), [libratbag](https://github.com/libratbag/libratbag/blob/master/src/hidpp20.c), [OpenRazer mouse handling](https://github.com/openrazer/openrazer/blob/master/driver/razermouse_driver.c) and [report definitions](https://github.com/openrazer/openrazer/blob/master/driver/razerchromacommon.c).

On the shared MCHOSE 3837:100B receiver the V2 identity request can also return a recognised paired mouse, firmware and charge. This is a read request on the configuration interface. A failed or unexpected response never grants write access. Direct MCHOSE ID matches use Windows data only. Read-only entries do not control the tray number or automatic profiles.

## Evidence

- [Rivalcfg](https://github.com/flozz/rivalcfg) and [SteelSeries device records](https://github.com/Ven0m0/steelseriesgg-rs/blob/main/docs/development/devices.md) for SteelSeries variants.
- [BatteryTray](https://github.com/qu1ncky/BatteryTray/blob/main/docs/en/devices.md), [wireless device monitor](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor), [Fire X hardware report](https://github.com/HeyOkay/HaloBattery/issues/247) and [ATK 1K observations](https://github.com/crastinator/atk-mouse-udev-fix) for ATK, VXE and shared receivers.
- [VXE R1 receiver](https://github.com/azaek/hrtz/blob/main/docs/PROTOCOL.md) and [VGN 4K observations](https://github.com/NasirA1991/atk-control/blob/main/docs/PROTOCOL.md).
- [X3 transport records](https://github.com/prodmutant/Attack-Shark-X3/blob/main/docs/PROTOCOL.md) and [shared receiver report](https://github.com/HeyOkay/HaloBattery/issues/228) for Attack Shark.

- [OpenMouse MCHOSE protocol notes](https://github.com/OpenMouse-Project/mouse-protocol/blob/main/docs/mchose-protocol.md) for model IDs and V2 identity fields.
- [OpenRazer device list](https://openrazer.github.io/) for Razer product IDs.
- libratbag device records for [G305](https://github.com/libratbag/libratbag/blob/master/data/devices/logitech-g305.device), [G502 HERO](https://github.com/libratbag/libratbag/blob/master/data/devices/logitech-g502-hero.device), [G502 Wireless](https://github.com/libratbag/libratbag/blob/master/data/devices/logitech-g502-hero-wireless.device), [G502 X Plus](https://github.com/libratbag/libratbag/blob/master/data/devices/logitech-g502-x-plus.device), [G PRO Wireless](https://github.com/libratbag/libratbag/blob/master/data/devices/logitech-g-pro-wireless.device) and [PRO X Superlight](https://github.com/libratbag/libratbag/blob/master/data/devices/logitech-g-pro-x-wireless-superlight.device).

Only the A7 V2 Ultra+ has been physically tested here. To report a mismatch, share the model, connection type and relevant VID/PID only. Omit serials, paths and exported profiles.
