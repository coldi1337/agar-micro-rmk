# Agar Micro BLE · RMK + Vial

**[Download the firmware ZIP](https://github.com/coldi1337/agar-micro-rmk/releases/latest/download/Agar-Micro-RMK.zip)** · [UF2 only](https://github.com/coldi1337/agar-micro-rmk/releases/latest/download/Agar-Micro-RMK.uf2) · [Vial layout](https://github.com/coldi1337/agar-micro-rmk/releases/latest/download/Agar-Micro.vil) · [Release notes](https://github.com/coldi1337/agar-micro-rmk/releases/latest)

Unofficial firmware for the **42-key KBDfans Agar Micro BLE** with the Klink nRF52840 controller. Remap four layers over USB with [Vial](https://get.vial.today/), switch between three Bluetooth hosts, and check the battery or selected profile with the status LED.

**First installation?** Extract the ZIP and open `START-HERE.txt`. The ZIP includes the firmware, Vial layout, key guide and checksums. [Check your board before flashing](#before-flashing). The firmware already contains the four layers.

![Layer 3 in Vial, including USB, Bluetooth profiles and the two LED buttons](docs/vial-layer-3.png)

*Layer 3 in the [Vial keymap editor](https://github.com/vial-kb/vial-gui), rendered offline from the release layout. Hold ≡ below Enter to use these keys.*

## What changed

We read the four layers and physical layout from the original ZMK keyboard, mapped the two 74HC595 shift registers to a 4 × 12 matrix, and generated both the RMK keymap and the Vial layout from the same data. The port adds power-off and LED queries on three previously transparent keys. The [step-by-step guide](docs/porting.md) covers the wiring, memory map, layout conversion, build, recovery and hardware checks.

## Before flashing

Use this build only with **KLINK-BOOT**, board ID **nRF52840-Klink-v1.0** and SoftDevice **S140 6.1.1**. Confirm these values in `INFO_UF2.TXT`. Save your layout and get a matching [stock firmware image](https://github.com/openkbd/zmk-config-agar-micro-ble/releases/tag/fw_261112) first. Be prepared to pair your Bluetooth devices again.

1. Extract the [firmware ZIP](https://github.com/coldi1337/agar-micro-rmk/releases/latest/download/Agar-Micro-RMK.zip). On Linux, run `sha256sum -c SHA256SUMS` in the extracted folder to verify the UF2 and Vial files.
2. Hold **Tab** and the **left B** for at least three seconds, then release both. For [hardware recovery](https://github.com/openkbd/openkbd.github.io/blob/master/zmk/bootloader/README.md), disconnect USB, switch the battery off, hold Esc while connecting USB and release Esc when the LED pulses green.
3. Copy **only the UF2** to KLINK-BOOT. Start promptly as the drive disappears after about 30 seconds. If the window is almost over, enter the bootloader again first.
4. After the keyboard restarts, turn the battery back on. Open Vial over USB. Hold Esc and Backspace together if prompted to unlock. The default layout is built in. Loading the Vial file also replaces macros, combos and their timing.

To restore ZMK, repeat the same process with the matching stock UF2. The public release contains no device backups.

## Keys

**≡** is the black key directly below Enter. Tap it for Right or hold it for layer 3. Hold the left spacebar for layer 1 and Tab for layer 2.

| Hold | Tap | Result |
|---|---|---|
| ≡ | H | Prefer USB |
| ≡ | J / K / L | Select Bluetooth profile 1 / 2 / 3 |
| ≡ | Left B next to V | Measure battery voltage and flash the estimated charge |
| ≡ | Right B next to N | Flash the selected Bluetooth profile |
| ≡ | Esc for one second | Power off on battery. Wake with F |
| Tab | Left B | Restart. Hold B for three seconds for the bootloader |

**Holding J, K or L for three seconds with ≡ clears that profile's pairing.** Use a different host for each profile. Press Q and Backspace together in an empty editor to type the version macro.

## LED signals

| Flashes | Battery | Bluetooth profile |
|---|---|---|
| 1 | Red · 0–25% | Yellow · 1 |
| 2 | Yellow · 26–50% | Cyan · 2 |
| 3 | Cyan · 51–75% | Magenta · 3 |
| 4 | Green · 76–100% | — |

A single white battery flash indicates an unavailable reading. The charge estimate is voltage based and can read high while charging. The profile query leaves the preferred transport unchanged.

![Agar Micro shortcuts for USB, Bluetooth, LED signals and restart](docs/key-guide.svg)

## Testing and limitations

USB, Vial, all four layers and both LED queries were checked on one Agar Micro BLE. All three profiles were tested with separate hosts on v0.3.0. Profile 1 reconnected after updating to v0.4.0. Initial Linux pairing took several attempts. Long-term battery life, wake after 30 minutes idle on battery, and reconnect after extended sleep still need testing.

On Linux, use `python3 verify.py --status` with USB connected and access to the Vial hidraw interface. Run `python3 verify.py` for a comparison against the supplied layout before remapping keys.

## Build from source

Use stable Rust with rustfmt, Python 3.11+, Git, ARM GNU binutils, arm-none-eabi-gcc with Newlib, and libclang with ARM headers. The release was built on Linux. If bindgen cannot find Newlib headers, see the [ARM include paths](docs/porting.md#arm-include-paths).

```sh
rustup target add thumbv7em-none-eabihf
sh prepare.sh
python3 convert.py
cargo fmt --check
rustc --edition=2024 --test src/policy.rs -o target-policy-tests
./target-policy-tests
cargo build --release --locked
python3 package.py
```

`prepare.sh` fetches the [pinned RMK source](https://github.com/rmk-rs/rmk/tree/89080eef6b0cd905d9cee2051d0f9ca1ff5e73e9) and applies `agar.patch`. Set `RMK_SOURCE` to an existing RMK Git checkout for a local copy. The patch exposes transport and profile selection to the board code. `convert.py` regenerates the keymap, Vial definition and layout from the two ZMK Studio JSON files. `package.py` checks the image and writes `Agar-Micro-RMK.uf2`. Different toolchains may produce different checksums.

## Credits and licensing

Based on [RMK](https://github.com/rmk-rs/rmk), the [OpenKBD matrix definition](https://github.com/openkbd/zmk-config-agar-micro-ble/tree/main/config/boards/shields/klink_kbd) and the [Klink board description](https://github.com/yangdigi/zmk-keyboards-klink/blob/main/boards/arm/klink/klink.dts).

The project source uses [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE). The firmware also includes Nordic controller libraries for Nordic chips. See [Nordic's terms](licenses/Nordic-5-Clause.txt) and the [ARM attribution](licenses/ARM-BSD-3-Clause.txt).
