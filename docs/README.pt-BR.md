<div align="center">

[![zPlayer · Earthrise · Rust + libmpv · Windows / Linux](brand/cover.png)](https://github.com/zaxchou/zPlayer/releases/latest)

**zPlayer** · Um reprodutor de vídeo leve feito com Rust e libmpv. Ao avançar com as setas, a barra de controles desaparece e deixa as legendas à vista.

[Baixar versão estável](https://github.com/zaxchou/zPlayer/releases/latest)　·　[Histórico](../CHANGELOG.md)　·　[Metodologia](benchmarks/0.8.0.md)　·　[Relatar problema](https://github.com/zaxchou/zPlayer/issues/new/choose)

[简体中文](../README.md)　·　[English](README.en.md)　·　[繁體中文](README.zh-TW.md)　·　[Español](README.es.md)　·　[Deutsch](README.de.md)　·　[日本語](README.ja.md)　·　[한국어](README.ko.md) <br>
[Français](README.fr.md)　·　[Русский](README.ru.md)　·　[Türkçe](README.tr.md)　·　**Português (Brasil)**　·　[Українська](README.uk.md)　·　[العربية](README.ar.md)

</div>

## Escolha o pacote

| 0.8.0 Preview 7 | Instalador | Portátil |
| --- | --- | --- |
| **Windows x64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-x64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-x64-portable.zip) |
| **Windows ARM64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-arm64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-arm64-portable.zip) |
| **Linux x64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zplayer_0.8.0_amd64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Linux-x64-portable.tar.xz) |
| **Linux ARM64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zplayer_0.8.0_arm64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Linux-arm64-portable.tar.xz) |

[SHA256SUMS.txt](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/SHA256SUMS.txt)

No Windows, instale na sua conta ou extraia todo o ZIP. Abra `zPlayer.exe` com `libmpv-2.dll` na mesma pasta. Pressione **F2** para registrar e escolha os formatos nos aplicativos padrão. Os arquivos do Windows não são assinados. Confira os hashes.

Recomendamos Debian 12 ou Ubuntu 24.04 ou posterior. Para ARM64, troque amd64 por arm64. A versão portátil exige libmpv2 e Zenity.

```sh
sudo apt install ./zplayer_0.8.0_amd64.deb
```

No Windows, atualizações estáveis são baixadas do GitHub e verificadas em segundo plano. F5 confirma a instalação. Desative o download automático com F4. Quem usa uma prévia da 0.8.0 deve baixar a versão estável manualmente.

Interface em inglês, chinês simplificado e chinês tradicional. Os pacotes ARM64 usam compilação cruzada e ainda não foram testados em dispositivos ARM64 físicos.

## Desempenho

| Desempenho | 0.6.1 | 0.8.0 | Δ |
| --- | ---: | ---: | ---: |
| Espera após avanços seguidos | 872 ms | **606 ms** | 30.5% menos tempo |
| Primeiro quadro | 255 ms | 277 ms | +22 ms |
| Windows x64 ZIP | 22.7 MiB | **15.7 MiB** | 31% menor |

Linux x64, decodificação por software, H.264 em 1080p. Medianas por versão de 8 testes do fim de 12 toques na seta direita até o motor atingir o destino e de 20 inicializações até o primeiro quadro visível. A abertura levou 22 ms a mais. Comparamos o ZIP padrão antigo ao portátil atual, que usa fontes do sistema.

[Metodologia](benchmarks/0.8.0.md) · [D3D11VA / 4K / 8K](benchmark.md)

## Reprodução

| Configurações claras | Lista escura |
| :---: | :---: |
| [![Configurações claras](brand/prefs-light.png)](brand/prefs-light.png) | [![Lista escura](brand/queue-dark.png)](brand/queue-dark.png) |

| Atalho | Ação |
| --- | --- |
| **Ctrl+O** | Abra ou arraste vídeos para reproduzi-los em sequência. |
| **L · Ctrl+L · Ctrl+Shift+S** | Mostre a lista, acrescente arquivos ou exporte em M3U8. |
| **← → · F3** | Toque para avançar com precisão. Segure para ver quadros-chave e solte para chegar ao ponto desejado. F3 alterna a ocultação da barra. |
| **J · V · A** | Alterne legendas, mude a visibilidade ou troque a faixa de áudio. Legendas de mesmo nome são carregadas automaticamente. |
| **Botão direito · Z** | Escolha entre 12 velocidades de 0,25× a 4×. Z volta à normal. |
| **F4 · F6** | Configure tema claro ou escuro, retomada e intervalo de salto. F6 recarrega skin.ini. |
| **I** | Veja o decodificador e os quadros perdidos. O Windows prioriza D3D11VA. Ative a cópia zero experimental com F4 e reinicie. |

[Contribuir](../CONTRIBUTING.md) · [skin.ini](../assets/skin.ini) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/workflows/check.yml)

## Compilação

Requer Rust 1.85 ou posterior.

```sh
cargo build --release --locked
```

## Créditos e licença

[AGPL-3.0-only](../LICENSE) · [libmpv](https://mpv.io/) · [Microsoft Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) ([MIT](../assets/Fluent-LICENSE.txt)) · [Argus](https://github.com/Ray-lea/Argus)

Windows x64 · Wine · [Earthrise](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg) NASA / Bill Anders · AS08-14-2383
