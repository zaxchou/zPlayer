<div align="center">

[![zPlayer · Windows · 0.3 s · 13 MB · Light & dark](brand/cover.png)](https://github.com/zaxchou/zPlayer/releases/latest)

**Быстрый, лёгкий, красивый.** Плеер для Windows на Rust. Тестовый ролик запустился за **0,25 с**. Установщик x64 занимает около **13 МБ**. На выбор светлая и тёмная темы. <sup>[↗ 1.4.0](benchmarks/1.4.0.md)</sup>

Перематывайте одной рукой. Удерживайте ← или → для просмотра и отпустите для точного перехода. F3 включает автоскрытие панели, чтобы она не закрывала субтитры.

[Стабильная версия 1.4.2](https://github.com/zaxchou/zPlayer/releases/latest)　·　[История версий](../CHANGELOG.md)　·　[Методика](benchmarks/1.4.0.md)　·　[Сообщить об ошибке](https://github.com/zaxchou/zPlayer/issues/new/choose)

[简体中文](../README.md)　·　[English](README.en.md)　·　[繁體中文](README.zh-TW.md)　·　[Español](README.es.md)　·　[Deutsch](README.de.md)　·　[日本語](README.ja.md)　·　[한국어](README.ko.md) <br>
[Français](README.fr.md)　·　**Русский**　·　[Türkçe](README.tr.md)　·　[Português (Brasil)](README.pt-BR.md)　·　[Українська](README.uk.md)　·　[العربية](README.ar.md)

</div>

## Выбор пакета

| 1.4.2 | Установщик | Портативная версия |
| --- | --- | --- |
| **Windows x64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-x64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-x64-portable.zip) |
| **Windows ARM64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-arm64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-arm64-portable.zip) |
| **Linux x64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zplayer_1.4.2_amd64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Linux-x64-portable.tar.xz) |
| **Linux ARM64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zplayer_1.4.2_arm64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Linux-arm64-portable.tar.xz) |

[SHA256SUMS.txt](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/SHA256SUMS.txt)

В Windows установите плеер для текущего пользователя или распакуйте ZIP целиком. Оставьте `libmpv-2.dll` рядом с `zPlayer.exe`. После обновления нажмите **F2** и выберите «Add or repair» (в версии 0.8.2 — «Да»). В приложениях Windows по умолчанию отдельно выберите плеер для музыки и видео. Файлы Windows без цифровой подписи. Сверьте контрольные суммы.

В F4 отключите очистку списка при выходе. Локальные пути сохранятся, а список восстановится без автозапуска.

Рекомендуется Debian 12 или Ubuntu 24.04 и новее. Для ARM64 замените amd64 на arm64. Портативной версии нужны libmpv2 и Zenity.

```sh
sudo apt install ./zplayer_1.4.2_amd64.deb
```

При первом запуске zPlayer использует язык системы. Наведите указатель на кнопку, чтобы увидеть подсказку. Нажмите **F1**, чтобы открыть список горячих клавиш, или **F12**, чтобы узнать, что изменилось.

В F4 доступны 13 языков, три размера текста и два варианта плотности интерфейса. В Windows виден ход загрузки. Обновление можно установить одним нажатием на главном экране. Автоперезапуск при простое по умолчанию отключён. Для проверки обновлений в Windows нажмите **F5**.

Сборки ARM64 получены кросс-компиляцией и ещё не проверены на физических устройствах ARM64.

## Сравнение плееров Windows

**Время до первого кадра** · **[1.4.0 · Результаты](benchmarks/1.4.0.md)**

На двух виртуальных машинах Windows после прогрева видео 1080p без звука открывалось примерно на 39% быстрее, чем в 1.3.0. При пустом кеше ускорения не было. В таблице приведён отдельный тест.

| Windows x64 | Размер установщика | Со звуковой дорожкой | Без звуковой дорожки |
| --- | ---: | ---: | ---: |
| **zPlayer 1.4.0** | **13.0 MB** | **226 ms** | **249.5 ms** |
| PotPlayer 26.10.21 | 51.3 MB | — | 1637.5 ms |
| VLC 3.0.24 | 46.3 MB | 573 ms | 763.5 ms |

<details>
<summary>0.8.0 · 1080p</summary>

| Windows x64 | Размер установщика | Со звуковой дорожкой | Без звуковой дорожки |
| --- | ---: | ---: | ---: |
| **zPlayer 0.8.0** | **12.8 MB** | **348 ms** | **275 ms** |
| PotPlayer 26.10.21 | 51.3 MB | — | 1104.5 ms |
| VLC 3.0.24 | 46.3 MB | 608 ms | 434 ms |

Один компьютер Windows и один ролик 1080p. После прогрева каждого плеера взята медиана шести запусков с чередованием порядка.

[Методика и источники](benchmarks/windows-players.md) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/runs/52829553438) · [D3D11VA / 4K / 8K](benchmark.md)
</details>

## Воспроизведение

| Светлая тема настроек | Тёмный список |
| :---: | :---: |
| [![Светлая тема настроек](brand/prefs-light.png)](brand/prefs-light.png) | [![Тёмный список](brand/queue-dark.png)](brand/queue-dark.png) |

| Клавиши | Действие |
| --- | --- |
| **Ctrl+O** | Откройте или перетащите несколько видео для просмотра по порядку. |
| **L · Ctrl+L · Ctrl+Shift+S** | Показать список, добавить файлы или сохранить M3U8. |
| **Ctrl+Shift+L** | Добавить следующие файлы из этой папки в естественном порядке. |
| **Ctrl+J · Ctrl+B** | Сменить вторые субтитры или включить фон текста. |
| **F1 · Tab · F8** | F1 открывает подсказки, Tab меняет страницу, F8 переключает мини-режим. |
| **← → · F3** | Одно нажатие для точного перехода. Удерживайте для просмотра ключевых кадров, отпустите для перехода к цели. F3 управляет скрытием панели. |
| **, · . · Home** | Запятая и точка позволяют перейти на кадр назад или вперёд. Home возвращает к началу. |
| **Ctrl+↑ ↓ · Ctrl+← → · Ctrl+0** | Ctrl+↑/↓ меняет размер субтитров, Ctrl+←/→ сдвигает их по времени. Ctrl+0 сбрасывает обе настройки. Они действуют только для текущего файла. |
| **J · V · A** | Сменить субтитры, показать или скрыть их, переключить аудиодорожку. Одноимённые субтитры загружаются автоматически. |
| **Правая кнопка · Z** | 12 скоростей от 0,25× до 4×. Z возвращает обычную скорость. |
| **F4 · F6** | Выберите светлую или тёмную тему, продолжение просмотра и шаг перемотки. F6 перечитывает skin.ini. |
| **I** | Сравнить размеры видео и окна, проверить масштаб экрана. Проверить декодер и пропуски кадров. В Windows приоритет у D3D11VA. Экспериментальный режим без копирования включается через F4 после перезапуска. |

[Помочь проекту](../CONTRIBUTING.md) · [skin.ini](../assets/skin.ini) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/workflows/check.yml)

## Сборка

Нужен Rust 1.85 или новее.

```sh
cargo build --release --locked
```

## Благодарности и лицензия

[AGPL-3.0-only](../LICENSE) · [libmpv](https://mpv.io/) · [Microsoft Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) ([MIT](../assets/Fluent-LICENSE.txt)) · [Argus](https://github.com/Ray-lea/Argus)

Windows x64 · Wine · [Earthrise](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg) NASA / Bill Anders · AS08-14-2383
