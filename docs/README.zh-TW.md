<div align="center">

[![zPlayer · Windows · 0.3 s · 13 MB · Light & dark](brand/cover.png)](https://github.com/zaxchou/zPlayer/releases/latest)

**快、小、美。** 用 Rust 打造的 Windows 影片播放器。測試影片約 **0.25 秒** 開始播放，x64 安裝檔約 **13 MB**。可切換深淺雙主題。 <sup>[↗ 1.4.0](benchmarks/1.4.0.md)</sup>

單手按住 ← 或 → 連續預覽，放開精確定位。按 F3 切換自動隱藏工具列，字幕不被擋住。

[下載正式版 1.4.2](https://github.com/zaxchou/zPlayer/releases/latest)　·　[版本紀錄](../CHANGELOG.md)　·　[測試方式](benchmarks/1.4.0.md)　·　[回報問題](https://github.com/zaxchou/zPlayer/issues/new/choose)

[简体中文](../README.md)　·　[English](README.en.md)　·　**繁體中文**　·　[Español](README.es.md)　·　[Deutsch](README.de.md)　·　[日本語](README.ja.md)　·　[한국어](README.ko.md) <br>
[Français](README.fr.md)　·　[Русский](README.ru.md)　·　[Türkçe](README.tr.md)　·　[Português (Brasil)](README.pt-BR.md)　·　[Українська](README.uk.md)　·　[العربية](README.ar.md)

</div>

## 選擇下載檔案

| 1.4.2 | 安裝版 | 免安裝版 |
| --- | --- | --- |
| **Windows x64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-x64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-x64-portable.zip) |
| **Windows ARM64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-arm64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-arm64-portable.zip) |
| **Linux x64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zplayer_1.4.2_amd64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Linux-x64-portable.tar.xz) |
| **Linux ARM64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zplayer_1.4.2_arm64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Linux-arm64-portable.tar.xz) |

[SHA256SUMS.txt](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/SHA256SUMS.txt)

Windows 可安裝於目前的使用者帳戶，或完整解壓縮 ZIP 後執行 `zPlayer.exe`，請將 `libmpv-2.dll` 留在相同資料夾。升級後按 **F2** 選「新增或修復」（0.8.2 選「是」），再到 Windows 預設應用程式分別選擇音樂和影片播放器。Windows 版本未簽章，請核對雜湊值。

在 F4 關閉「結束時清空清單」，即可在本機儲存檔案路徑，下次啟動時還原清單，不會自動播放。

Linux 建議使用 Debian 12 或 Ubuntu 24.04 以上版本。ARM64 請將下方的 amd64 改為 arm64。免安裝版需要系統提供 libmpv2 與 Zenity。

```sh
sudo apt install ./zplayer_1.4.2_amd64.deb
```

首次使用時，介面預設跟隨系統語言。將游標停在按鈕上可查看提示，按 **F1** 查看快捷鍵，按 **F12** 查看更新記錄。

在 F4 選擇 13 種介面語言、三種字級與兩種版面密度。Windows 會顯示下載進度，更新就緒後可在首頁一鍵重新啟動。閒置時自動重啟預設關閉。 在 Windows 按 **F5** 檢查更新。

ARM64 版本經交叉編譯，尚未在實體 ARM64 裝置驗證播放。

## Windows 播放器實測

**啟動至顯示畫面** · **[1.4.0 · 實測詳情](benchmarks/1.4.0.md)**

兩台 Windows 虛擬機預熱後開啟無音軌 1080p 影片的時間都比 1.3.0 縮短約 39%。首次編譯著色器時沒有加速。下表另測。

| Windows x64 | 安裝檔大小 | 有音軌 | 無音軌 |
| --- | ---: | ---: | ---: |
| **zPlayer 1.4.0** | **13.0 MB** | **226 ms** | **249.5 ms** |
| PotPlayer 26.10.21 | 51.3 MB | — | 1637.5 ms |
| VLC 3.0.24 | 46.3 MB | 573 ms | 763.5 ms |

<details>
<summary>0.8.0 · 1080p</summary>

| Windows x64 | 安裝檔大小 | 有音軌 | 無音軌 |
| --- | ---: | ---: | ---: |
| **zPlayer 0.8.0** | **12.8 MB** | **348 ms** | **275 ms** |
| PotPlayer 26.10.21 | 51.3 MB | — | 1104.5 ms |
| VLC 3.0.24 | 46.3 MB | 608 ms | 434 ms |

同一台 Windows 電腦、同一段 1080p 影片。各預熱一次，輪流啟動 6 次，取中位數。

[測試方式與來源](benchmarks/windows-players.md) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/runs/52829553438) · [D3D11VA / 4K / 8K](benchmark.md)
</details>

## 播放功能

| 淺色設定 | 深色播放清單 |
| :---: | :---: |
| [![淺色設定](brand/prefs-light.png)](brand/prefs-light.png) | [![深色播放清單](brand/queue-dark.png)](brand/queue-dark.png) |

| 快速鍵 | 操作 |
| --- | --- |
| **Ctrl+O** | 開啟或拖入影片。一次選取多部可依序播放。 |
| **L · Ctrl+L · Ctrl+Shift+S** | 顯示播放清單、加入檔案或匯出 M3U8。 |
| **Ctrl+Shift+L** | 依自然順序加入同資料夾中的後續影音。 |
| **Ctrl+J · Ctrl+B** | 切換第二字幕、切換文字字幕底色。 |
| **F1 · Tab · F8** | 按 F1 查看快捷鍵，Tab 翻頁，F8 切換迷你視窗。 |
| **← → · F3** | 單按精準跳轉，連按預覽關鍵影格，放開後精準定位。按 F3 切換是否自動隱藏工具列。 |
| **, · . · Home** | 按逗號或句點逐格後退或前進，按 Home 回到開頭。 |
| **Ctrl+↑ ↓ · Ctrl+← → · Ctrl+0** | Ctrl+↑/↓ 調整字幕大小，Ctrl+←/→ 調整時間，Ctrl+0 重設。只套用至目前的檔案。 |
| **J · V · A** | 切換字幕、顯示或隱藏字幕、切換音軌。自動載入同名字幕。 |
| **滑鼠右鍵 · Z** | 按滑鼠右鍵選擇 0.25× 至 4× 共 12 段速度。按 Z 回到原速。 |
| **F4 · F6** | 選擇淺色或深色、續播與跳轉間隔。修改 skin.ini 後按 F6 重新載入。 |
| **I** | 分別查看片源、視窗尺寸與系統縮放比例。檢查解碼器與掉格。Windows 優先使用 D3D11VA。實驗性零複製需在 F4 開啟後重新啟動。 |

[參與開發](../CONTRIBUTING.md) · [skin.ini](../assets/skin.ini) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/workflows/check.yml)

## 從原始碼建置

需要 Rust 1.85 或以上版本。

```sh
cargo build --release --locked
```

## 致謝與授權

[AGPL-3.0-only](../LICENSE) · [libmpv](https://mpv.io/) · [Microsoft Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) ([MIT](../assets/Fluent-LICENSE.txt)) · [Argus](https://github.com/Ray-lea/Argus)

Windows x64 · Wine · [Earthrise](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg) NASA / Bill Anders · AS08-14-2383
