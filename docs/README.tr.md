<div align="center">

[![zPlayer · Earthrise · Rust + libmpv · Windows / Linux](brand/cover.png)](https://github.com/zaxchou/zPlayer/releases/latest)

**zPlayer** · Rust ve libmpv ile yazılmış hafif bir video oynatıcı. Ok tuşlarıyla ileri sararken denetim çubuğu gizlenir ve altyazılar görünür kalır.

[Kararlı sürüm](https://github.com/zaxchou/zPlayer/releases/latest)　·　[Değişiklikler](../CHANGELOG.md)　·　[Ölçüm yöntemi](benchmarks/0.8.0.md)　·　[Sorun bildir](https://github.com/zaxchou/zPlayer/issues/new/choose)

[简体中文](../README.md)　·　[English](README.en.md)　·　[繁體中文](README.zh-TW.md)　·　[Español](README.es.md)　·　[Deutsch](README.de.md)　·　[日本語](README.ja.md)　·　[한국어](README.ko.md) <br>
[Français](README.fr.md)　·　[Русский](README.ru.md)　·　**Türkçe**　·　[Português (Brasil)](README.pt-BR.md)　·　[Українська](README.uk.md)　·　[العربية](README.ar.md)

</div>

## Paket seçin

| 0.8.0 Preview 7 | Kurulum | Taşınabilir |
| --- | --- | --- |
| **Windows x64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-x64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-x64-portable.zip) |
| **Windows ARM64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-arm64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-arm64-portable.zip) |
| **Linux x64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zplayer_0.8.0_amd64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Linux-x64-portable.tar.xz) |
| **Linux ARM64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zplayer_0.8.0_arm64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Linux-arm64-portable.tar.xz) |

[SHA256SUMS.txt](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/SHA256SUMS.txt)

Windows’ta kendi hesabınıza kurun veya ZIP dosyasının tamamını çıkarın. `zPlayer.exe` ile `libmpv-2.dll` aynı klasörde kalsın. **F2** ile kaydedip Varsayılan uygulamalar bölümünde dosya türlerini seçin. Windows dosyaları imzasızdır. Sağlama toplamlarını doğrulayın.

Debian 12 veya Ubuntu 24.04 ve üstü önerilir. ARM64 için amd64 yerine arm64 yazın. Taşınabilir paket libmpv2 ve Zenity gerektirir.

```sh
sudo apt install ./zplayer_0.8.0_amd64.deb
```

Windows kararlı güncellemeleri GitHub’dan arka planda indirip doğrular. Kurulumu F5 ile onaylayın. F4 ile otomatik indirmeyi kapatabilirsiniz. 0.8.0 önizlemesini kullanıyorsanız kararlı paketi elle indirin.

Arayüz İngilizce, basitleştirilmiş ve geleneksel Çince sunar. Çapraz derlenen ARM64 paketleri fiziksel ARM64 cihazlarda henüz denenmedi.

## Ölçümler

| Ölçümler | 0.6.1 | 0.8.0 | Δ |
| --- | ---: | ---: | ---: |
| Art arda atlama sonrası bekleme | 872 ms | **606 ms** | 30.5% daha kısa |
| İlk kare | 255 ms | 277 ms | +22 ms |
| Windows x64 ZIP | 22.7 MiB | **15.7 MiB** | 31% daha küçük |

Linux x64, yazılımla çözme, 1080p H.264. Her sürümde sağ oka 12 kez bastıktan sonra motorun hedefe ulaşması 8 kez, açılıştan ilk görünür kareye kadar geçen süre 20 kez ölçüldü. Ortanca değerler gösteriliyor. Açılış 22 ms uzadı. Eski standart ZIP ile sistem yazı tiplerini kullanan yeni taşınabilir ZIP karşılaştırıldı.

[Ölçüm yöntemi](benchmarks/0.8.0.md) · [D3D11VA / 4K / 8K](benchmark.md)

## Oynatma

| Açık tema ayarları | Koyu oynatma listesi |
| :---: | :---: |
| [![Açık tema ayarları](brand/prefs-light.png)](brand/prefs-light.png) | [![Koyu oynatma listesi](brand/queue-dark.png)](brand/queue-dark.png) |

| Kısayol | İşlem |
| --- | --- |
| **Ctrl+O** | Videoları açın veya sırayla oynatmak için sürükleyip bırakın. |
| **L · Ctrl+L · Ctrl+Shift+S** | Listeyi gösterin, dosya ekleyin veya M3U8 olarak kaydedin. |
| **← → · F3** | Hassas atlama için bir kez basın. Anahtar kareleri görmek için basılı tutup hedefte bırakın. F3 çubuğun otomatik gizlenmesini açar veya kapatır. |
| **J · V · A** | Altyazıyı değiştirin, gizleyin veya gösterin, ses parçasını seçin. Aynı adlı altyazılar otomatik yüklenir. |
| **Sağ tık · Z** | 0,25× ile 4× arası 12 hız. Z normal hıza döner. |
| **F4 · F6** | Açık veya koyu temayı, kaldığınız yerden devam etmeyi ve atlama süresini ayarlayın. F6 skin.ini dosyasını yeniden yükler. |
| **I** | Kod çözücüyü ve atlanan kareleri görün. Windows D3D11VA’yı tercih eder. Deneysel sıfır kopya için F4 ile etkinleştirip yeniden başlatın. |

[Katkıda bulun](../CONTRIBUTING.md) · [skin.ini](../assets/skin.ini) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/workflows/check.yml)

## Derleme

Rust 1.85 veya üstü gerekir.

```sh
cargo build --release --locked
```

## Katkılar ve lisans

[AGPL-3.0-only](../LICENSE) · [libmpv](https://mpv.io/) · [Microsoft Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) ([MIT](../assets/Fluent-LICENSE.txt)) · [Argus](https://github.com/Ray-lea/Argus)

Windows x64 · Wine · [Earthrise](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg) NASA / Bill Anders · AS08-14-2383
