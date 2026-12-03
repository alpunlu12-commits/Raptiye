//! Kartın sağ tık menüsü (Mac'teki sagTikMenusu) ve menü komutları.

use uuid::Uuid;

use crate::cizim::{kartlar, mantar, miknatis};
use crate::model::{PanoTuru, Stil, Tur, Tutucu, IP_RENKLERI};

use super::kart::V;
use super::{Istek, Pano};

/// Platformun göstereceği menü öğesi. `komut` 0 ise tıklanmaz (başlık ya da alt menü).
#[derive(Clone, Debug, Default)]
pub struct MenuOgesi {
    pub baslik: String,
    pub komut: u32,
    pub isaretli: bool,
    pub etkin: bool,
    pub ayirac: bool,
    pub alt: Vec<MenuOgesi>,
}

impl MenuOgesi {
    fn ayirac() -> MenuOgesi {
        MenuOgesi { ayirac: true, ..Default::default() }
    }
    fn alt_menu(baslik: &str, alt: Vec<MenuOgesi>) -> MenuOgesi {
        MenuOgesi { baslik: baslik.into(), etkin: true, alt, ..Default::default() }
    }
    fn pasif(baslik: &str) -> MenuOgesi {
        MenuOgesi { baslik: baslik.into(), etkin: false, ..Default::default() }
    }
}

#[derive(Clone, Debug)]
pub(super) enum Komut {
    Duzenle(Uuid),
    Kagit { id: Uuid, cizgili: bool },
    YapilacaklarListesi(Uuid),
    BitenleriSil(Uuid),
    KagitRengi(Uuid, i32),
    Ac(Uuid),
    BaglantiyiKopyala(Uuid),
    KlasordeGoster(Uuid),
    GeldigiSayfa(Uuid),
    Gorunum(Uuid, Stil),
    TakvimAc,
    Tutturma(Uuid, Tutucu),
    Boyut(Uuid, f64),
    OraniSifirla(Uuid),
    Miknatis(Uuid, &'static str),
    RaptiyeRengi(Uuid, i32),
    IpBagla(Uuid),
    IpRengi(Uuid, i32),
    IpleriCoz(Uuid),
    YeniNot,
    Kaldir(Uuid),
}

impl Pano {
    pub(super) fn komut_ekle(&mut self, k: Komut) -> u32 {
        self.komutlar.push(k);
        self.komutlar.len() as u32
    }

    fn oge_(&mut self, baslik: &str, isaretli: bool, k: Komut) -> MenuOgesi {
        let komut = self.komut_ekle(k);
        MenuOgesi { baslik: baslik.into(), komut, isaretli, etkin: true, ..Default::default() }
    }

