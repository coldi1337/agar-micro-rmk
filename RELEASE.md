## [Download Agar Micro BLE v0.4.0 (ZIP, 275 KiB)](https://github.com/coldi1337/agar-micro-rmk/releases/download/v0.4.0/Agar-Micro-RMK.zip)

Extract the ZIP and open **START-HERE.txt**. The ZIP contains the tested firmware, the Vial layout, an illustrated key guide and checksums. If you already know the flashing procedure, you can download individual files below.

[UF2 firmware](https://github.com/coldi1337/agar-micro-rmk/releases/download/v0.4.0/Agar-Micro-RMK.uf2) · [Vial layout](https://github.com/coldi1337/agar-micro-rmk/releases/download/v0.4.0/Agar-Micro.vil) · [SHA256 checksums](https://github.com/coldi1337/agar-micro-rmk/releases/download/v0.4.0/SHA256SUMS)

Unofficial RMK firmware for the 42-key KBDfans Agar Micro BLE. Requires the Klink nRF52840 board with `nRF52840-Klink-v1.0` and S140 6.1.1.

- Four Vial layers, USB and three Bluetooth profiles.
- Hold ≡ below Enter and tap the left B for battery level or the right B for the selected Bluetooth profile.
- The included Vial layout is already built into the UF2.

Back up your layout and confirm the board ID in `INFO_UF2.TXT` before flashing. Read the [installation and recovery instructions](https://github.com/coldi1337/agar-micro-rmk/blob/main/README.md#before-flashing) or follow the [full ZMK to RMK porting guide](https://github.com/coldi1337/agar-micro-rmk/blob/main/docs/porting.md).

On Linux, run `sha256sum -c SHA256SUMS` in the extracted folder. Copy **only `Agar-Micro-RMK.uf2`** to KLINK-BOOT. The GitHub source archives are for developers.

Tested on one keyboard. Initial Linux Bluetooth pairing took several attempts. Battery percentages are estimates. Extended sleep, reconnect and battery life still need longer tests.

The binary includes Nordic controller libraries. See the [Nordic terms](https://github.com/coldi1337/agar-micro-rmk/blob/v0.4.0/licenses/Nordic-5-Clause.txt) and [ARM attribution](https://github.com/coldi1337/agar-micro-rmk/blob/v0.4.0/licenses/ARM-BSD-3-Clause.txt).
