<div align="center">

[![zPlayer · Primer fotograma en unos 0,2 s · Ligero · Rápido · Elegante](brand/cover-wave-en.png)](https://github.com/zaxchou/zPlayer/releases/latest)

**zPlayer es un reproductor multimedia de código abierto para Windows y Linux, desarrollado con Rust y libmpv.**

[简体中文](../README.md)　·　[English](README.en.md)　·　[繁體中文](README.zh-TW.md)　·　**Español**　·　[Deutsch](README.de.md)　·　[日本語](README.ja.md)　·　[한국어](README.ko.md) <br>
[Français](README.fr.md)　·　[Русский](README.ru.md)　·　[Türkçe](README.tr.md)　·　[Português (Brasil)](README.pt-BR.md)　·　[Українська](README.uk.md)　·　[العربية](README.ar.md)

**Rápido, ligero y elegante.** El vídeo de prueba empezó en **0,2 s**. Instalador x64 de unos **13 MB** y temas claro y oscuro. <sup>[↗ 1.4.3](benchmarks/1.4.3.md)</sup>

Avanza o retrocede con una mano. Mantén pulsada ← o → para previsualizar y suelta para saltar con precisión. F3 oculta la barra para dejar los subtítulos a la vista.

[Descargar versión estable 1.4.4](https://github.com/zaxchou/zPlayer/releases/latest)　·　[Historial](../CHANGELOG.md)　·　[Controles de reproducción](brand/earthrise.png)　·　[Metodología](benchmarks/1.4.3.md)　·　[Informar de un error](https://github.com/zaxchou/zPlayer/issues/new/choose)

</div>

## Elige tu descarga

| 1.4.4 | Instalador | Portátil |
| --- | --- | --- |
| **Windows x64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zPlayer-1.4.4-Windows-x64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zPlayer-1.4.4-Windows-x64-portable.zip) |
| **Windows ARM64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zPlayer-1.4.4-Windows-arm64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zPlayer-1.4.4-Windows-arm64-portable.zip) |
| **Linux x64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zplayer_1.4.4_amd64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zPlayer-1.4.4-Linux-x64-portable.tar.xz) |
| **Linux ARM64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zplayer_1.4.4_arm64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zPlayer-1.4.4-Linux-arm64-portable.tar.xz) |

[SHA256SUMS.txt](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/SHA256SUMS.txt)

En Windows, instala para tu cuenta o extrae el ZIP completo y abre `zPlayer.exe` junto a `libmpv-2.dll`. Tras actualizar, pulsa **F2** y elige **Añadir / reparar**. En las aplicaciones predeterminadas de Windows, elige por separado el reproductor de música y el de vídeo. Los binarios de Windows no están firmados. Comprueba las sumas de verificación.

En F4, desactiva la opción de borrar la lista al salir para guardar las rutas locales y recuperar la lista sin iniciar la reproducción.

Se recomienda Debian 12 o Ubuntu 24.04 o posterior. Para ARM64 cambia amd64 por arm64. El paquete portátil necesita libmpv2 y Zenity.

```sh
sudo apt install ./zplayer_1.4.4_amd64.deb
```

Al iniciar por primera vez, zPlayer usa el idioma del sistema. Pasa el ratón sobre un botón para ver su función. Pulsa **F1** para ver los atajos. Pulsa [**F12**](brand/about.png) para abrir Acerca de y actualizaciones en el reproductor, ver las novedades o informar de un problema en GitHub.

En F4 puedes elegir entre 13 idiomas, tres tamaños de texto y dos diseños. En Windows verás el progreso de descarga y podrás reiniciar con un clic para actualizar. El reinicio automático en reposo es opcional. Pulsa **F5** para buscar actualizaciones en Windows.

Las compilaciones cruzadas para ARM64 aún no se han probado en dispositivos ARM64 físicos.

## Comparativa en Windows