    pub(super) fn sag_tik_menusu(&mut self, i: usize, nokta: V) {
        self.komutlar.clear();
        let oge = self.kartlar[i].oge.clone();
        let id = oge.id;
        let tutucu_adi = self.depo.ayarlar.tur.tutucu();
        let buzdolabi = self.depo.ayarlar.tur == PanoTuru::Buzdolabi;
        let mut m: Vec<MenuOgesi> = Vec::new();
        match oge.tur {
            Tur::Not => {
                m.push(self.oge_("Düzenle", false, Komut::Duzenle(id)));
                let kagit = vec![
                    self.oge_("Yapışkan Not", !oge.cizgili, Komut::Kagit { id, cizgili: false }),
                    self.oge_("Çizgili Yaprak", oge.cizgili, Komut::Kagit { id, cizgili: true }),
                ];
                m.push(MenuOgesi::alt_menu("Kâğıt", kagit));
                m.push(self.oge_("Yapılacaklar Listesi", oge.liste.is_some(), Komut::YapilacaklarListesi(id)));
                if oge.liste.as_ref().map(|l| l.contains(&1)).unwrap_or(false) {
                    m.push(self.oge_("Bitenleri Sil", false, Komut::BitenleriSil(id)));
                }
                if !oge.cizgili {
                    let renkler: Vec<MenuOgesi> = kartlar::NOT_RENKLERI
                        .iter()
                        .enumerate()
                        .map(|(n, (ad, _))| (n as i32, *ad))
                        .collect::<Vec<_>>()
                        .into_iter()
                        .map(|(n, ad)| self.oge_(ad, oge.not_rengi == n, Komut::KagitRengi(id, n)))
                        .collect();
                    m.push(MenuOgesi::alt_menu("Kâğıt Rengi", renkler));
                }
            }
            Tur::Baglanti => {
                m.push(self.oge_("Bağlantıyı Aç", false, Komut::Ac(id)));
                m.push(self.oge_("Bağlantıyı Kopyala", false, Komut::BaglantiyiKopyala(id)));
            }
            Tur::Foto | Tur::Dosya => {
                m.push(self.oge_("Aç", false, Komut::Ac(id)));
                let disarida = oge
                    .dosya_yolu
                    .as_ref()
                    .map(|y| std::path::Path::new(y).exists() && !std::path::Path::new(y).starts_with(&self.depo.klasor))
                    .unwrap_or(false);
                if disarida {
                    m.push(self.oge_("Klasörde Göster", false, Komut::KlasordeGoster(id)));
                }
                if oge.tur == Tur::Foto && oge.adres.is_some() {
                    m.push(self.oge_("Geldiği Sayfayı Aç", false, Komut::GeldigiSayfa(id)));
                }
                let stil = oge.stil.unwrap_or(Stil::Polaroid);
                if oge.tur == Tur::Foto && matches!(stil, Stil::Polaroid | Stil::YakaKarti) {
                    let baslik = if stil == Stil::YakaKarti { "İsmi Düzenle" } else { "Yazıyı Düzenle" };
                    m.push(self.oge_(baslik, false, Komut::Duzenle(id)));
                }
                if oge.tur == Tur::Foto {
                    let stiller: Vec<MenuOgesi> =
                        Stil::HEPSI.iter().map(|s| self.oge_(s.ad(), stil == *s, Komut::Gorunum(id, *s))).collect();
                    m.push(MenuOgesi::alt_menu("Görünüm", stiller));
                }
            }
            Tur::Raptiye => {}
            Tur::Takvim => m.push(self.oge_("Takvim Uygulamasını Aç", false, Komut::TakvimAc)),
        }
        if oge.tur != Tur::Raptiye {
            let yapisik = format!("Yapışık ({}sız)", tutucu_adi.to_lowercase().replace('ı', "ı"));
            let secenekler = [
                (Tutucu::Raptiye, tutucu_adi.to_string()),
                (Tutucu::Ip, "İple Asılı".to_string()),
                (Tutucu::Kiskac, "Kıskaçlı".to_string()),
                (Tutucu::Yok, yapisik),
            ];
            let alt: Vec<MenuOgesi> =
                secenekler.iter().map(|(t, ad)| self.oge_(ad, oge.tutucu == *t, Komut::Tutturma(id, *t))).collect();
            m.push(MenuOgesi::alt_menu("Tutturma", alt));
        }
        let boylar: [(&str, f64); 4] = if oge.tur == Tur::Raptiye {
            [("Küçük", 0.75), ("Normal", 1.0), ("Büyük", 1.4), ("Kocaman", 2.0)]
        } else {
            [("Küçük", 0.72), ("Normal", 1.0), ("Büyük", 1.4), ("Çok Büyük", 1.9)]
        };
        let mut boy_ogeleri: Vec<MenuOgesi> =
            boylar.iter().map(|(ad, v)| self.oge_(ad, (oge.olcek - v).abs() < 0.01, Komut::Boyut(id, *v))).collect();
        if oge.ozel_boyut().is_some() {
            boy_ogeleri.push(MenuOgesi::ayirac());
            boy_ogeleri.push(self.oge_("Oranı Sıfırla", false, Komut::OraniSifirla(id)));
        }
        boy_ogeleri.push(MenuOgesi::ayirac());
        boy_ogeleri.push(MenuOgesi::pasif("İpucu: Ctrl ile köşeden sürükle, Alt ile en-boy"));
        m.push(MenuOgesi::alt_menu("Boyut", boy_ogeleri));
        let tutuculu = oge.tur == Tur::Raptiye || oge.tutucu != Tutucu::Yok;
        if buzdolabi && tutuculu {
            let simdiki = Self::miknatis_turu(&oge);
            let alt: Vec<MenuOgesi> = miknatis::MiknatisTuru::HEPSI
                .iter()
                .map(|t| self.oge_(t.ad(), simdiki == *t, Komut::Miknatis(id, t.kod())))
                .collect();
            m.push(MenuOgesi::alt_menu("Mıknatıs", alt));
        }
        if tutuculu && (!buzdolabi || Self::miknatis_turu(&oge) == miknatis::MiknatisTuru::Duz) {
            let alt: Vec<MenuOgesi> = mantar::RAPTIYE_RENKLERI
                .iter()
                .enumerate()
                .map(|(n, (ad, _))| (n as i32, *ad))
                .collect::<Vec<_>>()
                .into_iter()
                .map(|(n, ad)| self.oge_(ad, oge.raptiye_rengi == n, Komut::RaptiyeRengi(id, n)))
                .collect();
            m.push(MenuOgesi::alt_menu(&format!("{tutucu_adi} Rengi"), alt));
        }
        if tutuculu {
            m.push(self.oge_("İp Bağla…", false, Komut::IpBagla(id)));
            let bagli: Vec<_> = self.depo.baglantilar.iter().filter(|b| b.a == id || b.b == id).cloned().collect();
            if !bagli.is_empty() {
                let alt: Vec<MenuOgesi> = IP_RENKLERI
                    .iter()
                    .enumerate()
                    .map(|(n, (ad, _))| (n as i32, *ad))
                    .collect::<Vec<_>>()
                    .into_iter()
                    .map(|(n, ad)| self.oge_(ad, bagli.iter().all(|b| b.renk == n), Komut::IpRengi(id, n)))
                    .collect();
                m.push(MenuOgesi::alt_menu(if bagli.len() == 1 { "İpin Rengi" } else { "İplerin Rengi" }, alt));
                let baslik = if bagli.len() == 1 { "İpi Çöz".to_string() } else { format!("İpleri Çöz ({})", bagli.len()) };
                m.push(self.oge_(&baslik, false, Komut::IpleriCoz(id)));
            }
        }
        m.push(MenuOgesi::ayirac());
        m.push(self.oge_("Yeni Not", false, Komut::YeniNot));
        m.push(MenuOgesi::ayirac());
        let sok = if oge.tutucu == Tutucu::Yok && oge.tur != Tur::Raptiye {
            "Panodan Kaldır"
        } else if buzdolabi {
            "Mıknatısı Çek"
        } else {
            "Raptiyeyi Sök"
        };
        m.push(self.oge_(sok, false, Komut::Kaldir(id)));
        self.istekler.push(Istek::Menu { ogeler: m, nokta });
    }

