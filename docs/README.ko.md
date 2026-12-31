<div align="center">

[![zPlayer · Windows · 0.3 s · 13 MB · Light & dark](brand/cover.png)](https://github.com/zaxchou/zPlayer/releases/latest)

**빠르고 가볍고 아름답게.** Rust로 만든 Windows 동영상 플레이어입니다. 테스트 영상 재생까지 약 **0.25초**가 걸렸습니다. x64 설치 파일은 약 **13 MB**이며 밝은 테마와 어두운 테마를 지원합니다. <sup>[↗ 1.4.0](benchmarks/1.4.0.md)</sup>

한 손으로 ← 또는 → 키를 길게 눌러 미리 보고 손을 떼면 정확한 위치로 이동합니다. F3으로 도구 모음을 자동으로 숨겨 자막을 가리지 않게 하세요.

[안정 버전 다운로드 1.4.2](https://github.com/zaxchou/zPlayer/releases/latest)　·　[변경 기록](../CHANGELOG.md)　·　[측정 방법](benchmarks/1.4.0.md)　·　[문제 신고](https://github.com/zaxchou/zPlayer/issues/new/choose)

[简体中文](../README.md)　·　[English](README.en.md)　·　[繁體中文](README.zh-TW.md)　·　[Español](README.es.md)　·　[Deutsch](README.de.md)　·　[日本語](README.ja.md)　·　**한국어** <br>
[Français](README.fr.md)　·　[Русский](README.ru.md)　·　[Türkçe](README.tr.md)　·　[Português (Brasil)](README.pt-BR.md)　·　[Українська](README.uk.md)　·　[العربية](README.ar.md)

</div>

## 다운로드 선택

| 1.4.2 | 설치형 | 무설치형 |
| --- | --- | --- |
| **Windows x64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-x64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-x64-portable.zip) |
| **Windows ARM64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-arm64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-arm64-portable.zip) |
| **Linux x64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zplayer_1.4.2_amd64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Linux-x64-portable.tar.xz) |
| **Linux ARM64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zplayer_1.4.2_arm64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Linux-arm64-portable.tar.xz) |

[SHA256SUMS.txt](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/SHA256SUMS.txt)

Windows에서는 현재 사용자용으로 설치하거나 ZIP 전체를 풀고 `libmpv-2.dll`과 같은 폴더의 `zPlayer.exe`를 실행합니다. 업데이트 후 **F2**를 누르고 **Add or repair**(0.8.2에서는 **예**)를 선택한 다음 Windows 기본 앱에서 음악과 동영상 플레이어를 각각 지정하세요. Windows 파일은 서명되지 않았으므로 체크섬을 확인하세요.

F4에서 종료 시 목록 지우기를 끄면 로컬 파일 경로가 저장되며 다음 실행 시 자동 재생 없이 목록이 복원됩니다.

Debian 12 또는 Ubuntu 24.04 이상을 권장합니다. ARM64에서는 아래 amd64를 arm64로 바꾸세요. 무설치형에는 libmpv2와 Zenity가 필요합니다.

```sh
sudo apt install ./zplayer_1.4.2_amd64.deb
```

처음 실행하면 시스템 언어를 따릅니다. 버튼에 마우스를 올리면 도움말이 표시됩니다. **F1** 키로 단축키를, **F12** 키로 업데이트 내역을 확인할 수 있습니다.

F4에서 13개 언어, 글자 크기 3단계, 화면 밀도 2단계를 선택할 수 있습니다. Windows에서는 다운로드 진행률을 확인하고 홈 화면에서 클릭 한 번으로 업데이트할 수 있습니다. 대기 시 자동 재시작은 기본적으로 꺼져 있습니다. Windows에서는 **F5**로 업데이트를 확인할 수 있습니다.

ARM64 패키지는 교차 컴파일했으며 실제 ARM64 기기에서 재생을 검증하지 않았습니다.

## Windows 플레이어 비교

**시작부터 첫 화면까지** · **[1.4.0 · 측정 결과](benchmarks/1.4.0.md)**

Windows 가상 머신 두 대에서 예열 후 오디오 트랙이 없는 1080p 영상의 시작 시간이 1.3.0보다 약 39% 줄었습니다. 캐시가 비어 있으면 빨라지지 않았습니다. 아래 표는 별도 비교입니다.

