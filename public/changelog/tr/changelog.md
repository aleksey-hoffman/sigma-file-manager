# Değişiklik Günlüğü

## [2.4.0] - December 2026

**Özet:** Duraklatılabilen ve kesintiden sonra sürdürülebilen aktarımlar, uygulama içinde çöp kutusu ve dosya rafı, klasör gibi açılan 7z, RAR ve tar arşivleri, toplu yeniden adlandırma, geri alma geçmişi, arama filtreleri, medya ayrıntıları, RAW fotoğraflar, hızlı görünümde görüntü yakınlaştırma, bir dosyayı neyin kullandığını gösteren araç, çok daha hızlı açılış ve arama dizini oluşturma ve Windows'taki Aç ve Kaydet pencereleri için deneysel bir seçenek.

- [Yeni Özellikler](#yeni-özellikler)
  - [Aktarımları Duraklatma, Sıraya Alma ve Sürdürme](#aktarımları-duraklatma-sıraya-alma-ve-sürdürme)
  - [Çöp Kutusu](#çöp-kutusu)
  - [Dosya Rafı](#dosya-rafı)
  - [Arşivler](#arşivler)
  - [Toplu Yeniden Adlandırma](#toplu-yeniden-adlandırma)
  - [Geri Alma ve Yineleme Geçmişi](#geri-alma-ve-yineleme-geçmişi)
  - [Arama Filtreleri](#arama-filtreleri)
  - [Medya Ayrıntıları](#medya-ayrıntıları)
  - [RAW Fotoğraflar ve Daha Fazla Küçük Resim](#raw-fotoğraflar-ve-daha-fazla-küçük-resim)
  - [Hızlı Görünümde Görüntü Yakınlaştırma](#hızlı-görünümde-görüntü-yakınlaştırma)
  - [Kullanımdaki Dosyaların Kilidini Açma](#kullanımdaki-dosyaların-kilidini-açma)
  - [Sabitlenmiş Öğeler](#sabitlenmiş-öğeler)
  - [Aç ve Kaydet Pencereleri](#aç-ve-kaydet-pencereleri)
- [Yeni Ayarlar](#yeni-ayarlar)
- [Yeni Kısayollar](#yeni-kısayollar)
- [Yeni Diller](#yeni-diller)
- [Performans](#performans)
- [Kullanıcı Deneyimi İyileştirmeleri](#kullanıcı-deneyimi-i̇yileştirmeleri)
  - [Dosya İşlemleri](#dosya-i̇şlemleri)
  - [Genel Arama](#genel-arama)
  - [Klasör Seçenekleri ve Bölünmüş Görünüm](#klasör-seçenekleri-ve-bölünmüş-görünüm)
  - [Sürücüler ve Ağ Konumları](#sürücüler-ve-ağ-konumları)
  - [Windows Entegrasyonu](#windows-entegrasyonu)
  - [macOS](#macos)
  - [Uzantılar](#uzantılar)
  - [Erişilebilirlik ve Sağdan Sola Yazılan Diller](#erişilebilirlik-ve-sağdan-sola-yazılan-diller)
- [Arayüz İyileştirmeleri](#arayüz-i̇yileştirmeleri)
- [Güvenlik](#güvenlik)
- [Hata Düzeltmeleri](#hata-düzeltmeleri)

### Yeni Özellikler

#### Aktarımları Duraklatma, Sıraya Alma ve Sürdürme

Kopyalama ve taşımayı sürerken durum merkezinden yönetin.

- **Duraklatma ve sürdürme**: bir aktarımı veya hepsini duraklatın, istediğinizde sürdürün;
- **Sıra**: aynı sürücüdeki büyük aktarımlar birbirini yavaşlatmak yerine art arda çalışır; sıralarını değiştirin veya birini hemen başlatın;
- **Hız sınırı**: tüm aktarımların toplam hızını, çalışırlarken bile sınırlayın;
- **Kesintiden sonra sürdürme**: uygulama veya bilgisayar aktarımın ortasında durursa ya da bir sürücü çıkarılırsa kaldığı yerden devam edin veya yarım kalan dosyaları silip tamamlananları tutun;
- **Boyuta göre ilerleme**: aktarımlar kopyalanan veri miktarını, hızı ve kalan süreyi gösterir; böylece tek bir büyük dosya artık takılmış gibi görünmez;
- **Güvenli çıkış**: aktarım sırasında sistem tepsisinden çıkarken uygulama hemen mi yoksa aktarım bitince mi kapanacağını sorar;

![transfers](./public/changelog/assets/2.4.0/transfers.webp)

#### Çöp Kutusu

Çöp kutusunu kenar çubuğundan veya `Alt+6` ile normal bir navigatör sekmesi olarak açın.

- **Geri yükleme**: öğeleri özgün konumlarına geri koyun ya da başka bir yere kopyalayın veya taşıyın;
- **Temizleme**: seçili öğeleri kalıcı olarak silin veya `Çöp kutusunu boşalt` ile her şeyi kaldırın;
- **Ayrıntılar**: her öğenin nereden ve ne zaman silindiğini görün;
- **Anında güncelleme**: liste ve kenar çubuğundaki simge, diğer uygulamalarda yapılan değişiklikleri izler;

macOS'ta çöp kutusunu listelemek için Tam Disk Erişimi gerekir.

![recycle-bin](./public/changelog/assets/2.4.0/recycle-bin.webp)

#### Dosya Rafı

Farklı yerlerdeki dosya ve klasörleri kenar çubuğundaki rafta toplayın, ardından birlikte kopyalayın veya taşıyın.

- **Öğe ekleme**: öğeleri navigatörden veya diğer uygulamalardan rafa sürükleyin, `Ctrl+D` tuşlarına basın veya bağlam menüsünde `Rafa ekle` seçeneğini kullanın;
- **Kullanma**: öğeleri tek tek veya birlikte dışarı sürükleyin, açık klasöre kopyalayın veya taşıyın, paylaşın veya silin;
- **Açık tutma**: gezinirken açık kalması için raf panelini sabitleyin; açmak veya kapatmak için `Alt+7` tuşlarına basın;

Raf, yeniden başlatmadan sonra öğelerini korur.

![shelf](./public/changelog/assets/2.4.0/shelf.webp)

#### Arşivler

- **Daha fazla biçim**: gz, bz2, xz ve zst dahil 7z, RAR ve tar arşivlerini çıkarın; zip'in yanı sıra 7z ve tar.gz arşivleri oluşturun. Şifreli olanlar gibi bazı RAR arşivleri için bilgisayarınızda 7-Zip veya WinRAR gerekir;
- **Klasör gibi açma**: içine bakmak, dosyaları açmak ve her şeyi çıkarmadan öğeleri kopyalamak veya dışarı sürüklemek için arşive çift tıklayın. Arşivin içeriği değiştirilemez;

Arşivleri varsayılan programlarında açmak için `Ayarlar > Genel > Dosya görünümü > Arşivleri klasör gibi aç` ayarını kapatın.

![open-archive](./public/changelog/assets/2.4.0/open-archive.webp)

#### Toplu Yeniden Adlandırma

Birkaç öğe seçin ve hepsini tek seferde yeniden adlandırmak için `F2` tuşuna basın.

- **Kurallar**: bul ve değiştir (normal ifadelerle de), sayaç, tarih veya üst klasör içeren ad kalıpları, metin ekleme ve kaldırma ile büyük/küçük harf kurallarını birleştirin;
- **Canlı önizleme**: hiçbir şey değişmeden önce tüm yeni adları görün; çakışmalar ve geçersiz adlar işaretlenir;
- **Güvenli**: var olan dosyaların üzerine asla yazılmaz, öğeler adlarını birbiriyle değiştirebilir ve tüm işlem tek adımda geri alınır;

![bulk-rename](./public/changelog/assets/2.4.0/bulk-rename.webp)

#### Geri Alma ve Yineleme Geçmişi

Geri alma artık bildirimdeki düğmeyle sınırlı değil.

- **Geri alma**: son 100 dosya işleminde geriye gitmek için `Ctrl+Z` tuşlarına basın: kopyalama, oluşturma, yeniden adlandırma, taşıma ve çöp kutusuna taşıma;
- **Yineleme**: bunları yeniden yapmak için `Ctrl+Y` veya `Ctrl+Shift+Z` tuşlarına basın;
- **Değişen öğeler korunur**: geri alma, bu arada değişmiş öğelere dokunmaz;

Geçmiş, uygulama kapatılana kadar saklanır. Değiştirilen öğeler geri getirilemez.

#### Arama Filtreleri

Sorguya filtre ekleyerek genel aramada ve hızlı aramada sonuçları daraltın.

- **Türe göre**: `kind:image`, `kind:video`, `kind:audio`, `kind:document`, `kind:archive`, `kind:code`, `kind:app`, `kind:font`, `kind:folder`;
- **Uzantıya göre**: `ext:pdf`;
- **Hariç tutma**: öğeleri dışarıda bırakmak için eksi işareti ekleyin, örneğin `-ext:tmp`;
- **Tam metin**: metni tam yazıldığı gibi aramak için tırnak içine alın;

Yazarken öneriler görünür. Genel aramada eşleşen en yeni öğeleri görmek için filtreyi ad olmadan kullanın.

![search-filters](./public/changelog/assets/2.4.0/search-filters.webp)

#### Medya Ayrıntıları

Görüntü, video ve ses dosyalarının ayrıntılarını açmadan görün.

- **Bilgi paneli**: görüntü boyutu, süre, çekim tarihi, kamera, lens, pozlama, sanatçı, albüm, kodekler, bit hızı ve daha fazlası;
- **Liste sütunları**: `Görüntü boyutu`, `Süre`, `Çekim tarihi`, `Kamera`, `Sanatçı`, `Albüm` ve `Bit hızı` sütunlarını ekleyin ve bunlara göre sıralayın;
- **Toplam süre**: birlikte ne kadar sürdüklerini görmek için birkaç şarkı veya video seçin;

![media-columns-menu](./public/changelog/assets/2.4.0/media-columns-menu.webp)

![media-columns-music](./public/changelog/assets/2.4.0/media-columns-music.webp)

#### RAW Fotoğraflar ve Daha Fazla Küçük Resim

- **RAW fotoğraflar**: DNG, CR2, CR3, NEF, ARW, ORF, RAF, RW2 ve diğer RAW biçimleri artık küçük resimlerle gösterilir ve hızlı görünümde açılır; bunun için kameranın dosyaya kaydettiği önizleme kullanılır;
- **Windows küçük resimleri**: HEIC, PSD, belgeler ve HEVC ya da FLV videolar gibi uygulamanın kendisinin gösteremediği dosyalar, Dosya Gezgini'ndeki küçük resimlerle gösterilir. Bazı biçimler için bir kodek veya başka bir uygulama gerekir;
- **Kırpmadan**: isterseniz ızgara küçük resimlerinde ve bilgi panelinde görüntüyü veya videoyu kırpmak yerine bütün olarak gösterin;

#### Hızlı Görünümde Görüntü Yakınlaştırma

- **Yakınlaştırma**: fare tekerleğini veya `+` ve `-` tuşlarını kullanın; sığdırılmış boyut ile %100 arasında geçmek için çift tıklayın ya da `0` ve `1` tuşlarına basın;
- **Kaydırma**: yakınlaştırılmış görüntüyü taşımak için sürükleyin;
- **Bilgi çubuğu**: yeni bir çubuk dosya adını, görüntü boyutunu, dosya boyutunu ve konumu, yakınlaştırma ve tam ekran düğmeleriyle birlikte gösterir;
- **Dosya şeridi**: küçük resim şeridi daha küçük ve `T` ile gizlenebilir;
- **TIFF**: TIFF görüntüleri artık Windows ve Linux'ta açılır;

![quick-view-zoom](./public/changelog/assets/2.4.0/quick-view-zoom.webp)

#### Kullanımdaki Dosyaların Kilidini Açma

Bir dosya veya klasörün yeniden adlandırılmasını, taşınmasını veya silinmesini neyin engellediğini öğrenin.

- **İşlemleri görme**: öğeyi kullanan işlemleri listelemek için bağlam menüsünde `Kilidi aç` seçeneğini seçin;
- **Öğeyi serbest bırakma**: bir işlemi sonlandırın veya Windows'ta yalnızca tanıtıcılarını kapatın;
- **Hatadan açma**: bir öğe kullanımda olduğu için işlem başarısız olduğunda, bildirimde aynı pencereyi açan bir düğme bulunur;

![unlock](./public/changelog/assets/2.4.0/unlock.webp)

#### Sabitlenmiş Öğeler

Bağlam menüsündeki `En üste sabitle` ile önemli dosya ve klasörleri üst klasörlerinin en başında tutun. Sık kullanılanlar ayarlardan otomatik olarak sabitlenebilir.

#### Aç ve Kaydet Pencereleri

Deneysel. Windows'ta diğer uygulamalar dosya açmanızı, kaydetmenizi veya klasör seçmenizi istediğinde Sigma File Manager'ı kullanın.

- **Sekmeler ve yerler**: pencerede uygulamada açık olan klasörler sekme olarak, pencereyi açan uygulamanın son klasörleri, hızlı erişim ve sürücüler bulunur;
- **Önizlemeler**: görüntü istekleri ızgara olarak açılır ve seçilen dosyaların önizlemesi gösterilir;
- **Ad çakışmaları**: dosya adı zaten kullanılıyorsa pencere bunu hemen bildirir ve boş bir ad önerir;
- **Windows penceresi**: istediğiniz an normal Windows penceresine geçebilirsiniz;

`Ayarlar > Deneysel > Açma ve kaydetme pencereleri için Sigma File Manager'ı kullan` bölümünden etkinleştirin. Microsoft Store, taşınabilir ve ARM sürümlerinde kullanılamaz. Yönetici olarak çalışan uygulamalar ve 32 bit uygulamalar Windows penceresini kullanmaya devam eder.

![save-dialog](./public/changelog/assets/2.4.0/save-dialog.webp)

### Yeni Ayarlar

- **Pencere kapatıldığında**: uygulamayı sistem tepsisinde çalışır durumda tutun veya kapatın;
  `Ayarlar > Genel > Pencere kapatıldığında`
- **Pencere açıldığında**: önceki sekmeleri geri yükleyin veya varsayılan bir sekmeyle başlayın;
  `Ayarlar > Sekmeler > Pencere açıldığında`
- **Kopyalama ve taşıma**: aynı sürücüdeki aktarımların sırayla çalışıp çalışmayacağını seçin ve hız sınırı belirleyin;
  `Ayarlar > Genel > Kopyalama ve taşıma`
- **Animasyonlar**: kısa veya uzun animasyonları seçin. Animasyonlar artık varsayılan olarak kapalıdır;
  `Ayarlar > UI görünümü > Animasyonlar`
- **Favorileri üste sabitle**: sık kullanılanları üst klasörlerinin en başında ayrı bir bölümde gösterin;
  `Ayarlar > Genel > Dosya görünümü > Favorileri üste sabitle`
- **Arşivleri klasör gibi aç**: arşivlerin içine navigatörde bakın veya onları varsayılan programlarında açın;
  `Ayarlar > Genel > Dosya görünümü > Arşivleri klasör gibi aç`
- **Izgara küçük resimlerini sığdırma**: küçük resimleri kartı dolduracak şekilde kırpın veya görüntünün tamamını gösterin;
  `Ayarlar > Genel > Dosya görünümü > Izgara küçük resimlerini sığdırma`
- **Görüntü ve video sığdırma**: bilgi paneli önizlemesi için aynı seçim;
  `Ayarlar > UI görünümü > Bilgi paneli > Görüntü ve video sığdırma`
- **Kullanıcı klasörlerini izle**: diğer uygulamalar kullanıcı klasörlerinizdeki dosyaları değiştirdiğinde arama dizinini güncelleyin;
  `Ayarlar > Arama > Genel arama > Kullanıcı klasörlerini izle`
- **Güncellemeleri otomatik olarak indir**: güncellemeler artık varsayılan olarak arka planda indirilir ve yükleyici hazır olduğunda uygulama haber verir;
  `Ayarlar > Hakkında > Uygulama güncellemeleri > Güncellemeleri otomatik olarak indir`
- **Atlanan kabuk uzantıları**: Windows'ta diğer uygulamaların hangi bağlam menüsü uzantılarının yanıt vermediği için atlandığını görün ve onları yeniden kullanın;
  `Ayarlar > Genel > Atlanan kabuk uzantıları`

### Yeni Kısayollar

- **Son dosya işlemini geri al** (`Ctrl+Z`);
- **Geri alınan son dosya işlemini yinele** (`Ctrl+Y` / `Ctrl+Shift+Z`);
- **Çöp kutusunu aç** (`Alt+6`);
- **Rafı aç / kapat** (`Alt+7`);
- **Seçili öğeleri rafa ekle** (`Ctrl+D`): raftan kaldırmak için yeniden basın;

### Yeni Diller

- **Macarca** (`Magyar`): @berrybeten-hash tarafından yapılan çeviriye dayanır (`Ayarlar > Genel > Dil`);

### Performans

- **Açılış**: pencere daha erken görünür ve arka plan işleri uygulama hazır olana kadar bekler;
- **Arama dizini oluşturma**: dizin yeniden oluşturulmak yerine yerinde güncellenir; tam taramalar birkaç kat daha hızlıdır ve daha düşük öncelik kullanır;
- **Kopyalama ve taşıma**: çok sayıda küçük dosya aynı anda birkaçı birden kopyalanır;
- **Çöp kutusuna taşıma ve silme**: büyük seçimler çok daha hızlı işlenir;
- **Klasörlerde gezinme**: büyük klasörlerde seçme, filtreleme ve gruplama daha hızlıdır. Fikirleri ve ölçümleri için @Quantum-Quasar'a teşekkürler;
- **Fotoğraf küçük resimleri**: kamera fotoğraflarının küçük resimleri çok daha hızlı görünür;
- **Klasör boyutları**: hesaplanan boyutlar yeniden başlatmadan sonra hatırlanır;

### Kullanıcı Deneyimi İyileştirmeleri

#### Dosya İşlemleri

- **Başarısız öğeler**: bazı öğeler başarısız olduğunda diğerleri yine de işlenir ve başarısız olanların tümü nedeniyle birlikte listelenir;
- **Yönetici olarak yeniden deneme**: Windows kopyalama veya taşıma sırasında erişimi reddettiğinde yalnızca reddedilen öğeleri yönetici olarak yeniden deneyin;
- **Boş alan**: uygulama kopyalamadan önce boş alanı denetler;
- **Uyku**: uzun aktarımlar sırasında bilgisayar uyanık kalır;
- **Kalıcı silme**: her dosya için ilerlemeyi gösterir ve büyük bir klasörün ortasında iptal edilebilir;
- **Geri Dönüşüm Kutusu sınırları**: Windows'ta Geri Dönüşüm Kutusu'na gidemeyen öğeler silmeden önce bulunur ve uygulama nedenini açıklar;
- **Onay**: sabitlenmiş öğeleri veya sık kullanılanları silmeden önce artık onay istenir;
- **Birden çok dosya açma**: seçilen dosyalar birlikte açılır, böylece medya oynatıcılar hepsini alır;

#### Genel Arama

- **Daha iyi eşleşmeler**: dosyalar, Çince ve Japonca adlar dahil, adın herhangi bir bölümüyle bulunur ve en yakın adlar önce listelenir;
- **Güncel sonuçlar**: uygulamadaki dosya işlemleri dizini hemen günceller;
- **Klavye**: sonuç seçmek için ok tuşlarını, açmak için `Enter` tuşunu kullanın;
- **Ağ ve WSL sürücüleri**: yalnızca siz seçtiğinizde taranır;

#### Klasör Seçenekleri ve Bölünmüş Görünüm

- **Klasör seçenekleri**: menünün yeni bir tasarımı var ve tamamen klavyeyle kullanılabilir;
- **Bağlı bölmeler**: bölmeleri ayırıcıdaki düğmeyle, her sekme için ayrı ayrı bağlayın veya ayırın;
- **Komut paleti**: düzen, gizli öğeler, bölünmüş görünüm, bağlı bölmeler ve paneller için yeni komutlar;

#### Sürücüler ve Ağ Konumları

- **Ağ konumları**: ağ paylaşımlarına bağlanmak artık güvenilir ve alfa aşamasından çıktı. SMB her sistemde, SSHFS ve NFS ise Linux ve macOS'ta desteklenir;
- **Sunucu adı**: Windows'ta paylaşılan klasörlerini görmek için adres çubuğuna `\\server` gibi bir ad girin;
- **Yeniden bağlanan sürücüler**: bağlantısı kesilmiş bir sürücüdeki klasörü açamayan sekme, sürücü geri geldiğinde klasörü yükler;
- **Çıkarma**: açık bir klasör artık Windows'ta sürücünün çıkarılmasını engellemez;

#### Windows Entegrasyonu

- **OneDrive**: bir klasörde gezinmek artık dosyalarını indirmez ve yalnızca çevrimiçi dosyalar bulut simgesiyle işaretlenir;
- **Fotoğraflar uygulaması**: uygulamadan bir resim açtığınızda Fotoğraflar ve benzeri görüntüleyiciler klasördeki sonraki resme geçebilir;
- **Outlook**: ekler klasik Outlook'tan sürüklenebilir veya yapıştırılabilir;
- **Bağlam menüsü**: başka bir uygulamanın yanıt vermeyen uzantısı artık menüyü dondurmaz;

#### macOS

- **Çöp kutusu**: çöp kutusuna taşınan dosyalar artık geri alma ile geri yüklenebilir;
- **Birlikte aç**: dosyayı açabilen yüklü uygulamaları listeler;
- **Birimler**: bağlanmamış birimler uygulamadan bağlanabilir;
- **Kısayollar**: etiketler Command, Option ve Shift simgelerini gösterir;
- **Güncellemeler**: uygulama uygun dmg dosyasını bulur ve indirir;

#### Uzantılar

- **Yükleme sırası**: birkaç uzantıyı aynı anda yükleyin; bekleyenler iptal edilebilir;
- **İndirme boyutları**: kurulum penceresi, uzantının ihtiyaç duyduğu her aracın boyutunu gösterir;
- **Kaldırma**: onay ister;

#### Erişilebilirlik ve Sağdan Sola Yazılan Diller

- **Ekran okuyucular**: dosya listesi ve ızgara; adları, konumu, seçimi, sıralamayı ve öğe durumunu bildirir;
- **Klavye odağı**: `Tab` dosya listesinde her öğe yerine tek bir öğede durur;
- **Sağdan sola düzen**: menüler, kaydırıcılar, paneller ve kaydırma alanları artık Farsça, İbranice ve Urducada doğru yerleştirilir;

### Arayüz İyileştirmeleri

- **Bildirimler**: simgeler, kapatma düğmeleri ve daha kısa yollar içeren yeni bir tasarım;
- **Hakkında sayfası**: uygulama sürümü, güncellemeler, değişiklik günlüğü ve proje bağlantıları ayarlardaki yeni `Hakkında` sekmesindedir; hata raporları için kopyalamak üzere sürüme tıklayın;
- **Arka planlar**: arka planlar birbirine yumuşakça geçer ve indirilemeyenler sunulmaz;
- **Kullanıcı dizinleri**: gezinme paneli, kullanıcı dizinlerinizi ağacın en üstünde gösterir;

### Güvenlik

- **Güvenlik düzeltmeleri**: uzantılar ve arşivler için düzeltmeler (sorunları bildirdikleri için @EnisAksu ve @adityasunny06help-coder kullanıcılarına teşekkürler). Güncelleme herkese önerilir;

### Hata Düzeltmeleri

- **Değiştirme**: değiştirme başarısız olduğunda özgün dosyanın kaybolması düzeltildi;
- **Sürücüler arası taşıma**: taşıma sırasında bir klasöre eklenen dosyaların klasörle birlikte silinmesi düzeltildi;
- **Değişen dosyalar**: `Değiştir` seçildikten sonra değişen dosyaların üzerine yazılması düzeltildi;
- **Aynı adlar**: aynı anda aynı adı alan iki kopyanın veya iki arşivin birbirinin üzerine yazabildiği nadir bir durum düzeltildi;
- **Sık kullanılanlar ve etiketler**: bir sürücü bağlı değilken açılışta silinmeleri ve taşıma yalnızca kısmen tamamlandığında öğeleri izlememeleri düzeltildi;
- **Bağlam menüsü (Windows)**: birden çok dosya seçiliyken yanlış komutun çalışması düzeltildi, örneğin virüs taraması yerine arşiv oluşturulması;
- **Silme kısayolu**: bir menü veya açılır pencere açıkken `Delete` gibi kısayolların seçili dosyaları etkilemesi düzeltildi;
- **Geri düğmesi**: sekmenin açıldığı klasöre geri dönülememesi düzeltildi;
- **Adres çubuğu**: yapıştırılan yolların eski yola eklenmesi ve yapıştırmanın hemen ardından `Enter` tuşunun yok sayılması düzeltildi;
- **Erişimi reddedilen klasörler**: bir klasör açılamadığında yolun, sekme başlığının ve bilgi panelinin önceki klasörü göstermesi düzeltildi;
- **Yeniden adlandırma**: `CON` gibi Windows'a ayrılmış adlar artık reddedilir ve yeniden adlandırma daha fazla ağ sürücüsünde çalışır;
- **Bölünmüş görünüm**: sekme değiştirildikten sonra ayırıcının yanlış yönde hareket etmesi ve bölmelerdeki seçim sorunları düzeltildi;
- **Bildirimler**: bir iletişim kutusu, çekmece veya menü açıkken tıklanamayan düğmeler düzeltildi;
- **Simge teması**: yeni bir kurulumun ilk yeniden başlatılmasından sonra renkli dosya simgelerinin sade simgelere dönüşmesi düzeltildi;
- **İpuçları**: kenar çubuğundaki bir ipucunun dosya listesinin üzerinde kalıp tıklamaları engellemesi düzeltildi;
- **Uzantılar**: hızlı görünüm veya yazdırma açıldığında süren bir yüklemenin kaldırılması düzeltildi;
- **Güncellemeler**: atlanan güncelleme denetimleri düzeltildi;
- **Güvenlik yazılımı uyarıları (Windows)**: arama dizini oluşturma ve klasör boyutları artık Windows'un kayıtlı parolaları sakladığı klasörleri açmaz;
- **Varsayılan etiketler**: adlarının diğer dillerde İngilizce kalması düzeltildi;
- **Çeviriler**: yanlış ve eksik çeviriler düzeltildi;

---

## [2.3.0] - November 2026

**Özet:** Klasör ağaçlı gezinme paneli, klasöre özel görünüm seçenekleri ve gruplama, dosya işlemlerini geri alma, Windows için taşınabilir ve imzalı sürümler, Linux için deneysel Chromium sürümü, yenilenen sekmeler, klasör kartları ve gösterge tablosu, daha hızlı klasör boyutu hesaplama, daha güvenli dosya işlemleri ve daha sıkı eklenti güvenliği.

- [Yeni Özellikler](#yeni-özellikler)
  - [Gezinme Paneli](#gezinme-paneli)
  - [Klasör Seçenekleri ve Gruplama](#klasör-seçenekleri-ve-gruplama)
  - [Dosya İşlemlerini Geri Alma](#dosya-i̇şlemlerini-geri-alma)
  - [Çoklu Aralık ve Klavyeyle Seçim](#çoklu-aralık-ve-klavyeyle-seçim)
  - [Sekme Çoğaltma](#sekme-çoğaltma)
  - [Bölünmüş Görünüm Sekmelerini Ayırma](#bölünmüş-görünüm-sekmelerini-ayırma)
  - [Windows için Taşınabilir ve İmzalı Sürümler](#windows-için-taşınabilir-ve-i̇mzalı-sürümler)
  - [Linux için Chromium Sürümü](#linux-için-chromium-sürümü)
- [Eklentiler](#eklentiler)
  - [Eklenti Güvenliği](#eklenti-güvenliği)
- [Yeni Ayarlar](#yeni-ayarlar)
- [Yeni Kısayollar](#yeni-kısayollar)
- [Yeni Diller](#yeni-diller)
- [Kullanıcı Deneyimi İyileştirmeleri](#kullanıcı-deneyimi-i̇yileştirmeleri)
  - [Gösterge Tablosu](#gösterge-tablosu)
  - [Pano](#pano)
  - [Klasör Boyutları](#klasör-boyutları)
  - [Hızlı Erişim ve Etiketler](#hızlı-erişim-ve-etiketler)
  - [Arşivler](#arşivler)
  - [Yollar, Terminal ve Ayarlar](#yollar-terminal-ve-ayarlar)
- [Arayüz İyileştirmeleri](#arayüz-i̇yileştirmeleri)
- [Hata Düzeltmeleri](#hata-düzeltmeleri)

### Yeni Özellikler

#### Gezinme Paneli

Gezginin sol tarafında, genişliği ayarlanabilen bir panel. Pencere araç çubuğundaki `Gezinme paneli` düğmesiyle açılır.

- **Ağaç**: tüm sürücü ve konumların klasör ağacına etkin bölmeyle eşzamanlı olarak göz atın; genişletilmiş üst klasörler kaydırırken en üstte sabit kalır;
- **Hızlı erişim**: sık kullanılan ve etiketli öğelerinizi dosya listesinin yanında görün ve yönetin;
- **Dosya işlemleri**: ağaçtaki klasörler bağlam menülerini ve sürükleyip bırakmayı destekler;
- **Klavye**: `Ctrl+Left` / `Ctrl+Right` odağı gezinme paneli ile dosya bölmeleri arasında taşır; ağaçta ok tuşları açık klasörler arasında gezinir, `Space` klasörü genişletir veya daraltır, `Enter` ayrıca klasörü etkin bölmede açar;

![navigation-panel](./public/changelog/assets/2.3.0/navigation-panel.webp)

#### Klasör Seçenekleri ve Gruplama

Her klasör artık kendi düzenini, sıralamasını, gruplamasını ve gizli öğe ayarını hatırlar. Bunları hızlı aramanın yanındaki yeni `Bu klasörün seçenekleri` menüsünden değiştirin. Bölünmüş görünümde her bölmenin kendi menüsü vardır.

- **Grupla**: öğeleri `Tür` veya `Değiştirilme` ölçütüne göre gruplayın ya da `Hiçbiri` seçin; grup başlıkları hem liste hem ızgara düzeninde gösterilir;
- **Ortak sıralama**: `Hiçbiri` seçildiğinde klasörler artık dosyaların üstünde tutulmaz; tarihe veya boyuta göre sıralama tüm öğelere uygulanır;
- **Varsayılanlar**: bir klasörün seçeneklerini varsayılan yapmak için `Geçerli seçenekleri varsayılan yap`, klasörün kendi seçeneklerini kaldırmak için `Varsayılan ayarlara sıfırla` komutunu kullanın;

![folder-options](./public/changelog/assets/2.3.0/folder-options.webp)

![group-by](./public/changelog/assets/2.3.0/group-by.webp)

#### Dosya İşlemlerini Geri Alma

Öğeleri yeniden adlandırdıktan, taşıdıktan veya çöp kutusuna gönderdikten sonra bildirimde `Geri al` düğmesi gösterilir. Çöp kutusuna göndermeyi geri alma macOS'ta kullanılamaz. Bildirimde etkilenen öğelerin yolları, yeniden adlandırılan ve taşınan öğelerin ise eski ve yeni yolları da gösterilir.

#### Çoklu Aralık ve Klavyeyle Seçim

Geçerli seçimi kaybetmeden birden fazla dosya grubu seçin.

- **Birden fazla aralık**: seçime yeni bir aralık eklemek için `Ctrl+Shift` tuşlarını basılı tutup tıklayın;
- **Klavyeyle seçim**: seçimi genişletmek veya daraltmak için `Shift` tuşunu basılı tutup ok tuşlarına basın;

#### Sekme Çoğaltma

Bir sekmeyi bağlam menüsünden çoğaltın veya geçerli sekmeyi çoğaltmak için `Ctrl+Alt+T` tuşlarına basın.

#### Bölünmüş Görünüm Sekmelerini Ayırma

Her bölmeyi kendi sekmesinde açmak için bölünmüş görünüm sekmesine sağ tıklayıp `Sekmeleri ayır` seçeneğini kullanın.

![duplicate-and-separate-tabs](./public/changelog/assets/2.3.0/duplicate-and-separate-tabs.webp)

#### Windows için Taşınabilir ve İmzalı Sürümler

- **Taşınabilir sürüm (deneysel)**: uygulamayı kurmadan çalıştırın; veriler uygulamanın yanındaki `sigma-file-manager-data` klasöründe tutulur. Windows 11 ile birlikte gelen WebView2 gereklidir;
- **Taşınabilir sürüm güncellemeleri**: yeni sürüm uygulama klasörüne indirilir ve eskisini siz değiştirirsiniz; veri klasörünüz korunur;
- **İmzalı sürümler**: Windows yükleyicisi ve taşınabilir uygulama artık dijital olarak imzalıdır; ücretsiz imzalama SignPath.io, sertifika SignPath Foundation tarafından sağlanır;

#### Linux için Chromium Sürümü

Normal sürümün yavaş çalıştığı sistemler için, WebKitGTK yerine Chromium içeren deneysel bir AppImage. Normal Linux sürümleri kullanılmaya devam eder.

- **Gereksinimler**: X11 veya XWayland gerekir; indirme boyutu daha büyüktür, yaklaşık 175 MB;
- **Ayrı güncellemeler**: her AppImage kendi sürümüne güncellenir;
- **Taşınabilir veriler**: verileri orada tutmak için AppImage dosyalarından birinin yanında `sigma-file-manager-data` klasörü oluşturun;

### Eklentiler

#### Eklenti Güvenliği

Eklentiler uygulamadan ve ağdan daha sıkı şekilde yalıtılır.

- **Ağ erişimi**: eklenti kodu artık ağa doğrudan bağlanamaz; istekler HTTP API'sinden ve izin verilen ana makine listesinden geçer. Gömülü görünümler uzak görselleri, yazı tiplerini ve stilleri yüklemeye devam edebilir;
- **Kenar çubuğu sayfaları**: eklentilerin HTML sayfaları artık uygulamaya ve ağa erişimi olmayan bir korumalı alanda çalışır;
- **İzinler**: kabuk komutu izinleri artık uygulamanın arka ucunda, yüklü eklentinin bildirim dosyasına göre denetlenir;
- **İndirmeler**: eklenti indirmeleri artık yönlendirmeler veya DNS değişiklikleri yoluyla özel ağ adreslerine ulaşamaz;

### Yeni Ayarlar

- **Başlangıç sayfası**: uygulama açıldığında gösterilecek sayfayı seçin veya son sayfayı yeniden açın;
  `Ayarlar > Genel > Başlangıç sayfası`
- **Varsayılan terminal**: `Terminalde aç` komutu ve `Alt+T` için terminali seçin veya özel bir komut girin;
  `Ayarlar > Genel > Varsayılan terminal`
- **Varsayılan dizin**: yeni sekmelerin klasörünü seçin: kullanıcı klasörü, yerler veya özel bir klasör;
  `Ayarlar > Sekmeler > Varsayılan dizin`
- **Grupla**: tüm klasörler için varsayılan gruplamayı seçin;
  `Ayarlar > Arayüz görünümü > Grupla`
- **Otomatik önizleme**: seçildiğinde bilgi panelinde önizlemesi yüklenecek dosya türlerini belirleyin; diğer türler `Önizlemeyi yükle` düğmesini gösterir;
  `Ayarlar > Arayüz görünümü > Bilgi paneli > Otomatik önizleme`
- **Büyük dosya sınırı**: bu boyutun üzerindeki PDF'leri ve tam boyutlu görselleri otomatik olarak yüklemeyin;
  `Ayarlar > Arayüz görünümü > Bilgi paneli > Büyük dosya sınırı`
- **Şununla karıştır**: arka plan efektini arayüzle veya seçtiğiniz bir dolgu rengiyle karıştırın; karışım modlarına `Doğrusal soldurma (ekle)` eklendi;
  `Ayarlar > Arayüz görünümü > Görsel efektler > Şununla karıştır`

![startup-page-setting](./public/changelog/assets/2.3.0/startup-page-setting.webp)

![default-directory-setting](./public/changelog/assets/2.3.0/default-directory-setting.webp)

### Yeni Kısayollar

- **Gezinme paneli** (`Alt+Q`): gezinme panelini gösterin veya gizleyin;
- **Bilgi paneli** (`Alt+E`): bilgi panelini gösterin veya gizleyin;
- **Bölmeler arasında geçiş** (`Ctrl+Left` / `Ctrl+Right`): diğer bölmede aynı satırdaki öğeyi seçer ve artık odağı gezinme paneline de taşır;
- **Sonraki / önceki sekmeye geç** (`Ctrl+Tab` / `Ctrl+Shift+Tab`): açık sekmeler arasında geçiş yapın;
- **Geçerli sekmeyi çoğalt** (`Ctrl+Alt+T`): geçerli sekmenin bir kopyasını açın;
- **Yeni sekme aç** (`Ctrl+T`): artık geçerli dizin yerine, sekme çubuğundaki artı düğmesi gibi varsayılan dizini açar;

### Yeni Diller

- **Ermenice** (`Հայերեն`): eksiksiz çeviri (`Ayarlar > Genel > Dil`);

### Kullanıcı Deneyimi İyileştirmeleri

#### Gösterge Tablosu

Gösterge tablosu sayfası sık kullanılanlara eklenen, etiketli, sık açılan ve son görüntülenen öğelerin özetini içeren yeni bir tasarıma sahip.

- **Etiket kenar çubuğu**: etiketleri arayın, oluşturun, yeniden adlandırın, renklendirin, silin ve sıralayın;
- **Etiketli öğeler**: türe göre filtreleyin, sıralayın, liste ve ızgara düzenleri arasında geçiş yapın;
- **Öğe kartları**: kartlar önizleme, boyut ve yol gösterir ve içeren klasörü açan bir düğmeye sahiptir;
- **Onay**: bir listeyi temizlemek veya etiketi silmek artık onay ister;

![dashboard-tagged](./public/changelog/assets/2.3.0/dashboard-tagged.webp)

![dashboard-tagged-grid](./public/changelog/assets/2.3.0/dashboard-tagged-grid.webp)

#### Pano

- **Diğer uygulamalardan öğeler**: diğer uygulamalarda kopyalanan dosya ve görseller artık kaynak uygulamayı gösteren ayrı, küçük bir bileşende yer alır;
- **Aktarma seçenekleri**: öğeleri tek tek veya topluca yapıştırın ya da gezginde istediğiniz yere sürükleyin;
- **Pano listesi**: hazırlanan öğeler listesi önizlemeler, tam yollar ve dosya boyutlarıyla yenilendi;

![external-clipboard](./public/changelog/assets/2.3.0/external-clipboard.webp)

#### Klasör Boyutları

Klasör boyutları daha hızlı hesaplanır ve gezinmeyi artık yavaşlatmaz.

- **Önce görünen klasörler**: önce ekrandaki klasörlerin boyutu hesaplanır;
- **Paralel hesaplama**: büyük klasörler birkaç düşük öncelikli iş parçacığıyla taranır ve alt klasörlerin boyutları bu sırada kaydedilir;
- **Kısmi boyutlar**: hızlı taramanın süresi dolduğunda sayılan boyut en az değer olarak gösterilir, örneğin `14.2 GB+`;
- **Canlı ilerleme**: `Boyut al` boyutu büyüdükçe gösterir ve istediğiniz zaman iptal edilebilir;
- **Okunamayan klasörler**: okunamayan klasörler `0 B` göstermek yerine işaretlenir;

![folder-size](./public/changelog/assets/2.3.0/folder-size.webp)

#### Hızlı Erişim ve Etiketler

- **Yeniden sıralama**: hızlı erişim panelindeki bölümleri ve öğeleri sürükleyerek sıralayın;
- **Etiket sırası**: gösterilme sırasını değiştirmek için etiketleri etiket düzenleyicide sürükleyin;
- **Etiket sütunu**: yalnızca ilk etiketi değil, sığan tüm etiketleri gösterir;

![quick-access-and-tags](./public/changelog/assets/2.3.0/quick-access-and-tags.webp)

#### Arşivler

- **Çakışmalar**: çıkarma sırasında zaten var olan dosyalarla ne yapılacağı sorulur;
- **Kök klasör**: `Buraya çıkar` artık arşivin kök klasörünü korur;
- **Temizlik**: başarısız bir çıkarmadan kalan dosyalar silinir;

#### Yollar, Terminal ve Ayarlar

- **Kullanıcı klasörü yolu**: `~` adres çubuğunda, yapıştırılan yollarda ve varsayılan dizin ayarında kullanıcı klasörüne dönüştürülür;
- **Terminalde aç**: varsayılan terminal `Terminalde aç` menüsünde ilk sırada gösterilir; ipuçları herhangi bir terminalin yönetici olarak nasıl açılacağını açıklar (`Shift` tuşunu basılı tutun);
- **Ayar araması**: eşleşen kısayollar artık arama sonuçlarında görünür;
- **Bilgi paneli**: gezgin, bilgi panelinin görünür olup olmadığını hatırlar;
- **Ağ sürücüleri**: Windows'ta Geri Dönüşüm Kutusu olmayan konumlardaki öğeler çöp kutusuna gönderilirken kalıcı silmeden önce onay istenir;
- **Veri kurtarma**: bozulan ayarlar ve çalışma alanları açılışta yedekten geri yüklenir ve bir bildirim gösterilir;

![settings-search](./public/changelog/assets/2.3.0/settings-search.webp)

### Arayüz İyileştirmeleri

- **Sekme çubuğu**: sekmeler tek bir kenarlıklı çubukta yer alır ve klasör, sürücü veya arama simgesi gösterir; bölünmüş görünüm sekmeleri iki klasörü de aralarında bir ayırıcıyla gösterir;
- **Klasör kartları**: ızgaradaki klasör kartları klasör biçimindedir ve boyutu KB ile TB arasındaki bir ölçekte gösteren noktalı bir göstergeye sahiptir; yerleşik, sistem ve eklenti simgeleriyle çalışır;
- **Izgara düzeni**: tutarlı aralıklarla daha temiz düzen;

![tab-bar-redesign](./public/changelog/assets/2.3.0/tab-bar-redesign.webp)

![folder-cards](./public/changelog/assets/2.3.0/folder-cards.webp)

### Hata Düzeltmeleri

- **Arşiv çıkarma**: arşivin en üst düzeyinde birden fazla öğe olduğunda dosyaların klasörlerinin dışına yerleştirilmesi düzeltildi;
- **Arşiv sıkıştırma**: bozuk bağlantılar veya klasör bağlantıları içeren klasörlerin sıkıştırılamaması düzeltildi;
- **Değiştir**: `Değiştir` seçeneğinin, kopyalanan veya taşınan öğeyi içeren klasörü silmesi düzeltildi;
- **Bağlantılar**: kopyalama ve birleştirmenin bağlantıları korumak yerine izlemesi ve bozuk bağlantıların kopyalanamaması, taşınamaması, yeniden adlandırılamaması veya silinememesi düzeltildi;
- **İptal**: iptalin büyük bir dosyanın kopyalanmasını veya birleştirmeyi ortasında durdurmaması düzeltildi;
- **Kes ve yapıştır**: Linux ve macOS'ta kesilen öğelerin taşınmak yerine kopyalanması düzeltildi;
- **Dosya adları**: Linux ve macOS'ta dosya adlarındaki ters eğik çizgilerin yol ayırıcısı olarak okunması düzeltildi;
- **Yeniden adlandırma**: adın yalnızca büyük/küçük harflerinin değiştirilememesi ve yol ayırıcısı içeren adların kabul edilmesi düzeltildi;
- **Taşınan öğeler**: sık kullanılanların, etiketlerin, geçmişin ve sekmelerin eski yolları tutması düzeltildi;
- **SMB paylaşımları**: ağ klasörlerinde çöp kutusuna taşımanın başarısız olması düzeltildi;
- **Hızlı arama**: nokta, tire, boşluk ve diğer noktalama işaretlerinin aramadan atılması düzeltildi;
- **Dizin yenileme**: aynı klasörü gösteren bölmelerin, biri başka klasöre geçtiğinde yenilenmemesi ve öğe sayısı ile bağlantı durumunun yanıp sönmesi düzeltildi;
- **Bağlantısı kesilen sürücüler**: sürücü ayrıldıktan veya çıkarıldıktan sonra eski dosya listesinin ekranda kalması düzeltildi;
- **Etkin bölme**: boş alana tıklamanın bölmeyi etkinleştirmemesi düzeltildi;
- **Özel simgeler**: ilk yüklemede simgelerin yanıp sönmesi düzeltildi;
- **Kenar çubuğu sürücüleri**: orta tıklamayla yeni sekmede açılmamaları düzeltildi;
- **Tutma imleci**: sekme veya sütun hızla sürüklendikten sonra imlecin takılı kalması düzeltildi;
- **Pencere durumu**: tam ekran, ekranı kaplama ve yaslama sonrası hatalı pencere boyutu ve pencerenin üstüne çift tıklamanın ekranı kaplamaması düzeltildi;
- **LAN paylaşımı**: büyük yüklemelerin bellekte tutulması düzeltildi;
- **Temalar (Linux)**: birleştirme kapalıyken tema değiştirildiğinde oluşan çökme düzeltildi;
- **Flatpak (Linux)**: açılıştaki çökme düzeltildi ve eski GNOME çalışma ortamı güncellendi;
- **Tarihler**: sistem yerel ayarı `C` olduğunda tarihlerin boş görünmesi düzeltildi;
- **Çeviriler**: birçok dildeki yanlış kısa etiketler düzeltildi;

---

## [2.2.0] - July 2026

**Özet:** Sistem panosu aracılığıyla diğer uygulamalarla entegrasyon, kutu seçimi, bağlı bölünmüş görünüm, bağlantı yönetimi, parola korumalı ZIP arşivleri, Windows'ta yerel Özellikler penceresi, genişletilmiş eklenti API'leri, İbranice dil desteği ve gezginde yapılan iyileştirmeler.

- [Yeni Özellikler](#yeni-özellikler)
  - [Sistem Panosu Entegrasyonu](#sistem-panosu-entegrasyonu)
  - [Kutu Seçimi](#kutu-seçimi)
  - [Bağlı Bölünmüş Görünüm](#bağlı-bölünmüş-görünüm)
  - [Bağlantı Yönetimi](#bağlantı-yönetimi)
  - [Yerel Özellikler Penceresi](#yerel-özellikler-penceresi)
  - [Liste Görünümünde Sütunları Yeniden Boyutlandırma ve Sıralama](#liste-görünümünde-sütunları-yeniden-boyutlandırma-ve-sıralama)
  - [Kök Konumlar Adresi](#kök-konumlar-adresi)
- [Eklentiler](#eklentiler)
  - [Eklenti API'leri ve Görünümleri](#eklenti-apileri-ve-görünümleri)
- [Yeni Ayarlar](#yeni-ayarlar)
- [Yeni Kısayollar](#yeni-kısayollar)
- [Yeni Diller](#yeni-diller)
- [Kullanıcı Deneyimi İyileştirmeleri](#kullanıcı-deneyimi-iyileştirmeleri)
  - [Arşiv Çıkarma](#arşiv-çıkarma)
  - [Izgara Sıralama](#ızgara-sıralama)
  - [Kabuk Uzantıları](#kabuk-uzantıları)
  - [Oturum Belleği](#oturum-belleği)
  - [Gezgin Performansı](#gezgin-performansı)
  - [Ana Sayfa ve Bağlam Menüleri](#ana-sayfa-ve-bağlam-menüleri)
- [Arayüz İyileştirmeleri](#arayüz-iyileştirmeleri)
- [Hata Düzeltmeleri](#hata-düzeltmeleri)

### Yeni Özellikler

#### Sistem Panosu Entegrasyonu

Sigma File Manager ile diğer uygulamalar arasında dosya, klasör ve görselleri sistem panosu aracılığıyla kopyalayıp yapıştırın.

- **Uygulamalar arası dosya aktarımı**: SFM'de öğeleri kopyalayın veya kesin ve Windows Dosya Gezgini gibi uygulamalara yapıştırın; diğer uygulamalardan kopyalanan yolları ve dosyaları da `Ctrl+V` ile gezgine yapıştırın;
- **Görsel yapıştırma**: tarayıcılardan ve diğer uygulamalardan kopyalanan görselleri doğrudan bir klasöre yapıştırın;
- **Çakışma pencereleri**: yapıştırılan öğeler zaten varsa `Yeniden adlandır` veya `Birleştir` seçeneğini kullanın; tek tek dosya çakışmalarını `Değiştir`, `Atla`, `İkisini de koru` veya `Tümüne uygula` seçenekleriyle çözün;
- **Pano araç çubuğu**: diğer uygulamalarda kopyalanan görseller ve dosya yolları için isteğe bağlı araç çubuğu önizlemesini kullanın;

Araç çubuğunun görünürlüğünü `Ayarlar > Arayüz görünümü > Pano` bölümünden ayarlayabilirsiniz. Araç çubuğu gizli olsa bile `Ctrl+V` ile yapıştırma çalışır.

![system-clipboard](./public/changelog/assets/2.2.0/system-clipboard.webp)

#### Kutu Seçimi

Gezginde boş alanda sürükleyerek bir seçim kutusuyla birden fazla öğe seçin.

- **Değiştiriciler**: mevcut seçime eklemek için `Ctrl` veya `Shift` tuşunu, seçimi tersine çevirmek için `Alt` tuşunu basılı tutun;
- **Daha kolay hedefleme**: sürüklemeyi daha kolay başlatmak için isteğe bağlı olarak liste öğelerinin iç boşluğunu ve ızgara aralıklarını artırın;

Bu özelliği `Ayarlar > Genel > Dosya görünümü > Kutu seçimini etkinleştir` bölümünden etkinleştirin.

![box-selection](./public/changelog/assets/2.2.0/box-selection.webp)

#### Bağlı Bölünmüş Görünüm

Daha sade, sütun düzenine benzer bir iş akışı sunan yeni `Bağlı` bölünmüş görünüm modunda, ilk panelde bir klasöre tıkladığınızda klasörün içeriği ikinci panelde gösterilir.

Mevcut bağımsız `Bölünmüş` modu değişmedi. Modu gezgin seçenekleri menüsündeki `Bölünmüş görünüm modu` bölümünden seçin veya `Ctrl+S` ile bölünmüş görünümü açıp kapatın.

Bilgi paneli simgesi de bölünmüş görünüm simgesinden daha kolay ayırt edilecek şekilde güncellendi.

![linked-split-view](./public/changelog/assets/2.2.0/linked-split-view.webp)

#### Bağlantı Yönetimi

Dosya sistemi bağlantılarını doğrudan gezginden oluşturun ve inceleyin.

- **Bağlantı oluşturma**: bağlam menüsündeki `Bağlantı oluştur` seçeneğiyle sembolik bağlantılar, kısayollar, sabit bağlantılar ve birleşimler oluşturun;
- **Bağlantı sütunları**: `Tür`, `Bağlantılar`, `Bağlantı hedefi` ve `Bağlantı durumu` için isteğe bağlı liste sütunlarını kullanın (`Geçerli`, `Bozuk`, `Bilinmiyor`, `Desteklenmiyor`);
- **Açma davranışı**: dizin kısayolları ve sembolik bağlantı klasörleri hedeflerine yönlendirir; diğer bağlantı hedefleri varsayılan uygulamayla açılır;

![link-handling](./public/changelog/assets/2.2.0/link-handling.webp)

#### Yerel Özellikler Penceresi

Windows'ta seçili öğeler için sistemin yerel `Özellikler` iletişim kutusunu bağlam menüsünden, eylemler menüsünden, `Alt+Enter` ile veya `Alt` + çift tıklamayla açın.

![native-properties](./public/changelog/assets/2.2.0/native-properties.webp)

#### Liste Görünümünde Sütunları Yeniden Boyutlandırma ve Sıralama

Liste görünümü sütunlarını çalışma biçiminize göre yeniden boyutlandırabilir ve sıralayabilirsiniz.

- **Yeniden boyutlandır**: genişlikleri değiştirmek için sütun kenarlarını sürükleyin;
- **Sıralama ve görünürlük**: sütunların sırasını ve görünürlüğünü liste başlığındaki `Sütunlar` açılır menüsünden yönetin;
- **Genişlik seçenekleri**: `Kullanılabilir genişliği doldur` ve `En küçük genişlikleri ayarla` seçeneklerini kullanın;

![list-column-resize](./public/changelog/assets/2.2.0/list-column-resize.webp)

#### Kök Konumlar Adresi

Kök `Konumlar` adresi, sürücüler ve sanal konumlar arasında daha hızlı geçiş yapabilmeniz için bunları tek bir yerde listeler.

- **Adres çubuğu**: bir sürücünün kök dizininden yukarı çıkın veya adres çubuğu ya da adres düzenleyici üzerinden `Konumlar`ı açın;
- **Sık kullanılanlar ve etiketler**: `Konumlar`, diğer dizinler gibi sık kullanılanlara eklenebilir ve etiketlenebilir;
- **Bölünmüş görünüm**: gezginden ayrılmadan panellerde farklı sürücülere geçmek için özellikle kullanışlıdır;

![root-locations-address](./public/changelog/assets/2.2.0/root-locations-address.webp)

### Eklentiler

#### Eklenti API'leri ve Görünümleri

Eklentiler artık ana uygulamanın daha fazla özelliğine ve yeni arayüz bileşenlerine erişebilir.

- **Yerel ikili dosyalar**: eklenti bağımlılıklarını otomatik kurulumla veya elle seçilen yerel ikili dosyalarla yapılandırın (`Eklentiler > Bağımlılıklar`);
- **HTTP istekleri**: eklentiler, manifestlerinde izin verilen adreslere HTTP istekleri gönderebilir;
- **Görünüm denetimi**: eklentiler gezgin düzeni ve sıralama tercihlerini uygulayabilir (görünüm izniyle);
- **Pano API'si**: eklentiler panoyu okuyup yazabilir (izinle);
- **Liste ve ayrıntı görünümü**: aranabilir bir liste ile ayrıntı panelini bir araya getiren yeni eklenti arayüzü;

![extension-local-binaries](./public/changelog/assets/2.2.0/extension-local-binaries.webp)

![extension-dependency-config](./public/changelog/assets/2.2.0/extension-dependency-config.webp)

![extension-list-detail](./public/changelog/assets/2.2.0/extension-list-detail.webp)

![extension-http-api](./public/changelog/assets/2.2.0/extension-http-api.webp)

### Yeni Ayarlar

- **Kutu seçimini etkinleştir**: boş alanda sürükleyerek birden fazla öğe seçin;
  `Ayarlar > Genel > Dosya görünümü > Kutu seçimini etkinleştir`
- **Dosya görünümü boşluklarını artır**: öğeleri daha kolay hedeflemek için liste iç boşluğunu ve ızgara aralıklarını artırın;
  `Ayarlar > Genel > Dosya görünümü > Dosya görünümü boşluklarını artır`
- **Quick View penceresini bellekte tut**: anında açılması için Quick View'ı bellekte yüklü tutun (yaklaşık 200 MB kullanır);
  `Ayarlar > Genel > Performans > Quick View penceresini bellekte tut`
- **Yazdırma penceresini bellekte tut**: anında açılması için Yazdırma penceresini bellekte yüklü tutun (yaklaşık 200 MB kullanır);
  `Ayarlar > Genel > Performans > Yazdırma penceresini bellekte tut`
- **Harici görseller için pano araç çubuğu**: diğer uygulamalarda kopyalanan görseller için pano araç çubuğunu göster;
  `Ayarlar > Arayüz görünümü > Pano`
- **Harici yollar için pano araç çubuğu**: diğer uygulamalarda kopyalanan dosya yolları için pano araç çubuğunu göster;
  `Ayarlar > Arayüz görünümü > Pano`
- **Dinamik bilgi paneli boyutu**: bilgi panelinin boyutunun içeriğe göre otomatik ayarlanmasını sağlayın; paneli elle yeniden boyutlandırmak bu seçeneği kapatır;
  `Ayarlar > Arayüz görünümü > Bilgi paneli > Dinamik bilgi paneli boyutu`
- **Bilgi paneli önizlemesinde tam boyutlu görüntü göster**: bilgi panelinde tam çözünürlüklü görselleri göster;
  `Ayarlar > Arayüz görünümü > Bilgi paneli > Bilgi paneli önizleme alanında tam boyutlu görüntüyü göster`
- **Video önizlemesini varsayılan olarak sessize al**: gezinirken bilgi paneli video önizlemelerini sessize al;
  `Ayarlar > Arayüz görünümü > Bilgi paneli > Video önizlemesini varsayılan olarak sessize al`
- **Video önizlemelerini otomatik oynat**: seçildiğinde bilgi panelinde videoları otomatik oynat;
  `Ayarlar > Arayüz görünümü > Bilgi paneli > Video önizlemelerini otomatik oynat`

### Yeni Kısayollar

- **Yerel Özellikler** (`Alt+Enter`): Windows'ta seçili öğelerin yerel Özellikler penceresini açın;

### Yeni Diller

- **İbranice** (`עברית`): sağdan sola yerleşim desteğiyle eksiksiz çeviri (`Ayarlar > Genel > Dil`);

### Kullanıcı Deneyimi İyileştirmeleri

#### Arşiv Çıkarma

ZIP çıkarma artık parolayla korunan arşivleri ve UTF-8 olmayan dosya adlarını destekler.

- **Parola korumalı ZIP**: çıkarma sırasında istendiğinde arşiv parolasını girin;
- **Dosya adı kodlaması**: `Arşiv çıkarma seçenekleri` bölümünden kodlama seçin; otomatik algılama tercih edilir, bölgesel kodlamalar ise gruplandırılmış yedek seçenekler olarak sunulur;

![archive-extraction-options](./public/changelog/assets/2.2.0/archive-extraction-options.webp)

![archive-extraction-encoding](./public/changelog/assets/2.2.0/archive-extraction-encoding.webp)

#### Izgara Sıralama

Izgara düzeni artık gezgin seçenekleri menüsünde kendine ait sıralama denetimleri sunar.

- **Sıralama ölçütü**: Ad, Öğeler, Boyut, Değiştirilme, Oluşturulma, Etiketler, Tür, Bağlantılar ve Bağlantı durumu;
- **Yön**: artan veya azalan sıralama tercihi, liste görünümünün sıralamasından ayrı olarak saklanır;

![grid-sorting](./public/changelog/assets/2.2.0/grid-sorting.webp)

#### Kabuk Uzantıları

Bağlam menüsünde, diğer uygulamaların kaydettiği modern kabuk uzantısı eylemleri `Kabuk uzantıları` altında gösterilebilir.

![shell-extensions](./public/changelog/assets/2.2.0/shell-extensions.webp)

#### Oturum Belleği

Bir sayfa veya panelden ayrılıp aynı oturumda geri döndüğünüzde kaydırma konumları ve etkin sekmeler geri yüklenir.

#### Gezgin Performansı

Büyük klasörlere ve medya dosyalarına göz atmak artık daha hızlıdır ve daha az bellek kullanır.

- **İlk yükleme**: dizinler açılırken ilk yükleme daha hızlı tamamlanır;
- **Simge yükleme**: özel ve sistem simgeleri daha az gecikmeyle görünür;
- **Liste kaydırma**: büyük dizinlerde daha akıcı liste kaydırma;
- **Medya önizlemeleri**: görsel, GIF ve video önizlemeleri daha duyarlıdır ve daha az bellek kullanır;
- **Dizin oluşturma**: genel arama için dizin oluşturma işlemi daha kararlıdır;

#### Ana Sayfa ve Bağlam Menüleri

- **Bağlantıyı kes**: desteklendiğinde ağ bağlantılarını veya çıkarılabilir aygıt bağlantılarını bağlam menüsünden kesin;
- **Tüm yinelenenleri kapat**: sekme menüsündeki `Tüm yinelenenleri kapat` seçeneği artık yalnızca geçerli sekmenin yinelenenlerini değil, çalışma alanındaki tüm yinelenen yolları kapatır;
- **Sağ tıklamayla seçimi temizleme**: gezginin boş arka planına sağ tıklamak, arka plan menüsü açılmadan önce geçerli seçimi temizler;
- **Ana sayfa eylemleri**: ana sayfa bağlam menüleri bir eylem seçildikten sonra kapanır, `Yeni sekmede aç` gezgini açar ve yeni sekmeler görünür alana kaydırılır;
- **Pencere sürükleme bölgesi**: Linux tarzı başlık çubuklarında sürükleme bölgesi, pencereyi daha kolay taşımak için araç çubuğu düğmelerinin üzerine uzanır;

![window-drag-region](./public/changelog/assets/2.2.0/window-drag-region.webp)

### Arayüz İyileştirmeleri

- **Etkin panel göstergesi**: bölünmüş görünüm açıkken durum çubuğunda etkin paneli daha net gösteren bir işaretçi;
- **Yeniden boyutlandırılabilir bilgi paneli**: bilgi panelinin genişliğini ve önizleme ile ayrıntılar arasındaki bölmeyi sürükleyerek yeniden boyutlandırın;
- **Kompakt bilgi paneli**: bilgi panelindeki özellikler için daha yoğun bir düzen;
- **Bağlam menüsü eylemleri**: `Kartı düzenle` seçeneği bir eylem düğmesi olarak gösterilir; eylem düğmeleri genel olarak daha küçüktür;
- **Gezgin stilleri**: uyarlanabilir düzen, bölünmüş görünümdeki etkin sekme stilleri ve komut paletindeki eklenti görünümü tasarımı iyileştirildi;
- **RTL düzen**: sağdan sola diller için daha temiz hizalama;

![resizable-info-panel](./public/changelog/assets/2.2.0/resizable-info-panel.webp)

![compact-info-panel](./public/changelog/assets/2.2.0/compact-info-panel.webp)

### Hata Düzeltmeleri

- **Yazarak arama**: Latin olmayan klavye düzenlerinde hızlı aramanın etkinleşmemesi düzeltildi;
- **Dizin yükleme**: bir dizin yüklendikten sonra girdilerin kendiliğinden yeniden sıralanması düzeltildi;
- **Özel simgeler**: özel simgelerin belirgin gecikmeyle yüklenmesi düzeltildi;
- **Izgara kartları**: ızgara düzeni kartlarının yüklenirken boyut değiştirmesi düzeltildi;
- **Izgara kaydırma çubuğu**: ızgara kaydırma çubuğunun yapışkan başlıkların arkasında gizlenmesi düzeltildi;
- **Hızlı seçim**: hızlı dosya seçiminin bazen dosyayı açması düzeltildi;
- **Terminal kısayolu**: `Alt+T` seçili girdi yerine geçerli dizin için terminal açacak şekilde düzeltildi;
- **Dosyaları aç**: açılan dosyaların yanlış çalışma dizininden başlatılması düzeltildi;
- **SMB paylaşımları**: SMB paylaşımlarındaki dosyaların açılamaması düzeltildi;
- **WSL yolları**: Windows'ta WSL ana bilgisayarının UNC yollarını işleme sorunu düzeltildi; `//wsl.localhost` sanal dağıtım listesine eklendi;
- **Varsayılan dosya yöneticisi**: ayar doğrudan Windows kurulumlarında kullanılmaya devam eder; Microsoft Store sürümünde artık kullanılamaz olarak gösterilir;
- **AppImage (Linux)**: `Could not create default EGL display: EGL_BAD_PARAMETER` hatası düzeltildi;
- **Eklenti yükleme (Linux)**: çok dosyalı dağıtım paketine sahip eklentilerdeki yükleme hataları düzeltildi;
- **Eklenti ayrıntıları**: genel bakış sayfasındaki hizalama stilleri düzeltildi;
- **Cihaz uyanması**: cihaz uyandıktan sonra uygulamanın yükleme durumunda takılması düzeltildi;
- **Güncelleme bildirimleri**: henüz yayımlanmamış sürümler için güncelleme bildirimlerinin görünmesi düzeltildi;
- **RTL**: sağdan sola düzen sorunları düzeltildi;
- **Çeviriler**: eksik ve yanlış çeviri dizeleri düzeltildi;

---

## [2.1.0] - May 2026

**Özet:** Gezgin performansındaki iyileştirmeler, otomatik oluşturulan küçük resimler, eklenti temaları, yazdırma, dosya önizlemeleri, yeni kısayollar, geliştirilmiş adres düzenleyici, yeniden tasarlanan durum merkezi ve sekme ile gezinti deneyimindeki iyileştirmeler.

- [Yeni Özellikler](#yeni-özellikler)
  - [Yazdırma](#yazdırma)
  - [Dosyaları Sekmelere Bırakma](#dosyaları-sekmelere-bırakma)
  - [Bilgi Panelinde Dosya Önizleme](#bilgi-panelinde-dosya-önizleme)
  - [Gezginin Liste Görünümü Sütunları](#gezginin-liste-görünümü-sütunları)
- [Eklentiler](#eklentiler)
  - [Eklentilerin Sağladığı Uygulama Temaları](#eklentilerin-sağladığı-uygulama-temaları)
  - [Eklentilerin Sağladığı Simge Temaları](#eklentilerin-sağladığı-simge-temaları)
- [Yeni Ayarlar](#yeni-ayarlar)
- [Yeni Kısayollar](#yeni-kısayollar)
- [Kullanıcı Deneyimi İyileştirmeleri](#kullanıcı-deneyimi-iyileştirmeleri)
  - [Büyük Dizin Performansı](#büyük-dizin-performansı)
  - [Hızlı Arama](#hızlı-arama)
  - [Adres Düzenleyici](#adres-düzenleyici)
  - [Durum Merkezi](#durum-merkezi)
  - [Gezinti ve Sekmeler](#gezinti-ve-sekmeler)
  - [Kısayol Yönetimi](#kısayol-yönetimi)
- [Arayüz İyileştirmeleri](#arayüz-iyileştirmeleri)
- [Hata Düzeltmeleri](#hata-düzeltmeleri)

### Yeni Özellikler

#### Yazdırma

Seçili dosyaları bağlam menüsü, eylemler menüsü veya `Ctrl+O` aracılığıyla doğrudan gezginden yazdırın.

- **Desteklenen biçimler**: görseller, PDF, metin biçimleri;
- **Hızlı çıkış**: yazdırma görünümünü `Escape` ile kapatın;

![printing](./public/changelog/assets/2.1.0/printing.webp)

#### Dosyaları Sekmelere Bırakma

Dosya veya dizinleri sekmelere sürükleyerek başka bir sekmede açık olan dizine taşıyın veya kopyalayın.

- **Bırakma hedefi olarak sekmeler**: gezginde dosya sürüklerken sekmeleri bırakma hedefi olarak kullanın;
- **Üzerine gelince etkinleştirme**: sürükleme sırasında bir sekmenin üzerinde beklediğinizde, öğeyi bırakmadan önce o sekme etkinleşir;
- **Bölünmüş sekmeler**: dizin sekme grupları, bölünmüş görünümün sekme yapısını korurken normal bırakma davranışını sürdürür;

![file-drop-to-tabs](./public/changelog/assets/2.1.0/file-drop-to-tabs.webp)

#### Bilgi Panelinde Dosya Önizleme

Bilgi paneli artık yalnızca görselleri ve videoları değil, Quick View'ın desteklediği tüm dosya türlerini önizleyebilir.

- **Medya önizlemeleri**: görseller için oluşturulan küçük resimler kullanılır, video ve ses dosyalarında yerel denetimler sunulur, PDF'ler ise panel içinde görüntülenir;
- **Metin önizlemeleri**: metin dosyaları, güvenli bir boyut sınırıyla kod çözümü yapılmış kompakt bir önizleme gösterir;
- **Yedek görünüm**: desteklenmeyen dosya ve klasörler için basit simge yer tutucuları gösterilmeye devam eder;

![info-panel-file-preview](./public/changelog/assets/2.1.0/info-panel-file-preview.webp)

#### Gezginin Liste Görünümü Sütunları

Liste görünümü artık daha fazla isteğe bağlı sütun sunuyor ve meta verilerin doğrudan satır üzerinden yönetilmesini kolaylaştırıyor.

- **Oluşturulma sütunu**: oluşturma tarihini görüntüleyin ve bu tarihe göre sıralayın;
- **Etiketler sütunu**: etiketleri doğrudan liste görünümünde görüntüleyin; sütun üzerinden etiket ekleyin, kaldırın veya düzenleyin;

![navigator-list-columns](./public/changelog/assets/2.1.0/navigator-list-columns.webp)

### Eklentiler

#### Eklentilerin Sağladığı Uygulama Temaları

Eklentiler artık uygulamanın tamamında kullanılabilen renk temaları sağlayabilir. Yüklü tema eklentileri tema seçicide görünür.

#### Eklentilerin Sağladığı Simge Temaları

Eklentiler artık klasörler ve dosyalar için gezgin simge temaları sağlayabilir.

- **Ayrı seçimler**: klasör ve dosya simge temalarını `Ayarlar > Arayüz görünümü > Simge teması` içinde bağımsız seçin;
- **Yerleşik ve eklenti temaları**: yerleşik varsayılan veya sistem simge temalarını ya da etkinleştirilmiş herhangi bir eklenti temasını kullanın;
- **Tema eşleştirme**: eklentilerin sağladığı temalar dosya uzantısına, dosya adına, klasör adına ve klasörün genişletilmiş olup olmamasına göre simgeler tanımlayabilir;

### Yeni Ayarlar

- **Etkin sekme metnini kalın yap**: etkin sekme başlığını kalın yapın (`Ayarlar > Sekmeler > Sekme görünümü > Etkin sekme metnini kalın yap`);

![bold-active-tab-text-setting](./public/changelog/assets/2.1.0/bold-active-tab-text-setting.webp)

### Yeni Kısayollar

- **Bölünmüş görünümü aç/kapat** (`Ctrl+S`): gezginde bölünmüş görünümü gösterin veya gizleyin;
- **Kapatılan sekmeyi geri yükle** (`Ctrl+Shift+T`): en son kapatılan sekme grubunu geri yükleyin;
- **Dosya / dizin oluştur** (`Ctrl+Shift+M` / `Ctrl+Shift+N`): geçerli dizinde yeni bir dosya veya dizin oluşturun;
- **Seçili dosyayı yazdır** (`Ctrl+O`): seçili dosyayı yazdırın;
- **Kopyalanan yolu aç** (`Ctrl+Shift+V`): panodaki geçerli bir yolu açın;
- **Sayfalar arasında geç** (`Alt+1` - `Alt+5`): Ana Sayfa, Gezgin, Gösterge Paneli, Ayarlar ve Eklentiler arasında geçiş yapın;
- **Dizin geçmişinde gezin** (`Alt+Left` / `Alt+Right`): gezgin geçmişinde geri veya ileri gidin;
- **Üst dizine git** (`Alt+Up`): üst dizine gidin;
- **Fare geçmiş düğmeleri** (`Mouse Button 4` / `Mouse Button 5`): farenin yan düğmeleriyle geri ve ileri gidin;

![create-file-directory-shortcuts](./public/changelog/assets/2.1.0/create-file-directory-shortcuts.webp)

![navigator-shortcuts](./public/changelog/assets/2.1.0/navigator-shortcuts.webp)

### Kullanıcı Deneyimi İyileştirmeleri

#### Büyük Dizin Performansı

Gezinti, hızlı arama ve yoğun medya içeren klasörler artık daha hızlı yanıt verir ve daha az bellek kullanır.

- **Oluşturulan küçük resimler**: her dosya kartında tam boyutlu medya yüklemek yerine görsel ve videolar için daha küçük boyutlarda önizlemeler oluşturulur;
- **Aşamalı görseller**: ızgara görsel kartları, nihai küçük resim hazır olana kadar bulanık düşük çözünürlüklü bir küçük resim gösterebilir;
- **Küçük resim oluşturmayı iptal etme**: klasör veya görünür girdiler değiştiğinde küçük resim oluşturma işlemi iptal edilebilir;
- **Görüntüleme performansı**: büyük dizinlerdeki girdiler daha verimli görüntülenir; Quick View ise oluşturulan küçük resimleri sanal bir listeyle gösterir;

![low-res-image-thumbnail-preview](./public/changelog/assets/2.1.0/low-res-image-thumbnail-preview.webp)

#### Hızlı Arama

Hızlı aramanın artık iki modu vardır: pasif ve etkin:

- **Pasif mod**: yazmaya başladığınızda otomatik olarak etkinleşir. Arama alanına odaklanmadan girdileri filtreler ve gezinmeyi engellemez.
- **Etkin mod**: `Ctrl+F` ile etkinleşir. Arama alanına odaklanır ve gezinmeyi engeller ancak girilen sorgu üzerinde daha ayrıntılı denetim sağlar.

Diğer değişiklikler:

- **Yazarak filtreleme**: alfasayısal tuşlara basmak artık etkin panelde her zaman hızlı aramayı (pasif mod) başlatır;
- **Klavye gezintisi**: ilk eşleşen öğe otomatik seçilir;
- **Açılır panel tasarımı**: hızlı arama paneli artık daha kompakttır ve dizin öğelerinin üzerini kapatmaz;

![quick-search](./public/changelog/assets/2.1.0/quick-search.webp)

#### Adres Düzenleyici

Adres düzenleyici artık daha kapsamlı bir yol açma aracı olarak kullanılabilir.

- **Dosyalar ve dizinler**: adres düzenleyiciden dizinlerin yanı sıra dosyaları da açın;
- **Sık kullanılan yollar**: sık kullandığınız yolları hızla açmaya odaklanan moda geçin;
- **Öneriler**: dizin girdilerine, tam eşleşmelere, son yollara, etiketli öğelere, kullanıcı klasörlerine ve sistem sürücülerine göz atın;
- **Klavye eylemleri**: düzenleyiciden geri, ileri veya yukarı gidin ve bir girdiyi üst dizininde görüntüleyin;

![address-editor](./public/changelog/assets/2.1.0/address-editor.webp)

#### Durum Merkezi

Durum merkezi artık daha anlaşılır işlem grupları sunan, araç çubuğuna yerleştirilmiş kompakt bir bileşendir.

- **Etkin işlem sayısı**: araç çubuğu düğmesi, etkin işlem sayısını gösteren bir rozete dönüşür;
- **İşlem grupları**: etkin ve tamamlanan işlemler birbirinden ayrılır; tamamlanan işlemler daraltılabilir bir bölümde gösterilir;
- **Tümünü iptal et**: etkin işlemlerin tümünü bölüm başlığından tek seferde iptal edin;
- **İşlem kartları**: işlem kartlarında `Kopyalama | Başarılı` veya `Arşiv | Hata` gibi daha anlaşılır tür ve durum etiketleri gösterilir;
- **Pano kurtarma**: yapıştırma işlemi, bir görev kuyruğa alındığında panoyu hemen temizler ve görev başarısız olursa içeriği geri yükler;

![status-center](./public/changelog/assets/2.1.0/status-center.webp)

#### Gezinti ve Sekmeler

Gezginde dolaşma ve sekme davranışları artık daha öngörülebilirdir.

- **Kenar çubuğundaki sürücüler**: gezinti kenar çubuğunda bir sürücüye tıkladığınızda sürücü geçerli sekmede açılır;
- **Geçerli dizin**: adresin geçerli dizini gösteren son bölümü daha belirgindir; bu bölümün bağlam menüsü, üzerine sağ tıklayarak açılır;
- **Kapatılan sekmeler**: geri yüklenen sekmeler önceki konumlarına döner, yeniden adlandırılmış yolları korur ve silinen yolları ana sayfaya yönlendirir;
- **Duyarlı düzen**: araç çubuğundaki gezinti düğmeleri daha erken daralır, çok dar panellerde bölünmüş görünüm adres çubukları ikinci satıra geçer ve kompakt sekmeler tutarlı yüksekliklerini korur;

![nav-sidebar-drive-current-tab](./public/changelog/assets/2.1.0/nav-sidebar-drive-current-tab.webp)

![current-directory-address-bar](./public/changelog/assets/2.1.0/current-directory-address-bar.webp)

#### Kısayol Yönetimi

Kısayol düzenleme arayüzü artık çakışmaları ve özelleştirmeleri daha anlaşılır biçimde yönetir.

- **Birden fazla atama**: bir eyleme birden fazla kısayol atayın;
- **Kısayol atamasını kaldırma**: atanmış kısayolları kaldırın;
- **Çakışan kısayolu değiştirme**: çakışan bir kısayolu doğrudan çakışma iletişim kutusundan değiştirin;
- **Kısayol listesi menüsü**: kısayol listesindeki bir bağlam menüsünden kısayolları yönetin;

![shortcut-editor](./public/changelog/assets/2.1.0/shortcut-editor.webp)

#### Sürükle ve Bırak

`Alt+Tab` ile uygulamalar arasında geçerken dışarı sürükleme işlemini başlatabilirsiniz. Böylece dosyaları, yalnızca imleci pencerenin dışına çıkararak değil, uygulama değiştirerek de dışarı sürükleyebilirsiniz;

### Arayüz İyileştirmeleri

- **Seçim halkası**: gezgin seçim halkasının opaklığı ve konumu, panel başlığı stilleri ve klavye odak davranışı iyileştirildi;
- **Sekme çubuğu**: sekme çubuğunun stilleri ve etkin sekmenin okunabilirliği iyileştirildi;
- **Tema seçimi**: tema seçme arayüzünün tasarımı iyileştirildi;
- **Hızlı erişim**: hızlı erişim panelinin stilleri geliştirildi;
- **Açılış ekranı**: uygulama başlatılırken gösterilen bir açılış ekranı eklendi;
- **Açılır panel görünürlüğü**: yarı saydam açılır panel öğelerinin görünürlüğü iyileştirildi;
- **Araç ipuçları**: daha fazla araç çubuğu düğmesine araç ipuçları eklendi;
- **Çeviriler**: Japonca ve Vietnamca çeviri metinleri iyileştirildi, yerelleştirme yapısı sadeleştirildi;

![selection-ring](./public/changelog/assets/2.1.0/selection-ring.webp)

![tab-bar-styles](./public/changelog/assets/2.1.0/tab-bar-styles.webp)

![narrow-window-layout](./public/changelog/assets/2.1.0/narrow-window-layout.webp)

### Hata Düzeltmeleri

- **Eşlenmiş sürücüler**: eşlenmiş ağ sürücülerinden uygulama dışına sürükleyip bırakmanın çalışmaması düzeltildi;
- **Klavye kaydırma**: ilk satırın yapışkan başlığın arkasında gizlenmesi düzeltildi;
- **Başlangıç donması**: başlangıç ve güncelleme kontrolleri sırasında yavaş senkron sistem çağrılarının neden olduğu nadir çok dakikalık Windows başlangıç donmaları düzeltildi;
- **Arşiv çıkarma**: arşivler çıkarılırken Unix dosya modları korundu;
- **Eklenti HTTP istekleri**: kalıcı 2xx dışı yanıtların işlenmesi yeniden sağlandı ve yeniden denemeler arasındaki bekleme iptal edilebilir hale getirildi;
- **Komut paleti**: kısayolu özelleştirildiğinde komut paleti araç çubuğu düğmesi düzeltildi;
- **Izgara aralık seçimi**: ızgara görünümünde aralık seçiminin kapsam dışındaki girdileri seçmesi düzeltildi;
- **Bağlam menüleri**: seçili öğe ve geçerli dizin bağlam menülerinin eylem tıklamalarından sonra açık kalması düzeltildi;
- **Kısayol kaydı**: pencere yeniden yüklemesinden sonra kısayol kayıt hataları düzeltildi;
- **Tema uygulama**: seçili temaların tüm pencerelerde uygulanmaması düzeltildi;
- **macOS taşıma işlemleri**: macOS'ta birimler arası taşıma işlemleri düzeltildi ve paket hedeflerine taşıma etkinleştirildi;
- **Varsayılan dosya yöneticisi**: etkinleştirme başarısız olduğunda veya önceki sistem değerleri geri yüklenirken Windows'un varsayılan dosya yöneticisi kayıt defteri değerlerinin daha güvenli biçimde geri yüklenmesi sağlandı;

![keyboard-scroll-floating-header](./public/changelog/assets/2.1.0/keyboard-scroll-floating-header.webp)

---
## [2.0.0-beta.3] - April 2026

**Özet:** Mağazalı eklenti sistemi, LAN dosya paylaşımı, hızlı erişim menüsü, zip arşivleri, WSL sürücüleri, etiket düzenleme, geliştirilmiş hızlı önizleme ve arama, görsel efekt iyileştirmeleri ve birçok kullanıcı deneyimi ve kararlılık iyileştirmesi.

### Yeni Özellikler

#### Eklenti Sistemi

Açık mağazalı tam eklenti sistemi.

- **Mağaza**: mağazadan eklentilere göz atın, yükleyin ve yönetin;
- **Yerel yükleme**: eklentileri yerel klasörden yükleyebilirsiniz;
- **Komut paleti**: uygulama ve eklenti komutlarını etkinleştirmenin yeni yolu;
- **Yetenekler**: eklentiler yerel ve genel kısayolları, bağlam menüsü öğelerini, ayarları, tam sayfaları ve komutları kaydedebilir;
- **Sürüm yönetimi**: eklentilerin farklı sürümlerini yükleyebilir ve otomatik güncellemeyi etkinleştirebilirsiniz;
- **Yerelleştirme**: eklentiler farklı diller için çeviriler sağlayabilir;
- **İkili dosya yönetimi**: eklentiler ikili dosyaları kullanabilir (ffmpeg, deno, node, yt-dlp, 7z ve diğer mevcut ikili dosyalar);
- **Korumalı çalıştırma**: eklentiler ayrıntılı izinlerle yalıtılmış ESM korumalı alanlarında çalışır;

#### Varsayılan dosya yöneticisi

Artık SFM'yi Windows'ta varsayılan dosya yöneticisi yapabilirsiniz (`Ayarlar > Deneysel`). Bu ayar etkinleştirildiğinde, çoğu sistem dosya eylemi SFM'ye yönlendirilir:

- Dosya Gezgini uygulama simgesi;
- `Ctrl+E` kısayolu;
- Dosyayı klasörde göster;
- İndirmeleri göster (tarayıcıda dosya indirdiğinizde);
- Terminal komutları: "start {yol}", "code {yol}" vb.
- Ve daha fazlası;

"Geri Dönüşüm Kutusu", "Denetim Masası" gibi yerel sistem görünümleri ve bu tür derinden entegre programlar yerel Dosya Gezgini'ne geri yönlendirilir.

#### LAN Paylaşımı

Dosya ve dizinleri doğrudan uygulamadan yerel ağınız üzerinden paylaşın ve yayınlayın.

LAN paylaşımına gezgin araç çubuğundaki düğmeden veya herhangi bir dosya ya da dizin üzerindeki bağlam menüsünden erişin. Bir paylaşım etkin olduğunda, QR kodu ve paylaşılabilir URL'ler görüntülenir. İki mod mevcuttur:

- **Yayınlama**: dosya ve dizinleri web tarayıcısı aracılığıyla ağınızdaki herhangi bir cihaza yayınlayın;
- **FTP**: diğer uygulamalardan doğrudan erişim için dosyaları FTP üzerinden paylaşın. Diğer cihazdan bilgisayara dosya indirebilir ve yükleyebilirsiniz;

#### Hızlı Erişim Menüsü

Kenar çubuğundaki "Gösterge Paneli" düğmesi artık hızlı erişim menüsü olarak çalışır. Üzerine geldiğinizde Sık Kullanılanlarınızı ve Etiketli öğelerinizi gösteren bir panel açılır.

Paneldeki tüm öğeler gerçek dizin girdileridir - öğeleri sürükleyip bırakabilir, sağ tıkla bağlam menülerini açabilir ve tüm standart dosya işlemlerini gerçekleştirebilirsiniz.

`Ayarlar > Arayüz görünümü > Fareyle üzerine gelindiğinde hızlı erişim panelini aç` bölümünden devre dışı bırakılabilir.

#### Zip Arşivleri

Dosya tarayıcısı eylemler menüsünden doğrudan zip arşivlerini sıkıştırın ve çıkarın:

- **Çıkar**: bir `.zip` dosyasını geçerli dizine veya adlandırılmış bir klasöre çıkarın;
- **Sıkıştır**: seçili dosya ve dizinleri bir `.zip` arşivine sıkıştırın;

#### WSL Sürücü Algılama

Windows'ta uygulama artık yüklü WSL dağıtımlarını otomatik olarak algılar ve sürücülerini gezginde göstererek WSL dosya sistemlerini yerel olarak gezmenize olanak tanır.

#### Etiket Düzenleme

Artık etiket adlarını ve renklerini düzenleyebilirsiniz. Etiketleri yeniden adlandırmak, renklerini değiştirmek veya silmek için herhangi bir dosya ya da dizinde etiket seçiciyi açın.

#### Uygulama İçi Güncellemeler

Artık uygulamadan çıkmadan güncelleme bildiriminden doğrudan güncellemeleri indirip yükleyebilirsiniz.

#### Yolu Kopyala

Dosya ve dizin bağlam menüsüne "Yolu kopyala" seçeneği eklendi.

#### Yinelenen Sekmeleri Kapat

Sekme çubuğundan yinelenen sekmeleri kapatma özelliği eklendi; aynı dizine işaret eden tüm sekmeler kaldırılır.

#### Ana Sayfa ve Gösterge Paneli Bağlam Menüleri

Ana sayfa ve gösterge panelindeki öğeler artık gezginde mevcut olan işlevsellikle eşleşen tam bağlam menülerine sahiptir.

### Yeni Ayarlar

- **Ana sayfa medya afişini göster**: ana sayfa medya afişini gösterin veya gizleyin (`Ayarlar > Arayüz görünümü > Ana sayfa medya afişi`);
- **Araç ipucu gecikmesi**: araç ipuçlarının görünmesinden önceki gecikmeyi yapılandırın (`Ayarlar > Arayüz görünümü > Araç ipuçları`);
- **Göreli zaman**: son zaman damgalarını göreli biçimde görüntüleyin, ör. "5 dk önce" (`Ayarlar > Genel > Tarih / saat`);
- **Tarih ve saat biçimi**: ay biçimini, bölgesel biçimi, 12 saatlik saati, saniyeleri ve milisaniyeleri yapılandırın (`Ayarlar > Genel > Tarih / saat`);
- **İletişim kutusu arka plan bulanıklığı**: iletişim kutusu arka planları için bulanıklık yoğunluğunu ayarlayın (`Ayarlar > Arayüz görünümü > Stil ayarları`);
- **Parlaklık ve kontrast filtreleri**: uygulama arayüzü için parlaklık ve kontrast stil filtrelerini ayarlayın (`Ayarlar > Arayüz görünümü > Stil ayarları`);
- **Kaplama medya parlaklığı**: görsel efektler kaplama medyasının parlaklığını ayarlayın (`Ayarlar > Arayüz görünümü > Görsel efektler`);
- **Görsel Efektler Karıştırma Modu**: arka plan medyasının uygulama arayüzüyle nasıl karıştığını seçmenize olanak tanıyan görsel efektler için karıştırma modunu ayarlayın (`Ayarlar > Arayüz görünümü > Görsel efektler`);
- **Arka plan videosunu duraklat**: uygulama boşta veya simge durumuna küçültülmüşken ana sayfa afişini ve arka plan videosunu duraklatın (`Ayarlar > Arayüz görünümü > Görsel efektler`);
- **Varsayılan dosya yöneticisi**: Sigma File Manager'ı Windows'ta varsayılan dosya gezgini olarak ayarlayın (`Ayarlar > Deneysel`);
- **Sistem girişinde başlat**: sisteme giriş yaptığınızda uygulamayı otomatik olarak başlatın (`Ayarlar > Genel > Başlangıç davranışı`);

### Yeni Kısayollar

- **Geçerli dizin yolunu kopyala** (`Ctrl+Shift+C`): geçerli dizin yolunu panoya kopyalayın;
- **Geçerli dizini yenile** (`F5`): gezgin dosya listesini yenileyin;
- **Yakınlaştır / uzaklaştır** (`Ctrl+=` / `Ctrl+-`): arayüz yakınlaştırmasını artırın veya azaltın;
- **Tam ekran** (`F11`): tam ekran modunu açın/kapatın;

### Yeni Diller

- **Hintçe**;
- **Urduca**;

### Kullanıcı Deneyimi İyileştirmeleri

#### Hızlı Önizleme İyileştirmeleri

- **Medya gezintisi**: hızlı önizlemeyi kapatmadan geçerli dizindeki dosyalar arasında gezinin;
- **Metin dosyası önizlemesi**: doğru kodlama algılama, satır içi düzenleme ve ayrıştırılmış markdown oluşturma ile geliştirilmiş metin dosyası önizlemesi;

#### Hızlı Arama İyileştirmeleri

- **Tüm özellikler**: herhangi bir dosya özelliğine göre arama yapın - ad, boyut, öğe sayısı, değiştirilme, oluşturulma, erişilme, yol veya MIME türü (ör. `modified: today`, `mime: image`);
- **Boyut aralıkları**: karşılaştırmalar ve aralıklar kullanarak boyuta göre filtreleyin (ör. `size: >=2mb`, `size: 1mb..10mb`);

#### Dosya İşlemleri

- **Çakışma çözümü güvenliği**: kazara veri kaybını önlemek için çakışma çözümü penceresindeki dosya güvenliği iyileştirildi;
- **Tek kullanımlık yapıştırma**: kopyalanan öğeler yalnızca bir kez yapıştırılabilir, kazara yinelenen yapıştırmaları önler;
- **Metin kopyalama**: dosya seçili değilken `Ctrl+C` ile arayüz metnini kopyalamaya izin verir;

#### Görsel Efektler

- **Arka plan yöneticisi**: merkezi arka plan özelleştirmesi için ayarlar sayfasına arka plan yöneticisi eklendi;
- **Arka plan efektlerini sıfırla**: arka plan efektleri ayarlarına sıfırlama düğmesi eklendi;

#### Diğer

- **Uygulama boyutu küçültme**: yüksek çözünürlüklü yerleşik arka planlar hariç tutularak ve medya afişi düzenleyicisinde sıkıştırılmış önizlemeler kullanılarak uygulama paketi boyutu küçültüldü;
- **Genel arama**: boş durumda "ayarları göster" düğmesi gösteriliyor ve varsayılan arama derinliği artırıldı;
- **Windows kısayolları**: `.lnk` dosyaları artık harici olarak başlatmak yerine hedeflerini gezginde açar;
- **Gösterge paneli**: etiketli bölüm düzeni iyileştirildi;
- **Adres çubuğu bağlam menüsü**: adres çubuğu öğelerine bağlam menüsü eklendi;
- **Gezgin bağlam menüsü**: gezginde boş alana tıklandığında bağlam menüsü gösterme;
- **Yeni sekmede aç**: orta fare düğmesi tıklamasıyla dizinleri yeni sekmede açın;
- **Sekme kaydırma**: yeni eklenen sekmeler otomatik olarak görünüme kaydırılır;
- **Menü odağı**: menüler artık dışarı tıklanarak kapatıldığında tetikleyici düğmelerine odak döndürmez;
- **Aramayı kapat**: `Escape` ile genel aramayı kapatın;
- **Daha hızlı başlatma**: ayarların Rust'ta önceden yüklenmesiyle uygulama başlatma hızı hafifçe iyileştirildi;
- **Kullanıcı dizinleri**: ana sayfada kullanıcı dizinleri ekleme ve kaldırma özelliği eklendi;
- **Liste sınırları**: performansı artırmak için sık kullanılan ve geçmiş listesi girdileri sınırları azaltıldı;

### Arayüz İyileştirmeleri

- **Araç çubuğu simgeleri**: uygulama genelinde araç çubuğu simge renkleri birleştirildi;
- **Kart animasyonları**: kartlara kademeli ve belirme efektleri eklendi;
- **Açık tema**: açık tema renkleri ve kontrastı iyileştirildi;
- **Başlatma kararlılığı**: titreşimi azaltmak için uygulama başlatma sırasında görsel kararlılık iyileştirildi;
- **Bildirimler**: daha iyi tutarlılık için bildirim tasarımı iyileştirildi;
- **Sekme otomatik kaydırma**: gezgin sayfası açılırken seçili sekme otomatik olarak görünüme kaydırılır;
- **Kök yol etiketleri**: sekmeler ve bilgi paneli genelinde kök yol etiketleri normalleştirildi;
- **Çeviriler**: uygulama genelinde çeviriler iyileştirildi;

### Hata Düzeltmeleri

- Birçok öğe kopyalama veya taşımanın arayüzü dondurması düzeltildi; durum merkezine dosya işlemi ilerlemesi eklendi;
- Birçok öğe silmenin arayüzü dondurması düzeltildi; durum merkezine silme ilerlemesi eklendi;
- Izgara düzeninde başka bir öğenin zaten menüsü açıkken geçerli dizin için bağlam menüsünün açılmaması düzeltildi;
- Bilgi panelinin geçerli dizin için tüm bilgileri göstermemesi düzeltildi;
- Uygulama kısayollarının yalnızca ana pencere yerine hızlı önizleme penceresinde kaydedilmesi düzeltildi;
- Web tarayıcılarından sürüklenen dosyaların işlenmemesi düzeltildi;
- Harici URL bırakmalarından gelen dosya adlarının geçerli segmentleri korumaması düzeltildi;
- Ana sayfa afişinin sürüklenebilir olması düzeltildi;
- Dosya yoluna göre anahtarlanmayan sistem simgesi önbelleğinin yanlış simgelere neden olması düzeltildi;
- Gezginde erişilemeyen Windows kök girdilerinin gösterilmesi düzeltildi;
- Bazı klavye düzenlerinde özel kısayolların tanınmaması düzeltildi;
- Linux'ta SSHFS bağlantıları düzeltildi;
- Kırıntı tıklamasında adres çubuğunun yinelenen geçmiş girdileri oluşturması düzeltildi;
- Genel arama sonuçlarının klavye gezintisine yanıt vermemesi düzeltildi;
- Genel arama sonuçlarının tıklamada açılmaması düzeltildi;
- Artımlı indekslemeden sonra genel arama durumunun eşitlenmemesi düzeltildi;
- Bazı uygulamalarda giden dosya sürükle-bırakın çalışmaması düzeltildi;
- Uygulama genelinde tutarsız kısayol rozeti tasarımı düzeltildi;
- Dar panellerde gezgin sütun görünürlüğü düzeltildi;

---

## [2.0.0-beta.2] - February 2026

**Özet:** Genel kısayollar, yeni ayarlar, yeni özellikler, geliştirilmiş dosya filtreleme, geliştirilmiş adres çubuğu, ana sayfa afişi iyileştirmeleri ve hata düzeltmeleri.

### Genel Kısayollar

Artık uygulama odakta olmasa bile klavye kısayollarını kullanarak uygulamayla etkileşim kurabilirsiniz.

Eklenen kısayollar:

- Uygulama penceresini göstermek ve odaklamak için `Win+Shift+E`;

### Yeni ayarlar

Son sekme kapatıldığında ne olacağını seçmek için ayar eklendi.

![Son sekmeyi kapat ayarı](./public/changelog/assets/beta-2/setting-close-last-tab.png)

### Yeni özellikler

Yeni erken önizleme özellikleri eklendi:

- Ağ konumları: bir ağ konumuna bağlanmanızı sağlar (SSHFS (SSH) / NFS / SMB / CIFS);
- [Linux] Sürücü bağlama: konumları ayırmanızı sağlar;

### Dosya Filtresi

Dosya filtresi iyileştirildi:
- Artık dizin değiştirdiğinizde otomatik olarak temizlenir ve kapanır;
- "Yazarken filtrele" özelliği ilk panelde değil, seçili panelde etkinleşir;

### Adres Çubuğu

- Geliştirilmiş tasarım ve otomatik tamamlama mantığı;
- Yol ayırıcıları artık herhangi bir üst dizine hızlı gezinti sağlayan açılır menülerdir;

![Ayırıcı menüleri](./public/changelog/assets/beta-2/divider-menus.png)

### Ana Sayfa Afişi / Arka Plan Efektleri

- Geliştirilmiş medya afişi düzenleyici tasarımı:
  - Medya afişi seçenekler menüsü artık görünümü engellemamek için aşağı doğru açılır;
  - Artık arka plan konumu düzenleyicisini kapatmak için dışarı tıklayabilirsiniz;
  - URL girişi özel arka planların üstüne taşındı;
- Özel resimler/videolar arka plan görsel efektlerinde kullanılabilir;
- Bazı varsayılan medya afişi resimleri kaldırıldı;
- Yeni afiş resmi "Exile by Aleksey Hoffman" eklendi;

### Kullanıcı Deneyimi İyileştirmeleri

- Uygulama başlatıldığında önceki pencere konumunu geri yükler;
- Geçerli sekme artık `Ctrl+W` kısayolu veya orta fare düğmesi tıklamasıyla kapatılabilir;
- Izgara düzeni görünümünde dosya simgesi boyutu artırıldı;

### Hata Düzeltmeleri

- Sekmeler arasında dosya taşımanın bazen yanlış konuma taşıması düzeltildi;
- Gezginin bazen dizinler için yanlış sistem simgeleri göstermesi düzeltildi;
- Birden fazla uygulama ve sistem tepsisi örneği oluşturulması düzeltildi;
- Kabuk eklentileri menüsünün düzenli olarak verileri yeniden alarak listeyi sürekli en üste kaydırmaya zorlaması düzeltildi;

## [2.0.0-beta.1] - February 2026

**Özet:** Klavye gezintisi, yeni kısayollar, terminalde açma, dizin otomatik yenileme, sürükle-bırak ve geliştirilmiş arama ve liste görünümleri dahil büyük kullanılabilirlik ve tasarım iyileştirmeleri.

### Klavye Gezintisi

Izgara ve liste düzenleri ve bölünmüş görünüm için tam destekle klavye kullanarak dosyalarda gezinin.

- Izgara görünümünde mekansal gezinti ve liste görünümünde sıralı gezinti için ok tuşları;
- Seçili dizin veya dosyayı açmak için Enter, geri gitmek için Backspace;
- Bölünmüş görünüm panelleri arasında odak geçişi için Ctrl+Sol / Ctrl+Sağ;
- Geçerli dizini yeni sekmede açmak için Ctrl+T;
- Tüm gezinti kısayolları Ayarlar > Kısayollar bölümünde özelleştirilebilir;

### Dizin Otomatik Yenileme

Gezgin görünümü, geçerli dizinde dosyalar oluşturulduğunda, silindiğinde, yeniden adlandırıldığında veya değiştirildiğinde otomatik olarak yenilenir.

- Harici uygulamalar tarafından değiştirildiğinde dosya boyutları otomatik olarak güncellenir;
- Aşırı yenilemeleri önlemek için geciktirmeli verimli dosya sistemi izleme;
- Akıllı fark tabanlı güncellemeler yalnızca etkilenen öğeleri değiştirir, kaydırma konumunu ve seçimi korur;

### Sürükle ve Bırak

<video width="100%" mute autoplay loop controls src="./public/changelog/assets/beta-1/drag-and-drop.mp4"></video>

Artık dosya ve klasörleri kolayca kopyalamak/taşımak için sürükleyebilirsiniz. Paneller arasında, arama sonuçları listelerinden veya listelerine, harici uygulamalardan veya uygulamalara sürükleyin.

### Kopyalama Çakışmaları

Kolay kopyalama/taşıma çakışma çözümü için modal pencere eklendi.

### Otomatik Güncelleme

Otomatik güncelleme kontrolü eklendi (ayarlardan kontrol edilebilir).

### Ana Sayfa Afişi Medya Düzenleyici

Ana sayfa afişi özelleştirmesi için düzenleyici eklendi. Artık özel resim ve videolar yükleyebilirsiniz (hem yerel hem de uzak URL dosyaları desteklenir).

### Liste Görünümü İyileştirmeleri

- Geliştirilmiş tasarım ve küçük rahatsızlıklar düzeltildi;
- Sütun görünürlüğü özelleştirmesi eklendi: hangi sütunların görüntüleneceğini seçin;
- Sütun sıralaması eklendi: girdileri sıralamak için sütun başlıklarına tıklayın;
- Varsayılan gezgin düzeni liste görünümüne değiştirildi;

### Genel Arama İyileştirmeleri

- Sürükle-bırak desteğiyle güncellenmiş düzen ve tasarım;
- Sürücüler hâlâ indekslenirken arama artık kullanılabilir;

### Terminalde Aç

Dizinleri doğrudan bağlam menüsünden tercih ettiğiniz terminalde açın.

- Windows, macOS ve Linux'ta yüklü terminallerin otomatik algılanması;
- Windows Terminal, yürütülebilir simgeleriyle tüm yapılandırılmış kabuk profillerini gösterir;
- Linux varsayılan terminali otomatik algılanır ve ilk sırada gösterilir;
- Normal ve yönetici/yükseltilmiş modları içerir;
- Varsayılan kısayol: Alt+T;

### Yerelleştirme

- Slovence dili eklendi (teşekkürler: @anderlli0053);

### Arayüz / Kullanıcı Deneyimi İyileştirmeleri

- Yazı tipi seçici eklendi: yüklü sistem yazı tiplerinden arayüz yazı tipini seçin;
- Hızlı dosya veya dizin oluşturmak için "Yeni oluştur" menüsü eklendi;
- Boş dizinlere gidildiğinde boş durum görünümü gösteriliyor;
- Durum çubuğu, liste filtrelendiğinde gizli sayısıyla birlikte toplam öğeleri gösterir;
- Yeni oluşturulan, kopyalanan ve taşınan öğeler otomatik olarak görünüme kaydırılır;
- Pano araç çubuğu her panelde yerine panellerin altında bir kez gösterilir;
- Basitleştirilmiş yeniden adlandırma modal tasarımı;
- Küçük pencere boyutlarında açılır menüye daralan duyarlı araç çubuğu simgeleri;
- Ayarlardan boş "Gezinti" sekmesi kaldırıldı;
- Bir dizini yeniden adlandırmak artık yolunu tüm sekmeler, çalışma alanları, sık kullanılanlar, etiketler, geçmiş ve sık kullanılan öğeler genelinde günceller;
- Bir dosya veya dizini silmek artık onu tüm depolanan listelerden kaldırır ve etkilenen sekmeleri ana sayfaya yönlendirir;
- Sık kullanılanlar, etiketler, geçmiş ve sık kullanılan öğelerdeki mevcut olmayan yollar artık başlangıçta otomatik temizlenir;

### Hata Düzeltmeleri

- Genel arama indeksleme durumunun gerçek zamanlı güncellenmemesi düzeltildi;
- Bölünmüş görünüm panelinin dizini diğer panelden silindiğinde veya yeniden adlandırıldığında güncellenmemesi düzeltildi;
- Depolanan yolları artık mevcut olmayan sekmelerinin hatayla yüklenmesi düzeltildi;
- Sistem simgelerinin dosya başına benzersiz simgeler yerine aynı türdeki tüm dosyalar için aynı simgeyi göstermesi düzeltildi;
- Bölünmüş görünümün ikinci panelinde klavye kısayollarının çalışmaması düzeltildi;
- Sayfa gezintisinden sonra klavye kısayollarının çalışmayı durdurması düzeltildi;
- Kaldırma sırasında temizlenmeyen filtre tuş dinleyicileriyle bellek sızıntısı düzeltildi;
- Linux: "birlikte aç" menüsünde varsayılan uygulama alma desteği eklendi;

---

## [2.0.0-alpha.6] - January 2026

**Özet:** Yenilikler penceresi, Hızlı Önizleme, bağlam menüsü geliştirmeleri ve yeni ayarlar.

### Yenilikler Penceresi

Her sürüm için yeni özellikleri ve iyileştirmeleri gösteren bir değişiklik günlüğü penceresi.

- Güncellemelerden sonra otomatik olarak görünür (devre dışı bırakılabilir);
- Tüm sürümler arasında gezinin;
- Her özellik için ayrıntılı açıklamaları ve ekran görüntülerini görün;

### Hızlı Önizleme

Hafif bir önizleme penceresi kullanarak dosyaları tamamen açmadan önizleyin.

- Dosyaları hızlıca görüntülemek için `Space` tuşuna veya bağlam menüsündeki "Hızlı önizleme" seçeneğine basın;
- `Space` veya `Escape` ile anında kapatın.
- Resimleri, videoları, sesleri, metin dosyalarını, PDF'leri ve daha fazlasını destekler;

<video width="100%" mute autoplay loop controls src="./public/changelog/assets/alpha-6/quick-view.mp4"></video>

### Dizin Boyutu Hesaplama

- Dizinlerin boyutu artık otomatik olarak hesaplanır;
- Herhangi bir dizini açar açmaz tüm alt dizinler ve dosyalar dahil tüm dizinlerin toplam boyutunu görebilirsiniz;

![Birlikte Aç](./public/changelog/assets/alpha-6/size.png)

### Yeni Bağlam Menüsü Seçenekleri

#### Birlikte Aç

- Bir dosyayı hangi uygulamayla açacağınızı seçin;
- Dosyaları bayraklarla uygulamalarda açmak için özel ön ayarlar yapın;
- Herhangi bir dosya türü için tüm uyumlu uygulamaları görüntüleyin;
- Belirli dosya türleri için varsayılan uygulamaları ayarlayın;

![Birlikte Aç](./public/changelog/assets/alpha-6/open-with.png)

#### Kabuk Eklentileri

- Windows kabuk bağlam menüsü öğelerine erişin;
- Üçüncü taraf kabuk eklentilerine erişin (7-Zip, Git vb.);

![Kabuk Eklentileri](./public/changelog/assets/alpha-6/shell-extensions.png)

### Yeni Ayarlar

#### Sürücü Algılama

- Çıkarılabilir sürücüler bağlandığında uygulamayı odaklar (devre dışı bırakılabilir);
- Çıkarılabilir sürücüler için Windows Gezgini otomatik açma davranışını kontrol edin;

#### Yazarken Filtrele

Geçerli dizindeki öğeleri anında filtrelemek için gezginde herhangi bir yerde yazmaya başlayın;

#### Ayar Arama Kısayolu

Ayar aramasına hızlı erişim için yeni klavye kısayolu;

#### Kullanıcı İstatistik Verileri

- İstatistik ayarları bölümü eklendi;
- Gösterge paneli sayfasında geçmişi, sık kullanılanları ve sık kullanılan öğeleri görüntüleyebilir, gezinebilir ve temizleyebilirsiniz;

### Arama İyileştirmeleri

Daha güvenilir ve güncel sonuçlar için hibrit indeksli + doğrudan arama sistemiyle geliştirilmiş genel arama.

- Aramalar artık dosyaların sürücülerinizde nerede olduğuna bakılmaksızın tutarlı olarak 1 saniyeden az sürer (~1 TB tamamen dolu sürücü);
- "Öncelikli yollarınızda" (sık açtığınız yollar) arama yaptığınızda, sonuçları anında alırsınız ve henüz oluşturulmuş ve indekslenmemiş dosyaları bile bulur.

#### Öncelikli yollar şunları içerir:
- Kullanıcı dizinleri: İndirilenler, Belgeler, Masaüstü, Resimler, Videolar, Müzik;
- Sık kullanılanlar;
- Son açılanlar;
- Sık kullanılanlar;
- Etiketliler;

---

## [2.0.0-alpha.5] - January 2026

**Özet:** Dosya işlemleri, genel arama ve kısayol özelleştirmesi.

### Genel Arama

Tüm sürücülerinizde dosyaları indeksleyen ve arayan güçlü tam disk araması. Yazım hatalarıyla bile dosyaları bulmak için bulanık eşleştirme, otomatik periyodik yeniden indeksleme, sık kullanılan dizinler için öncelikli indeksleme ve daha hızlı indeksleme için isteğe bağlı paralel tarama özellikleri sunar.

![Genel Arama](./public/changelog/assets/alpha-5/search.png)

### Dosya İşlemleri

İlerleme takibi dahil kopyalama, taşıma ve silme işlevselliğiyle tam dosya işlemi desteği. Ayrıca yerinde dosya ve klasör yeniden adlandırma içerir.

### Kısayol Düzenleyici

Uygulamadaki tüm klavye kısayollarını özelleştirin. Mevcut atamaları görüntüleyin, çakışmaları algılayın ve varsayılanlara sıfırlayın.

### Gezgin İyileştirmeleri

Dosya ve dizinler için minimalist glifler yerine yerel sistem simgelerini görüntüleme seçeneği eklendi. Ayarlar gezinti sekmeleri artık kaydırma sırasında sayfaya yapışır.

---

## [2.0.0-alpha.4] - January 2026

**Özet:** Ana sayfa, görsel efektler ve kullanıcı özelleştirme seçenekleri.

### Ana Sayfa

Animasyonlu medya afişi, sürücü listesi ve Belgeler, İndirilenler, Resimler ve daha fazlası gibi yaygın kullanıcı dizinlerine hızlı erişim içeren güzel bir ana sayfa.

### Görsel Efektler

Uygulama arka planına bulanıklık, opaklık ve gürültü efektleri ekleyen ayarlardaki özelleştirilebilir görsel efektler bölümü. Her sayfa için farklı ayarları destekler.

### Kullanıcı Dizinleri Düzenleyici

Kullanıcı dizin kartlarınızı özel başlıklar, simgeler ve yollarla özelleştirin. Hızlı erişim dizinlerinizin ana sayfada nasıl göründüğünü kişiselleştirin.

### Afiş Konumu Düzenleyici

Ana sayfa afişi arka planlarınızın konumunu ince ayarlayın. Mükemmel görünüm için yakınlaştırma, yatay ve dikey konumlandırmayı ayarlayın.

### Ayar İyileştirmeleri

- Ayar araması artık yalnızca mevcut dilde değil, herhangi bir dilde çalışır;
- Uygulama yeniden yüklemede her seferinde ilkini açmak yerine son ziyaret edilen ayarlar sekmesini geri yükler;

---

## [2.0.0-alpha.3] - December 2025

**Özet:** Sekmeler, çalışma alanları ve yeni bir tasarım sistemi ile gezgin görünümü.

### Gezgin Görünümü

Çalışma alanlarını destekleyen modern sekme sistemi, entegre kontrollerle yeni pencere araç çubuğu tasarımı ve verimli dosya yönetimi için çift panelli gezinti ile temel dosya tarama deneyimi.

### Video Küçük Resimleri

Gezginde video dosyaları için önizleme küçük resimleri eklendi.

### Tasarım Sistemi Geçişi

Daha ferah, modern bir tasarım ve geliştirilmiş kod kalitesi için uygulama Vuetify'dan Sigma-UI'ye taşındı.

---

## [2.0.0-alpha.1] - January 2024

**Özet:** Modern teknolojiler kullanılarak tamamen yeniden yazım.

### Tauri Geçişi

Sigma File Manager v2, Vue 3 Composition API, TypeScript ve Tauri v2 kullanılarak sıfırdan yeniden inşa edildi. Uygulama kurulum boyutu Windows'ta 153 MB'den yalnızca 4 MB'ye düşürüldü. Yüklü uygulama boyutu 419 MB'den 12 MB'ye düşürüldü.

### Yeniden Boyutlandırılabilir Paneller

Gezgin görünümünü ikiye bölmenize ve 2 dizinle yan yana çalışmanıza olanak tanıyan yeniden boyutlandırılabilir paneller özelliği eklendi.

### İlk Özellikler

Dizin listeleme ile temel dosya gezintisi, küçültme, büyütme ve kapatma kontrolleriyle pencere yönetimi ve ilk ayarlar sayfası yapısı.
