<div align="center">

[![zPlayer · Earthrise · Rust + libmpv · Windows / Linux](brand/cover.png)](https://github.com/zaxchou/zPlayer/releases/latest)

**zPlayer** · Un lecteur vidéo léger écrit en Rust avec libmpv. Avancez avec les flèches et les commandes s’effacent pour laisser les sous-titres visibles.

[Version stable](https://github.com/zaxchou/zPlayer/releases/latest)　·　[Historique](../CHANGELOG.md)　·　[Protocole](benchmarks/0.8.0.md)　·　[Signaler un problème](https://github.com/zaxchou/zPlayer/issues/new/choose)

[简体中文](../README.md)　·　[English](README.en.md)　·　[繁體中文](README.zh-TW.md)　·　[Español](README.es.md)　·　[Deutsch](README.de.md)　·　[日本語](README.ja.md)　·　[한국어](README.ko.md) <br>
**Français**　·　[Русский](README.ru.md)　·　[Türkçe](README.tr.md)　·　[Português (Brasil)](README.pt-BR.md)　·　[Українська](README.uk.md)　·　[العربية](README.ar.md)

</div>

## Choisir un téléchargement

| 0.8.0 Preview 7 | Installation | Portable |
| --- | --- | --- |
| **Windows x64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-x64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-x64-portable.zip) |
| **Windows ARM64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-arm64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-arm64-portable.zip) |
| **Linux x64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zplayer_0.8.0_amd64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Linux-x64-portable.tar.xz) |
| **Linux ARM64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zplayer_0.8.0_arm64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Linux-arm64-portable.tar.xz) |

[SHA256SUMS.txt](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/SHA256SUMS.txt)

Sous Windows, installez le lecteur pour votre compte ou extrayez tout le ZIP. Lancez `zPlayer.exe` en laissant `libmpv-2.dll` à côté. Appuyez sur **F2**, puis choisissez les formats dans Applications par défaut. Les fichiers Windows ne sont pas signés. Vérifiez les sommes de contrôle.

Utilisez Debian 12 ou Ubuntu 24.04 ou une version ultérieure. Pour ARM64, remplacez amd64 par arm64. La version portable nécessite libmpv2 et Zenity.

```sh
sudo apt install ./zplayer_0.8.0_amd64.deb
```

Sous Windows, les mises à jour stables sont téléchargées depuis GitHub et vérifiées en arrière-plan. F5 confirme l’installation. F4 permet de désactiver le téléchargement automatique. Depuis une préversion de 0.8.0, téléchargez la version stable manuellement.

Interface en anglais, chinois simplifié et chinois traditionnel. Les paquets ARM64 sont issus d’une compilation croisée et restent à tester sur du matériel ARM64.

## Mesures

| Mesures | 0.6.1 | 0.8.0 | Δ |
| --- | ---: | ---: | ---: |
| Attente après plusieurs sauts | 872 ms | **606 ms** | 30.5% de temps en moins |
| Première image | 255 ms | 277 ms | +22 ms |
| Windows x64 ZIP | 22.7 MiB | **15.7 MiB** | 31% plus petit |

Linux x64, décodage logiciel H.264 en 1080p. Médianes par version sur 8 essais entre la fin de 12 pressions sur la flèche droite et l’arrivée du moteur à destination, puis sur 20 démarrages jusqu’à la première image visible. Le démarrage a pris 22 ms de plus. Taille de l’ancien ZIP standard comparée à celle du nouveau ZIP portable utilisant les polices système.

[Protocole](benchmarks/0.8.0.md) · [D3D11VA / 4K / 8K](benchmark.md)

## Lecture

| Réglages clairs | Liste en mode sombre |
| :---: | :---: |
| [![Réglages clairs](brand/prefs-light.png)](brand/prefs-light.png) | [![Liste en mode sombre](brand/queue-dark.png)](brand/queue-dark.png) |

| Raccourci | Action |
| --- | --- |
| **Ctrl+O** | Ouvrir ou déposer des vidéos pour les lire dans l’ordre. |
| **L · Ctrl+L · Ctrl+Shift+S** | Afficher la liste, ajouter des fichiers ou exporter en M3U8. |
| **← → · F3** | Appuyer une fois pour un saut précis. Maintenir pour voir les images clés, puis relâcher pour atteindre la cible. F3 active ou désactive le masquage de la barre. |
| **J · V · A** | Changer de sous-titres, les masquer ou les afficher, changer de piste audio. Les sous-titres de même nom sont chargés automatiquement. |
| **Clic droit · Z** | Choisir parmi 12 vitesses de 0,25× à 4×. Z rétablit la vitesse normale. |
| **F4 · F6** | Régler le thème clair ou sombre, la reprise et la durée du saut. F6 recharge skin.ini. |
| **I** | Vérifier le décodeur et les images perdues. Windows privilégie D3D11VA. Activer le mode expérimental sans copie dans F4 et redémarrer. |

[Contribuer](../CONTRIBUTING.md) · [skin.ini](../assets/skin.ini) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/workflows/check.yml)

## Compilation

Rust 1.85 ou ultérieur requis.

```sh
cargo build --release --locked
```

## Crédits et licence

[AGPL-3.0-only](../LICENSE) · [libmpv](https://mpv.io/) · [Microsoft Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) ([MIT](../assets/Fluent-LICENSE.txt)) · [Argus](https://github.com/Ray-lea/Argus)

Windows x64 · Wine · [Earthrise](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg) NASA / Bill Anders · AS08-14-2383
