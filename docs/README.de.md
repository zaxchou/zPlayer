<div align="center">

[![zPlayer · Earthrise · Rust + libmpv · Windows / Linux](brand/cover.png)](https://github.com/zaxchou/zPlayer/releases/latest)

**zPlayer** · Ein schlanker Videoplayer mit Rust und libmpv. Beim Springen mit den Pfeiltasten verschwindet die Steuerleiste und die Untertitel bleiben frei.

[Stabile Version](https://github.com/zaxchou/zPlayer/releases/latest)　·　[Änderungen](../CHANGELOG.md)　·　[Messverfahren](benchmarks/0.8.0.md)　·　[Fehler melden](https://github.com/zaxchou/zPlayer/issues/new/choose)

[简体中文](../README.md)　·　[English](README.en.md)　·　[繁體中文](README.zh-TW.md)　·　[Español](README.es.md)　·　**Deutsch**　·　[日本語](README.ja.md)　·　[한국어](README.ko.md) <br>
[Français](README.fr.md)　·　[Русский](README.ru.md)　·　[Türkçe](README.tr.md)　·　[Português (Brasil)](README.pt-BR.md)　·　[Українська](README.uk.md)　·　[العربية](README.ar.md)

</div>

## Download auswählen

| 0.8.0 Preview 7 | Installation | Portabel |
| --- | --- | --- |
| **Windows x64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-x64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-x64-portable.zip) |
| **Windows ARM64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-arm64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-arm64-portable.zip) |
| **Linux x64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zplayer_0.8.0_amd64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Linux-x64-portable.tar.xz) |
| **Linux ARM64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zplayer_0.8.0_arm64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Linux-arm64-portable.tar.xz) |

[SHA256SUMS.txt](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/SHA256SUMS.txt)

Unter Windows für das eigene Konto installieren oder das ZIP vollständig entpacken. `zPlayer.exe` und `libmpv-2.dll` im selben Ordner lassen. Mit **F2** registrieren und Dateitypen unter Standard-Apps wählen. Die Windows-Dateien sind unsigniert. Bitte Prüfsummen vergleichen.

Empfohlen werden Debian ab 12 oder Ubuntu ab 24.04. Für ARM64 unten amd64 durch arm64 ersetzen. Die portable Ausgabe braucht libmpv2 und Zenity.

```sh
sudo apt install ./zplayer_0.8.0_amd64.deb
```

Windows lädt stabile Updates im Hintergrund von GitHub und prüft sie. F5 bestätigt die Installation. Unter F4 lässt sich der Download abschalten. Wer die Vorabversion 0.8.0 nutzt, lädt die stabile Ausgabe manuell herunter.

Bedienoberfläche auf Englisch sowie in vereinfachtem und traditionellem Chinesisch. Die ARM64-Pakete wurden per Cross-Compilation erstellt und noch nicht auf ARM64-Geräten getestet.

## Messwerte

| Messwerte | 0.6.1 | 0.8.0 | Δ |
| --- | ---: | ---: | ---: |
| Wartezeit nach mehreren Sprüngen | 872 ms | **606 ms** | 30.5% weniger Wartezeit |
| Erstes Bild | 255 ms | 277 ms | +22 ms |
| Windows x64 ZIP | 22.7 MiB | **15.7 MiB** | 31% kleiner |

Linux x64 mit Softwaredecodierung, H.264 in 1080p. Median je Version aus 8 Messungen vom letzten der 12 Tastendrücke nach rechts bis zum Erreichen des Ziels sowie 20 Starts bis zum ersten sichtbaren Bild. Der Start dauerte 22 ms länger. Vergleich des alten Standard-ZIPs mit dem neuen portablen ZIP mit Systemschriften.

[Messverfahren](benchmarks/0.8.0.md) · [D3D11VA / 4K / 8K](benchmark.md)

## Wiedergabe

| Helle Einstellungen | Dunkle Wiedergabeliste |
| :---: | :---: |
| [![Helle Einstellungen](brand/prefs-light.png)](brand/prefs-light.png) | [![Dunkle Wiedergabeliste](brand/queue-dark.png)](brand/queue-dark.png) |

| Taste | Funktion |
| --- | --- |
| **Ctrl+O** | Videos öffnen oder hineinziehen. Mehrere Dateien werden nacheinander abgespielt. |
| **L · Ctrl+L · Ctrl+Shift+S** | Liste anzeigen, Dateien hinzufügen oder als M3U8 speichern. |
| **← → · F3** | Kurz drücken für genaue Sprünge, halten für eine Vorschau der Schlüsselbilder. Beim Loslassen wird das Ziel angesteuert. F3 schaltet das Ausblenden der Leiste um. |
| **J · V · A** | Untertitel wechseln, einblenden oder ausblenden und Tonspur wechseln. Gleichnamige Untertitel werden automatisch geladen. |
| **Rechtsklick · Z** | 12 Geschwindigkeiten von 0,25× bis 4×. Z setzt auf Normaltempo zurück. |
| **F4 · F6** | Helles oder dunkles Design, Fortsetzen und Sprungweite wählen. F6 lädt skin.ini neu. |
| **I** | Decoder und ausgelassene Bilder prüfen. Windows bevorzugt D3D11VA. Experimentelles Zero-Copy unter F4 aktivieren und neu starten. |

[Mitwirken](../CONTRIBUTING.md) · [skin.ini](../assets/skin.ini) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/workflows/check.yml)

## Selbst kompilieren

Rust ab Version 1.85 erforderlich.

```sh
cargo build --release --locked
```

## Quellen und Lizenz

[AGPL-3.0-only](../LICENSE) · [libmpv](https://mpv.io/) · [Microsoft Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) ([MIT](../assets/Fluent-LICENSE.txt)) · [Argus](https://github.com/Ray-lea/Argus)

Windows x64 · Wine · [Earthrise](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg) NASA / Bill Anders · AS08-14-2383
