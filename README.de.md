# KBDfans Agar Micro BLE · RMK 0.4.0 mit Vial

[Schritt für Schritt von ZMK zu RMK](docs/Portierung.md) · [Firmware und Layout herunterladen](https://github.com/coldi1337/agar-micro-rmk/releases/tag/v0.4.0) · [English README](README.md)

Inoffizielle Firmware für die Agar Micro BLE mit 42 Tasten, Klink nRF52840 und USB-ID `9d5b:2660`. Die vier aus ZMK Studio übernommenen Ebenen sind in der Firmware enthalten. Auf Ebene 3 liegen jetzt drei Funktionen auf zuvor transparenten Positionen. Esc schaltet im Akkubetrieb aus, die beiden B-Tasten zeigen Akku und Bluetooth-Profil an.

![Profilwahl, LED-Abfragen und Neustart](Tasten.svg)

## Bedienung mit den originalen Tastenkappen

Die schwarze **≡** mit drei Punkten liegt ganz rechts direkt unter Enter. Kurz angetippt sendet sie Pfeil rechts. Gehalten schaltet sie auf Ebene 3. **Tab** ist die schwarze Taste links neben A mit den zwei gegenläufigen Pfeilen. Das **linke B** sitzt neben V und hat vorne einen Kreispfeil.

| Kombination | Funktion |
|---|---|
| Linke Leertaste mit Punkt halten | Ebene 1 mit Zahlen und Maus |
| Tab halten | Ebene 2 mit Navigation und Neustart |
| Schwarze Taste direkt links von ≡ | Kurz Pfeil hoch, gehalten rechte Umschalttaste |
| ≡ halten, linkes B neben V antippen | Akkustand über die LED abfragen |
| ≡ halten, rechtes B neben N antippen | Gewähltes Bluetooth-Profil anzeigen |
| ≡ halten, H antippen | USB bevorzugen |
| ≡ halten, J, K oder L kurz antippen | Bluetooth-Profil 1, 2 oder 3 wählen |
| ≡ halten, J, K oder L mindestens drei Sekunden halten und loslassen | **Löscht die Kopplung** des gewählten Profils |
| Tab halten, linkes B kurz antippen | Neustart |
| Tab halten, linkes B mindestens drei Sekunden halten und loslassen | UF2-Bootloader |
| ≡ halten, Esc eine Sekunde halten, alles loslassen | Im Akkubetrieb ausschalten, mit F wecken |
| Q und Backspace gleichzeitig drücken | Tippt `rmk 0.4.0` ohne Enter ins aktive Fenster |
| Esc und Backspace halten | Vial auf Aufforderung entsperren |

Backspace ist die schwarze Taste rechts neben P. Die Versionsabfrage verwendet auf der Basisebene ein Zeitfenster von 20 ms. Im leeren Textfeld testen. Sie belegt in Vial die letzte Combo und das letzte Makro (Index 7 und 31). Die Ausgabe ist als bearbeitbarer Text hinterlegt. Die tatsächliche Firmwareversion lässt sich unabhängig davon über USB auslesen.

Die Profilwahl erfolgt beim Loslassen. Eine frische USB-Anmeldung bevorzugt wieder USB. Die zusätzlichen Vial-Funktionen `BT next`, `BT prev` und `BT clear` können frei belegt werden. Zum Löschen mit `BT clear` die Taste drei Sekunden halten. Bei einem Wechsel von ZMK die Bluetooth-Verbindung neu koppeln.

## LED-Abfragen

**≡ unter Enter halten**, das gewünschte B kurz antippen und wieder loslassen. Die Anzeige beginnt nach einer kurzen Dunkelphase. Jede Abfrage dauert höchstens drei Sekunden. Eine neue Abfrage ersetzt die laufende. Anschließend gilt wieder die normale LED-Anzeige. Die Abfragen ändern weder die Profilwahl noch die Kopplungen oder den bevorzugten Ausgang.

| Lichtimpulse | Linkes B · Akku | Rechtes B · Bluetooth |
|---|---|---|
| 1 | Rot für 0–25 % | Gelb für Profil 1 |
| 2 | Gelb für 26–50 % | Cyan für Profil 2 |
| 3 | Cyan für 51–75 % | Magenta für Profil 3 |
| 4 | Grün für 76–100 % | — |

Ein einzelner weißer Impuls bei der Akkuabfrage bedeutet, dass kein plausibler Spannungswert vorliegt. Die Tastatur misst für jede Abfrage neu. Der Prozentwert ist eine Schätzung, besonders während des Ladens. Die Profilanzeige gilt auch bei aktivem USB-Ausgang. Die Nummer bezeichnet das ausgewählte Profil und sagt nichts darüber aus, ob ein Gerät verbunden ist.

In Vial heißen die beiden Funktionen **Battery LED** und **BT LED**. Bei einer älteren gespeicherten Belegung lassen sie sich einzeln auf Ebene 3 zuweisen. Beim Import der alten 0.3.0-Datei werden die beiden B-Tasten wieder transparent. Unter Linux zeigen `battery_queries` und `profile_queries` in `python verify.py --status`, wie oft die Abfragen seit dem letzten Start ausgelöst wurden.

## Strom und LED

- Die Profilfarben sind Gelb, Cyan und Magenta für 1, 2 und 3. Ohne Verbindung wechseln sie mit Rot für ein freies oder Blau für ein gekoppeltes Profil. Die Anzeige endet nach rund 19 Sekunden ohne Verbindung oder 4 Sekunden bei aktiver Verbindung. Danach zeigt Magenta Caps Lock an. Bei höchstens 10 Prozent im Akkubetrieb blinkt die LED vorrangig rot.
- Bei gleichbleibender Anzeige wartet die LED-Steuerung auf Ereignisse. Der ungenutzte Zähler für Wörter pro Minute entfällt. Bei inaktiver Matrix wartet die Firmware auf ein Signal der Eingänge.
- Nach **30 Minuten Inaktivität im Akkubetrieb** geht das Board in System OFF. Jede Taste kann es wecken. Der erste Anschlag kann beim Aufwachen und Wiederverbinden verloren gehen. Beim manuellen Abschalten weckt F. Bei USB-Strom bleibt die Tastatur aktiv.
- Die Messung mittelt acht ADC-Werte alle 15 Sekunden an USB und alle 60 Sekunden im Akkubetrieb. Die lineare Schätzung reicht von 3450 bis 4200 mV. Eine Messung am Ladekabel eignet sich nur bedingt zur Bestimmung des Ladezustands. Der Korrekturwert `OFFSET_MV` in `src/policy.rs` bleibt bis zum Vergleich mit einer unabhängigen Spannungsmessung auf null.
- Der Schiebeschalter schaltet den Akku. Zum [Laden den Akku einschalten](https://github.com/openkbd/openkbd.github.io/blob/master/zmk/device/zmk-battery.md).

## Ebene 3 in Vial

![Vial mit USB, Bluetooth-Profilen und beiden LED-Abfragen](docs/vial-layer-3.png)

*Ansicht aus dem [Vial-Editor](https://github.com/vial-kb/vial-gui), offline aus der mitgelieferten Belegung erzeugt. Die beiden B-Tasten in der Mitte zeigen die LED-Funktionen.*

## Vial und Prüfung

Die mitgelieferte `Agar-Micro.vil` ist zum Wiederherstellen über **File → Load layout** gedacht. Nach einer frischen Installation ist kein Import nötig. Vor dem Laden eigene Änderungen sichern, denn die Datei enthält auch Makros, Combos und die Combo-Zeit. Die letzte Position auf Ebene 1 übernimmt Pfeil runter von der Basis, da die ursprüngliche ZMK-Zuordnung dort leer war.

Esc mit Shift oder Super ergibt die Grave-Taste. Nur die rechte Umschalttaste bleibt dabei gehalten. Strg und Alt allein ändern Esc nicht. Die linke Leertaste verwendet für `LT(1, Space)` auch nach einem Vial-Import 200 ms mit 180 ms für schnelles Wiederholen. Die übrigen Tap-Hold-Tasten verwenden 260 und 240 ms mit Vorrang für Halten bei einem weiteren Tastendruck.

Unter Linux im Projektordner ausführen. Dafür ist Zugriff auf das Vial-hidraw-Gerät erforderlich. Während der Prüfung keine Änderungen in der App vornehmen.

    python3 verify.py --status
    python3 verify.py

Der erste Aufruf liest Firmwareversion, Laufzeit, Spannung, geschätzten Akkustand, USB-Strom, Bluetooth-Profil, Kopplung, Verbindung und bevorzugten Transport aus. Der zweite vergleicht zusätzlich alle vier Ebenen, Versionskombination, Makro und Zeitfenster mit der mitgelieferten Belegung. Mit `--layout DATEI.vil` kann eine andere numerische Datei aus `convert.py` geprüft werden. Exporte der Vial-App mit symbolischen Tastencodes bitte in der App öffnen.

Beide LED-Abfragen wurden am Gerät bestätigt. Auf der Agar wurden nach dem Flashen Version 0.4.0, Vial v6, UID, Tastaturdefinition, alle vier Ebenen inklusive beider LED-Funktionen, Versionskombination, Textmakro und Zeitfenster über USB zurückgelesen. Bluetooth-Profil 1 blieb gekoppelt und nach dem Abziehen von USB verbunden.

Mit Version 0.3.0 wurden Eingaben auf allen drei Bluetooth-Profilen bestätigt. Die drei Profile verwenden dieselbe Bluetooth-Adresse und sind für unterschiedliche Gegenstellen vorgesehen. Bei der ersten Kopplung mit Linux gab es mehrere Zeitüberschreitungen, bevor Linux die Bluetooth-Tastatur samt Akkustand erkannte.

Für weitere Praxistests eignen sich folgende Schritte.

1. Im Matrix Tester alle 42 Schalter einschließlich der beiden B und Leertasten prüfen. Für die Version und das Verhalten von Esc und Shift ein leeres Textfeld öffnen.
2. In Vial eine Änderung speichern, per Tab und linkem B kurz neu starten und erneut auslesen. Anschließend die Änderung zurücknehmen.
3. Bluetooth-Profile einzeln wählen, LED-Farben kontrollieren, koppeln und nach dem Trennen von USB Eingabe und Wiederverbindung prüfen. Mit ≡ und H zurück zu USB.
4. Am Akku manuelles Ausschalten und Wecken mit F prüfen. Getrennt davon 30 Minuten ohne Eingabe warten und mit einer anderen Taste wecken. Die reale Laufzeit und der Ruhestrom brauchen eine Messung am Gerät.

## Update und Wiederherstellung

1. Vor dem Flashen die Belegung sichern, die [Originalfirmware](https://github.com/openkbd/zmk-config-agar-micro-ble/releases/tag/fw_261112) bereithalten, alle drei Dateien aus dem [Release](https://github.com/coldi1337/agar-micro-rmk/releases/tag/v0.4.0) laden und `sha256sum -c SHA256SUMS` ausführen. Die gewünschte Datei zum Kopieren bereithalten.
2. Mit Tab und dem linken B wie oben in den Bootloader wechseln. Für den [Hardwarezugang](https://github.com/openkbd/openkbd.github.io/blob/master/zmk/bootloader/README.md) USB abziehen, Akkuschalter ausschalten, Esc halten und USB einstecken. Bei grün pulsierender LED loslassen. Dieser Weg wurde bei der ZMK-Wiederherstellung geprüft.
3. Auf **KLINK-BOOT** muss `INFO_UF2.TXT` die Board-ID `nRF52840-Klink-v1.0` und SoftDevice S140 6.1.1 melden. Das Laufwerk bleibt nur etwa 30 Sekunden erreichbar. Den Kopiervorgang in den ersten Sekunden starten. Bei Verzögerung erneut in den Bootloader wechseln.
4. Genau **eine** UF2-Datei kopieren. Das Gerät startet selbstständig neu. Bei einem Kopierfehler die zurückgemeldete Version prüfen, bevor ein weiterer Versuch unternommen wird.

Zum Wiederherstellen von ZMK die passende Original-UF2 von OpenKBD auf KLINK-BOOT kopieren. Beim Firmwarewechsel können Einstellungen und Kopplungen verloren gehen. Die beiden JSON-Dateien enthalten Geometrie und Belegung aus ZMK Studio.

## Build und Tests

Benötigt werden Rust stable mit `thumbv7em-none-eabihf`, rustfmt, arm-none-eabi-gcc samt Newlib und Binutils, libclang mit passenden Headern, Python ab 3.11 und Git.

    rustup target add thumbv7em-none-eabihf
    rustup component add rustfmt
    sh prepare.sh
    python3 convert.py
    cargo fmt --check
    rustc --edition=2024 --test src/policy.rs -o /tmp/agar-policies
    /tmp/agar-policies
    cargo build --release --locked
    python3 package.py

`prepare.sh` lädt die festgelegte [RMK-Revision](https://github.com/rmk-rs/rmk/tree/89080eef6b0cd905d9cee2051d0f9ca1ff5e73e9/examples/use_rust/nrf52840_ble) oder verwendet mit `RMK_SOURCE=/pfad/zum/rmk-repo sh prepare.sh` einen lokalen Git-Checkout. Es prüft Revision und Patch anhand einer Markierung und der Rückwärtsanwendbarkeit des Patches. `agar.patch` stellt die Anbindung für die Profilwahl, die Transportwahl und die eigenen Tasten bereit. Die Tastaturfunktionen stehen in `src/board.rs`, `src/matrix.rs` und `src/policy.rs`.

`convert.py` überschreibt `src/keymap.rs`, `vial.json` und `Agar-Micro.vil` aus den ZMK-Daten und der Paketversion. Die Tests prüfen Spannungsumrechnung, LED-Zeiten, Akkuintervalle, Profilfarben, Impulsfolgen und Weckmasken. `package.py` prüft Startvektoren, Vial-Daten und Adressgrenzen vor dem Schreiben des UF2. Andere Toolchains können abweichende Binärdateien erzeugen. Die Prüfsummen gelten für die ausgelieferten Dateien.

Die [Agar-Matrix](https://github.com/openkbd/zmk-config-agar-micro-ble/tree/main/config/boards/shields/klink_kbd) nutzt zwei 74HC595 mit den Ausgängen 0–5 und 8–13. Gemäß der [Klink-Aufteilung](https://github.com/yangdigi/zmk-keyboards-klink/blob/main/boards/arm/klink/klink.dts) beginnt die Anwendung bei 0x26000. RMK verwendet 0xE4000 bis 0xE9FFF für Einstellungen. Ab 0xEC000 liegen ZMK-Daten und ab 0xF4000 der Bootloader.
