<div align="center">

[![zPlayer · İlk kare yaklaşık 0,2 saniyede · Hafif · Hızlı · Şık](brand/cover-wave-en.png)](https://github.com/zaxchou/zPlayer/releases/latest)

**zPlayer, Rust ve libmpv ile geliştirilen, Windows ve Linux için açık kaynaklı bir medya oynatıcıdır.**

[简体中文](../README.md)　·　[English](README.en.md)　·　[繁體中文](README.zh-TW.md)　·　[Español](README.es.md)　·　[Deutsch](README.de.md)　·　[日本語](README.ja.md)　·　[한국어](README.ko.md) <br>
[Français](README.fr.md)　·　[Русский](README.ru.md)　·　**Türkçe**　·　[Português (Brasil)](README.pt-BR.md)　·　[Українська](README.uk.md)　·　[العربية](README.ar.md)

**Hızlı, hafif ve şık.** Test videosu **0,2 saniyede** başladı. x64 kurulum dosyası yaklaşık **13 MB**. Açık ve koyu tema seçenekleri var. <sup>[↗ 1.4.3](benchmarks/1.4.3.md)</sup>

Tek elle ileri geri sarın. Önizleme için ← veya → tuşunu basılı tutun, tam konuma gitmek için bırakın. F3 ile çubuğu otomatik gizleyerek altyazıları görünür tutun.

[Kararlı sürüm 1.4.4](https://github.com/zaxchou/zPlayer/releases/latest)　·　[Değişiklikler](../CHANGELOG.md)　·　[Oynatma denetimleri](brand/earthrise.png)　·　[Ölçüm yöntemi](benchmarks/1.4.3.md)　·　[Sorun bildir](https://github.com/zaxchou/zPlayer/issues/new/choose)

</div>

## Paket seçin

| 1.4.4 | Kurulum | Taşınabilir |
| --- | --- | --- |
| **Windows x64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zPlayer-1.4.4-Windows-x64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zPlayer-1.4.4-Windows-x64-portable.zip) |
| **Windows ARM64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zPlayer-1.4.4-Windows-arm64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zPlayer-1.4.4-Windows-arm64-portable.zip) |
| **Linux x64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zplayer_1.4.4_amd64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zPlayer-1.4.4-Linux-x64-portable.tar.xz) |
| **Linux ARM64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zplayer_1.4.4_arm64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/zPlayer-1.4.4-Linux-arm64-portable.tar.xz) |

