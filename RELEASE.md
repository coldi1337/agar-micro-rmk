## Agar Micro BLE · v0.4.0 pre-release

Unofficial RMK firmware for the 42-key KBDfans Agar Micro BLE. Requires the Klink nRF52840 board with `nRF52840-Klink-v1.0` and S140 6.1.1.

- Four Vial layers, USB and three Bluetooth profiles.
- Hold ≡ below Enter and tap the left B for battery level or the right B for the selected Bluetooth profile.
- The included Vial layout is already built into the UF2.

Back up your layout and check the board ID before copying the UF2. See the [installation and recovery guide](https://github.com/coldi1337/agar-micro-rmk/blob/v0.4.0/README.md) or [German instructions](https://github.com/coldi1337/agar-micro-rmk/blob/v0.4.0/README.de.md).

For a walkthrough from ZMK to RMK, see [Portierung und Wiederherstellung](https://github.com/coldi1337/agar-micro-rmk/blob/v0.4.0/docs/Portierung.md). Download the UF2, Vial layout and SHA256SUMS below and run `sha256sum -c SHA256SUMS` before flashing.

Tested on one keyboard. Initial Linux Bluetooth pairing took several attempts. Battery percentages are estimates. Extended sleep, reconnect and battery life still need longer tests.

The binary includes Nordic controller libraries. See the [Nordic terms](https://github.com/coldi1337/agar-micro-rmk/blob/v0.4.0/licenses/Nordic-5-Clause.txt) and [ARM attribution](https://github.com/coldi1337/agar-micro-rmk/blob/v0.4.0/licenses/ARM-BSD-3-Clause.txt).
