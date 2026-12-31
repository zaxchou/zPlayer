<div align="center">

[![zPlayer · Windows · 0.3 s · 13 MB · Light & dark](brand/cover.png)](https://github.com/zaxchou/zPlayer/releases/latest)

**Rapide, léger et élégant.** Un lecteur Windows écrit en Rust. La vidéo de test a démarré en **0,25 s**. Environ **13 Mo** pour l’installateur x64, avec un thème clair et un thème sombre. <sup>[↗ 1.4.0](benchmarks/1.4.0.md)</sup>

Gardez ← ou → enfoncée d’une main pour prévisualiser, puis relâchez pour viser précisément. F3 masque automatiquement la barre pour laisser les sous-titres visibles.

[Version stable 1.4.2](https://github.com/zaxchou/zPlayer/releases/latest)　·　[Historique](../CHANGELOG.md)　·　[Protocole](benchmarks/1.4.0.md)　·　[Signaler un problème](https://github.com/zaxchou/zPlayer/issues/new/choose)

[简体中文](../README.md)　·　[English](README.en.md)　·　[繁體中文](README.zh-TW.md)　·　[Español](README.es.md)　·　[Deutsch](README.de.md)　·　[日本語](README.ja.md)　·　[한국어](README.ko.md) <br>
**Français**　·　[Русский](README.ru.md)　·　[Türkçe](README.tr.md)　·　[Português (Brasil)](README.pt-BR.md)　·　[Українська](README.uk.md)　·　[العربية](README.ar.md)

</div>

## Choisir un téléchargement

| 1.4.2 | Installation | Portable |
| --- | --- | --- |
| **Windows x64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-x64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-x64-portable.zip) |
| **Windows ARM64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-arm64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-arm64-portable.zip) |
| **Linux x64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zplayer_1.4.2_amd64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Linux-x64-portable.tar.xz) |
| **Linux ARM64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zplayer_1.4.2_arm64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Linux-arm64-portable.tar.xz) |

[SHA256SUMS.txt](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/SHA256SUMS.txt)

Sous Windows, installez le lecteur pour votre compte ou extrayez tout le ZIP. Lancez `zPlayer.exe` en laissant `libmpv-2.dll` à côté. Après la mise à jour, appuyez sur **F2** et choisissez **Add or repair** (**Oui** en version 0.8.2). Dans les applications par défaut de Windows, choisissez séparément le lecteur de musique et de vidéos. Les fichiers Windows ne sont pas signés. Vérifiez les sommes de contrôle.

Dans F4, désactivez l’effacement de la liste à la fermeture pour enregistrer les chemins locaux et restaurer la liste sans lecture automatique.

Utilisez Debian 12 ou Ubuntu 24.04 ou une version ultérieure. Pour ARM64, remplacez amd64 par arm64. La version portable nécessite libmpv2 et Zenity.

```sh
sudo apt install ./zplayer_1.4.2_amd64.deb
```

Au premier lancement, zPlayer utilise la langue du système. Survolez un bouton pour afficher une infobulle. Appuyez sur **F1** pour les raccourcis ou sur **F12** pour les notes de version.

Dans F4, choisissez parmi 13 langues, trois tailles de texte et deux densités. Sous Windows, suivez le téléchargement puis redémarrez en un clic pour appliquer la mise à jour. Le redémarrage automatique au repos est facultatif. Sous Windows, appuyez sur **F5** pour rechercher des mises à jour.

Les paquets ARM64 sont issus d’une compilation croisée et restent à tester sur du matériel ARM64.

## Comparaison sous Windows

**Délai avant la première image** · **[1.4.0 · Résultats](benchmarks/1.4.0.md)**

Sur deux machines virtuelles Windows, le temps d’ouverture de la vidéo 1080p sans piste audio a diminué de 39 % après préchauffage par rapport à la version 1.3.0. Aucun gain avec un cache vide. Le tableau présente un autre essai.

