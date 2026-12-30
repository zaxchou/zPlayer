<div align="center">

[![zPlayer · Earthrise · Rust + libmpv · Windows / Linux](brand/cover.png)](https://github.com/zaxchou/zPlayer/releases/latest)

**zPlayer** · Лёгкий видеоплеер на Rust и libmpv. При перемотке стрелками панель управления скрывается и не закрывает субтитры.

[Стабильная версия](https://github.com/zaxchou/zPlayer/releases/latest)　·　[История версий](../CHANGELOG.md)　·　[Методика](benchmarks/0.8.0.md)　·　[Сообщить об ошибке](https://github.com/zaxchou/zPlayer/issues/new/choose)

[简体中文](../README.md)　·　[English](README.en.md)　·　[繁體中文](README.zh-TW.md)　·　[Español](README.es.md)　·　[Deutsch](README.de.md)　·　[日本語](README.ja.md)　·　[한국어](README.ko.md) <br>
[Français](README.fr.md)　·　**Русский**　·　[Türkçe](README.tr.md)　·　[Português (Brasil)](README.pt-BR.md)　·　[Українська](README.uk.md)　·　[العربية](README.ar.md)

</div>

## Выбор пакета

| 0.8.0 Preview 7 | Установщик | Портативная версия |
| --- | --- | --- |
| **Windows x64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-x64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-x64-portable.zip) |
| **Windows ARM64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-arm64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-arm64-portable.zip) |
| **Linux x64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zplayer_0.8.0_amd64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Linux-x64-portable.tar.xz) |
| **Linux ARM64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zplayer_0.8.0_arm64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Linux-arm64-portable.tar.xz) |

[SHA256SUMS.txt](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/SHA256SUMS.txt)

В Windows установите плеер для текущего пользователя или распакуйте ZIP целиком. Оставьте `libmpv-2.dll` рядом с `zPlayer.exe`. Нажмите **F2** для регистрации и выберите форматы в приложениях по умолчанию. Файлы Windows без цифровой подписи. Сверьте контрольные суммы.

Рекомендуется Debian 12 или Ubuntu 24.04 и новее. Для ARM64 замените amd64 на arm64. Портативной версии нужны libmpv2 и Zenity.

```sh
sudo apt install ./zplayer_0.8.0_amd64.deb
```

В Windows стабильные обновления загружаются с GitHub и проверяются в фоне. Нажмите F5 для установки. Автозагрузку можно отключить через F4. С предварительной версии 0.8.0 переходите вручную.

Интерфейс доступен на английском, упрощённом и традиционном китайском. Сборки ARM64 получены кросс-компиляцией и ещё не проверены на физических устройствах ARM64.

## Замеры

| Замеры | 0.6.1 | 0.8.0 | Δ |
| --- | ---: | ---: | ---: |
| Ожидание после перемотки | 872 ms | **606 ms** | 30.5% меньше времени |
| Первый кадр | 255 ms | 277 ms | +22 ms |
| Windows x64 ZIP | 22.7 MiB | **15.7 MiB** | 31% меньше |

Linux x64, программное декодирование 1080p H.264. Медианы для каждой версии по 8 замерам от конца серии из 12 нажатий стрелки вправо до перехода движка к цели и 20 запускам до первого видимого кадра. Запуск стал на 22 мс дольше. Сравниваются прежний стандартный ZIP и новый портативный ZIP с системными шрифтами.

[Методика](benchmarks/0.8.0.md) · [D3D11VA / 4K / 8K](benchmark.md)

## Воспроизведение

| Светлая тема настроек | Тёмный список |
| :---: | :---: |
| [![Светлая тема настроек](brand/prefs-light.png)](brand/prefs-light.png) | [![Тёмный список](brand/queue-dark.png)](brand/queue-dark.png) |

| Клавиши | Действие |
| --- | --- |
| **Ctrl+O** | Откройте или перетащите несколько видео для просмотра по порядку. |
| **L · Ctrl+L · Ctrl+Shift+S** | Показать список, добавить файлы или сохранить M3U8. |
| **← → · F3** | Одно нажатие для точного перехода. Удерживайте для просмотра ключевых кадров, отпустите для перехода к цели. F3 управляет скрытием панели. |
| **J · V · A** | Сменить субтитры, показать или скрыть их, переключить аудиодорожку. Одноимённые субтитры загружаются автоматически. |
| **Правая кнопка · Z** | 12 скоростей от 0,25× до 4×. Z возвращает обычную скорость. |
| **F4 · F6** | Выберите светлую или тёмную тему, продолжение просмотра и шаг перемотки. F6 перечитывает skin.ini. |
| **I** | Проверить декодер и пропуски кадров. В Windows приоритет у D3D11VA. Экспериментальный режим без копирования включается через F4 после перезапуска. |

[Помочь проекту](../CONTRIBUTING.md) · [skin.ini](../assets/skin.ini) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/workflows/check.yml)

## Сборка

Нужен Rust 1.85 или новее.

```sh
cargo build --release --locked
```

## Благодарности и лицензия

[AGPL-3.0-only](../LICENSE) · [libmpv](https://mpv.io/) · [Microsoft Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) ([MIT](../assets/Fluent-LICENSE.txt)) · [Argus](https://github.com/Ray-lea/Argus)

Windows x64 · Wine · [Earthrise](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg) NASA / Bill Anders · AS08-14-2383
