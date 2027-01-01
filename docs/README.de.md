<div align="center">

[![zPlayer · Erstes Bild nach etwa 0,2 s · Klein · Schnell · Schön](brand/cover-wave-en.png)](https://github.com/zaxchou/zPlayer/releases/latest)

**zPlayer ist ein quelloffener Mediaplayer für Windows und Linux, entwickelt mit Rust und libmpv.**

[简体中文](../README.md)　·　[English](README.en.md)　·　[繁體中文](README.zh-TW.md)　·　[Español](README.es.md)　·　**Deutsch**　·　[日本語](README.ja.md)　·　[한국어](README.ko.md) <br>
[Français](README.fr.md)　·　[Русский](README.ru.md)　·　[Türkçe](README.tr.md)　·　[Português (Brasil)](README.pt-BR.md)　·　[Українська](README.uk.md)　·　[العربية](README.ar.md)

**Schnell, schlank und schön.** Das Testvideo startete in **0,2 s**. Der x64-Installer ist rund **13 MB** klein. Helles und dunkles Design zur Wahl. <sup>[↗ 1.4.3](benchmarks/1.4.3.md)</sup>

Mit einer Hand spulen. Für die Vorschau ← oder → gedrückt halten, zum genauen Springen loslassen. F3 blendet die Leiste automatisch aus und hält Untertitel frei.

[Stabile Version 1.4.4](https://github.com/zaxchou/zPlayer/releases/latest)　·　[Änderungen](../CHANGELOG.md)　·　[Wiedergabesteuerung](brand/earthrise.png)　·　[Messverfahren](benchmarks/1.4.3.md)　·　[Fehler melden](https://github.com/zaxchou/zPlayer/issues/new/choose)

</div>

## Download auswählen

| 1.4.4 | Installation | Portabel |
| --- | --- | --- |
| **Windows x64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zPlayer-1.4.4-Windows-x64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zPlayer-1.4.4-Windows-x64-portable.zip) |
| **Windows ARM64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zPlayer-1.4.4-Windows-arm64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zPlayer-1.4.4-Windows-arm64-portable.zip) |
| **Linux x64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zplayer_1.4.4_amd64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zPlayer-1.4.4-Linux-x64-portable.tar.xz) |
| **Linux ARM64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zplayer_1.4.4_arm64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zPlayer-1.4.4-Linux-arm64-portable.tar.xz) |

[SHA256SUMS.txt](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/SHA256SUMS.txt)

Unter Windows für das eigene Konto installieren oder das ZIP vollständig entpacken. `zPlayer.exe` und `libmpv-2.dll` im selben Ordner lassen. Nach dem Update **F2** drücken und **Einrichten** wählen. In den Windows-Standard-Apps Musik und Video getrennt zuweisen. Die Windows-Dateien sind unsigniert. Bitte Prüfsummen vergleichen.

In F4 das Leeren beim Beenden deaktivieren. Dann werden lokale Dateipfade gespeichert und die Liste beim Start ohne automatische Wiedergabe geladen.

Empfohlen werden Debian ab 12 oder Ubuntu ab 24.04. Für ARM64 unten amd64 durch arm64 ersetzen. Die portable Ausgabe braucht libmpv2 und Zenity.

```sh
sudo apt install ./zplayer_1.4.4_amd64.deb
```

Beim ersten Start übernimmt zPlayer die Systemsprache. Halte den Mauszeiger über eine Schaltfläche, um einen Hinweis zu sehen. **F1** zeigt die Tastenkürzel. Mit [**F12**](brand/about.png) öffnest du „Info und Updates“ im Player. Dort findest du die Versionshinweise und kannst Probleme auf GitHub melden.

Unter F4 stehen 13 Sprachen, drei Schriftgrößen und zwei Layouts zur Wahl. Windows zeigt den Downloadfortschritt an. Ein Klick startet zPlayer mit dem Update neu. Der automatische Neustart im Leerlauf ist optional. Mit **F5** unter Windows nach Updates suchen.

Die ARM64-Pakete wurden per Cross-Compilation erstellt und noch nicht auf ARM64-Geräten getestet.

## Windows-Player im Vergleich

