<div align="center">

[![zPlayer · Windows · 0.3 s · 13 MB · Light & dark](brand/cover.png)](https://github.com/zaxchou/zPlayer/releases/latest)

**Rápido, leve e bonito.** Um reprodutor para Windows feito em Rust. O vídeo de teste começou em **0,25 s**. Instalador x64 de cerca de **13 MB** e temas claro e escuro. <sup>[↗ 1.4.0](benchmarks/1.4.0.md)</sup>

Avance ou volte com uma mão. Segure ← ou → para visualizar e solte para ir ao ponto exato. F3 oculta a barra automaticamente e deixa as legendas visíveis.

[Baixar versão estável 1.4.2](https://github.com/zaxchou/zPlayer/releases/latest)　·　[Histórico](../CHANGELOG.md)　·　[Metodologia](benchmarks/1.4.0.md)　·　[Relatar problema](https://github.com/zaxchou/zPlayer/issues/new/choose)

[简体中文](../README.md)　·　[English](README.en.md)　·　[繁體中文](README.zh-TW.md)　·　[Español](README.es.md)　·　[Deutsch](README.de.md)　·　[日本語](README.ja.md)　·　[한국어](README.ko.md) <br>
[Français](README.fr.md)　·　[Русский](README.ru.md)　·　[Türkçe](README.tr.md)　·　**Português (Brasil)**　·　[Українська](README.uk.md)　·　[العربية](README.ar.md)

</div>

## Escolha o pacote

| 1.4.2 | Instalador | Portátil |
| --- | --- | --- |
| **Windows x64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-x64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-x64-portable.zip) |
| **Windows ARM64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-arm64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-arm64-portable.zip) |
| **Linux x64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zplayer_1.4.2_amd64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Linux-x64-portable.tar.xz) |
| **Linux ARM64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zplayer_1.4.2_arm64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Linux-arm64-portable.tar.xz) |

[SHA256SUMS.txt](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/SHA256SUMS.txt)

No Windows, instale na sua conta ou extraia todo o ZIP. Abra `zPlayer.exe` com `libmpv-2.dll` na mesma pasta. Após atualizar, pressione **F2** e escolha **Add or repair** (**Sim** na versão 0.8.2). Nos aplicativos padrão do Windows, defina os players de música e de vídeo separadamente. Os arquivos do Windows não são assinados. Confira os hashes.

Em F4, desative a limpeza da lista ao sair para salvar os caminhos locais e restaurar a lista sem reprodução automática.

Recomendamos Debian 12 ou Ubuntu 24.04 ou posterior. Para ARM64, troque amd64 por arm64. A versão portátil exige libmpv2 e Zenity.

```sh
sudo apt install ./zplayer_1.4.2_amd64.deb
```

Na primeira execução, o zPlayer usa o idioma do sistema. Passe o mouse sobre um botão para ver a dica. Pressione **F1** para ver os atalhos ou **F12** para conferir as novidades.

Em F4, escolha entre 13 idiomas, três tamanhos de texto e duas opções de espaçamento. No Windows, acompanhe o download e reinicie com um clique para atualizar. A reinicialização automática quando ocioso é opcional. No Windows, pressione **F5** para procurar atualizações.

Os pacotes ARM64 usam compilação cruzada e ainda não foram testados em dispositivos ARM64 físicos.

## Comparação no Windows

**Tempo até a primeira imagem** · **[1.4.0 · Resultados](benchmarks/1.4.0.md)**

Em duas máquinas virtuais Windows, o tempo de abertura do vídeo 1080p sem áudio caiu cerca de 39% após o aquecimento em relação à versão 1.3.0. Não houve ganho com o cache vazio. A tabela mostra outro teste.

| Windows x64 | Tamanho do instalador | Com áudio | Sem áudio |
| --- | ---: | ---: | ---: |
| **zPlayer 1.4.0** | **13.0 MB** | **226 ms** | **249.5 ms** |
| PotPlayer 26.10.21 | 51.3 MB | — | 1637.5 ms |
| VLC 3.0.24 | 46.3 MB | 573 ms | 763.5 ms |

<details>
<summary>0.8.0 · 1080p</summary>

| Windows x64 | Tamanho do instalador | Com áudio | Sem áudio |
| --- | ---: | ---: | ---: |
| **zPlayer 0.8.0** | **12.8 MB** | **348 ms** | **275 ms** |
| PotPlayer 26.10.21 | 51.3 MB | — | 1104.5 ms |
| VLC 3.0.24 | 46.3 MB | 608 ms | 434 ms |

Mesmo PC Windows e vídeo 1080p. Uma execução de aquecimento por aplicativo, seguida da mediana de seis execuções em ordem alternada.

[Método e fontes](benchmarks/windows-players.md) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/runs/52829553438) · [D3D11VA / 4K / 8K](benchmark.md)
</details>

## Reprodução

| Configurações claras | Lista escura |
| :---: | :---: |
| [![Configurações claras](brand/prefs-light.png)](brand/prefs-light.png) | [![Lista escura](brand/queue-dark.png)](brand/queue-dark.png) |

| Atalho | Ação |
| --- | --- |
| **Ctrl+O** | Abra ou arraste vídeos para reproduzi-los em sequência. |
| **L · Ctrl+L · Ctrl+Shift+S** | Mostre a lista, acrescente arquivos ou exporte em M3U8. |
| **Ctrl+Shift+L** | Adicione as mídias seguintes da pasta em ordem natural. |
| **Ctrl+J · Ctrl+B** | Troque a segunda legenda ou ative o fundo do texto. |
| **F1 · Tab · F8** | F1 abre os atalhos, Tab muda de página e F8 alterna o modo mini. |
| **← → · F3** | Toque para avançar com precisão. Segure para ver quadros-chave e solte para chegar ao ponto desejado. F3 alterna a ocultação da barra. |
| **, · . · Home** | Use vírgula e ponto para voltar ou avançar um quadro. Home retorna ao início. |
| **Ctrl+↑ ↓ · Ctrl+← → · Ctrl+0** | Ctrl+↑/↓ altera o tamanho das legendas. Ctrl+←/→ ajusta a sincronização. Ctrl+0 redefine os dois ajustes. As mudanças valem apenas para o arquivo atual. |
| **J · V · A** | Alterne legendas, mude a visibilidade ou troque a faixa de áudio. Legendas de mesmo nome são carregadas automaticamente. |
| **Botão direito · Z** | Escolha entre 12 velocidades de 0,25× a 4×. Z volta à normal. |
| **F4 · F6** | Configure tema claro ou escuro, retomada e intervalo de salto. F6 recarrega skin.ini. |
| **I** | Compare as dimensões do vídeo e da janela e veja a escala da tela. Veja o decodificador e os quadros perdidos. O Windows prioriza D3D11VA. Ative a cópia zero experimental com F4 e reinicie. |

[Contribuir](../CONTRIBUTING.md) · [skin.ini](../assets/skin.ini) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/workflows/check.yml)

## Compilação

Requer Rust 1.85 ou posterior.

```sh
cargo build --release --locked
```

## Créditos e licença

[AGPL-3.0-only](../LICENSE) · [libmpv](https://mpv.io/) · [Microsoft Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) ([MIT](../assets/Fluent-LICENSE.txt)) · [Argus](https://github.com/Ray-lea/Argus)

Windows x64 · Wine · [Earthrise](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg) NASA / Bill Anders · AS08-14-2383
