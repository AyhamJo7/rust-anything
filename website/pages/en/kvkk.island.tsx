import Navbar from '../../components/site/Navbar' with { island: 'load' }
import LegalPage, { DataUse } from '../../components/site/LegalPage'
import { messages } from '../../lib/i18n'
import { localizedNav } from '../../lib/nav'

export default function Kvkk() {
  return (
    <LegalPage lang="tr"
      navbar={<Navbar currentPath="/kvkk" locale="en" ui={messages('en').ui} nav={localizedNav('en')} />}
    >
      <h1>KVKK aydınlatma metni</h1>
      <p>Son güncelleme: 20 Aralık 2026. <a href="/privacy" lang="en">Privacy and cookies in English</a></p>
      <p>
        Bu metin, 6698 sayılı Kişisel Verilerin Korunması Kanunu'nun (KVKK) 10. maddesi uyarınca rustanything.ai ve Rust
        Anything Pro kullanıcılarını bilgilendirmek için hazırlanmıştır.
      </p>

      <h2>Veri sorumlusu</h2>
      <p>
        Erkam Yaman, İstanbul, Türkiye. E-posta: <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a>
      </p>

      <h2>Hangi verileri, neden ve hangi hukuki sebeple işliyoruz</h2>
      <DataUse
        title="Siteyi ziyaret"
        rows={[
          ['Veri', "IP adresi, tarayıcı bilgileri, sayfa görüntüleme ve yüklenme süreleri"],
          ['Amaç', "Siteyi sunmak, korumak ve hangi sayfaların çalıştığını görmek"],
          ['Hukuki sebep', "Meşru menfaat (KVKK m. 5/2-f)"],
        ]}
      />
      <DataUse
        title="Pro, kurulum veya ödeme bağlantısına tıklama"
        rows={[
          ['Veri', "Bulunduğunuz sayfa ve bu bağlantılardan hangisine tıkladığınız. Yanında çerez, kimlik, IP adresi veya tarayıcı bilgisi kaydedilmez. Tarayıcınız izlenmek istemediğinizi bildiriyorsa hiçbir şey gönderilmez"],
          ['Amaç', "Hangi sayfaların Pro'yu bulmaya yardım ettiğini saymak"],
          ['Hukuki sebep', "Meşru menfaat (KVKK m. 5/2-f)"],
        ]}
      />
      <DataUse
        title="Satıcı bekleme listesi"
        rows={[
          ['Veri', "E-posta adresi, isteğe bağlı not, kayıt zamanı"],
          ['Amaç', "Talebiniz üzerine bu liste hakkında sizinle iletişim kurmak"],
          ['Hukuki sebep', "Sözleşmenin kurulması için gerekli olması (KVKK m. 5/2-c)"],
        ]}
      />
      <DataUse
        title="Pro aboneliği"
        rows={[
          ['Veri', "Ad, e-posta, fatura adresi ve sipariş bilgileri"],
          ['Amaç', "Aboneliği, desteği ve iadeleri yürütmek"],
          ['Hukuki sebep', "Sözleşmenin ifası (KVKK m. 5/2-c) ve hukuki yükümlülük (KVKK m. 5/2-ç)"],
        ]}
      />
      <DataUse
        title="Pro sunucusu kullanımı"
        rows={[
          ['Veri', "Lisans anahtarı ve istekler. Kayıtlarda yalnızca kısaltılmış lisans numarası, araç adı ve hata durumu tutulur"],
          ['Amaç', "Lisansı doğrulamak, isteği yanıtlamak ve arızaları gidermek"],
          ['Hukuki sebep', "Sözleşmenin ifası (KVKK m. 5/2-c)"],
        ]}
      />
      <DataUse
        title="Bir ajanın herkese açık ajanımızı kullanması"
        rows={[
          ['Veri', "Kayıt olmadan hiçbir şey saklanmaz. İsteğe bağlı anonim kayıtta rastgele bir kimlik, erişim anahtarlarının özeti ve kaydedilen her görevin bağlam kimliği, becerisi, girdileri (mesajdan kelimeler içerebilir) ve sonucu. Kayıtları saymak için ağ adresinin anahtarlı özeti"],
          ['Amaç', "Ajanın kaydetmemizi istediği görevleri saklamak ve kötüye kullanımı önlemek"],
          ['Hukuki sebep', "Meşru menfaat (KVKK m. 5/2-f)"],
        ]}
      />
      <DataUse
        title="E-posta gönderimi"
        rows={[
          ['Veri', "E-posta adresiniz ve mesajınız"],
          ['Amaç', "Size yanıt vermek"],
          ['Hukuki sebep', "Meşru menfaat (KVKK m. 5/2-f)"],
        ]}
      />

      <h2>Toplama yöntemi</h2>
      <p>
        Veriler, siteyi veya Pro sunucusunu kullandığınızda otomatik yollarla; form doldurduğunuzda, abone olduğunuzda
        veya e-posta yazdığınızda doğrudan sizden elektronik ortamda toplanır.
      </p>

      <h2>Aktarım</h2>
      <p>Veriler, belirtilen amaçlarla sınırlı olarak şu hizmet sağlayıcılara aktarılır:</p>
      <ul>
        <li>Cloudflare: site, Pro sunucusu ve bekleme listesinin barındırılması, ziyaret ölçümü.</li>
        <li>Polar: abonelik satışı, ödeme, fatura ve lisans doğrulama.</li>
        <li>GitHub: sayfalardaki profil fotoğraflarının sunulması.</li>
        <li>E-posta hizmet sağlayıcıları: yazışmaların iletilmesi.</li>
      </ul>
      <p>Bu sağlayıcıların sunucuları yurt dışında, ABD dahil, bulunabilir.</p>

      <h2>Saklama süresi</h2>
      <p>
        Bekleme listesi kayıtları, silinmesini istediğinizde veya liste kapandığında silinir. Pro sunucusu kayıtları en
        geç 7 günde silinir. Ajanların kaydettiği görevler en çok 31 gün veya ajan kaydını silene kadar, ardından veritabanı yedeklerinde en çok 7 gün, ağ adresi özeti yaklaşık bir gün saklanır. Sipariş kayıtları abonelik boyunca ve vergi mevzuatının gerektirdiği süre kadar saklanır.
      </p>

      <h2>Çerezler</h2>
      <p>
        Bu site çerez kullanmaz. Tema veya dil seçerseniz tercihiniz yalnızca tarayıcınızın yerel depolamasında{' '}
        <code>theme</code> ve <code>locale</code> adlarıyla tutulur. Polar'ın ödeme sayfası ayrı bir sitedir ve kendi
        çerezlerini kullanır.
      </p>

      <h2>Haklarınız</h2>
      <p>KVKK'nın 11. maddesine göre şunları isteyebilirsiniz:</p>
      <ul>
        <li>Verilerinizin işlenip işlenmediğini öğrenmek ve bilgi almak,</li>
        <li>İşleme amacını ve amacına uygun kullanılıp kullanılmadığını öğrenmek,</li>
        <li>Yurt içinde veya yurt dışında aktarıldığı kişileri bilmek,</li>
        <li>Eksik veya yanlış verilerin düzeltilmesini, şartları oluştuğunda silinmesini veya yok edilmesini istemek,</li>
        <li>Bu işlemlerin verilerin aktarıldığı kişilere bildirilmesini istemek,</li>
        <li>Yalnızca otomatik sistemlerle yapılan analiz sonucu aleyhinize çıkan bir sonuca itiraz etmek,</li>
        <li>Kanuna aykırı işleme nedeniyle uğradığınız zararın giderilmesini istemek.</li>
      </ul>
      <p>
        Başvurunuzu <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a> adresine gönderin. En geç 30 gün
        içinde yanıtlarız. Yanıtı yetersiz bulursanız{' '}
        <a href="https://www.kvkk.gov.tr">Kişisel Verileri Koruma Kurulu'na</a> şikâyette bulunabilirsiniz.
      </p>
    </LegalPage>
  )
}