**Start bis zum ersten Bild** · **[1.4.3 · Messergebnisse](benchmarks/1.4.3.md)**

| Windows x64 | Installationsdatei | Mit Tonspur | Ohne Tonspur |
| --- | ---: | ---: | ---: |
| **zPlayer 1.4.3** | **13.1 MB** | **211 ms** | **184 ms** |
| PotPlayer 26.10.21 | 51.3 MB | — | 1227.5 ms |
| VLC 3.0.24 | 46.3 MB | 624 ms | 508.5 ms |

Jede Spalte stammt von einer eigenen Windows-VM. Nach einem Probelauf öffnete jeder Player abwechselnd denselben 1080p-Clip. Angegeben ist der Median aus sechs Starts. Mit Tonspur zeigte PotPlayer kein Bild.

[CSV](benchmarks/windows-1.4.3.csv) · [GitHub Actions · H.264](https://github.com/zaxchou/zPlayer/actions/runs/53036349007) · [GitHub Actions · H.264 + AAC](https://github.com/zaxchou/zPlayer/actions/runs/53036352381)

## Wiedergabe

| Helle Einstellungen | Dunkle Wiedergabeliste |
| :---: | :---: |
| [![Helle Einstellungen](brand/prefs-light.png)](brand/prefs-light.png) | [![Dunkle Wiedergabeliste](brand/queue-dark.png)](brand/queue-dark.png) |

| Taste | Funktion |
| --- | --- |
| **Ctrl+O** | Videos öffnen oder hineinziehen. Mehrere Dateien werden nacheinander abgespielt. |
| **L · Ctrl+L · Ctrl+Shift+S** | Liste anzeigen, Dateien hinzufügen oder als M3U8 speichern. |
| **Ctrl+Shift+L** | Die übrigen Medien im Ordner in natürlicher Reihenfolge anhängen. |
| **Ctrl+J · Ctrl+B** | Zweiten Untertitel wechseln oder Texthintergrund ein- und ausschalten. |
| **F1 · Tab · F8** | F1 öffnet die Tastenkürzel, Tab blättert, F8 schaltet den Mini-Modus um. |
| **← → · F3** | Kurz drücken für genaue Sprünge, halten für eine Vorschau der Schlüsselbilder. Beim Loslassen wird das Ziel angesteuert. F3 schaltet das Ausblenden der Leiste um. |
| **, · . · Home** | Mit Komma und Punkt gehst du ein Bild zurück oder vor. Pos1 springt zum Anfang. |
| **Ctrl+↑ ↓ · Ctrl+← → · Ctrl+0** | Ctrl+↑/↓ ändert die Untertitelgröße, Ctrl+←/→ den Zeitversatz. Ctrl+0 setzt beides zurück. Die Änderungen gelten nur für die aktuelle Datei. |
| **J · V · A** | Untertitel wechseln, einblenden oder ausblenden und Tonspur wechseln. Gleichnamige Untertitel werden automatisch geladen. |
| **Rechtsklick · Z** | 12 Geschwindigkeiten von 0,25× bis 4×. Z setzt auf Normaltempo zurück. Lege das **Standardtempo** fest. Vorübergehende Änderungen gelten dann nur für die aktuelle Datei. |
| **F4 · F6** | Helles oder dunkles Design, Fortsetzen und Sprungweite wählen. F6 lädt skin.ini neu. |
| **I** | Video- und Fenstergröße sowie Anzeigeskalierung prüfen. Decoder und ausgelassene Bilder prüfen. Windows bevorzugt D3D11VA. Experimentelles Zero-Copy unter F4 aktivieren und neu starten. |

[Mitwirken](../CONTRIBUTING.md) · [skin.ini](../assets/skin.ini) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/workflows/check.yml)

## Selbst kompilieren

Rust ab Version 1.88 erforderlich.

```sh
cargo build --release --locked
```

## Quellen und Lizenz

[AGPL-3.0-only](../LICENSE) · [libmpv](https://mpv.io/) · [Microsoft Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) ([MIT](../assets/Fluent-LICENSE.txt)) · [Argus](https://github.com/Ray-lea/Argus)

Windows x64 · Wine · [Earthrise](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg) NASA / Bill Anders · AS08-14-2383
