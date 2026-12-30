<div align="center">

[![zPlayer · Earthrise · Rust + libmpv · Windows / Linux](brand/cover.png)](https://github.com/zaxchou/zPlayer/releases/latest)

**zPlayer** · Un reproductor de vídeo ligero hecho con Rust y libmpv. Al avanzar con las flechas, los controles se ocultan para dejar los subtítulos a la vista.

[Descargar versión estable](https://github.com/zaxchou/zPlayer/releases/latest)　·　[Historial](../CHANGELOG.md)　·　[Metodología](benchmarks/0.8.0.md)　·　[Informar de un error](https://github.com/zaxchou/zPlayer/issues/new/choose)

[简体中文](../README.md)　·　[English](README.en.md)　·　[繁體中文](README.zh-TW.md)　·　**Español**　·　[Deutsch](README.de.md)　·　[日本語](README.ja.md)　·　[한국어](README.ko.md) <br>
[Français](README.fr.md)　·　[Русский](README.ru.md)　·　[Türkçe](README.tr.md)　·　[Português (Brasil)](README.pt-BR.md)　·　[Українська](README.uk.md)　·　[العربية](README.ar.md)

</div>

## Elige tu descarga

| 0.8.0 Preview 7 | Instalador | Portátil |
| --- | --- | --- |
| **Windows x64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-x64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-x64-portable.zip) |
| **Windows ARM64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-arm64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-arm64-portable.zip) |
| **Linux x64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zplayer_0.8.0_amd64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Linux-x64-portable.tar.xz) |
| **Linux ARM64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zplayer_0.8.0_arm64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Linux-arm64-portable.tar.xz) |

[SHA256SUMS.txt](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/SHA256SUMS.txt)

En Windows, instala para tu cuenta o extrae el ZIP completo y abre `zPlayer.exe` junto a `libmpv-2.dll`. Pulsa **F2** para registrar el reproductor y elige los formatos en Aplicaciones predeterminadas. Los binarios de Windows no están firmados. Comprueba las sumas de verificación.

Se recomienda Debian 12 o Ubuntu 24.04 o posterior. Para ARM64 cambia amd64 por arm64. El paquete portátil necesita libmpv2 y Zenity.

```sh
sudo apt install ./zplayer_0.8.0_amd64.deb
```

En Windows, las actualizaciones estables se descargan de GitHub y se verifican en segundo plano. F5 confirma la instalación. F4 permite desactivar la descarga. Si usas una versión preliminar de 0.8.0, descarga la estable manualmente.

Interfaz en inglés, chino simplificado y chino tradicional. Las compilaciones cruzadas para ARM64 aún no se han probado en dispositivos ARM64 físicos.

## Rendimiento

| Rendimiento | 0.6.1 | 0.8.0 | Δ |
| --- | ---: | ---: | ---: |
| Espera tras varios saltos | 872 ms | **606 ms** | 30.5% menos tiempo |
| Primer fotograma | 255 ms | 277 ms | +22 ms |
| Windows x64 ZIP | 22.7 MiB | **15.7 MiB** | 31% menos tamaño |

Linux x64, decodificación por software, H.264 a 1080p. Medianas por versión de 8 pruebas desde la última de 12 pulsaciones de la flecha derecha hasta alcanzar el destino y de 20 inicios hasta el primer fotograma visible. El inicio tardó 22 ms más. Se compara el ZIP estándar anterior con el portátil actual, que usa fuentes del sistema.

[Metodología](benchmarks/0.8.0.md) · [D3D11VA / 4K / 8K](benchmark.md)

## Reproducción

| Ajustes en modo claro | Lista en modo oscuro |
| :---: | :---: |
| [![Ajustes en modo claro](brand/prefs-light.png)](brand/prefs-light.png) | [![Lista en modo oscuro](brand/queue-dark.png)](brand/queue-dark.png) |

| Atajo | Acción |
| --- | --- |
| **Ctrl+O** | Abre o arrastra varios vídeos para reproducirlos en orden. |
| **L · Ctrl+L · Ctrl+Shift+S** | Muestra la lista, añade archivos o exporta a M3U8. |
| **← → · F3** | Pulsa una vez para saltar con precisión. Mantén pulsado para ver fotogramas clave y suelta para ir al punto exacto. F3 alterna la ocultación de la barra. |
| **J · V · A** | Cambia de subtítulo, muéstralo u ocúltalo y cambia de pista de audio. Se cargan los subtítulos del mismo nombre. |
| **Clic derecho · Z** | Elige entre 12 velocidades de 0,25× a 4×. Z vuelve a la normal. |
| **F4 · F6** | Elige tema claro u oscuro, reanudación e intervalo de salto. F6 recarga skin.ini. |
| **I** | Consulta el decodificador y los fotogramas perdidos. Windows prioriza D3D11VA. Activa el modo experimental de copia cero en F4 y reinicia. |

[Contribuir](../CONTRIBUTING.md) · [skin.ini](../assets/skin.ini) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/workflows/check.yml)

## Compilar

Requiere Rust 1.85 o posterior.

```sh
cargo build --release --locked
```

## Créditos y licencia

[AGPL-3.0-only](../LICENSE) · [libmpv](https://mpv.io/) · [Microsoft Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) ([MIT](../assets/Fluent-LICENSE.txt)) · [Argus](https://github.com/Ray-lea/Argus)

Windows x64 · Wine · [Earthrise](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg) NASA / Bill Anders · AS08-14-2383
