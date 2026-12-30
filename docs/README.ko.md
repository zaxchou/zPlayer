<div align="center">

[![zPlayer · Earthrise · Rust + libmpv · Windows / Linux](brand/cover.png)](https://github.com/zaxchou/zPlayer/releases/latest)

**zPlayer** · Rust와 libmpv로 만든 가벼운 동영상 플레이어입니다. 방향키로 이동하면 조작 막대가 사라져 자막을 가리지 않습니다.

[안정 버전 다운로드](https://github.com/zaxchou/zPlayer/releases/latest)　·　[변경 기록](../CHANGELOG.md)　·　[측정 방법](benchmarks/0.8.0.md)　·　[문제 신고](https://github.com/zaxchou/zPlayer/issues/new/choose)

[简体中文](../README.md)　·　[English](README.en.md)　·　[繁體中文](README.zh-TW.md)　·　[Español](README.es.md)　·　[Deutsch](README.de.md)　·　[日本語](README.ja.md)　·　**한국어** <br>
[Français](README.fr.md)　·　[Русский](README.ru.md)　·　[Türkçe](README.tr.md)　·　[Português (Brasil)](README.pt-BR.md)　·　[Українська](README.uk.md)　·　[العربية](README.ar.md)

</div>

## 다운로드 선택

| 0.8.0 Preview 7 | 설치형 | 무설치형 |
| --- | --- | --- |
| **Windows x64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-x64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-x64-portable.zip) |
| **Windows ARM64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-arm64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-arm64-portable.zip) |
| **Linux x64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zplayer_0.8.0_amd64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Linux-x64-portable.tar.xz) |
| **Linux ARM64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zplayer_0.8.0_arm64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Linux-arm64-portable.tar.xz) |

[SHA256SUMS.txt](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/SHA256SUMS.txt)

Windows에서는 현재 사용자용으로 설치하거나 ZIP 전체를 풀고 `libmpv-2.dll`과 같은 폴더의 `zPlayer.exe`를 실행합니다. **F2**로 등록한 뒤 기본 앱에서 확장자를 선택하세요. Windows 파일은 서명되지 않았으므로 체크섬을 확인하세요.

Debian 12 또는 Ubuntu 24.04 이상을 권장합니다. ARM64에서는 아래 amd64를 arm64로 바꾸세요. 무설치형에는 libmpv2와 Zenity가 필요합니다.

```sh
sudo apt install ./zplayer_0.8.0_amd64.deb
```

Windows에서 GitHub의 안정 버전을 백그라운드로 받아 검증합니다. F5로 설치를 승인합니다. F4에서 자동 다운로드를 끌 수 있습니다. 0.8.0 미리 보기 버전에서는 직접 다운로드하세요.

앱은 영어와 중국어 간체 및 번체를 지원합니다. ARM64 패키지는 교차 컴파일했으며 실제 ARM64 기기에서 재생을 검증하지 않았습니다.

## 성능 측정

| 성능 측정 | 0.6.1 | 0.8.0 | Δ |
| --- | ---: | ---: | ---: |
| 연속 이동 후 대기 시간 | 872 ms | **606 ms** | 30.5% 단축 |
| 첫 프레임 | 255 ms | 277 ms | +22 ms |
| Windows x64 ZIP | 22.7 MiB | **15.7 MiB** | 31% 감소 |

Linux x64 소프트웨어 디코딩, 1080p H.264. 오른쪽 방향키를 12회 누른 직후부터 재생 엔진이 목표에 도달할 때까지 버전별 8회, 실행부터 첫 화면까지 20회 측정한 중앙값입니다. 실행은 22ms 더 걸렸습니다. 용량은 기존 표준판과 시스템 글꼴을 쓰는 새 무설치판을 비교했습니다.

[측정 방법](benchmarks/0.8.0.md) · [D3D11VA / 4K / 8K](benchmark.md)

## 재생 방법

| 밝은 테마 설정 | 어두운 테마 재생 목록 |
| :---: | :---: |
| [![밝은 테마 설정](brand/prefs-light.png)](brand/prefs-light.png) | [![어두운 테마 재생 목록](brand/queue-dark.png)](brand/queue-dark.png) |

| 단축키 | 기능 |
| --- | --- |
| **Ctrl+O** | 동영상을 열거나 끌어 놓습니다. 여러 개를 선택하면 순서대로 재생합니다. |
| **L · Ctrl+L · Ctrl+Shift+S** | 목록 열기, 파일 추가, M3U8 저장. |
| **← → · F3** | 한 번 누르면 정확히 이동합니다. 길게 누르면 키 프레임을 미리 보고 놓으면 목표 지점으로 이동합니다. F3로 조작 막대 자동 숨김을 전환합니다. |
| **J · V · A** | 자막 변경, 자막 표시 전환, 오디오 트랙 변경. 이름이 같은 자막을 자동으로 불러옵니다. |
| **우클릭 · Z** | 0.25배부터 4배까지 12단계로 조절합니다. Z로 원래 속도로 돌아갑니다. |
| **F4 · F6** | 밝은 테마와 어두운 테마, 이어 보기, 이동 간격을 설정합니다. F6로 skin.ini를 다시 읽습니다. |
| **I** | 디코더와 누락 프레임을 확인합니다. Windows는 D3D11VA를 우선 사용합니다. 실험적 제로 카피는 F4에서 켜고 다시 시작하세요. |

[기여하기](../CONTRIBUTING.md) · [skin.ini](../assets/skin.ini) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/workflows/check.yml)

## 빌드

Rust 1.85 이상이 필요합니다.

```sh
cargo build --release --locked
```

## 출처와 라이선스

[AGPL-3.0-only](../LICENSE) · [libmpv](https://mpv.io/) · [Microsoft Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) ([MIT](../assets/Fluent-LICENSE.txt)) · [Argus](https://github.com/Ray-lea/Argus)

Windows x64 · Wine · [Earthrise](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg) NASA / Bill Anders · AS08-14-2383
