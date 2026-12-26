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
| Lamzu / Pulsar | Atlantis and Thorn family · X2 V2 family |
| Endgame Gear / ZOWIE | XM2we, OP1w 4K, XM2w 4K, their v2 variants and the 4K receiver · EC-CW, U2 and DW |
| Finalmouse / HyperX | UltralightX and Starlight X · Pulsefire Haste, Haste 2 variants and Dart |

### FPS mouse discovery

The v0.8.0-alpha readers are experimental. Only the A7 has been physically tested in GlideBind. The following entries have no settings controls.

| Family | What the scanner can read |
| --- | --- |
| SteelSeries | Battery on selected Aerox and Prime wireless variants and Rival 3 Wireless receivers. Configured rate on wired Aerox 3, Aerox 5, Rival 5 and Rival 3 Gen 2 IDs. No DPI readback. |
| ATK / VXE / VGN | Battery on matching CompX or BitMouse collections, including selected Zero, A9, Fire X, R1 and Dragonfly interfaces. |
| Attack Shark | Waits for two matching passive reports on FA60 or FA65. Known codes identify X3 variants, X11, X11 SE, X8 Pro, V3 Pro, G3 Pro, X1 or the X6/R1 family. External power can suppress the percentage. Cable IDs remain detection-only. |
| Lamzu | Experimental CompX battery reader on selected Atlantis / Thorn IDs. |
| Pulsar | X2 V2 family F507/F508/F509 on matching Nordic interfaces. Battery, active DPI and polling rate. Shared IDs can obscure the exact model. |
| Endgame Gear | XM2we and OP1w/XM2w 4K families. Battery, active DPI and polling rate. The 4K reader requires the bulk feature report for settings. |
| ZOWIE | EC-CW cable or receiver battery. U2 and DW receiver voltage converted to an estimate. No verified DPI or rate query. |
| Finalmouse | UltralightX and Starlight X receivers. Battery, DPI and rate when returned in the status burst. Voltage estimates are used when charge is missing. |
| HyperX | Pulsefire Haste Wireless and Haste 2 Wireless battery, DPI and rate on supported report layouts. Haste 2 Core, Haste 2 Mini and Dart have battery queries only. |

A **~** before a percentage in Devices indicates an estimate derived from voltage. The numeric tray icon omits the marker. Estimates can vary with charging, temperature and wear. Compare in Devices before reporting a discrepancy. On 4K Endgame Gear mice the manual settings query reads a configuration report into memory. Only the values for display are retained. Tray refreshes skip separate settings queries on the five new families.

Scans may take several seconds. Busy, ambiguous or mismatched interfaces can yield no reading. A reported percentage can be stale on a sleeping receiver. The selected tray ID is polled at five-minute intervals. Only a numeric percentage is eligible. No serial numbers are saved.

A shared receiver can appear while the mouse is asleep or absent. For example, 1D57:FA60 can appear with an Attack Shark X3, G3 Pro or unrelated mouse. Report the model printed on the mouse and test its cable and receiver separately. Never infer the paired model or actual polling rate from a receiver label.

The [catalogue](../src/drivers/catalog.rs) maps 124 VID/PID pairs. Several IDs can describe the same model. A name indicates an ID match only. Windows may expose a shared receiver instead of the paired mouse, especially with wireless devices. Where possible, try a direct USB data connection and rescan.

Windows Raw Input supplies mouse IDs, button counts and horizontal wheel flags. These describe the logical interface and can differ from the physical controls. Matching IDs are combined. The scanner retains the maximum button count and any positive wheel flag. On each explicit scan, selected Logitech and Razer devices can also report battery, current DPI (X/Y when different) and polling rate. Missing fields are omitted. **Readings unavailable** means no validated readings arrived. Wake the mouse and rescan. Busy drivers, multiple identical interfaces and unsupported Windows report layouts can prevent access.

- Logitech HID++ 2.0 uses long reports on a vendor collection. Eight additional LIGHTSPEED receiver IDs are recognised. Only slot 1 is queried, and its type must be mouse. A receiver name does not identify the paired model. Battery may be a charge band or millivolts when percentage is unavailable.
- Razer uses getter commands on a vendor collection exposing 91-byte Windows feature reports. Battery readings are skipped on the wired DeathAdder V3. Devices requiring a different USB transport stay detection-only.
- Both protocols require sending a request to receive a response. No settings commands, profile changes, or remapping are enabled for these devices. The example scanner image uses simulated values.

