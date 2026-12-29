// Subset rebuild: take a large subset of the terms of the current solution (typically those of smallest weight), sum it,
// and decompose the sum from scratch with the fast constructive pass (yapici.rs). Accept if shorter, sometimes if equal.
// The idea of a large neighbourhood search comes from rcs-birkhoff (MIT, Copyright (c) 2026 András Czégel) and its article;
// here a group may have hundreds of terms and the repair is a complete constructive pass. The code is our own.

use crate::temel::{Cozum, Rng};
use crate::yapici::{Kural, Yapici};
use std::time::Instant;

pub const KOVA: [usize; 13] = [8, 12, 16, 24, 32, 48, 64, 96, 128, 192, 256, 330, 440];
pub const TUR: usize = 6;
/// (reward for a zeroed entry, shift of phi)
pub const KURALLAR: [(f64, f64); 7] = [(0.0, 0.0), (1000.0, -0.9), (1000.0, 0.0), (4.0, 0.0), (8.0, 0.0), (1000.0, 4.0), (1.0, 0.0)];
pub const GURULTU: [f64; 3] = [0.01, 0.3, 1.5];
/// crowded-line reward (bits per extra entry, form)
pub const DENGE: [(f64, u8); 9] = [(0.0, 0), (1.0, 0), (3.0, 0), (10.0, 0), (30.0, 0), (3.0, 2), (0.3, 0), (4.0, 3), (16.0, 3)];

#[derive(Clone)]
pub struct Istatistik {
    pub kova_basari: [f64; KOVA.len()],
    pub kova_sure: [f64; KOVA.len()],
    pub kova_deneme: [u64; KOVA.len()],
    pub tur_basari: [f64; TUR],
    pub tur_deneme: [u64; TUR],
    pub kural_basari: [f64; KURALLAR.len() * GURULTU.len()],
    pub kural_deneme: [u64; KURALLAR.len() * GURULTU.len()],
    pub denge_basari: [f64; DENGE.len()],
    pub denge_deneme: [u64; DENGE.len()],
    pub deneme: u64,
    pub adim_terim: u64,
    pub plato: u64,
}
impl Istatistik {
    pub fn new() -> Istatistik {
        Istatistik {
            kova_basari: [0.0; KOVA.len()],
            kova_sure: [0.0; KOVA.len()],
            kova_deneme: [0; KOVA.len()],
            tur_basari: [0.0; TUR],
            tur_deneme: [0; TUR],
            kural_basari: [0.0; KURALLAR.len() * GURULTU.len()],
            kural_deneme: [0; KURALLAR.len() * GURULTU.len()],
            denge_basari: [0.0; DENGE.len()],
            denge_deneme: [0; DENGE.len()],
            deneme: 0,
            adim_terim: 0,
            plato: 0,
        }
    }
}

pub struct Kuyruk {
    pub n: usize,
    pub coz: Cozum,
    sira: Vec<u32>,
    g: Vec<i32>,
    secili: Vec<bool>,
    pub son_islem: String,
    /// iterated local search: perturb after this many seconds without a strict improvement (0 = off)
    pub sarsinti_sn: f64,
    pub en_iyi: Cozum,
    saat: Instant,
    pub sarsinti_say: u64,
}

fn agirlikli_sec(rng: &mut Rng, w: &[f64]) -> usize {
    let top: f64 = w.iter().sum();
    let mut x = rng.unit() * top;
    for (i, &v) in w.iter().enumerate() {
        x -= v;
        if x <= 0.0 {
            return i;
        }
    }
    w.len() - 1
}

impl Kuyruk {
    pub fn new(c: Cozum) -> Kuyruk {
        let n = c.n;
        let en_iyi = c.clone();
        let mut k = Kuyruk { n, coz: c, sira: Vec::new(), g: vec![0; n * n], secili: Vec::new(), son_islem: String::new(), sarsinti_sn: 0.0, en_iyi, saat: Instant::now(), sarsinti_say: 0 };
        k.sirala();
        k
    }

    fn sirala(&mut self) {
        let k = self.coz.k();
        self.sira = (0..k as u32).collect();
        let w = &self.coz.w;
        self.sira.sort_by_key(|&t| w[t as usize]);
        self.secili = vec![false; k];
    }

