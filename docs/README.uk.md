<div align="center">

[![zPlayer · Windows · 0.3 s · 13 MB · Light & dark](brand/cover.png)](https://github.com/zaxchou/zPlayer/releases/latest)

**Швидкий, легкий і гарний.** Програвач для Windows на Rust. Тестове відео запустилося за **0,25 с**. Інсталятор x64 займає близько **13 МБ**. Є світла й темна теми. <sup>[↗ 1.4.0](benchmarks/1.4.0.md)</sup>

Перемотуйте однією рукою. Утримуйте ← або → для перегляду й відпустіть для точного переходу. F3 вмикає автоматичне приховування панелі, щоб було видно субтитри.

[Стабільна версія 1.4.2](https://github.com/zaxchou/zPlayer/releases/latest)　·　[Історія змін](../CHANGELOG.md)　·　[Методика](benchmarks/1.4.0.md)　·　[Повідомити про помилку](https://github.com/zaxchou/zPlayer/issues/new/choose)

[简体中文](../README.md)　·　[English](README.en.md)　·　[繁體中文](README.zh-TW.md)　·　[Español](README.es.md)　·　[Deutsch](README.de.md)　·　[日本語](README.ja.md)　·　[한국어](README.ko.md) <br>
[Français](README.fr.md)　·　[Русский](README.ru.md)　·　[Türkçe](README.tr.md)　·　[Português (Brasil)](README.pt-BR.md)　·　**Українська**　·　[العربية](README.ar.md)

</div>

## Вибір пакунка

| 1.4.2 | Інсталятор | Портативна версія |
| --- | --- | --- |
| **Windows x64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-x64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-x64-portable.zip) |
| **Windows ARM64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-arm64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-arm64-portable.zip) |
| **Linux x64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zplayer_1.4.2_amd64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Linux-x64-portable.tar.xz) |
| **Linux ARM64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zplayer_1.4.2_arm64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Linux-arm64-portable.tar.xz) |

[SHA256SUMS.txt](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/SHA256SUMS.txt)

У Windows установіть програму для свого облікового запису або розпакуйте ZIP повністю. Залиште `libmpv-2.dll` поруч із `zPlayer.exe`. Після оновлення натисніть **F2** і виберіть «Add or repair» (у версії 0.8.2 — «Так»). У стандартних програмах Windows окремо виберіть програвач для музики й відео. Файли Windows без підпису. Перевірте контрольні суми.

У F4 вимкніть очищення списку під час виходу. Локальні шляхи збережуться, а список відновиться без автоматичного відтворення.

Радимо Debian 12 або Ubuntu 24.04 і новіші. Для ARM64 замініть amd64 на arm64. Портативна версія потребує libmpv2 і Zenity.

```sh
sudo apt install ./zplayer_1.4.2_amd64.deb
```

Під час першого запуску zPlayer використовує мову системи. Наведіть вказівник на кнопку, щоб побачити підказку. Натисніть **F1**, щоб переглянути сполучення клавіш, або **F12**, щоб дізнатися про зміни.

У F4 доступні 13 мов, три розміри тексту та два варіанти щільності інтерфейсу. У Windows можна стежити за завантаженням і встановити оновлення одним натисканням на головному екрані. Автоперезапуск під час простою типово вимкнено. Щоб перевірити наявність оновлень у Windows, натисніть **F5**.

Пакунки ARM64 створені перехресною компіляцією й ще не перевірені на фізичних пристроях ARM64.

## Порівняння програвачів Windows

**Час до першого кадру** · **[1.4.0 · Результати](benchmarks/1.4.0.md)**

На двох віртуальних машинах Windows після прогрівання час відкриття відео 1080p без звуку скоротився приблизно на 39% проти версії 1.3.0. З порожнім кешем прискорення не було. У таблиці наведено окреме порівняння.

| Windows x64 | Розмір інсталятора | З аудіодоріжкою | Без аудіодоріжки |
| --- | ---: | ---: | ---: |
| **zPlayer 1.4.0** | **13.0 MB** | **226 ms** | **249.5 ms** |
| PotPlayer 26.10.21 | 51.3 MB | — | 1637.5 ms |
| VLC 3.0.24 | 46.3 MB | 573 ms | 763.5 ms |

<details>
<summary>0.8.0 · 1080p</summary>

| Windows x64 | Розмір інсталятора | З аудіодоріжкою | Без аудіодоріжки |
| --- | ---: | ---: | ---: |
| **zPlayer 0.8.0** | **12.8 MB** | **348 ms** | **275 ms** |
| PotPlayer 26.10.21 | 51.3 MB | — | 1104.5 ms |
| VLC 3.0.24 | 46.3 MB | 608 ms | 434 ms |

Один ПК з Windows і те саме відео 1080p. Після прогрівання кожного програвача взято медіану шести запусків у змінному порядку.

[Методика й джерела](benchmarks/windows-players.md) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/runs/52829553438) · [D3D11VA / 4K / 8K](benchmark.md)
</details>

## Відтворення

| Світлі налаштування | Темний список |
| :---: | :---: |
| [![Світлі налаштування](brand/prefs-light.png)](brand/prefs-light.png) | [![Темний список](brand/queue-dark.png)](brand/queue-dark.png) |

| Клавіші | Дія |
| --- | --- |
| **Ctrl+O** | Відкрийте або перетягніть кілька відео для послідовного перегляду. |
| **L · Ctrl+L · Ctrl+Shift+S** | Показати список, додати файли або зберегти M3U8. |
| **Ctrl+Shift+L** | Додати наступні медіафайли з цієї теки в природному порядку. |
| **Ctrl+J · Ctrl+B** | Змінити другі субтитри або увімкнути тло тексту. |
| **F1 · Tab · F8** | F1 відкриває підказки, Tab змінює сторінку, F8 перемикає мінірежим. |
| **← → · F3** | Одне натискання для точного переходу. Утримуйте для перегляду ключових кадрів, відпустіть для переходу до цілі. F3 перемикає приховування панелі. |
| **, · . · Home** | Кома й крапка дають змогу перейти на кадр назад або вперед. Home повертає на початок. |
| **Ctrl+↑ ↓ · Ctrl+← → · Ctrl+0** | Ctrl+↑/↓ змінює розмір субтитрів, Ctrl+←/→ коригує час. Ctrl+0 скидає обидва параметри. Зміни діють лише для поточного файлу. |
| **J · V · A** | Змінити субтитри, показати чи приховати їх, змінити звукову доріжку. Однойменні субтитри завантажуються автоматично. |
| **Права кнопка · Z** | 12 швидкостей від 0,25× до 4×. Z повертає звичайну швидкість. |
| **F4 · F6** | Виберіть світлу або темну тему, відновлення перегляду й крок перемотування. F6 перечитує skin.ini. |
| **I** | Порівняйте розміри відео й вікна та перевірте масштаб екрана. Перевірте декодер і пропущені кадри. Windows надає перевагу D3D11VA. Увімкніть експериментальний режим без копіювання через F4 і перезапустіть програму. |

[Долучитися](../CONTRIBUTING.md) · [skin.ini](../assets/skin.ini) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/workflows/check.yml)

## Збирання

Потрібен Rust 1.85 або новіший.

```sh
cargo build --release --locked
```

## Подяки та ліцензія

[AGPL-3.0-only](../LICENSE) · [libmpv](https://mpv.io/) · [Microsoft Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) ([MIT](../assets/Fluent-LICENSE.txt)) · [Argus](https://github.com/Ray-lea/Argus)

Windows x64 · Wine · [Earthrise](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg) NASA / Bill Anders · AS08-14-2383
