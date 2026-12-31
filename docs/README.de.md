<div align="center">

[![zPlayer · Windows · 0.3 s · 13 MB · Light & dark](brand/cover.png)](https://github.com/zaxchou/zPlayer/releases/latest)

**Schnell, schlank und schön.** Ein Windows-Videoplayer in Rust. Das Testvideo startete in **0,25 s**. Der x64-Installer ist rund **13 MB** klein. Helles und dunkles Design zur Wahl. <sup>[↗ 1.4.0](benchmarks/1.4.0.md)</sup>

Mit einer Hand spulen. Für die Vorschau ← oder → gedrückt halten, zum genauen Springen loslassen. F3 blendet die Leiste automatisch aus und hält Untertitel frei.

[Stabile Version 1.4.2](https://github.com/zaxchou/zPlayer/releases/latest)　·　[Änderungen](../CHANGELOG.md)　·　[Messverfahren](benchmarks/1.4.0.md)　·　[Fehler melden](https://github.com/zaxchou/zPlayer/issues/new/choose)

[简体中文](../README.md)　·　[English](README.en.md)　·　[繁體中文](README.zh-TW.md)　·　[Español](README.es.md)　·　**Deutsch**　·　[日本語](README.ja.md)　·　[한국어](README.ko.md) <br>
[Français](README.fr.md)　·　[Русский](README.ru.md)　·　[Türkçe](README.tr.md)　·　[Português (Brasil)](README.pt-BR.md)　·　[Українська](README.uk.md)　·　[العربية](README.ar.md)

</div>

## Download auswählen

| 1.4.2 | Installation | Portabel |
| --- | --- | --- |
| **Windows x64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-x64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-x64-portable.zip) |
| **Windows ARM64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-arm64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-arm64-portable.zip) |
| **Linux x64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zplayer_1.4.2_amd64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Linux-x64-portable.tar.xz) |
| **Linux ARM64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zplayer_1.4.2_arm64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Linux-arm64-portable.tar.xz) |

[SHA256SUMS.txt](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/SHA256SUMS.txt)

Unter Windows für das eigene Konto installieren oder das ZIP vollständig entpacken. `zPlayer.exe` und `libmpv-2.dll` im selben Ordner lassen. Nach dem Update **F2** drücken und **Add or repair** wählen (in 0.8.2 **Ja**). In den Windows-Standard-Apps Musik und Video getrennt zuweisen. Die Windows-Dateien sind unsigniert. Bitte Prüfsummen vergleichen.

In F4 das Leeren beim Beenden deaktivieren. Dann werden lokale Dateipfade gespeichert und die Liste beim Start ohne automatische Wiedergabe geladen.

Empfohlen werden Debian ab 12 oder Ubuntu ab 24.04. Für ARM64 unten amd64 durch arm64 ersetzen. Die portable Ausgabe braucht libmpv2 und Zenity.

```sh
sudo apt install ./zplayer_1.4.2_amd64.deb
```

Beim ersten Start übernimmt zPlayer die Systemsprache. Halte den Mauszeiger über eine Schaltfläche, um einen Hinweis zu sehen. **F1** zeigt die Tastenkürzel, **F12** die Versionshinweise.

Unter F4 stehen 13 Sprachen, drei Schriftgrößen und zwei Layouts zur Wahl. Windows zeigt den Downloadfortschritt an. Ein Klick startet zPlayer mit dem Update neu. Der automatische Neustart im Leerlauf ist optional. Mit **F5** unter Windows nach Updates suchen.

Die ARM64-Pakete wurden per Cross-Compilation erstellt und noch nicht auf ARM64-Geräten getestet.

## Windows-Player im Vergleich

**Start bis zum ersten Bild** · **[1.4.0 · Messergebnisse](benchmarks/1.4.0.md)**

Auf zwei Windows-VMs öffnete sich das 1080p-Video ohne Ton nach dem Aufwärmen rund 39 % schneller als mit 1.3.0. Bei leerem Shader-Cache gab es keinen Vorteil. Die Tabelle zeigt einen separaten Vergleich.

| Windows x64 | Installationsdatei | Mit Tonspur | Ohne Tonspur |
| --- | ---: | ---: | ---: |
| **zPlayer 1.4.0** | **13.0 MB** | **226 ms** | **249.5 ms** |
| PotPlayer 26.10.21 | 51.3 MB | — | 1637.5 ms |
| VLC 3.0.24 | 46.3 MB | 573 ms | 763.5 ms |

<details>
<summary>0.8.0 · 1080p</summary>

| Windows x64 | Installationsdatei | Mit Tonspur | Ohne Tonspur |
| --- | ---: | ---: | ---: |
| **zPlayer 0.8.0** | **12.8 MB** | **348 ms** | **275 ms** |
| PotPlayer 26.10.21 | 51.3 MB | — | 1104.5 ms |
| VLC 3.0.24 | 46.3 MB | 608 ms | 434 ms |

Derselbe Windows-Rechner und derselbe 1080p-Clip. Je ein Testlauf zum Aufwärmen, dann der Median aus sechs Starts in wechselnder Reihenfolge.

[Messverfahren und Quellen](benchmarks/windows-players.md) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/runs/52829553438) · [D3D11VA / 4K / 8K](benchmark.md)
</details>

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
| **Rechtsklick · Z** | 12 Geschwindigkeiten von 0,25× bis 4×. Z setzt auf Normaltempo zurück. |
| **F4 · F6** | Helles oder dunkles Design, Fortsetzen und Sprungweite wählen. F6 lädt skin.ini neu. |
| **I** | Video- und Fenstergröße sowie Anzeigeskalierung prüfen. Decoder und ausgelassene Bilder prüfen. Windows bevorzugt D3D11VA. Experimentelles Zero-Copy unter F4 aktivieren und neu starten. |

[Mitwirken](../CONTRIBUTING.md) · [skin.ini](../assets/skin.ini) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/workflows/check.yml)

## Selbst kompilieren

Rust ab Version 1.85 erforderlich.

```sh
cargo build --release --locked
```

## Quellen und Lizenz

[AGPL-3.0-only](../LICENSE) · [libmpv](https://mpv.io/) · [Microsoft Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) ([MIT](../assets/Fluent-LICENSE.txt)) · [Argus](https://github.com/Ray-lea/Argus)

Windows x64 · Wine · [Earthrise](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg) NASA / Bill Anders · AS08-14-2383