    /// Choose a subset; the result is the list of chosen terms.
    fn alt_kume(&mut self, m: usize, tur: usize, rng: &mut Rng, sec: &mut Vec<u32>) {
        let k = self.coz.k();
        sec.clear();
        match tur {
            // the m smallest
            0 => sec.extend_from_slice(&self.sira[..m]),
            // m random terms out of the 4m/3 or 3m smallest
            1 | 2 => {
                let havuz = if tur == 1 { (m + m / 3 + 3).min(k) } else { (m * 3).min(k) };
                let mut v: Vec<u32> = self.sira[..havuz].to_vec();
                for i in 0..m {
                    let j = i + rng.below(havuz - i);
                    v.swap(i, j);
                }
                sec.extend_from_slice(&v[..m]);
            }
            // the m - j smallest plus j random other terms (j = 1..3)
            4 => {
                let j = (1 + rng.below(3)).min(m - 1);
                sec.extend_from_slice(&self.sira[..m - j]);
                let kalan = &self.sira[m - j..];
                while sec.len() < m {
                    let t = kalan[rng.below(kalan.len())];
                    if !sec[m - j..].contains(&t) {
                        sec.push(t);
                    }
                }
            }
            // the m + j smallest without j random ones (j = 1..4)
            5 => {
                let havuz = (m + 1 + rng.below(4)).min(k);
                sec.extend_from_slice(&self.sira[..havuz]);
                while sec.len() > m {
                    let i = rng.below(sec.len());
                    sec.swap_remove(i);
                }
            }
            // a group grown by overlap (small weights preferred)
            _ => {
                let n = self.n;
                let mut kapli = vec![false; n * n];
                let mut skor = vec![0u32; k];
                let mut ilk = self.sira[rng.below((k / 2).max(1))] as usize;
                loop {
                    sec.push(ilk as u32);
                    self.secili[ilk] = true;
                    if sec.len() == m {
                        break;
                    }
                    let q = &self.coz.p[ilk * n..(ilk + 1) * n];
                    let yeni: Vec<usize> = (0..n).map(|r| r * n + q[r] as usize).filter(|&e| !kapli[e]).collect();
                    for &e in &yeni {
                        kapli[e] = true;
                    }
                    let (r_lar, c_ler): (Vec<usize>, Vec<u16>) = yeni.iter().map(|&e| (e / n, (e % n) as u16)).unzip();
                    let mut en = 0u32;
                    let mut en_t = usize::MAX;
                    for (sirasi, &t) in self.sira.iter().enumerate() {
                        let t = t as usize;
                        if self.secili[t] {
                            continue;
                        }
                        let p = &self.coz.p[t * n..(t + 1) * n];
                        let mut s = 0;
                        for i in 0..r_lar.len() {
                            s += (p[r_lar[i]] == c_ler[i]) as u32;
                        }
                        skor[t] += s;
                        let puan = skor[t] * 8 + ((k - sirasi) * 24 / k) as u32 + (rng.next() as u32 & 15) + 1;
                        if puan > en {
                            en = puan;
                            en_t = t;
                        }
                    }
                    if en_t == usize::MAX {
                        break;
                    }
                    ilk = en_t;
                }
                for &t in sec.iter() {
                    self.secili[t as usize] = false;
                }
            }
        }
    }

    /// remove the chosen terms and insert the new ones
    fn degistir(&mut self, sec: &[u32], yeni: &Cozum) {
        let k = self.coz.k();
        let n = self.n;
        for &t in sec {
            self.secili[t as usize] = true;
        }
        let mut c2 = Cozum::bos(n);
        for t in 0..k {
            if !self.secili[t] {
                c2.ekle(self.coz.w[t], &self.coz.p[t * n..(t + 1) * n]);
            }
        }
        for t in 0..yeni.k() {
            c2.ekle(yeni.w[t], yeni.perm(t));
        }
        c2.birlestir();
        self.coz = c2;
        self.sirala();
    }

    /// Rebuild a random part of the terms (independent of weight) and accept the result even if it is longer.
    fn sarsinti(&mut self, yap: &mut Yapici, rng: &mut Rng) {
        if self.coz.k() > self.en_iyi.k() {
            self.coz = self.en_iyi.clone();
            self.sirala();
        }
        let k = self.coz.k();
        let n = self.n;
        let m = (k / 10 + rng.below(k / 3 + 1)).clamp(4, k);
        let mut v: Vec<u32> = (0..k as u32).collect();
        for i in 0..m {
            let j = i + rng.below(k - i);
            v.swap(i, j);
        }
        v.truncate(m);
        self.g.iter_mut().for_each(|x| *x = 0);
        for &t in &v {
            let t = t as usize;
            let w = self.coz.w[t];
            for (r, &j) in self.coz.p[t * n..(t + 1) * n].iter().enumerate() {
                self.g[r * n + j as usize] += w;
            }
        }
        let (z, c) = KURALLAR[rng.below(KURALLAR.len())];
        let (denge, denge_tur) = DENGE[rng.below(DENGE.len())];
        let kural = Kural { z, c, us: 0.0, oran_say: 1, oran_adim: 0.0, gurultu: GURULTU[rng.below(GURULTU.len())], eps: 0.0, denge, denge_tur, es: 0.0 };
        if let Some(yeni) = yap.kur(&self.g, &kural, rng, usize::MAX) {
            if yeni.k() <= m + 2 + k / 50 {
                self.degistir(&v, &yeni);
                self.sarsinti_say += 1;
            }
        }
        self.saat = Instant::now();
    }

