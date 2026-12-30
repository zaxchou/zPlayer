<div align="center">

[![zPlayer · Earthrise · Rust + libmpv · Windows / Linux](brand/cover.png)](https://github.com/zaxchou/zPlayer/releases/latest)

**zPlayer** · Легкий відеопрогравач на Rust і libmpv. Під час перемотування стрілками панель керування ховається й не затуляє субтитри.

[Стабільна версія](https://github.com/zaxchou/zPlayer/releases/latest)　·　[Історія змін](../CHANGELOG.md)　·　[Методика](benchmarks/0.8.0.md)　·　[Повідомити про помилку](https://github.com/zaxchou/zPlayer/issues/new/choose)

[简体中文](../README.md)　·　[English](README.en.md)　·　[繁體中文](README.zh-TW.md)　·　[Español](README.es.md)　·　[Deutsch](README.de.md)　·　[日本語](README.ja.md)　·　[한국어](README.ko.md) <br>
[Français](README.fr.md)　·　[Русский](README.ru.md)　·　[Türkçe](README.tr.md)　·　[Português (Brasil)](README.pt-BR.md)　·　**Українська**　·　[العربية](README.ar.md)

</div>

## Вибір пакунка

| 0.8.0 Preview 7 | Інсталятор | Портативна версія |
| --- | --- | --- |
| **Windows x64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-x64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-x64-portable.zip) |
| **Windows ARM64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-arm64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-arm64-portable.zip) |
| **Linux x64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zplayer_0.8.0_amd64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Linux-x64-portable.tar.xz) |
| **Linux ARM64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zplayer_0.8.0_arm64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Linux-arm64-portable.tar.xz) |

[SHA256SUMS.txt](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/SHA256SUMS.txt)

У Windows установіть програму для свого облікового запису або розпакуйте ZIP повністю. Залиште `libmpv-2.dll` поруч із `zPlayer.exe`. Натисніть **F2** для реєстрації та виберіть формати в стандартних програмах. Файли Windows без підпису. Перевірте контрольні суми.

Радимо Debian 12 або Ubuntu 24.04 і новіші. Для ARM64 замініть amd64 на arm64. Портативна версія потребує libmpv2 і Zenity.

```sh
sudo apt install ./zplayer_0.8.0_amd64.deb
```

У Windows стабільні оновлення завантажуються з GitHub і перевіряються у фоновому режимі. F5 підтверджує встановлення. F4 дозволяє вимкнути автоматичне завантаження. З попередньої версії 0.8.0 оновіться вручну.

Інтерфейс доступний англійською, спрощеною та традиційною китайською. Пакунки ARM64 створені перехресною компіляцією й ще не перевірені на фізичних пристроях ARM64.

## Вимірювання

| Вимірювання | 0.6.1 | 0.8.0 | Δ |
| --- | ---: | ---: | ---: |
| Очікування після перемотування | 872 ms | **606 ms** | 30.5% менше часу |
| Перший кадр | 255 ms | 277 ms | +22 ms |
| Windows x64 ZIP | 22.7 MiB | **15.7 MiB** | 31% менший |

Linux x64, програмне декодування 1080p H.264. Медіани для кожної версії за 8 замірами від завершення 12 натискань стрілки вправо до досягнення цілі рушієм і 20 запусками до першого видимого кадру. Запуск тривав на 22 мс довше. Порівнюються старий стандартний ZIP і новий портативний ZIP із системними шрифтами.

[Методика](benchmarks/0.8.0.md) · [D3D11VA / 4K / 8K](benchmark.md)

## Відтворення

| Світлі налаштування | Темний список |
| :---: | :---: |
| [![Світлі налаштування](brand/prefs-light.png)](brand/prefs-light.png) | [![Темний список](brand/queue-dark.png)](brand/queue-dark.png) |

| Клавіші | Дія |
| --- | --- |
| **Ctrl+O** | Відкрийте або перетягніть кілька відео для послідовного перегляду. |
| **L · Ctrl+L · Ctrl+Shift+S** | Показати список, додати файли або зберегти M3U8. |
| **← → · F3** | Одне натискання для точного переходу. Утримуйте для перегляду ключових кадрів, відпустіть для переходу до цілі. F3 перемикає приховування панелі. |
| **J · V · A** | Змінити субтитри, показати чи приховати їх, змінити звукову доріжку. Однойменні субтитри завантажуються автоматично. |
| **Права кнопка · Z** | 12 швидкостей від 0,25× до 4×. Z повертає звичайну швидкість. |
| **F4 · F6** | Виберіть світлу або темну тему, відновлення перегляду й крок перемотування. F6 перечитує skin.ini. |
| **I** | Перевірте декодер і пропущені кадри. Windows надає перевагу D3D11VA. Увімкніть експериментальний режим без копіювання через F4 і перезапустіть програму. |

[Долучитися](../CONTRIBUTING.md) · [skin.ini](../assets/skin.ini) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/workflows/check.yml)

## Збирання

Потрібен Rust 1.85 або новіший.

```sh
cargo build --release --locked
```

## Подяки та ліцензія

[AGPL-3.0-only](../LICENSE) · [libmpv](https://mpv.io/) · [Microsoft Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) ([MIT](../assets/Fluent-LICENSE.txt)) · [Argus](https://github.com/Ray-lea/Argus)

Windows x64 · Wine · [Earthrise](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg) NASA / Bill Anders · AS08-14-2383