Protocol references include [Solaar](https://github.com/pwr-Solaar/Solaar/blob/master/lib/logitech_receiver/hidpp20.py), [receiver IDs](https://github.com/pwr-Solaar/Solaar/blob/master/lib/logitech_receiver/base_usb.py), [libratbag](https://github.com/libratbag/libratbag/blob/master/src/hidpp20.c), [OpenRazer mouse handling](https://github.com/openrazer/openrazer/blob/master/driver/razermouse_driver.c) and [report definitions](https://github.com/openrazer/openrazer/blob/master/driver/razerchromacommon.c).

On the shared MCHOSE 3837:100B receiver the V2 identity request can also return a recognised paired mouse, firmware and charge. This is a read request on the configuration interface. A failed or unexpected response never grants write access. Direct MCHOSE ID matches use Windows data only. Automatic profiles remain A7-only.

## Evidence

- [Pulsar report layout](https://github.com/OpenMouse-Project/mouse-protocol/blob/main/src/pulsar/index.ts), [XM2we](https://github.com/OpenMouse-Project/mouse-protocol/blob/main/src/endgame-gear/wireless.ts) and [4K report definitions](https://github.com/johanneszab/vole/blob/master/src/vole/protocol.h).
- [ZOWIE transport and voltage thresholds](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor/blob/main/src/drivers/zowie.cpp), [Finalmouse status codes](https://github.com/OpenMouse-Project/mouse-protocol/blob/main/src/finalmouse/index.ts) and [battery calibration](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor/blob/main/src/drivers/finalmouse.cpp).
- [Pulsefire Haste reports](https://github.com/evan-razzaque/open-pulsefire-haste/tree/main/protocol), [Haste 2 live settings](https://github.com/OpenMouse-Project/mouse-protocol/blob/main/src/hyperx/universal.ts) and [HyperX battery reports](https://github.com/qu1ncky/BatteryTray/blob/main/src/providers/devices/hyperx.rs).

- [SteelSeries rate query](https://github.com/Ven0m0/steelseriesgg-rs/blob/main/src/devices/mice/modern.rs) and [battery formats](https://github.com/qu1ncky/BatteryTray/blob/main/src/providers/steelseries.rs).
- [CompX interfaces](https://github.com/qu1ncky/BatteryTray/blob/main/src/providers/oem_mouse.rs), [BitMouse](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor/blob/main/src/drivers/atk_bitmouse.cpp) and [passive receiver codes](https://github.com/qu1ncky/BatteryTray/blob/main/src/providers/xenta.rs).
- [HyperX IDs](https://github.com/qu1ncky/BatteryTray/blob/main/src/providers/devices/hyperx.rs) and [Endgame Gear, Finalmouse and ZOWIE driver tables](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor/tree/main/src/drivers).

- [Rivalcfg](https://github.com/flozz/rivalcfg) and [SteelSeries device records](https://github.com/Ven0m0/steelseriesgg-rs/blob/main/docs/development/devices.md) for SteelSeries variants.
- [BatteryTray](https://github.com/qu1ncky/BatteryTray/blob/main/docs/en/devices.md), [wireless device monitor](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor), [Fire X hardware report](https://github.com/HeyOkay/HaloBattery/issues/247) and [ATK 1K observations](https://github.com/crastinator/atk-mouse-udev-fix) for ATK, VXE and shared receivers.
- [VXE R1 receiver](https://github.com/azaek/hrtz/blob/main/docs/PROTOCOL.md) and [VGN 4K observations](https://github.com/NasirA1991/atk-control/blob/main/docs/PROTOCOL.md).
- [X3 transport records](https://github.com/prodmutant/Attack-Shark-X3/blob/main/docs/PROTOCOL.md) and [shared receiver report](https://github.com/HeyOkay/HaloBattery/issues/228) for Attack Shark.

- [OpenMouse MCHOSE protocol notes](https://github.com/OpenMouse-Project/mouse-protocol/blob/main/docs/mchose-protocol.md) for model IDs and V2 identity fields.
- [OpenRazer device list](https://openrazer.github.io/) for Razer product IDs.
- libratbag device records for [G305](https://github.com/libratbag/libratbag/blob/master/data/devices/logitech-g305.device), [G502 HERO](https://github.com/libratbag/libratbag/blob/master/data/devices/logitech-g502-hero.device), [G502 Wireless](https://github.com/libratbag/libratbag/blob/master/data/devices/logitech-g502-hero-wireless.device), [G502 X Plus](https://github.com/libratbag/libratbag/blob/master/data/devices/logitech-g502-x-plus.device), [G PRO Wireless](https://github.com/libratbag/libratbag/blob/master/data/devices/logitech-g-pro-wireless.device) and [PRO X Superlight](https://github.com/libratbag/libratbag/blob/master/data/devices/logitech-g-pro-x-wireless-superlight.device).

Only the A7 V2 Ultra+ has been physically tested here. To report a mismatch, share the model, connection type and relevant VID/PID only. Omit serials, paths and exported profiles.