    pub fn soru_cevaplandi(&mut self, komut: u32, evet: bool) {
        if evet {
            self.menu_secildi(komut);
        }
    }

    /// Menüden seçilen komut (0: hiçbiri).
    pub fn menu_secildi(&mut self, komut: u32) {
        if komut == 0 {
            return;
        }
        let Some(k) = self.komutlar.get(komut as usize - 1).cloned() else { return };
        let bul = |p: &Pano, id: Uuid| p.indeks(id);
        match k {
            Komut::Duzenle(id) => {
                if let Some(i) = bul(self, id) {
                    self.duzenlemeye_basla(i);
                }
            }
            Komut::Kagit { id, cizgili } => {
                if let Some(i) = bul(self, id) {
                    let o = &mut self.kartlar[i].oge;
                    o.cizgili = cizgili;
                    o.en = None;
                    o.boy = None;
                    self.kaydet_oge(i);
                    self.kart_cizimini_yenile(i);
                }
            }
            Komut::YapilacaklarListesi(id) => {
                if let Some(i) = bul(self, id) {
                    let o = &mut self.kartlar[i].oge;
                    o.liste = if o.liste.is_none() { Some(o.metin.split('\n').map(|_| 0).collect()) } else { None };
                    self.kaydet_oge(i);
                    self.kart_cizimini_yenile(i);
                }
            }
            Komut::BitenleriSil(id) => {
                if let Some(i) = bul(self, id) {
                    let o = &mut self.kartlar[i].oge;
                    if let Some(liste) = o.liste.clone() {
                        let satirlar: Vec<&str> = o.metin.split('\n').collect();
                        let kalanlar: Vec<usize> =
                            (0..satirlar.len()).filter(|&j| j >= liste.len() || liste[j] != 1).collect();
                        o.metin = kalanlar.iter().map(|&j| satirlar[j]).collect::<Vec<_>>().join("\n");
                        o.liste = Some(kalanlar.iter().map(|&j| if j < liste.len() { liste[j] } else { 0 }).collect());
                    }
                    self.kaydet_oge(i);
                    self.kart_cizimini_yenile(i);
                }
            }
            Komut::KagitRengi(id, n) => {
                if let Some(i) = bul(self, id) {
                    self.kartlar[i].oge.not_rengi = n;
                    self.kaydet_oge(i);
                    self.kart_cizimini_yenile(i);
                }
            }
            Komut::Ac(id) => {
                if let Some(i) = bul(self, id) {
                    self.cift_tiklandi(i);
                }
            }
            Komut::BaglantiyiKopyala(id) => {
                if let Some(i) = bul(self, id) {
                    let a = self.kartlar[i].oge.adres.clone().unwrap_or_default();
                    self.istekler.push(Istek::Kopyala(a));
                }
            }
            Komut::KlasordeGoster(id) => {
                if let Some(y) = bul(self, id).and_then(|i| self.kartlar[i].oge.dosya_yolu.clone()) {
                    self.istekler.push(Istek::KlasordeGoster(y));
                }
            }
            Komut::GeldigiSayfa(id) => {
                if let Some(a) = bul(self, id).and_then(|i| self.kartlar[i].oge.adres.clone()) {
                    self.istekler.push(Istek::Ac(a));
                }
            }
            Komut::Gorunum(id, stil) => {
                if let Some(i) = bul(self, id) {
                    let o = &mut self.kartlar[i].oge;
                    o.stil = Some(stil);
                    o.en = None;
                    o.boy = None;
                    // Yaka kartı iple, çıkartma yapışık durur; nesne raptiyeye asılır.
                    match stil {
                        Stil::YakaKarti => o.tutucu = Tutucu::Ip,
                        Stil::Cikartma => o.tutucu = Tutucu::Yok,
                        Stil::Nesne if o.tutucu == Tutucu::Yok => o.tutucu = Tutucu::Raptiye,
                        _ => {}
                    }
                    self.kaydet_oge(i);
                    self.kart_cizimini_yenile(i);
                    let a = self.kartlar[i].aci;
                    let _ = a;
                }
            }
            Komut::TakvimAc => self.istekler.push(Istek::TakvimAc),
            Komut::Tutturma(id, t) => {
                if let Some(i) = bul(self, id) {
                    self.tutucuyu_degistir(i, t);
                }
            }
            Komut::Boyut(id, v) => {
                if let Some(i) = bul(self, id) {
                    self.boyutu_ayarla(i, v);
                }
            }
            Komut::OraniSifirla(id) => {
                if let Some(i) = bul(self, id) {
                    self.kartlar[i].oge.en = None;
                    self.kartlar[i].oge.boy = None;
                    self.kaydet_oge(i);
                    self.kart_cizimini_yenile(i);
                }
            }
            Komut::Miknatis(id, kod) => {
                if let Some(i) = bul(self, id) {
                    self.kartlar[i].oge.miknatis = Some(kod.to_string());
                    self.kaydet_oge(i);
                    self.kart_cizimini_yenile(i);
                }
            }
            Komut::RaptiyeRengi(id, n) => {
                if let Some(i) = bul(self, id) {
                    self.kartlar[i].oge.raptiye_rengi = n;
                    self.kaydet_oge(i);
                    self.kart_cizimini_yenile(i);
                }
            }
            Komut::IpBagla(id) => self.ipi_ele_al(id),
            Komut::IpRengi(id, n) => {
                let bagli: Vec<_> = self.depo.baglantilar.iter().filter(|b| b.a == id || b.b == id).cloned().collect();
                for mut ip in bagli {
                    ip.renk = n;
                    self.depo.baglanti_guncelle(&ip);
                    if let Some(a) = self.ip_alani(&ip) {
                        self.kirlet(a);
                    }
                }
                self.son_ip_rengi = n;
            }
            Komut::IpleriCoz(id) => {
                let bagli: Vec<Uuid> =
                    self.depo.baglantilar.iter().filter(|b| b.a == id || b.b == id).map(|b| b.id).collect();
                for b in bagli {
                    self.ip_kaldir(b);
                }
            }
            Komut::YeniNot => self.yeni_not(None, crate::model::Malzeme::Not),
            Komut::Kaldir(id) => {
                if let Some(i) = bul(self, id) {
                    self.kaldir(i, true, true);
                }
            }
        }
    }
}