[SHA256SUMS.txt](https://github.com/zaxchou/zPlayer/releases/download/v1.4.4/SHA256SUMS.txt)

Windows’ta kendi hesabınıza kurun veya ZIP dosyasının tamamını çıkarın. `zPlayer.exe` ile `libmpv-2.dll` aynı klasörde kalsın. Güncellemeden sonra **F2** ile **Ekle / onar** seçeneğini seçin. Windows varsayılan uygulamalarında müzik ve video oynatıcılarını ayrı ayrı seçin. Windows dosyaları imzasızdır. Sağlama toplamlarını doğrulayın.

F4 ile çıkışta listeyi temizleme seçeneğini kapatırsanız yerel dosya yolları kaydedilir ve liste otomatik oynatılmadan geri yüklenir.

Debian 12 veya Ubuntu 24.04 ve üstü önerilir. ARM64 için amd64 yerine arm64 yazın. Taşınabilir paket libmpv2 ve Zenity gerektirir.

```sh
sudo apt install ./zplayer_1.4.4_amd64.deb
```

İlk açılışta zPlayer sistem dilini kullanır. İpucu için imleci düğmenin üzerinde tutun. Kısayollar için **F1** tuşuna basın. Oynatıcıda Hakkında ve güncellemeler sayfasını açmak için [**F12**](brand/about.png) tuşuna basın. Buradan yenilikleri okuyabilir veya GitHub’da sorun bildirebilirsiniz.

F4 ile 13 dil, üç yazı boyutu ve iki yerleşim arasından seçim yapabilirsiniz. Windows’ta indirme ilerlemesini izleyebilir ve ana ekrandan tek tıkla güncelleyebilirsiniz. Boştayken otomatik yeniden başlatma varsayılan olarak kapalıdır. Windows’ta güncellemeleri denetlemek için **F5** tuşuna basın.

Çapraz derlenen ARM64 paketleri fiziksel ARM64 cihazlarda henüz denenmedi.

## Windows oynatıcı karşılaştırması

**İlk görüntüye kadar süre** · **[1.4.3 · Test sonuçları](benchmarks/1.4.3.md)**

| Windows x64 | Kurulum boyutu | Ses kanallı | Yalnızca video |
| --- | ---: | ---: | ---: |
| **zPlayer 1.4.3** | **13.1 MB** | **211 ms** | **184 ms** |
| PotPlayer 26.10.21 | 51.3 MB | — | 1227.5 ms |
| VLC 3.0.24 | 46.3 MB | 624 ms | 508.5 ms |

Her sütun ayrı bir Windows sanal makinesinde ölçüldü. Oynatıcılar bir ısınma turundan sonra aynı 1080p videoyu sırayla açtı. Altı denemenin ortanca değeri gösteriliyor. Ses parçalı videoda PotPlayer görüntü vermedi.

[CSV](benchmarks/windows-1.4.3.csv) · [GitHub Actions · H.264](https://github.com/zaxchou/zPlayer/actions/runs/53036349007) · [GitHub Actions · H.264 + AAC](https://github.com/zaxchou/zPlayer/actions/runs/53036352381)

## Oynatma

| Açık tema ayarları | Koyu oynatma listesi |
| :---: | :---: |
| [![Açık tema ayarları](brand/prefs-light.png)](brand/prefs-light.png) | [![Koyu oynatma listesi](brand/queue-dark.png)](brand/queue-dark.png) |

| Kısayol | İşlem |
| --- | --- |
| **Ctrl+O** | Videoları açın veya sırayla oynatmak için sürükleyip bırakın. |
| **L · Ctrl+L · Ctrl+Shift+S** | Listeyi gösterin, dosya ekleyin veya M3U8 olarak kaydedin. |
| **Ctrl+Shift+L** | Klasördeki sonraki medya dosyalarını doğal sırayla ekleyin. |
| **Ctrl+J · Ctrl+B** | İkinci altyazıyı değiştirin veya metin arka planını açıp kapatın. |
| **F1 · Tab · F8** | F1 ile kısayolları açın, Tab ile sayfa değiştirin ve F8 ile mini modu açıp kapatın. |
| **← → · F3** | Hassas atlama için bir kez basın. Anahtar kareleri görmek için basılı tutup hedefte bırakın. F3 çubuğun otomatik gizlenmesini açar veya kapatır. |
| **, · . · Home** | Virgül ve nokta ile bir kare geri veya ileri gidin. Home ile başa dönün. |
| **Ctrl+↑ ↓ · Ctrl+← → · Ctrl+0** | Ctrl+↑/↓ altyazı boyutunu, Ctrl+←/→ zamanlamayı ayarlar. Ctrl+0 ikisini de sıfırlar. Ayarlar yalnızca geçerli dosya için kullanılır. |
| **J · V · A** | Altyazıyı değiştirin, gizleyin veya gösterin, ses parçasını seçin. Aynı adlı altyazılar otomatik yüklenir. |
| **Sağ tık · Z** | 0,25× ile 4× arası 12 hız. Z normal hıza döner. **Varsayılan hız** ile tercihinizi kaydedin. Geçici değişiklikler yalnızca o anki dosyaya uygulanır. |
| **F4 · F6** | Açık veya koyu temayı, kaldığınız yerden devam etmeyi ve atlama süresini ayarlayın. F6 skin.ini dosyasını yeniden yükler. |
| **I** | Video ve pencere boyutlarıyla ekran ölçeğini görüntüleyin. Kod çözücüyü ve atlanan kareleri görün. Windows D3D11VA’yı tercih eder. Deneysel sıfır kopya için F4 ile etkinleştirip yeniden başlatın. |

[Katkıda bulun](../CONTRIBUTING.md) · [skin.ini](../assets/skin.ini) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/workflows/check.yml)

## Derleme

Rust 1.88 veya üstü gerekir.

```sh
cargo build --release --locked
```

## Katkılar ve lisans

[AGPL-3.0-only](../LICENSE) · [libmpv](https://mpv.io/) · [Microsoft Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) ([MIT](../assets/Fluent-LICENSE.txt)) · [Argus](https://github.com/Ray-lea/Argus)

Windows x64 · Wine · [Earthrise](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg) NASA / Bill Anders · AS08-14-2383
