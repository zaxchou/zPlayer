<div dir="rtl">

<div align="center">

[![zPlayer · Earthrise · Rust + libmpv · Windows / Linux](brand/cover.png)](https://github.com/zaxchou/zPlayer/releases/latest)

**zPlayer** · مشغّل فيديو خفيف مبني باستخدام Rust وlibmpv. عند التقديم بمفاتيح الأسهم يختفي شريط التحكم لتبقى الترجمة واضحة.

[تنزيل الإصدار المستقر](https://github.com/zaxchou/zPlayer/releases/latest)　·　[سجل التغييرات](../CHANGELOG.md)　·　[منهجية القياس](benchmarks/0.8.0.md)　·　[الإبلاغ عن مشكلة](https://github.com/zaxchou/zPlayer/issues/new/choose)

[简体中文](../README.md)　·　[English](README.en.md)　·　[繁體中文](README.zh-TW.md)　·　[Español](README.es.md)　·　[Deutsch](README.de.md)　·　[日本語](README.ja.md)　·　[한국어](README.ko.md) <br>
[Français](README.fr.md)　·　[Русский](README.ru.md)　·　[Türkçe](README.tr.md)　·　[Português (Brasil)](README.pt-BR.md)　·　[Українська](README.uk.md)　·　**العربية**

</div>

## اختر الحزمة

| 0.8.0 Preview 7 | المثبّت | النسخة المحمولة |
| --- | --- | --- |
| **Windows x64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-x64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-x64-portable.zip) |
| **Windows ARM64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-arm64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-arm64-portable.zip) |
| **Linux x64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zplayer_0.8.0_amd64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Linux-x64-portable.tar.xz) |
| **Linux ARM64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zplayer_0.8.0_arm64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Linux-arm64-portable.tar.xz) |

[SHA256SUMS.txt](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/SHA256SUMS.txt)

في Windows ثبّت البرنامج لحسابك أو فك ضغط ملف ZIP بالكامل. شغّل `zPlayer.exe` واترك `libmpv-2.dll` في المجلد نفسه. اضغط **F2** للتسجيل ثم اختر الصيغ في التطبيقات الافتراضية. ملفات Windows غير موقّعة، فتحقّق من قيم التجزئة.

نوصي باستخدام Debian 12 أو Ubuntu 24.04 أو أحدث. لمعمارية ARM64 استبدل amd64 بـ arm64 في الأمر أدناه. تحتاج النسخة المحمولة إلى libmpv2 وZenity.

```sh
sudo apt install ./zplayer_0.8.0_amd64.deb
```

في Windows تُنزّل التحديثات المستقرة من GitHub وتُفحص في الخلفية. اضغط F5 لتأكيد التثبيت. يمكنك تعطيل التنزيل التلقائي من F4. إذا كنت تستخدم النسخة التجريبية من 0.8.0 فنزّل الإصدار المستقر يدويًا.

تدعم الواجهة الإنجليزية والصينية المبسطة والتقليدية. أُعدّت حزم ARM64 بالترجمة المتقاطعة ولم يُختبر التشغيل بعد على أجهزة ARM64 فعلية.

## القياسات

| القياسات | 0.6.1 | 0.8.0 | Δ |
| --- | ---: | ---: | ---: |
| الانتظار بعد التقديم المتكرر | 872 ms | **606 ms** | 30.5% وقت أقل |
| أول إطار | 255 ms | 277 ms | +22 ms |
| Windows x64 ZIP | 22.7 MiB | **15.7 MiB** | 31% حجم أصغر |

فك ترميز برمجي لفيديو H.264 بدقة 1080p على Linux x64. نعرض الوسيط لكل إصدار لثماني محاولات من نهاية 12 ضغطة على السهم الأيمن حتى وصول المحرك إلى الهدف و20 محاولة من بدء التشغيل حتى ظهور أول إطار. زاد زمن البدء 22 مللي ثانية. نقارن الحزمة القياسية القديمة بالمحمولة الجديدة التي تستخدم خطوط النظام.

[منهجية القياس](benchmarks/0.8.0.md) · [D3D11VA / 4K / 8K](benchmark.md)

## التشغيل

| إعدادات المظهر الفاتح | القائمة الداكنة |
| :---: | :---: |
| [![إعدادات المظهر الفاتح](brand/prefs-light.png)](brand/prefs-light.png) | [![القائمة الداكنة](brand/queue-dark.png)](brand/queue-dark.png) |

| الاختصار | الإجراء |
| --- | --- |
| **Ctrl+O** | افتح مقاطع الفيديو أو اسحبها لتشغيلها بالترتيب. |
| **L · Ctrl+L · Ctrl+Shift+S** | اعرض القائمة أو أضف ملفات أو احفظها بصيغة M3U8. |
| **← → · F3** | اضغط مرة للانتقال الدقيق. استمر بالضغط لمعاينة الإطارات الرئيسية ثم أفلت للوصول إلى الموضع المطلوب. يبدّل F3 إخفاء الشريط تلقائيًا. |
| **J · V · A** | بدّل بين الترجمات أو أخفها أو أظهرها أو غيّر المسار الصوتي. تُحمّل ملفات الترجمة المطابقة للاسم تلقائيًا. |
| **النقر بالزر الأيمن · Z** | اختر من بين 12 سرعة من 0.25× إلى 4×. يعيد Z السرعة العادية. |
| **F4 · F6** | اختر المظهر الفاتح أو الداكن واستئناف التشغيل ومدة القفزة. يعيد F6 تحميل skin.ini. |
| **I** | تحقق من مفكك الترميز والإطارات المفقودة. يفضّل Windows استخدام D3D11VA. فعّل الوضع التجريبي دون نسخ من F4 ثم أعد التشغيل. |

[المساهمة](../CONTRIBUTING.md) · [skin.ini](../assets/skin.ini) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/workflows/check.yml)

## البناء من المصدر

يتطلب Rust 1.85 أو أحدث.

```sh
cargo build --release --locked
```

## المصادر والترخيص

[AGPL-3.0-only](../LICENSE) · [libmpv](https://mpv.io/) · [Microsoft Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) ([MIT](../assets/Fluent-LICENSE.txt)) · [Argus](https://github.com/Ray-lea/Argus)

Windows x64 · Wine · [Earthrise](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg) NASA / Bill Anders · AS08-14-2383

</div>