| Windows x64 | Taille de l’installateur | Avec piste audio | Sans piste audio |
| --- | ---: | ---: | ---: |
| **zPlayer 1.4.0** | **13.0 MB** | **226 ms** | **249.5 ms** |
| PotPlayer 26.10.21 | 51.3 MB | — | 1637.5 ms |
| VLC 3.0.24 | 46.3 MB | 573 ms | 763.5 ms |

<details>
<summary>0.8.0 · 1080p</summary>

| Windows x64 | Taille de l’installateur | Avec piste audio | Sans piste audio |
| --- | ---: | ---: | ---: |
| **zPlayer 0.8.0** | **12.8 MB** | **348 ms** | **275 ms** |
| PotPlayer 26.10.21 | 51.3 MB | — | 1104.5 ms |
| VLC 3.0.24 | 46.3 MB | 608 ms | 434 ms |

Même PC Windows et même vidéo 1080p. Après un essai par lecteur, médiane de six démarrages dans un ordre alterné.

[Méthode et sources](benchmarks/windows-players.md) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/runs/52829553438) · [D3D11VA / 4K / 8K](benchmark.md)
</details>

## Lecture

| Réglages clairs | Liste en mode sombre |
| :---: | :---: |
| [![Réglages clairs](brand/prefs-light.png)](brand/prefs-light.png) | [![Liste en mode sombre](brand/queue-dark.png)](brand/queue-dark.png) |

| Raccourci | Action |
| --- | --- |
| **Ctrl+O** | Ouvrir ou déposer des vidéos pour les lire dans l’ordre. |
| **L · Ctrl+L · Ctrl+Shift+S** | Afficher la liste, ajouter des fichiers ou exporter en M3U8. |
| **Ctrl+Shift+L** | Ajouter les médias suivants du dossier dans l’ordre naturel. |
| **Ctrl+J · Ctrl+B** | Changer le deuxième sous-titre ou afficher le fond du texte. |
| **F1 · Tab · F8** | F1 ouvre les raccourcis, Tab change de page et F8 active ou désactive le mode mini. |
| **← → · F3** | Appuyer une fois pour un saut précis. Maintenir pour voir les images clés, puis relâcher pour atteindre la cible. F3 active ou désactive le masquage de la barre. |
| **, · . · Home** | La virgule et le point permettent de reculer ou d’avancer d’une image. Début revient au début du fichier. |
| **Ctrl+↑ ↓ · Ctrl+← → · Ctrl+0** | Ctrl+↑/↓ règle la taille des sous-titres et Ctrl+←/→ leur décalage. Ctrl+0 réinitialise les deux réglages. Seul le fichier en cours est concerné. |
| **J · V · A** | Changer de sous-titres, les masquer ou les afficher, changer de piste audio. Les sous-titres de même nom sont chargés automatiquement. |
| **Clic droit · Z** | Choisir parmi 12 vitesses de 0,25× à 4×. Z rétablit la vitesse normale. |
| **F4 · F6** | Régler le thème clair ou sombre, la reprise et la durée du saut. F6 recharge skin.ini. |
| **I** | Comparer les dimensions de la vidéo et de la fenêtre et vérifier la mise à l’échelle. Vérifier le décodeur et les images perdues. Windows privilégie D3D11VA. Activer le mode expérimental sans copie dans F4 et redémarrer. |

[Contribuer](../CONTRIBUTING.md) · [skin.ini](../assets/skin.ini) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/workflows/check.yml)

## Compilation

Rust 1.85 ou ultérieur requis.

```sh
cargo build --release --locked
```

## Crédits et licence

[AGPL-3.0-only](../LICENSE) · [libmpv](https://mpv.io/) · [Microsoft Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) ([MIT](../assets/Fluent-LICENSE.txt)) · [Argus](https://github.com/Ray-lea/Argus)

Windows x64 · Wine · [Earthrise](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg) NASA / Bill Anders · AS08-14-2383
