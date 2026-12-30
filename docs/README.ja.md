<div align="center">

[![zPlayer · Earthrise · Rust + libmpv · Windows / Linux](brand/cover.png)](https://github.com/zaxchou/zPlayer/releases/latest)

**zPlayer** · Rust と libmpv で作った軽量動画プレーヤー。矢印キーで早送りすると操作バーが隠れ、字幕を遮りません。

[安定版をダウンロード](https://github.com/zaxchou/zPlayer/releases/latest)　·　[変更履歴](../CHANGELOG.md)　·　[測定方法](benchmarks/0.8.0.md)　·　[不具合の報告](https://github.com/zaxchou/zPlayer/issues/new/choose)

[简体中文](../README.md)　·　[English](README.en.md)　·　[繁體中文](README.zh-TW.md)　·　[Español](README.es.md)　·　[Deutsch](README.de.md)　·　**日本語**　·　[한국어](README.ko.md) <br>
[Français](README.fr.md)　·　[Русский](README.ru.md)　·　[Türkçe](README.tr.md)　·　[Português (Brasil)](README.pt-BR.md)　·　[Українська](README.uk.md)　·　[العربية](README.ar.md)

</div>

## ダウンロード

| 0.8.0 Preview 7 | インストーラー | ポータブル版 |
| --- | --- | --- |
| **Windows x64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-x64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-x64-portable.zip) |
| **Windows ARM64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-arm64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-arm64-portable.zip) |
| **Linux x64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zplayer_0.8.0_amd64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Linux-x64-portable.tar.xz) |
| **Linux ARM64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zplayer_0.8.0_arm64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Linux-arm64-portable.tar.xz) |

[SHA256SUMS.txt](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/SHA256SUMS.txt)

Windows では現在のユーザー用にインストールするか、ZIP をすべて展開し、`libmpv-2.dll` と同じ場所の `zPlayer.exe` を起動します。**F2** で登録し、既定のアプリで拡張子を選びます。Windows 版は未署名です。チェックサムをご確認ください。

Debian 12 または Ubuntu 24.04 以降を推奨します。ARM64 では下の amd64 を arm64 に変更してください。ポータブル版には libmpv2 と Zenity が必要です。

```sh
sudo apt install ./zplayer_0.8.0_amd64.deb
```

Windows では GitHub から安定版をバックグラウンドでダウンロードし、検証します。F5 でインストールを承認し、F4 で自動ダウンロードを無効にできます。0.8.0 のプレビュー版からは手動で更新してください。

操作画面は英語、簡体字中国語、繁体字中国語に対応。ARM64 版はクロスコンパイルしており、実機での再生は未検証です。

## 測定結果

| 測定結果 | 0.6.1 | 0.8.0 | Δ |
| --- | ---: | ---: | ---: |
| 連続早送り後の待ち時間 | 872 ms | **606 ms** | 30.5% 短縮 |
| 最初のフレーム | 255 ms | 277 ms | +22 ms |
| Windows x64 ZIP | 22.7 MiB | **15.7 MiB** | 縮小 31% |

Linux x64、ソフトウェアデコード、1080p H.264。右キーを 12 回押した直後から再生エンジンが目的の位置に到達するまでを各 8 回、起動から最初のフレームが見えるまでを各 20 回測定した中央値です。起動は 22 ms 遅くなりました。容量は旧標準版とシステムフォントを使う新ポータブル版の比較です。

[測定方法](benchmarks/0.8.0.md) · [D3D11VA / 4K / 8K](benchmark.md)

## 再生操作

| ライトテーマの設定 | ダークテーマの再生リスト |
| :---: | :---: |
| [![ライトテーマの設定](brand/prefs-light.png)](brand/prefs-light.png) | [![ダークテーマの再生リスト](brand/queue-dark.png)](brand/queue-dark.png) |

| キー | 機能 |
| --- | --- |
| **Ctrl+O** | 動画を開くかドロップします。複数選択すると順番に再生します。 |
| **L · Ctrl+L · Ctrl+Shift+S** | リストを表示、ファイルを追加、M3U8 に保存します。 |
| **← → · F3** | 単押しで正確に移動。長押しでキーフレームをプレビューし、離すと目的の位置に移動します。F3 でバーの自動非表示を切り替えます。 |
| **J · V · A** | 字幕の切り替え、表示と非表示、音声の切り替え。同名の字幕を自動で読み込みます。 |
| **右クリック · Z** | 0.25 倍から 4 倍までの 12 段階。Z で等速に戻します。 |
| **F4 · F6** | ライトとダーク、続きからの再生、移動秒数を設定。F6 で skin.ini を再読み込みします。 |
| **I** | デコーダーとコマ落ちを確認します。Windows では D3D11VA を優先。試験的なゼロコピーは F4 で有効にして再起動します。 |

[開発に参加](../CONTRIBUTING.md) · [skin.ini](../assets/skin.ini) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/workflows/check.yml)

## ビルド

Rust 1.85 以降が必要です。

```sh
cargo build --release --locked
```

## クレジットとライセンス

[AGPL-3.0-only](../LICENSE) · [libmpv](https://mpv.io/) · [Microsoft Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) ([MIT](../assets/Fluent-LICENSE.txt)) · [Argus](https://github.com/Ray-lea/Argus)

Windows x64 · Wine · [Earthrise](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg) NASA / Bill Anders · AS08-14-2383
