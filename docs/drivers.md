# Driver architecture

The Windows message loop sends jobs to a single worker. The worker resolves an exact HID interface against the static registry in `src/drivers/mod.rs`. Zero matches or multiple matches stop dispatch. The MCHOSE driver rechecks the interface after acquiring its receiver lock. It owns command encoding, identity checks, firmware policy, profile decoding and recovery.

The UI reads a normalised state. A revision token preserves the exact source profile for stale-write checks. A scan uses only identification and configuration reads. The independent Windows Raw Input inventory retains unique VID/PID pairs. An ID alone never authorises a configuration write.

## Adding a driver

1. Identify the model and transport with an owner. Collect only consented, redacted data and document protocol sources.
2. Add a module implementing the Driver interface, a distinct revision variant and a narrow interface matcher. Register it with synthetic positive, negative and ambiguous-interface tests.
3. Start with read-only discovery. Reject every unsupported edit in the backend. Add capability-specific UI before exposing settings. Current controls and automatic profile rules assume A7 capabilities.
4. Bind writes to the originating device and revision. Verify firmware, backup, stale state and readback on hardware. Test reconnect, rollback, profile switching and unsupported firmware before enabling writes.

The current registry selects one unambiguous supported device. Simultaneous configurable devices and arbitrary vendor plug-ins are outside this preview.
