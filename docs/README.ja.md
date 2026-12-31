<div align="center">

[![zPlayer · Windows · 0.3 s · 13 MB · Light & dark](brand/cover.png)](https://github.com/zaxchou/zPlayer/releases/latest)

**速く、軽く、美しく。** Rust 製の Windows 動画プレーヤー。テスト動画は約 **0.25 秒** で再生開始。x64 インストーラーは約 **13 MB**。ライトとダークの 2 つのテーマを選べます。 <sup>[↗ 1.4.0](benchmarks/1.4.0.md)</sup>

片手で ← または → を長押ししてプレビューし、離すと正確に移動します。F3 で操作バーを自動的に隠せば、字幕が見えます。

[安定版をダウンロード 1.4.2](https://github.com/zaxchou/zPlayer/releases/latest)　·　[変更履歴](../CHANGELOG.md)　·　[測定方法](benchmarks/1.4.0.md)　·　[不具合の報告](https://github.com/zaxchou/zPlayer/issues/new/choose)

[简体中文](../README.md)　·　[English](README.en.md)　·　[繁體中文](README.zh-TW.md)　·　[Español](README.es.md)　·　[Deutsch](README.de.md)　·　**日本語**　·　[한국어](README.ko.md) <br>
[Français](README.fr.md)　·　[Русский](README.ru.md)　·　[Türkçe](README.tr.md)　·　[Português (Brasil)](README.pt-BR.md)　·　[Українська](README.uk.md)　·　[العربية](README.ar.md)

</div>

## ダウンロード

| 1.4.2 | インストーラー | ポータブル版 |
| --- | --- | --- |
| **Windows x64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-x64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-x64-portable.zip) |
| **Windows ARM64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-arm64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-arm64-portable.zip) |
| **Linux x64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zplayer_1.4.2_amd64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Linux-x64-portable.tar.xz) |
| **Linux ARM64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zplayer_1.4.2_arm64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Linux-arm64-portable.tar.xz) |

[SHA256SUMS.txt](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/SHA256SUMS.txt)

Windows では現在のユーザー用にインストールするか、ZIP をすべて展開し、`libmpv-2.dll` と同じ場所の `zPlayer.exe` を起動します。更新後に **F2** で「Add or repair」（0.8.2 では「はい」）を選び、Windows の既定のアプリで音楽と動画を個別に設定します。Windows 版は未署名です。チェックサムをご確認ください。

F4 で終了時のリスト消去をオフにすると、ローカルファイルのパスを保存し、次回は自動再生せずにリストを復元します。

Debian 12 または Ubuntu 24.04 以降を推奨します。ARM64 では下の amd64 を arm64 に変更してください。ポータブル版には libmpv2 と Zenity が必要です。

```sh
sudo apt install ./zplayer_1.4.2_amd64.deb
```

初回起動時はシステムの言語に従います。ボタンにマウスを合わせると操作のヒントが表示されます。**F1** でショートカット、**F12** で更新履歴を確認できます。

F4 で表示言語を 13 言語から選べます。文字サイズは 3 段階、表示密度は 2 種類です。Windows ではダウンロードの進捗を確認し、ホーム画面からワンクリックで更新できます。待機時の自動再起動は初期設定でオフです。 Windows では **F5** で更新を確認できます。

ARM64 版はクロスコンパイルしており、実機での再生は未検証です。

## Windows プレーヤー比較

**起動から映像表示まで** · **[1.4.0 · 測定結果](benchmarks/1.4.0.md)**

Windows 仮想マシン 2 台で、ウォームアップ後の音声なし 1080p 動画の起動時間が 1.3.0 より約 39% 短縮しました。キャッシュが空のときは短縮しません。下表は別の比較です。

| Windows x64 | インストーラー容量 | 音声あり | 音声なし |
| --- | ---: | ---: | ---: |
| **zPlayer 1.4.0** | **13.0 MB** | **226 ms** | **249.5 ms** |
| PotPlayer 26.10.21 | 51.3 MB | — | 1637.5 ms |
| VLC 3.0.24 | 46.3 MB | 573 ms | 763.5 ms |

<details>
<summary>0.8.0 · 1080p</summary>

| Windows x64 | インストーラー容量 | 音声あり | 音声なし |
| --- | ---: | ---: | ---: |
| **zPlayer 0.8.0** | **12.8 MB** | **348 ms** | **275 ms** |
| PotPlayer 26.10.21 | 51.3 MB | — | 1104.5 ms |
| VLC 3.0.24 | 46.3 MB | 608 ms | 434 ms |

同じ Windows PC と 1080p 動画を使用。各プレーヤーを一度起動した後、順序を変えながら各 6 回計測した中央値です。

[測定方法と出典](benchmarks/windows-players.md) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/runs/52829553438) · [D3D11VA / 4K / 8K](benchmark.md)
</details>

## 再生操作

| ライトテーマの設定 | ダークテーマの再生リスト |
| :---: | :---: |
| [![ライトテーマの設定](brand/prefs-light.png)](brand/prefs-light.png) | [![ダークテーマの再生リスト](brand/queue-dark.png)](brand/queue-dark.png) |

| キー | 機能 |
| --- | --- |
| **Ctrl+O** | 動画を開くかドロップします。複数選択すると順番に再生します。 |
| **L · Ctrl+L · Ctrl+Shift+S** | リストを表示、ファイルを追加、M3U8 に保存します。 |
| **Ctrl+Shift+L** | 同じフォルダー内の続きのファイルを自然順で追加します。 |
| **Ctrl+J · Ctrl+B** | 第 2 字幕の切り替えと文字字幕の背景のオン・オフ。 |
| **F1 · Tab · F8** | F1 で操作一覧を開き、Tab でページを切り替え、F8 でミニモードを切り替えます。 |
| **← → · F3** | 単押しで正確に移動。長押しでキーフレームをプレビューし、離すと目的の位置に移動します。F3 でバーの自動非表示を切り替えます。 |
| **, · . · Home** | コンマとピリオドで 1 フレーム戻る、進む操作ができます。Home で先頭に戻ります。 |
| **Ctrl+↑ ↓ · Ctrl+← → · Ctrl+0** | Ctrl+↑/↓ で字幕の大きさ、Ctrl+←/→ でタイミングを調整します。Ctrl+0 で両方をリセットできます。変更は現在のファイルだけに適用されます。 |
| **J · V · A** | 字幕の切り替え、表示と非表示、音声の切り替え。同名の字幕を自動で読み込みます。 |
| **右クリック · Z** | 0.25 倍から 4 倍までの 12 段階。Z で等速に戻します。 |
| **F4 · F6** | ライトとダーク、続きからの再生、移動秒数を設定。F6 で skin.ini を再読み込みします。 |
| **I** | 映像とウィンドウのサイズ、画面の拡大率を確認します。デコーダーとコマ落ちを確認します。Windows では D3D11VA を優先。試験的なゼロコピーは F4 で有効にして再起動します。 |

[開発に参加](../CONTRIBUTING.md) · [skin.ini](../assets/skin.ini) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/workflows/check.yml)

## ビルド

Rust 1.85 以降が必要です。

```sh
cargo build --release --locked
```

## クレジットとライセンス

[AGPL-3.0-only](../LICENSE) · [libmpv](https://mpv.io/) · [Microsoft Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) ([MIT](../assets/Fluent-LICENSE.txt)) · [Argus](https://github.com/Ray-lea/Argus)

Windows x64 · Wine · [Earthrise](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg) NASA / Bill Anders · AS08-14-2383