| Windows x64 | 설치 파일 크기 | 오디오 포함 | 영상만 |
| --- | ---: | ---: | ---: |
| **zPlayer 1.4.0** | **13.0 MB** | **226 ms** | **249.5 ms** |
| PotPlayer 26.10.21 | 51.3 MB | — | 1637.5 ms |
| VLC 3.0.24 | 46.3 MB | 573 ms | 763.5 ms |

<details>
<summary>0.8.0 · 1080p</summary>

| Windows x64 | 설치 파일 크기 | 오디오 포함 | 영상만 |
| --- | ---: | ---: | ---: |
| **zPlayer 0.8.0** | **12.8 MB** | **348 ms** | **275 ms** |
| PotPlayer 26.10.21 | 51.3 MB | — | 1104.5 ms |
| VLC 3.0.24 | 46.3 MB | 608 ms | 434 ms |

같은 Windows PC와 1080p 영상을 사용했습니다. 각 프로그램을 한 번씩 미리 실행한 후 순서를 바꿔 6회씩 측정한 중앙값입니다.

[측정 방법과 출처](benchmarks/windows-players.md) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/runs/52829553438) · [D3D11VA / 4K / 8K](benchmark.md)
</details>

## 재생 방법

| 밝은 테마 설정 | 어두운 테마 재생 목록 |
| :---: | :---: |
| [![밝은 테마 설정](brand/prefs-light.png)](brand/prefs-light.png) | [![어두운 테마 재생 목록](brand/queue-dark.png)](brand/queue-dark.png) |

| 단축키 | 기능 |
| --- | --- |
| **Ctrl+O** | 동영상을 열거나 끌어 놓습니다. 여러 개를 선택하면 순서대로 재생합니다. |
| **L · Ctrl+L · Ctrl+Shift+S** | 목록 열기, 파일 추가, M3U8 저장. |
| **Ctrl+Shift+L** | 같은 폴더의 나머지 미디어를 자연 정렬 순서로 추가합니다. |
| **Ctrl+J · Ctrl+B** | 두 번째 자막을 바꾸거나 자막 배경을 켜고 끕니다. |
| **F1 · Tab · F8** | F1로 단축키를 열고 Tab으로 페이지를 넘기세요. F8로 미니 모드를 전환합니다. |
| **← → · F3** | 한 번 누르면 정확히 이동합니다. 길게 누르면 키 프레임을 미리 보고 놓으면 목표 지점으로 이동합니다. F3로 조작 막대 자동 숨김을 전환합니다. |
| **, · . · Home** | 쉼표와 마침표로 한 프레임씩 뒤로 또는 앞으로 이동합니다. Home을 누르면 처음으로 돌아갑니다. |
| **Ctrl+↑ ↓ · Ctrl+← → · Ctrl+0** | Ctrl+↑/↓로 자막 크기를, Ctrl+←/→로 표시 시간을 조절합니다. Ctrl+0으로 둘 다 초기화합니다. 현재 파일에만 적용됩니다. |
| **J · V · A** | 자막 변경, 자막 표시 전환, 오디오 트랙 변경. 이름이 같은 자막을 자동으로 불러옵니다. |
| **우클릭 · Z** | 0.25배부터 4배까지 12단계로 조절합니다. Z로 원래 속도로 돌아갑니다. |
| **F4 · F6** | 밝은 테마와 어두운 테마, 이어 보기, 이동 간격을 설정합니다. F6로 skin.ini를 다시 읽습니다. |
| **I** | 영상과 창 크기, 화면 배율을 확인합니다. 디코더와 누락 프레임을 확인합니다. Windows는 D3D11VA를 우선 사용합니다. 실험적 제로 카피는 F4에서 켜고 다시 시작하세요. |

[기여하기](../CONTRIBUTING.md) · [skin.ini](../assets/skin.ini) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/workflows/check.yml)

## 빌드

Rust 1.85 이상이 필요합니다.

```sh
cargo build --release --locked
```

## 출처와 라이선스

[AGPL-3.0-only](../LICENSE) · [libmpv](https://mpv.io/) · [Microsoft Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) ([MIT](../assets/Fluent-LICENSE.txt)) · [Argus](https://github.com/Ray-lea/Argus)

Windows x64 · Wine · [Earthrise](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg) NASA / Bill Anders · AS08-14-2383
