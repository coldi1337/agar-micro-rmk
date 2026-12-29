# Porting the Agar Micro BLE from ZMK to RMK and Vial

[README](../README.md) · [Download v0.4.0 (ZIP)](https://github.com/coldi1337/agar-micro-rmk/releases/download/v0.4.0/Agar-Micro-RMK.zip)

This guide covers the **42-key KBDfans Agar Micro BLE with a Klink nRF52840 controller**. We transferred the four original layers, added USB remapping through Vial and tested three Bluetooth profiles with separate hosts.

To install the prebuilt firmware, follow steps 1 and 2, then skip to [step 6](#6-flash-the-firmware). Steps 3–5 explain the hardware, layout conversion and build.

## 1. Save your layout and prepare for recovery

Before flashing the test keyboard, we read its ZMK configuration over USB. The repository includes two snapshots from ZMK Studio.

| File | Contents |
|---|---|
| [geometry.json](../geometry.json) | Position, size, rotation and pivot point for each of the 42 keys |
| [zmk-original.json](../zmk-original.json) | Four layers of key bindings, parameters and ZMK behavior names |

Save your own layout in ZMK Studio or record each layer before switching. Pay particular attention to the two B keys, both spacebars and the actions you get by holding a key. If you already use Vial, select **File → Save layout** before updating.

The supplied layout reflects our test unit. You can recreate your own changes in Vial after installation. The converter reads the two files above. It does not retrieve the layout from a connected ZMK keyboard.

For recovery, we used [OpenKBD release fw_261112](https://github.com/openkbd/zmk-config-agar-micro-ble/releases/tag/fw_261112). Extract `agar_micro_ble-klink-zmk.uf2` from `firmware-agar_micro_ble_zmk_20261112.zip` and keep it available locally. All 884 application blocks matched the original image on our unit. We verified this match only for that version. Keep device backups private.

## 2. Identify the bootloader

**Tab** is the black key immediately left of A. The **left B** sits next to V and has a circular arrow on its front face. The black key marked **≡** and three dots is directly below Enter.

![Agar Micro keys for connection selection, battery and profile checks, and restart](key-guide.svg)

1. Connect the keyboard over USB. Hold Tab, press and hold the left B for at least three seconds, then release both keys.
2. If the shortcut is unavailable or the firmware fails to start, use [hardware recovery](https://github.com/openkbd/openkbd.github.io/blob/master/zmk/bootloader/README.md). Unplug USB, switch off the battery, hold Esc and reconnect USB. Release Esc when the LED pulses green. The slide switch disconnects the battery. Turn it back on after flashing for charging and wireless use.
3. Open `INFO_UF2.TXT` on the **KLINK-BOOT** drive. Our board reported the following values.

```text
Model: YDKB Klink nRF52840
Board-ID: nRF52840-Klink-v1.0
SoftDevice: S140 6.1.1
```

**Stop if the board ID or SoftDevice version differs.** Use this first bootloader session to check the details. Let the board restart and enter the bootloader again when you are ready to copy the file. The drive stayed available for about 30 seconds in our tests.

## 3. Map the switches and convert the layout

We started from the [RMK nRF52840 example](https://github.com/rmk-rs/rmk/tree/89080eef6b0cd905d9cee2051d0f9ca1ff5e73e9/examples/use_rust/nrf52840_ble). The [Agar matrix](https://github.com/openkbd/zmk-config-agar-micro-ble/tree/main/config/boards/shields/klink_kbd) needs a custom scanner. [src/main.rs](../src/main.rs) configures the pins and [src/matrix.rs](../src/matrix.rs) scans the switches.

| Signal | nRF52840 pins, in order |
|---|---|
| Rows 0–3 with pull-ups | P0.30, P0.31, P0.29, P0.02 |
| Data, clock and latch for the two 74HC595s | P0.28, P1.13, P1.00 |
| Red, green and blue LED channels | P1.11, P1.10, P0.03 |
| Battery voltage input | P0.05 |

The scanner shifts 16 bits into the registers, most significant bit first. Outputs 0–5 and 8–13 drive the columns. The scanner pulls one column low at a time and reads all four rows. The 4 × 12 matrix has 48 positions, 42 of which have switches. When idle, the scanner waits for a row signal.

[convert.py](../convert.py) maps the 42 keys to matrix coordinates, divides the geometry values by 100, preserves rotation centers and translates the bindings into HID and Vial codes. An empty binding on layer 1 inherits Down from the base layer. Three previously transparent positions on layer 3 now have dedicated functions.

| Position | Vial action |
|---|---|
| Esc | `Off` |
| Left B | `Battery LED` |
| Right B | `BT LED` |

The converter generates [src/keymap.rs](../src/keymap.rs) for the firmware, [vial.json](../vial.json) for the editor and [Agar-Micro.vil](../Agar-Micro.vil) for **File → Load layout**. To change the compiled defaults, edit the generator or its inputs. Running it again overwrites all three outputs. The behavior IDs correspond to the included ZMK snapshot.

## 4. Adapt key behavior, Bluetooth and power management

- **Tap and hold.** The left spacebar uses a 200 ms hold threshold and a 180 ms quick-tap window. The firmware reapplies this timing to `LT(1, Space)` after a Vial import. Other tap-hold keys use 260 ms and 240 ms respectively.
- **Esc and Grave.** Shift or Super with Esc sends Grave. Only right Shift stays active for that chord. The character you see depends on the operating system's keyboard layout.
- **Version shortcut.** Press Q and Backspace within 20 ms on the base layer. Combo 7 triggers macro 31, counting from zero. The converter takes the text from the version in `Cargo.toml`. Since the macro is editable, use `verify.py --status` to check the running firmware.
- **Connection selection.** [agar.patch](../agar.patch) exposes profile and transport selection to the board code. [src/board.rs](../src/board.rs) handles custom keys on release so a short tap selects a profile and a long hold clears its pairing.
- **Battery and LED.** The firmware averages eight ADC samples and estimates charge on a linear scale from 3450 to 4200 mV. A manual query takes a fresh reading. [src/policy.rs](../src/policy.rs) sets the color and flash count. The LED then resumes its normal status display.
- **Sleep.** On battery power, the firmware is configured to enter System OFF after 30 minutes of inactivity. Any key can wake it from automatic sleep. After powering off manually with ≡ and Esc, press F to wake it. The first keystroke may be consumed during wake-up.

The [Klink memory map](https://github.com/yangdigi/zmk-keyboards-klink/blob/main/boards/arm/klink/klink.dts) determines the limits in [memory.x](../memory.x). The application starts at `0x26000`. RMK reserves six pages from `0xE4000` through `0xE9FFF` for settings. ZMK data starts at `0xEC000` and the bootloader at `0xF4000`. The release UF2 writes only the application blocks.

## 5. Build from source

On Linux, install Git, stable Rust with rustfmt, Python 3.11 or later, ARM GNU GCC with Newlib and Binutils, and libclang. We built v0.4.0 with Rust 1.101.0, ARM GCC 16.2.0 and Python 3.14. The first build downloads dependencies.

```sh
git clone --branch v0.4.0 https://github.com/coldi1337/agar-micro-rmk.git
cd agar-micro-rmk
rustup target add thumbv7em-none-eabihf
rustup component add rustfmt
sh prepare.sh
python3 convert.py
cargo fmt --check
rustc --edition=2024 --test src/policy.rs -o target-policy-tests
./target-policy-tests
cargo build --release --locked
python3 package.py
```

`prepare.sh` fetches the pinned RMK revision, extracts the required directories into `.rmk` and applies the patch. To use an existing checkout containing that commit, run `RMK_SOURCE=/path/to/rmk sh prepare.sh`.

### ARM include paths

If bindgen cannot find the ARM C headers, check where your toolchain installed them. On the Arch Linux system used for the release, we supplied these paths.

```sh
export BINDGEN_EXTRA_CLANG_ARGS="-I$(arm-none-eabi-gcc -print-sysroot)/include -I$(arm-none-eabi-gcc -print-file-name=include)"
cargo build --release --locked
python3 package.py
```

[package.py](../package.py) checks the initial vectors, Vial UID, compressed keyboard definition and upper flash address. It writes `Agar-Micro-RMK.uf2`. The v0.4.0 release contains 1,377 UF2 blocks totaling 705,024 bytes and covers flash addresses `0x26000` through `0x7C0FF`. Other toolchains may produce different binaries.

## 6. Flash the firmware

1. Download the [v0.4.0 firmware ZIP](https://github.com/coldi1337/agar-micro-rmk/releases/download/v0.4.0/Agar-Micro-RMK.zip), extract it and open `START-HERE.txt`. The two GitHub archives labeled “Source code” are for building from source.
2. On Linux, run `sha256sum -c SHA256SUMS` in the extracted folder. Both the UF2 and the Vial layout should pass.
3. Have the UF2 ready. Enter the bootloader again as described in [step 2](#2-identify-the-bootloader). Start copying as soon as KLINK-BOOT appears. Copy only the UF2 and leave USB connected during the transfer.
4. After the automatic restart, look for **Agar Micro RMK**. Turn the battery switch back on if you used the hardware recovery method.

### Recover from an interrupted transfer

During our first attempt the bootloader timed out while the file was being written. We used the hardware recovery method, copied the matching OpenKBD stock UF2 and verified the original ZMK layout. We then re-entered the bootloader and started copying RMK as soon as the drive appeared.

The drive disappears when the keyboard restarts. Linux occasionally reported a final sync error during that transition. Check the product name and running version before retrying. If the keyboard fails to start, repeat the hardware recovery procedure with the matching stock UF2. You can use the same procedure to return to ZMK.

## 7. Set up Vial and Bluetooth

1. Open the [Vial desktop app](https://get.vial.today/) and select the keyboard over USB. Hold Esc and Backspace together if prompted to unlock. The four layers are built in.
2. To restore the supplied layout, use **File → Load layout** and select the `.vil` file. Save your changes first. Importing also replaces macros, combos and the version shortcut timing.
3. Hold **≡ and tap J**. On the first host, find *Agar Micro RMK* and pair it. Use K for the second host and L for the third. **Holding the letter for three seconds clears that profile's pairing.**
4. Test each host in an empty text field. For USB, hold ≡ and tap H. Reconnecting the USB cable also makes USB the preferred output. The physical slide switch controls the battery.
5. Press ≡ and the left B to check battery level. Wait three seconds, then press ≡ and the right B to check the profile number. See the [LED signals table](../README.md#led-signals).

The firmware uses one Bluetooth address for all three profiles. A computer paired to profile 1 will be rejected if it tries to reconnect on another profile. We tested with three different hosts.

## 8. Verify the result

On Linux, connect USB and run these commands from the source directory. Close Vial first so the two programs do not compete for responses. Your user account needs access to the Vial hidraw interface.

```sh
python3 verify.py --status
python3 verify.py
```

The first command reports the running version, battery voltage, selected profile and connection status. The second also compares the four layers, version combo, macro and timing against the supplied layout. Your own remaps may explain differences. [verify.py](../verify.py) leaves the keymap unchanged.

| Check | Result at release |
|---|---|
| USB, Vial v6, UID, keyboard definition and four layers | Read back on v0.4.0 |
| Both LED queries | Confirmed on the keyboard with v0.4.0 |
| Input on three Bluetooth profiles | Tested on v0.3.0. Profile 1 reconnected after the update |
| Voltage conversion, LED behavior and wake masks | Six automated tests passed |
| Extended sleep, power consumption and battery life | Long-term tests pending |
| Persistence of custom Vial changes after restart | Hardware test pending |

Initial pairing on Linux took several attempts. If input goes to the wrong host, check the selected profile and preferred output. Bluetooth can stay connected while the keyboard sends keystrokes over USB.
