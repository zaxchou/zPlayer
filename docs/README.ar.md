<div dir="rtl">

<div align="center">

[![zPlayer · Windows · 0.3 s · 13 MB · Light & dark](brand/cover.png)](https://github.com/zaxchou/zPlayer/releases/latest)

**سريع وخفيف وأنيق.** مشغّل فيديو لنظام Windows مبني بلغة Rust. بدأ تشغيل مقطع الاختبار خلال **0.25 ثانية**. حجم مثبّت x64 نحو **13 ميغابايت** مع مظهرين فاتح وداكن. <sup>[↗ 1.4.0](benchmarks/1.4.0.md)</sup>

تنقّل بيد واحدة. اضغط مطولًا على ← أو → للمعاينة ثم اترك المفتاح للانتقال بدقة. يتيح F3 إخفاء الشريط تلقائيًا لتظل الترجمة ظاهرة.

[تنزيل الإصدار المستقر 1.4.2](https://github.com/zaxchou/zPlayer/releases/latest)　·　[سجل التغييرات](../CHANGELOG.md)　·　[منهجية القياس](benchmarks/1.4.0.md)　·　[الإبلاغ عن مشكلة](https://github.com/zaxchou/zPlayer/issues/new/choose)

[简体中文](../README.md)　·　[English](README.en.md)　·　[繁體中文](README.zh-TW.md)　·　[Español](README.es.md)　·　[Deutsch](README.de.md)　·　[日本語](README.ja.md)　·　[한국어](README.ko.md) <br>
[Français](README.fr.md)　·　[Русский](README.ru.md)　·　[Türkçe](README.tr.md)　·　[Português (Brasil)](README.pt-BR.md)　·　[Українська](README.uk.md)　·　**العربية**

</div>

## اختر الحزمة

| 1.4.2 | المثبّت | النسخة المحمولة |
| --- | --- | --- |
| **Windows x64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-x64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-x64-portable.zip) |
| **Windows ARM64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-arm64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-arm64-portable.zip) |
| **Linux x64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zplayer_1.4.2_amd64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Linux-x64-portable.tar.xz) |
| **Linux ARM64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zplayer_1.4.2_arm64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Linux-arm64-portable.tar.xz) |

[SHA256SUMS.txt](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/SHA256SUMS.txt)

في Windows ثبّت البرنامج لحسابك أو فك ضغط ملف ZIP بالكامل. شغّل `zPlayer.exe` واترك `libmpv-2.dll` في المجلد نفسه. بعد التحديث اضغط **F2** واختر **Add or repair** (في الإصدار 0.8.2 اختر **نعم**). حدّد مشغّل الموسيقى ومشغّل الفيديو كلًا على حدة في التطبيقات الافتراضية في Windows. ملفات Windows غير موقّعة، فتحقّق من قيم التجزئة.

عطّل مسح القائمة عند الخروج من خلال F4 لحفظ مسارات الملفات المحلية واستعادة القائمة دون تشغيل تلقائي.

نوصي باستخدام Debian 12 أو Ubuntu 24.04 أو أحدث. لمعمارية ARM64 استبدل amd64 بـ arm64 في الأمر أدناه. تحتاج النسخة المحمولة إلى libmpv2 وZenity.

```sh
sudo apt install ./zplayer_1.4.2_amd64.deb
```

عند التشغيل الأول، يستخدم zPlayer لغة النظام. مرّر المؤشر فوق الأزرار لرؤية التلميحات. اضغط **F1** لعرض الاختصارات أو **F12** لقراءة ملاحظات الإصدار.

اختر من F4 إحدى 13 لغة وثلاثة أحجام للنص وخيارين لتباعد العناصر. على Windows يمكنك متابعة تقدّم التنزيل وإعادة التشغيل بنقرة واحدة لتثبيت التحديث. إعادة التشغيل التلقائية عند الخمول معطّلة افتراضيًا. للبحث عن تحديثات على Windows، اضغط **F5**.

أُعدّت حزم ARM64 بالترجمة المتقاطعة ولم يُختبر التشغيل بعد على أجهزة ARM64 فعلية.

## مقارنة مشغلات Windows

**الوقت حتى ظهور الصورة** · **[1.4.0 · نتائج الاختبار](benchmarks/1.4.0.md)**

