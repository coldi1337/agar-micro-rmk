## Agar Micro BLE · v0.4.0 pre-release

Unofficial RMK firmware for the 42-key KBDfans Agar Micro BLE. Requires the Klink nRF52840 board with `nRF52840-Klink-v1.0` and S140 6.1.1.

- Four Vial layers, USB and three Bluetooth profiles.
- Hold ≡ below Enter and tap the left B for battery level or the right B for the selected Bluetooth profile.
- The included Vial layout is already built into the UF2.

Back up your layout and confirm the board ID in `INFO_UF2.TXT` before flashing. Read the [installation and recovery instructions](https://github.com/coldi1337/agar-micro-rmk/blob/main/README.md#before-flashing) or follow the [full ZMK to RMK porting guide](https://github.com/coldi1337/agar-micro-rmk/blob/main/docs/porting.md).

Download `Agar-Micro-RMK.uf2`, `Agar-Micro.vil` and `SHA256SUMS` below and run `sha256sum -c SHA256SUMS` before flashing.

Tested on one keyboard. Initial Linux Bluetooth pairing took several attempts. Battery percentages are estimates. Extended sleep, reconnect and battery life still need longer tests.

The binary includes Nordic controller libraries. See the [Nordic terms](https://github.com/coldi1337/agar-micro-rmk/blob/v0.4.0/licenses/Nordic-5-Clause.txt) and [ARM attribution](https://github.com/coldi1337/agar-micro-rmk/blob/v0.4.0/licenses/ARM-BSD-3-Clause.txt).
