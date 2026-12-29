# Von ZMK zu RMK und Vial auf der Agar Micro BLE

[Deutsche Bedienungsanleitung](../README.de.md) · [English README](../README.md) · [Release v0.4.0](https://github.com/coldi1337/agar-micro-rmk/releases/tag/v0.4.0)

Diese Anleitung beschreibt den Umbau einer **KBDfans Agar Micro BLE mit 42 Tasten und Klink nRF52840**. Die Tastatur behält ihre vier Ebenen und lässt sich anschließend mit der Vial-App über USB konfigurieren. Die drei Bluetooth-Profile dienen der Eingabe auf verschiedenen Geräten.

Wer nur die fertige Firmware installieren möchte, folgt den Schritten 1, 2 und 6 bis 8. Die Schritte 3 bis 5 erklären die Portierung und den eigenen Build.

## 1. Belegung sichern und Rückweg vorbereiten

Vor dem ersten Flashen haben wir die Tastatur mit ihrer ZMK-Firmware über USB ausgelesen. Im Projekt liegen zwei aus den ZMK-Studio-Daten erzeugte Momentaufnahmen.

| Datei | Inhalt |
|---|---|
| [geometry.json](../geometry.json) | Position, Größe, Drehung und Drehpunkt jeder der 42 Tastenkappen |
| [zmk-original.json](../zmk-original.json) | Vier Ebenen mit Tastenfunktionen, Parametern und den Namen der ZMK-Verhaltensweisen |

Bei einer eigenen Tastatur zuerst die aktuelle Belegung in ZMK Studio sichern oder jede Ebene dokumentieren. Besonders wichtig sind die beiden B-Tasten, die beiden Leertasten und die Funktionen beim Halten. Wer bereits Vial nutzt, speichert die Belegung vor dem Update über **File → Save layout**.

Das mitgelieferte Layout entspricht der hier portierten Tastatur. Die persönlichen Änderungen einer anderen Tastatur lassen sich nach der Installation in Vial nachtragen. Das Repository enthält die aufbereiteten Ausgangsdaten. Das einmalige Auslesen über das ZMK-Studio-Protokoll ist kein Bestandteil von `convert.py`.

Für die Wiederherstellung haben wir das [OpenKBD-Release fw_261112](https://github.com/openkbd/zmk-config-agar-micro-ble/releases/tag/fw_261112) verwendet. Aus dem ZIP `firmware-agar_micro_ble_zmk_20261112.zip` die Datei `agar_micro_ble-klink-zmk.uf2` vor dem Umbau lokal bereitlegen. Auf dem Testgerät stimmten alle 884 Anwendungsblöcke mit dem ausgelesenen Original überein. Das ist nur für diese Ausgangsversion geprüft. Eigene Sicherungen des Geräts bleiben privat.

## 2. Bootloader identifizieren

Die Taste **Tab** ist die schwarze Taste links neben A. Das **linke B** sitzt neben V und trägt vorne einen Kreispfeil. Die schwarze Taste mit **≡ und drei Punkten** liegt rechts direkt unter Enter.

![Tasten der Agar Micro](../Tasten.svg)

1. USB anschließen. Tab halten, das linke B mindestens drei Sekunden halten und beide loslassen.
2. Falls die Tastenkombination fehlt oder die Anwendung nicht startet, den [Hardwareweg](https://github.com/openkbd/openkbd.github.io/blob/master/zmk/bootloader/README.md) verwenden. USB abziehen, den Akkuschalter ausschalten, Esc gedrückt halten und USB wieder einstecken. Esc loslassen, sobald die LED grün pulsiert. Der Schieber trennt den Akku. Zum Laden und für den Funkbetrieb anschließend wieder einschalten.
3. Auf dem Laufwerk **KLINK-BOOT** die Datei `INFO_UF2.TXT` öffnen. Das Testgerät meldete folgende Werte.

```text
Model: YDKB Klink nRF52840
Board-ID: nRF52840-Klink-v1.0
SoftDevice: S140 6.1.1
```

**Bei abweichender Board-ID oder SoftDevice-Version hier aufhören.** Für den ersten Durchgang nur die Daten prüfen und das Board wieder starten lassen. Für das eigentliche Kopieren später frisch in den Bootloader wechseln. Das Laufwerk blieb bei uns etwa 30 Sekunden erreichbar.

## 3. Matrix und Layout übertragen

Als Grundlage diente das [nRF52840-Beispiel von RMK](https://github.com/rmk-rs/rmk/tree/89080eef6b0cd905d9cee2051d0f9ca1ff5e73e9/examples/use_rust/nrf52840_ble). Für die [Agar-Matrix](https://github.com/openkbd/zmk-config-agar-micro-ble/tree/main/config/boards/shields/klink_kbd) haben wir einen eigenen Scanner in [src/matrix.rs](../src/matrix.rs) geschrieben. [src/main.rs](../src/main.rs) initialisiert die Anschlüsse.

| Signal | Anschluss am nRF52840 |
|---|---|
| Zeilen 0 bis 3 mit Pull-up | P0.30, P0.31, P0.29, P0.02 |
| Daten, Takt, Übernahme der beiden 74HC595 | P0.28, P1.13, P1.00 |
| LED für Rot, Grün, Blau | P1.11, P1.10, P0.03 |
| Spannungsmessung | P0.05 |

Die beiden Schieberegister erhalten 16 Bits, höchstes Bit zuerst. Die Spalten liegen auf den Ausgängen 0–5 und 8–13. Beim Abtasten zieht der Scanner jeweils eine Spalte auf Low und liest die vier Zeilen. Die 4 × 12 Matrix hat 48 Positionen, davon sind 42 bestückt. Im Leerlauf wartet der Scanner auf ein Signal der Zeilen.

[convert.py](../convert.py) ordnet die 42 Positionen den Matrixkoordinaten zu. Die Geometriewerte werden durch 100 geteilt, die Drehpunkte für Vial übernommen und die Tastenfunktionen in HID- und Vial-Codes übersetzt. Ein leeres Feld auf Ebene 1 bleibt transparent und übernimmt Pfeil runter von der Basis. Auf Ebene 3 wurden drei zuvor transparente Positionen belegt.

| Position | Funktion in Vial |
|---|---|
| Esc | `Off` |
| Linkes B | `Battery LED` |
| Rechtes B | `BT LED` |

Aus einem Durchlauf entstehen [src/keymap.rs](../src/keymap.rs) für die Firmware, [vial.json](../vial.json) für die Tastaturansicht und [Agar-Micro.vil](../Agar-Micro.vil) für **File → Load layout**. Änderungen direkt an diesen Dateien überschreibt der nächste Durchlauf. Wer das Standardlayout im Quellcode ändern möchte, passt den Generator oder dessen Eingangsdaten an. Die Verhaltens-IDs sind auf diese ZMK-Daten abgestimmt.

## 4. Verhalten, Funk und Stromversorgung anpassen

- Die linke Leertaste unterscheidet Tippen und Halten mit 200 ms und einem Zeitfenster von 180 ms für schnelles Wiederholen. Auch nach einem Vial-Import erhält `LT(1, Space)` dieses Profil. Für die anderen Tap-Hold-Tasten gelten 260 und 240 ms.
- Esc sendet mit Shift oder Super die Grave-Taste. Nur die rechte Umschalttaste bleibt dabei aktiv. Die Zeichen auf dem Bildschirm hängen vom Tastaturlayout des Betriebssystems ab.
- Die Versionsabfrage verwendet auf der Basisebene Q und Backspace innerhalb von 20 ms. Combo 7 löst Makro 31 aus, jeweils ab null gezählt. Der Text folgt beim Generieren der Version aus `Cargo.toml`. Für die tatsächliche Firmwareversion liest `verify.py` die Diagnose aus.
- [agar.patch](../agar.patch) stellt der Firmware die Profil- und Transportwahl zur Verfügung. [src/board.rs](../src/board.rs) wertet die eigenen Vial-Tasten beim Loslassen aus. Dadurch unterscheiden sich kurze Profilwahl und langes Löschen einer Kopplung.
- Die Akkumessung mittelt acht ADC-Werte. Die Schätzung reicht linear von 3450 bis 4200 mV. Eine manuelle Abfrage misst neu. [src/policy.rs](../src/policy.rs) bestimmt Farbe und Anzahl der Impulse. Nach der Anzeige kehrt die LED zur normalen Statusanzeige zurück.
- Im Akkubetrieb ist nach 30 Minuten ohne Eingabe System OFF mit Wecken über die Matrix vorgesehen. Nach manuellem Ausschalten mit ≡ und Esc weckt F. Der erste Anschlag kann beim Aufwachen verloren gehen.

Die [Speicheraufteilung von Klink](https://github.com/yangdigi/zmk-keyboards-klink/blob/main/boards/arm/klink/klink.dts) bestimmt die Grenzen in [memory.x](../memory.x). Die Anwendung beginnt bei `0x26000`. RMK reserviert sechs Seiten von `0xE4000` bis einschließlich `0xE9FFF` für Einstellungen. Die ZMK-Daten beginnen bei `0xEC000`, der Bootloader bei `0xF4000`. Die ausgelieferte UF2 schreibt ausschließlich Anwendungsblöcke.

## 5. Aus dem Quellcode bauen

Für den Linux-Build werden Git, Rust stable mit rustfmt, Python ab 3.11, ARM GNU GCC mit Newlib und Binutils sowie libclang benötigt. Der veröffentlichte Build wurde mit Rust 1.101.0, ARM GCC 16.2.0 und Python 3.14 erstellt. Für den ersten Durchlauf wird eine Internetverbindung benötigt.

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

`prepare.sh` lädt exakt die im Skript hinterlegte RMK-Revision, extrahiert die benötigten Verzeichnisse nach `.rmk` und wendet den Patch an. Ein lokaler RMK-Checkout mit diesem Commit lässt sich über `RMK_SOURCE=/pfad/zum/rmk-repo sh prepare.sh` verwenden. Falls beim Build C-Header für ARM fehlen, zuerst die beiden Verzeichnisse der Toolchain kontrollieren. Auf dem verwendeten Arch-System haben wir die Header für bindgen so angegeben.

```sh
export BINDGEN_EXTRA_CLANG_ARGS="-I$(arm-none-eabi-gcc -print-sysroot)/include -I$(arm-none-eabi-gcc -print-file-name=include)"
cargo build --release --locked
python3 package.py
```

[package.py](../package.py) kontrolliert Startvektoren, Vial-UID, die komprimierte Tastaturdefinition und die obere Adressgrenze. Die fertige Datei heißt `Agar-Micro-RMK.uf2`. Version 0.4.0 umfasst 1.377 UF2-Blöcke mit 705.024 Byte und deckt die Flash-Adressen `0x26000` bis `0x7C0FF` ab. Andere Toolchain-Versionen können andere Binärdaten erzeugen.

## 6. Release installieren oder zu ZMK zurückkehren

1. Aus dem [Pre-Release](https://github.com/coldi1337/agar-micro-rmk/releases/tag/v0.4.0) die drei Dateien `Agar-Micro-RMK.uf2`, `Agar-Micro.vil` und `SHA256SUMS` in dasselbe Verzeichnis laden. Die automatisch angebotenen Quellcodearchive sind zum Flashen nicht erforderlich.
2. Im Downloadverzeichnis `sha256sum -c SHA256SUMS` ausführen. Für beide Dateien muss die Prüfung erfolgreich sein. Diese Prüfsummen beziehen sich auf die Release-Dateien.
3. Die UF2 zum Kopieren bereithalten. Schritt 2 für den Bootloader wiederholen und den Kopiervorgang direkt nach Erscheinen von KLINK-BOOT starten. Nur die gewünschte UF2 auf das Laufwerk kopieren. Das USB-Kabel während der Übertragung angeschlossen lassen.
4. Nach dem automatischen Neustart sollte **Agar Micro RMK** erscheinen. Den Akkuschalter wieder einschalten, wenn er für den Hardwareweg ausgeschaltet wurde.

Beim ersten Portierungsversuch lief das kurze Zeitfenster während des Schreibens ab. Wir haben die Tastatur mit dem Hardwareweg erneut in KLINK-BOOT gestartet, die passende Original-UF2 von OpenKBD kopiert und die ZMK-Belegung geprüft. Anschließend haben wir RMK direkt nach Erscheinen des Laufwerks übertragen.

Beim Neustart verschwindet das Laufwerk. Linux meldete dabei gelegentlich einen Fehler beim abschließenden Synchronisieren. Eine Fehlermeldung allein bestätigt weder Erfolg noch Misserfolg. Vor einem weiteren Flashversuch den Produktnamen und die gemeldete Version prüfen. Wenn keine Anwendung startet, den Hardwareweg und die passende Original-UF2 verwenden.

## 7. Vial und Bluetooth einrichten

1. Die [Vial-Desktop-App](https://get.vial.today/) öffnen und die Tastatur über USB auswählen. Zum Entsperren auf Aufforderung Esc und Backspace gleichzeitig halten. Die vier Ebenen sind bereits eingebaut.
2. Bei Bedarf die mitgelieferte `.vil` über **File → Load layout** laden. Vorher eigene Änderungen speichern. Der Import ersetzt auch Makros, Combos und das Zeitfenster der Versionsabfrage.
3. Für Bluetooth **≡ halten und J kurz antippen**. Am ersten Gerät nach *Agar Micro RMK* suchen und koppeln. Für das zweite Gerät K und für das dritte L verwenden. **Drei Sekunden Halten löscht die Kopplung des jeweiligen Profils.**
4. In einem leeren Textfeld auf jedem Gerät testen. Für USB ≡ halten und H antippen. Die Tastatur bevorzugt auch beim erneuten Anstecken USB. Der physische Schiebeschalter ist für den Akku zuständig.
5. Mit ≡ und dem linken B den Akku abfragen. Nach drei Sekunden mit ≡ und dem rechten B die Profilnummer prüfen. Die [Farbtabelle](../README.de.md#led-abfragen) erklärt die Impulse.

Auf dem Testgerät haben wir drei verschiedene Gegenstellen verwendet. Da die Firmware eine Bluetooth-Adresse für alle Profile nutzt, weist sie einen bereits auf Profil 1 gekoppelten Rechner bei der Anmeldung auf einem anderen Profil ab.

## 8. Ergebnis kontrollieren

Unter Linux im Quellverzeichnis mit angeschlossenem USB-Kabel ausführen. Die Vial-App währenddessen schließen, damit zwei Programme einander keine Antworten wegnehmen. Der Benutzer braucht Zugriff auf die Vial-hidraw-Schnittstelle.

```sh
python3 verify.py --status
python3 verify.py
```

Der erste Aufruf zeigt unter anderem Version, Spannung, Profil und Verbindungszustand. Beim zweiten prüft [verify.py](../verify.py) zusätzlich alle vier Ebenen, die Versionskombination, das Textmakro und das Zeitfenster gegen die mitgelieferte Belegung. Eigene Vial-Änderungen können Abweichungen erklären. Der Test schreibt keine Belegung.

| Prüfung | Stand beim Release |
|---|---|
| USB, Vial v6, UID, Tastaturdefinition und vier Ebenen | Auf Version 0.4.0 zurückgelesen |
| Akku- und Profilanzeige mit beiden B-Tasten | Auf Version 0.4.0 am Gerät bestätigt |
| Eingaben auf drei Bluetooth-Profilen | Auf Version 0.3.0 getestet, Profil 1 nach dem Update erneut verbunden |
| Spannungsumrechnung, LED-Logik und Weckmasken | Sechs automatisierte Tests bestanden |
| Betrieb nach längerem Schlaf, Verbrauch und Akkulaufzeit | Langzeittests offen |
| Dauerhaftigkeit individueller Vial-Änderungen nach Neustart | Eigener Praxistest offen |

Die erste Linux-Kopplung brauchte mehrere Anläufe. Bei Verbindungsproblemen zuerst das ausgewählte Profil und den bevorzugten Ausgang prüfen. Die Funkverbindung kann bestehen, obwohl Tastendrücke gerade über USB ausgegeben werden.