**Inicio hasta la primera imagen** · **[1.4.3 · Resultados](benchmarks/1.4.3.md)**

| Windows x64 | Instalador | Con audio | Sin audio |
| --- | ---: | ---: | ---: |
| **zPlayer 1.4.3** | **13.1 MB** | **211 ms** | **184 ms** |
| PotPlayer 26.10.21 | 51.3 MB | — | 1227.5 ms |
| VLC 3.0.24 | 46.3 MB | 624 ms | 508.5 ms |

Cada columna usa una máquina virtual Windows distinta. Los reproductores abrieron por turnos el mismo vídeo 1080p. Se muestra la mediana de seis arranques tras uno de calentamiento. PotPlayer no mostró imagen con la pista de audio.

[CSV](benchmarks/windows-1.4.3.csv) · [GitHub Actions · H.264](https://github.com/zaxchou/zPlayer/actions/runs/53036349007) · [GitHub Actions · H.264 + AAC](https://github.com/zaxchou/zPlayer/actions/runs/53036352381)

## Reproducción

| Ajustes en modo claro | Lista en modo oscuro |
| :---: | :---: |
| [![Ajustes en modo claro](brand/prefs-light.png)](brand/prefs-light.png) | [![Lista en modo oscuro](brand/queue-dark.png)](brand/queue-dark.png) |

| Atajo | Acción |
| --- | --- |
| **Ctrl+O** | Abre o arrastra varios vídeos para reproducirlos en orden. |
| **L · Ctrl+L · Ctrl+Shift+S** | Muestra la lista, añade archivos o exporta a M3U8. |
| **Ctrl+Shift+L** | Añade los archivos multimedia siguientes de la carpeta en orden natural. |
| **Ctrl+J · Ctrl+B** | Cambia el segundo subtítulo o el fondo del texto. |
| **F1 · Tab · F8** | Abre los atajos con F1, cambia de página con Tab y activa el modo mini con F8. |
| **← → · F3** | Pulsa una vez para saltar con precisión. Mantén pulsado para ver fotogramas clave y suelta para ir al punto exacto. F3 alterna la ocultación de la barra. |
| **, · . · Home** | Retrocede o avanza un fotograma con la coma y el punto. Inicio vuelve al principio. |
| **Ctrl+↑ ↓ · Ctrl+← → · Ctrl+0** | Ctrl+↑/↓ cambia el tamaño de los subtítulos. Ctrl+←/→ ajusta la sincronización. Ctrl+0 restablece ambos ajustes. Solo se aplican al archivo actual. |
| **J · V · A** | Cambia de subtítulo, muéstralo u ocúltalo y cambia de pista de audio. Se cargan los subtítulos del mismo nombre. |
| **Clic derecho · Z** | Elige entre 12 velocidades de 0,25× a 4×. Z vuelve a la normal. Elige **Velocidad predeterminada** para guardar tu preferencia. Los cambios temporales solo afectan al archivo actual. |
| **F4 · F6** | Elige tema claro u oscuro, reanudación e intervalo de salto. F6 recarga skin.ini. |
| **I** | Compara el tamaño del vídeo y de la ventana y consulta la escala de pantalla. Consulta el decodificador y los fotogramas perdidos. Windows prioriza D3D11VA. Activa el modo experimental de copia cero en F4 y reinicia. |

[Contribuir](../CONTRIBUTING.md) · [skin.ini](../assets/skin.ini) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/workflows/check.yml)

## Compilar

Requiere Rust 1.88 o posterior.

```sh
cargo build --release --locked
```

## Créditos y licencia

[AGPL-3.0-only](../LICENSE) · [libmpv](https://mpv.io/) · [Microsoft Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) ([MIT](../assets/Fluent-LICENSE.txt)) · [Argus](https://github.com/Ray-lea/Argus)

Windows x64 · Wine · [Earthrise](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg) NASA / Bill Anders · AS08-14-2383
