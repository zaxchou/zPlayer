<div align="center">

[![zPlayer · Première image en environ 0,2 s · Léger · Rapide · Élégant](brand/cover-wave-en.png)](https://github.com/zaxchou/zPlayer/releases/latest)

**zPlayer est un lecteur multimédia open source pour Windows et Linux, développé avec Rust et libmpv.**

[简体中文](../README.md)　·　[English](README.en.md)　·　[繁體中文](README.zh-TW.md)　·　[Español](README.es.md)　·　[Deutsch](README.de.md)　·　[日本語](README.ja.md)　·　[한국어](README.ko.md) <br>
**Français**　·　[Русский](README.ru.md)　·　[Türkçe](README.tr.md)　·　[Português (Brasil)](README.pt-BR.md)　·　[Українська](README.uk.md)　·　[العربية](README.ar.md)

**Rapide, léger et élégant.** La vidéo de test a démarré en **0,2 s**. Environ **13 Mo** pour l’installateur x64, avec un thème clair et un thème sombre. <sup>[↗ 1.4.3](benchmarks/1.4.3.md)</sup>

Gardez ← ou → enfoncée d’une main pour prévisualiser, puis relâchez pour viser précisément. F3 masque automatiquement la barre pour laisser les sous-titres visibles.

[Version stable 1.4.4](https://github.com/zaxchou/zPlayer/releases/latest)　·　[Historique](../CHANGELOG.md)　·　[Commandes de lecture](brand/earthrise.png)　·　[Protocole](benchmarks/1.4.3.md)　·　[Signaler un problème](https://github.com/zaxchou/zPlayer/issues/new/choose)

</div>

## Choisir un téléchargement

| 1.4.4 | Installation | Portable |
| --- | --- | --- |
| **Windows x64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zPlayer-1.4.4-Windows-x64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zPlayer-1.4.4-Windows-x64-portable.zip) |
| **Windows ARM64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zPlayer-1.4.4-Windows-arm64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zPlayer-1.4.4-Windows-arm64-portable.zip) |
| **Linux x64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zplayer_1.4.4_amd64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zPlayer-1.4.4-Linux-x64-portable.tar.xz) |
| **Linux ARM64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zplayer_1.4.4_arm64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zPlayer-1.4.4-Linux-arm64-portable.tar.xz) |

[SHA256SUMS.txt](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/SHA256SUMS.txt)

Sous Windows, installez le lecteur pour votre compte ou extrayez tout le ZIP. Lancez `zPlayer.exe` en laissant `libmpv-2.dll` à côté. Après la mise à jour, appuyez sur **F2** et choisissez **Ajouter / réparer**. Dans les applications par défaut de Windows, choisissez séparément le lecteur de musique et de vidéos. Les fichiers Windows ne sont pas signés. Vérifiez les sommes de contrôle.

Dans F4, désactivez l’effacement de la liste à la fermeture pour enregistrer les chemins locaux et restaurer la liste sans lecture automatique.

Utilisez Debian 12 ou Ubuntu 24.04 ou une version ultérieure. Pour ARM64, remplacez amd64 par arm64. La version portable nécessite libmpv2 et Zenity.

```sh
sudo apt install ./zplayer_1.4.4_amd64.deb
```

Au premier lancement, zPlayer utilise la langue du système. Survolez un bouton pour afficher une infobulle. Appuyez sur **F1** pour les raccourcis. Appuyez sur [**F12**](brand/about.png) pour ouvrir « À propos et mises à jour » dans le lecteur, consulter les nouveautés ou signaler un problème sur GitHub.

Dans F4, choisissez parmi 13 langues, trois tailles de texte et deux densités. Sous Windows, suivez le téléchargement puis redémarrez en un clic pour appliquer la mise à jour. Le redémarrage automatique au repos est facultatif. Sous Windows, appuyez sur **F5** pour rechercher des mises à jour.

Les paquets ARM64 sont issus d’une compilation croisée et restent à tester sur du matériel ARM64.

## Comparaison sous Windows

**Délai avant la première image** · **[1.4.3 · Résultats](benchmarks/1.4.3.md)**

| Windows x64 | Taille de l’installateur | Avec piste audio | Sans piste audio |
| --- | ---: | ---: | ---: |
| **zPlayer 1.4.3** | **13.1 MB** | **211 ms** | **184 ms** |
| PotPlayer 26.10.21 | 51.3 MB | — | 1227.5 ms |
| VLC 3.0.24 | 46.3 MB | 624 ms | 508.5 ms |

Chaque colonne correspond à une machine virtuelle Windows distincte. Après un lancement de chauffe, les lecteurs ont ouvert à tour de rôle la même vidéo 1080p. Les valeurs sont les médianes de six essais. PotPlayer n’a pas affiché d’image avec la piste audio.

[CSV](benchmarks/windows-1.4.3.csv) · [GitHub Actions · H.264](https://github.com/zaxchou/zPlayer/actions/runs/53036349007) · [GitHub Actions · H.264 + AAC](https://github.com/zaxchou/zPlayer/actions/runs/53036352381)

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
| **Clic droit · Z** | Choisir parmi 12 vitesses de 0,25× à 4×. Z rétablit la vitesse normale. Choisissez **Vitesse par défaut** pour enregistrer votre préférence. Les changements temporaires ne concernent alors que le fichier en cours. |
| **F4 · F6** | Régler le thème clair ou sombre, la reprise et la durée du saut. F6 recharge skin.ini. |
| **I** | Comparer les dimensions de la vidéo et de la fenêtre et vérifier la mise à l’échelle. Vérifier le décodeur et les images perdues. Windows privilégie D3D11VA. Activer le mode expérimental sans copie dans F4 et redémarrer. |

[Contribuer](../CONTRIBUTING.md) · [skin.ini](../assets/skin.ini) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/workflows/check.yml)

## Compilation

Rust 1.88 ou ultérieur requis.

```sh
cargo build --release --locked
```

## Crédits et licence

[AGPL-3.0-only](../LICENSE) · [libmpv](https://mpv.io/) · [Microsoft Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) ([MIT](../assets/Fluent-LICENSE.txt)) · [Argus](https://github.com/Ray-lea/Argus)

Windows x64 · Wine · [Earthrise](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg) NASA / Bill Anders · AS08-14-2383