على جهازين افتراضيين بنظام Windows انخفض وقت فتح فيديو 1080p بلا مسار صوتي بنحو 39% مقارنة بالإصدار 1.3.0 بعد تهيئة الذاكرة المؤقتة. لم يظهر تحسّن عندما كانت فارغة. يعرض الجدول اختبارًا منفصلًا.

| Windows x64 | حجم المثبّت | مع مسار صوتي | بدون مسار صوتي |
| --- | ---: | ---: | ---: |
| **zPlayer 1.4.0** | **13.0 MB** | **226 ms** | **249.5 ms** |
| PotPlayer 26.10.21 | 51.3 MB | — | 1637.5 ms |
| VLC 3.0.24 | 46.3 MB | 573 ms | 763.5 ms |

<details>
<summary>0.8.0 · 1080p</summary>

| Windows x64 | حجم المثبّت | مع مسار صوتي | بدون مسار صوتي |
| --- | ---: | ---: | ---: |
| **zPlayer 0.8.0** | **12.8 MB** | **348 ms** | **275 ms** |
| PotPlayer 26.10.21 | 51.3 MB | — | 1104.5 ms |
| VLC 3.0.24 | 46.3 MB | 608 ms | 434 ms |

جهاز Windows نفسه ومقطع الفيديو نفسه بدقة 1080p. شُغّل كل برنامج مرة للتهيئة ثم قيس وسيط ست محاولات بترتيب متغيّر.

[المنهجية والمصادر](benchmarks/windows-players.md) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/runs/52829553438) · [D3D11VA / 4K / 8K](benchmark.md)
</details>

## التشغيل

| إعدادات المظهر الفاتح | القائمة الداكنة |
| :---: | :---: |
| [![إعدادات المظهر الفاتح](brand/prefs-light.png)](brand/prefs-light.png) | [![القائمة الداكنة](brand/queue-dark.png)](brand/queue-dark.png) |

| الاختصار | الإجراء |
| --- | --- |
| **Ctrl+O** | افتح مقاطع الفيديو أو اسحبها لتشغيلها بالترتيب. |
| **L · Ctrl+L · Ctrl+Shift+S** | اعرض القائمة أو أضف ملفات أو احفظها بصيغة M3U8. |
| **Ctrl+Shift+L** | أضف ملفات الوسائط التالية في المجلد بالترتيب الطبيعي. |
| **Ctrl+J · Ctrl+B** | بدّل الترجمة الثانية أو أظهر خلفية النص وأخفها. |
| **F1 · Tab · F8** | افتح الاختصارات باستخدام F1 وتنقّل بين الصفحتين باستخدام Tab وبدّل الوضع المصغّر باستخدام F8. |
| **← → · F3** | اضغط مرة للانتقال الدقيق. استمر بالضغط لمعاينة الإطارات الرئيسية ثم أفلت للوصول إلى الموضع المطلوب. يبدّل F3 إخفاء الشريط تلقائيًا. |
| **, · . · Home** | استخدم الفاصلة والنقطة للرجوع أو التقدم إطارًا واحدًا. يعيدك Home إلى البداية. |
| **Ctrl+↑ ↓ · Ctrl+← → · Ctrl+0** | يغيّر Ctrl+↑/↓ حجم الترجمة ويضبط Ctrl+←/→ توقيتها. يعيد Ctrl+0 الإعدادين إلى قيمتيهما الأصليتين. تسري التغييرات على الملف الحالي فقط. |
| **J · V · A** | بدّل بين الترجمات أو أخفها أو أظهرها أو غيّر المسار الصوتي. تُحمّل ملفات الترجمة المطابقة للاسم تلقائيًا. |
| **النقر بالزر الأيمن · Z** | اختر من بين 12 سرعة من 0.25× إلى 4×. يعيد Z السرعة العادية. |
| **F4 · F6** | اختر المظهر الفاتح أو الداكن واستئناف التشغيل ومدة القفزة. يعيد F6 تحميل skin.ini. |
| **I** | عرض أبعاد الفيديو والنافذة ونسبة تكبير الشاشة. تحقق من مفكك الترميز والإطارات المفقودة. يفضّل Windows استخدام D3D11VA. فعّل الوضع التجريبي دون نسخ من F4 ثم أعد التشغيل. |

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