    /// One attempt. True if the number of terms fell below the best.
    pub fn adim(&mut self, yap: &mut Yapici, ist: &mut Istatistik, rng: &mut Rng, plato_payi: f64) -> bool {
        if self.sarsinti_sn > 0.0 && self.saat.elapsed().as_secs_f64() > self.sarsinti_sn {
            self.sarsinti(yap, rng);
        }
        let k = self.coz.k();
        let n = self.n;
        let kova_say = KOVA.iter().take_while(|&&x| x < k).count() + 1;
        let kova_say = kova_say.min(KOVA.len());
        ist.deneme += 1;
        // size bucket: by successes per second, one in thirty uniform
        let kova = if rng.below(30) == 0 {
            rng.below(kova_say)
        } else {
            let w: Vec<f64> = (0..kova_say).map(|i| (ist.kova_basari[i] + 0.15) / (ist.kova_sure[i] + 3.0)).collect();
            agirlikli_sec(rng, &w)
        };
        let ust = KOVA[kova].min(k);
        let alt = if kova == 0 { 4.min(ust) } else { KOVA[kova - 1].min(ust) };
        let m = alt + rng.below(ust - alt + 1);
        if m < 3 {
            return false;
        }
        // subset kind: by successes per attempt (the m smallest dominate), one in twenty uniform
        let olur = |i: usize| i == 0 || (m < k && (i != 3 || m <= 96));
        let tur = {
            let w: Vec<f64> = (0..TUR).map(|i| if olur(i) { (ist.tur_basari[i] + 0.5) / (ist.tur_deneme[i] as f64 + 300.0) } else { 0.0 }).collect();
            let t = if rng.below(20) == 0 { rng.below(TUR) } else { agirlikli_sec(rng, &w) };
            if olur(t) {
                t
            } else {
                0
            }
        };
        let ks = {
            let w: Vec<f64> = (0..KURALLAR.len() * GURULTU.len())
                .map(|i| (ist.kural_basari[i] + 1.0) / (ist.kural_deneme[i] as f64 + 50.0).sqrt())
                .collect();
            agirlikli_sec(rng, &w)
        };
        let ds = {
            let w: Vec<f64> = (0..DENGE.len()).map(|i| (ist.denge_basari[i] + 1.0) / (ist.denge_deneme[i] as f64 + 50.0).sqrt()).collect();
            agirlikli_sec(rng, &w)
        };
        let t0 = Instant::now();
        let mut sec = Vec::with_capacity(m);
        self.alt_kume(m, tur, rng, &mut sec);
        let m = sec.len();
        self.g.iter_mut().for_each(|x| *x = 0);
        for &t in &sec {
            let t = t as usize;
            let w = self.coz.w[t];
            for (r, &j) in self.coz.p[t * n..(t + 1) * n].iter().enumerate() {
                self.g[r * n + j as usize] += w;
            }
        }
        let (z, c) = KURALLAR[ks / GURULTU.len()];
        let kural = Kural { z, c, us: 0.0, oran_say: 1, oran_adim: 0.0, gurultu: GURULTU[ks % GURULTU.len()], eps: 0.0, denge: DENGE[ds].0, denge_tur: DENGE[ds].1, es: 0.0 };
        let sonuc = yap.kur(&self.g, &kural, rng, m + 1);
        ist.kova_deneme[kova] += 1;
        ist.tur_deneme[tur] += 1;
        ist.kural_deneme[ks] += 1;
        ist.denge_deneme[ds] += 1;
        let mut kesin = false;
        if let Some(yeni) = sonuc {
            ist.adim_terim += yeni.k() as u64;
            if yeni.k() < m || (yeni.k() == m && rng.unit() < plato_payi) {
                self.degistir(&sec, &yeni);
                let azaldi = self.coz.k() < k;
                if !azaldi {
                    ist.plato += 1;
                }
                kesin = self.coz.k() < self.en_iyi.k();
                if kesin {
                    self.en_iyi = self.coz.clone();
                    self.saat = Instant::now();
                }
                if azaldi {
                    ist.kova_basari[kova] += 1.0;
                    ist.tur_basari[tur] += 1.0;
                    ist.kural_basari[ks] += 1.0;
                    ist.denge_basari[ds] += 1.0;
                    self.son_islem = format!("alt-kume m={m} tur={tur} z={z} c={c} gurultu={} denge={}:{}", GURULTU[ks % GURULTU.len()], DENGE[ds].0, DENGE[ds].1);
                }
            }
        }
        ist.kova_sure[kova] += t0.elapsed().as_secs_f64();
        kesin
    }
}
