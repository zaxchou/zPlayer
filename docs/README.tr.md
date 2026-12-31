<div align="center">

[![zPlayer · Windows · 0.3 s · 13 MB · Light & dark](brand/cover.png)](https://github.com/zaxchou/zPlayer/releases/latest)

**Hızlı, hafif ve şık.** Rust ile yazılmış bir Windows oynatıcısı. Test videosu **0,25 saniyede** başladı. x64 kurulum dosyası yaklaşık **13 MB**. Açık ve koyu tema seçenekleri var. <sup>[↗ 1.4.0](benchmarks/1.4.0.md)</sup>

Tek elle ileri geri sarın. Önizleme için ← veya → tuşunu basılı tutun, tam konuma gitmek için bırakın. F3 ile çubuğu otomatik gizleyerek altyazıları görünür tutun.

[Kararlı sürüm 1.4.2](https://github.com/zaxchou/zPlayer/releases/latest)　·　[Değişiklikler](../CHANGELOG.md)　·　[Ölçüm yöntemi](benchmarks/1.4.0.md)　·　[Sorun bildir](https://github.com/zaxchou/zPlayer/issues/new/choose)

[简体中文](../README.md)　·　[English](README.en.md)　·　[繁體中文](README.zh-TW.md)　·　[Español](README.es.md)　·　[Deutsch](README.de.md)　·　[日本語](README.ja.md)　·　[한국어](README.ko.md) <br>
[Français](README.fr.md)　·　[Русский](README.ru.md)　·　**Türkçe**　·　[Português (Brasil)](README.pt-BR.md)　·　[Українська](README.uk.md)　·　[العربية](README.ar.md)

</div>

## Paket seçin

| 1.4.2 | Kurulum | Taşınabilir |
| --- | --- | --- |
| **Windows x64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-x64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-x64-portable.zip) |
| **Windows ARM64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-arm64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-arm64-portable.zip) |
| **Linux x64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zplayer_1.4.2_amd64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Linux-x64-portable.tar.xz) |
| **Linux ARM64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zplayer_1.4.2_arm64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Linux-arm64-portable.tar.xz) |

[SHA256SUMS.txt](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/SHA256SUMS.txt)

Windows’ta kendi hesabınıza kurun veya ZIP dosyasının tamamını çıkarın. `zPlayer.exe` ile `libmpv-2.dll` aynı klasörde kalsın. Güncellemeden sonra **F2** ile **Add or repair** seçeneğini seçin (0.8.2 sürümünde **Evet**). Windows varsayılan uygulamalarında müzik ve video oynatıcılarını ayrı ayrı seçin. Windows dosyaları imzasızdır. Sağlama toplamlarını doğrulayın.

F4 ile çıkışta listeyi temizleme seçeneğini kapatırsanız yerel dosya yolları kaydedilir ve liste otomatik oynatılmadan geri yüklenir.

Debian 12 veya Ubuntu 24.04 ve üstü önerilir. ARM64 için amd64 yerine arm64 yazın. Taşınabilir paket libmpv2 ve Zenity gerektirir.

```sh
sudo apt install ./zplayer_1.4.2_amd64.deb
```

İlk açılışta zPlayer sistem dilini kullanır. İpucu için imleci düğmenin üzerinde tutun. Kısayollar için **F1**, sürüm notları için **F12** tuşuna basın.

F4 ile 13 dil, üç yazı boyutu ve iki yerleşim arasından seçim yapabilirsiniz. Windows’ta indirme ilerlemesini izleyebilir ve ana ekrandan tek tıkla güncelleyebilirsiniz. Boştayken otomatik yeniden başlatma varsayılan olarak kapalıdır. Windows’ta güncellemeleri denetlemek için **F5** tuşuna basın.

Çapraz derlenen ARM64 paketleri fiziksel ARM64 cihazlarda henüz denenmedi.

## Windows oynatıcı karşılaştırması

**İlk görüntüye kadar süre** · **[1.4.0 · Test sonuçları](benchmarks/1.4.0.md)**

İki Windows sanal makinesinde önbellek ısındığında ses parçası olmayan 1080p videonun açılış süresi 1.3.0 sürümüne göre yaklaşık %39 kısaldı. Boş önbellekle hız artışı görülmedi. Tablo ayrı bir karşılaştırmadır.

| Windows x64 | Kurulum boyutu | Ses kanallı | Yalnızca video |
| --- | ---: | ---: | ---: |
| **zPlayer 1.4.0** | **13.0 MB** | **226 ms** | **249.5 ms** |
| PotPlayer 26.10.21 | 51.3 MB | — | 1637.5 ms |
| VLC 3.0.24 | 46.3 MB | 573 ms | 763.5 ms |

<details>
<summary>0.8.0 · 1080p</summary>

| Windows x64 | Kurulum boyutu | Ses kanallı | Yalnızca video |
| --- | ---: | ---: | ---: |
| **zPlayer 0.8.0** | **12.8 MB** | **348 ms** | **275 ms** |
| PotPlayer 26.10.21 | 51.3 MB | — | 1104.5 ms |
| VLC 3.0.24 | 46.3 MB | 608 ms | 434 ms |

Aynı Windows bilgisayarı ve 1080p video kullanıldı. Her oynatıcı bir kez ısıtıldı, ardından değişen sırayla altı kez çalıştırıldı. Ortanca süreler gösterilmiştir.

[Yöntem ve kaynaklar](benchmarks/windows-players.md) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/runs/52829553438) · [D3D11VA / 4K / 8K](benchmark.md)
</details>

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
| **Sağ tık · Z** | 0,25× ile 4× arası 12 hız. Z normal hıza döner. |
| **F4 · F6** | Açık veya koyu temayı, kaldığınız yerden devam etmeyi ve atlama süresini ayarlayın. F6 skin.ini dosyasını yeniden yükler. |
| **I** | Video ve pencere boyutlarıyla ekran ölçeğini görüntüleyin. Kod çözücüyü ve atlanan kareleri görün. Windows D3D11VA’yı tercih eder. Deneysel sıfır kopya için F4 ile etkinleştirip yeniden başlatın. |

[Katkıda bulun](../CONTRIBUTING.md) · [skin.ini](../assets/skin.ini) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/workflows/check.yml)

## Derleme

Rust 1.85 veya üstü gerekir.

```sh
cargo build --release --locked
```

## Katkılar ve lisans

[AGPL-3.0-only](../LICENSE) · [libmpv](https://mpv.io/) · [Microsoft Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) ([MIT](../assets/Fluent-LICENSE.txt)) · [Argus](https://github.com/Ray-lea/Argus)

Windows x64 · Wine · [Earthrise](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg) NASA / Bill Anders · AS08-14-2383
