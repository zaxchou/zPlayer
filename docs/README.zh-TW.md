<div align="center">

[![zPlayer · Earthrise · Rust + libmpv · Windows / Linux](brand/cover.png)](https://github.com/zaxchou/zPlayer/releases/latest)

**zPlayer** · 以 Rust 和 libmpv 打造的輕量影片播放器。按方向鍵快轉時，工具列會自動收起，讓字幕保持清晰。

[下載正式版](https://github.com/zaxchou/zPlayer/releases/latest)　·　[版本紀錄](../CHANGELOG.md)　·　[測試方式](benchmarks/0.8.0.md)　·　[回報問題](https://github.com/zaxchou/zPlayer/issues/new/choose)

[简体中文](../README.md)　·　[English](README.en.md)　·　**繁體中文**　·　[Español](README.es.md)　·　[Deutsch](README.de.md)　·　[日本語](README.ja.md)　·　[한국어](README.ko.md) <br>
[Français](README.fr.md)　·　[Русский](README.ru.md)　·　[Türkçe](README.tr.md)　·　[Português (Brasil)](README.pt-BR.md)　·　[Українська](README.uk.md)　·　[العربية](README.ar.md)

</div>

## 選擇下載檔案

| 0.8.0 Preview 7 | 安裝版 | 免安裝版 |
| --- | --- | --- |
| **Windows x64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-x64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-x64-portable.zip) |
| **Windows ARM64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-arm64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-arm64-portable.zip) |
| **Linux x64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zplayer_0.8.0_amd64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Linux-x64-portable.tar.xz) |
| **Linux ARM64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zplayer_0.8.0_arm64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Linux-arm64-portable.tar.xz) |

[SHA256SUMS.txt](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/SHA256SUMS.txt)

Windows 可安裝於目前的使用者帳戶，或完整解壓縮 ZIP 後執行 `zPlayer.exe`，請將 `libmpv-2.dll` 留在相同資料夾。按 **F2** 註冊後，至系統設定選擇預設應用程式。Windows 版本未簽章，請核對雜湊值。

Linux 建議使用 Debian 12 或 Ubuntu 24.04 以上版本。ARM64 請將下方的 amd64 改為 arm64。免安裝版需要系統提供 libmpv2 與 Zenity。

```sh
sudo apt install ./zplayer_0.8.0_amd64.deb
```

Windows 可在背景從 GitHub 下載並驗證正式版，按 F5 確認安裝。按 F4 可關閉自動下載。使用 0.8.0 預覽版請手動下載正式版。

介面支援繁體中文、簡體中文與英文。ARM64 版本經交叉編譯，尚未在實體 ARM64 裝置驗證播放。

## 效能實測

| 效能實測 | 0.6.1 | 0.8.0 | Δ |
| --- | ---: | ---: | ---: |
| 連續快轉後的等待時間 | 872 ms | **606 ms** | 縮短 30.5% |
| 首個影格 | 255 ms | 277 ms | +22 ms |
| Windows x64 ZIP | 22.7 MiB | **15.7 MiB** | 縮小 31% |

Linux x64 軟體解碼，1080p H.264。連按 12 次右鍵後至播放核心完成定位，各測 8 次。從啟動至出現首個影格各測 20 次。均取中位數。啟動慢了 22 毫秒。體積以舊版標準包與改用系統字型的新版免安裝包比較。

[測試方式](benchmarks/0.8.0.md) · [D3D11VA / 4K / 8K](benchmark.md)

## 播放功能

| 淺色設定 | 深色播放清單 |
| :---: | :---: |
| [![淺色設定](brand/prefs-light.png)](brand/prefs-light.png) | [![深色播放清單](brand/queue-dark.png)](brand/queue-dark.png) |

| 快速鍵 | 操作 |
| --- | --- |
| **Ctrl+O** | 開啟或拖入影片。一次選取多部可依序播放。 |
| **L · Ctrl+L · Ctrl+Shift+S** | 顯示播放清單、加入檔案或匯出 M3U8。 |
| **← → · F3** | 單按精準跳轉，連按預覽關鍵影格，放開後精準定位。按 F3 切換是否自動隱藏工具列。 |
| **J · V · A** | 切換字幕、顯示或隱藏字幕、切換音軌。自動載入同名字幕。 |
| **滑鼠右鍵 · Z** | 按滑鼠右鍵選擇 0.25× 至 4× 共 12 段速度。按 Z 回到原速。 |
| **F4 · F6** | 選擇淺色或深色、續播與跳轉間隔。修改 skin.ini 後按 F6 重新載入。 |
| **I** | 檢查解碼器與掉格。Windows 優先使用 D3D11VA。實驗性零複製需在 F4 開啟後重新啟動。 |

[參與開發](../CONTRIBUTING.md) · [skin.ini](../assets/skin.ini) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/workflows/check.yml)

## 從原始碼建置

需要 Rust 1.85 或以上版本。

```sh
cargo build --release --locked
```

## 致謝與授權

[AGPL-3.0-only](../LICENSE) · [libmpv](https://mpv.io/) · [Microsoft Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) ([MIT](../assets/Fluent-LICENSE.txt)) · [Argus](https://github.com/Ray-lea/Argus)

Windows x64 · Wine · [Earthrise](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg) NASA / Bill Anders · AS08-14-2383
