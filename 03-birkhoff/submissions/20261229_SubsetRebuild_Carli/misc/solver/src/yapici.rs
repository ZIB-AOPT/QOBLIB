// Constructive pass: Birkhoff steps chosen with a potential function. In every step, for a weight w, take the permutation
// of largest gain inside {R >= w} (an assignment problem). gain(e) = Z*[R_e == w] + phi(R_e) - phi(R_e - w).
// Z = 1000, phi = log2 and w = bottleneck is equivalent to the "logarithmic tie-breaker" rule of rcs-birkhoff
// (arXiv 2610.25837, MIT, Copyright (c) 2026 András Czégel); the code was written anew here.

use crate::temel::{Cozum, Rng};

#[derive(Clone, Copy, Debug)]
pub struct Kural {
    /// reward for a zeroed entry (bits)
    pub z: f64,
    /// phi(x) = log2(x + c)
    pub c: f64,
    /// phi(x) = x^us (instead of log if us > 0)
    pub us: f64,
    /// weights to try: these fractions of the bottleneck (1.0 = bottleneck)
    pub oran_say: usize,
    pub oran_adim: f64,
    /// noise of the cost (bits)
    pub gurultu: f64,
    /// with this probability the weight is lowered to a random value below the bottleneck (diversity)
    pub eps: f64,
    /// extra reward if the row/column of a zeroed entry is crowded (bits per extra entry)
    pub denge: f64,
    /// 0: linear difference; 1: only the most crowded lines; 2: squared difference
    pub denge_tur: u8,
    /// extra reward if the remaining value occurs often in the matrix (bits / log2(1+count))
    pub es: f64,
}

impl Kural {
    #[inline]
    fn phi(&self, x: i32) -> f64 {
        if self.us > 0.0 {
            (x as f64).powf(self.us)
        } else {
            let y = x as f64 + self.c;
            if y <= 0.0 {
                -10.0
            } else {
                y.log2()
            }
        }
    }
}

/// Sparse minimum-cost assignment: successive shortest augmenting paths (Dijkstra with potentials), only allowed
/// entries are visited. Column potentials are carried over from the previous step.
pub struct Atama {
    n: usize,
    /// allowed columns of row i: kol[bas[i]..bas[i+1]], their costs mal[..]
    pub bas: [u32; 129],
    pub kol: Vec<u8>,
    pub mal: Vec<i32>,
    v: [i64; 128],
    u: [i64; 128],
    es_sutun: [u8; 128],
    es_satir: [u8; 128],
}

impl Atama {
    pub fn new(n: usize) -> Atama {
        Atama { n, bas: [0; 129], kol: vec![0; n * n], mal: vec![0; n * n], v: [0; 128], u: [0; 128], es_sutun: [255; 128], es_satir: [255; 128] }
    }
    pub fn sifirla(&mut self) {
        self.v = [0; 128];
        self.es_satir = [255; 128];
        self.es_sutun = [255; 128];
    }
    pub fn coz(&mut self, perm: &mut [u16]) -> bool {
        let n = self.n;
        for i in 0..n {
            let (b, s) = (self.bas[i] as usize, self.bas[i + 1] as usize);
            if b == s {
                return false;
            }
            let mut en = i64::MAX;
            for (&c, &m) in self.kol[b..s].iter().zip(&self.mal[b..s]) {
                en = en.min(m as i64 - self.v[c as usize]);
            }
            self.u[i] = en;
        }
        // first the pairs of the previous matching that are still tight, then greedy
        self.es_sutun[..n].fill(255);
        self.es_satir[..n].fill(255);
        for i in 0..n {
            let (b, s) = (self.bas[i] as usize, self.bas[i + 1] as usize);
            let ui = self.u[i];
            for (&c, &m) in self.kol[b..s].iter().zip(&self.mal[b..s]) {
                let c = c as usize;
                if self.es_satir[c] == 255 && m as i64 - self.v[c] == ui {
                    self.es_satir[c] = i as u8;
                    self.es_sutun[i] = c as u8;
                    break;
                }
            }
        }
        let mut uz = [i64::MAX; 128];
        let mut once = [0u8; 128];
        let mut acik = [0u8; 128];
        let mut kapali = [0u8; 128];
        for r0 in 0..n {
            if self.es_sutun[r0] != 255 {
                continue;
            }
            uz[..n].fill(i64::MAX);
            let mut bitmis = 0u128;
            let mut n_acik = 0usize;
            let mut n_kapali = 0usize;
            let mut i = r0;
            let mut d_i = 0i64;
            let (son_sutun, son_uz);
            loop {
                let (b, s) = (self.bas[i] as usize, self.bas[i + 1] as usize);
                let taban = d_i - self.u[i];
                for (&c, &m) in self.kol[b..s].iter().zip(&self.mal[b..s]) {
                    let c = c as usize;
                    if bitmis >> c & 1 == 1 {
                        continue;
                    }
                    let d = taban + m as i64 - self.v[c];
                    if d < uz[c] {
                        if uz[c] == i64::MAX {
                            acik[n_acik] = c as u8;
                            n_acik += 1;
                        }
                        uz[c] = d;
                        once[c] = i as u8;
                    }
                }
                if n_acik == 0 {
                    return false;
                }
                let mut en_i = 0;
                let mut en = i64::MAX;
                for q in 0..n_acik {
                    let c = acik[q] as usize;
                    let d = uz[c];
                    // prefer a free column in a tie
                    if d < en || (d == en && self.es_satir[c] == 255) {
                        en = d;
                        en_i = q;
                    }
                }
                let c = acik[en_i] as usize;
                n_acik -= 1;
                acik[en_i] = acik[n_acik];
                if self.es_satir[c] == 255 {
                    son_sutun = c;
                    son_uz = en;
                    break;
                }
                bitmis |= 1u128 << c;
                kapali[n_kapali] = c as u8;
                n_kapali += 1;
                i = self.es_satir[c] as usize;
                d_i = en;
            }
            // potentials
            for &c in &kapali[..n_kapali] {
                let c = c as usize;
                let fark = son_uz - uz[c];
                self.v[c] -= fark;
                self.u[self.es_satir[c] as usize] += fark;
            }
            self.u[r0] += son_uz;
            // flip the matching along the path
            let mut c = son_sutun;
            loop {
                let i = once[c] as usize;
                let eski = self.es_sutun[i];
                self.es_sutun[i] = c as u8;
                self.es_satir[c] = i as u8;
                if i == r0 {
                    break;
                }
                c = eski as usize;
            }
        }
        for i in 0..n {
            perm[i] = self.es_sutun[i] as u16;
        }
        true
    }
}

/// Bottleneck value, starting from the value and matching of the previous step. The residual only decreases, so it cannot grow.
pub struct Darbogaz {
    n: usize,
    es: [u8; 128],
    adj: [u128; 128],
}

fn artir(i: usize, adj: &[u128; 128], es: &mut [u8; 128], gor: &mut u128, bos: &mut u128) -> bool {
    let m = adj[i] & !*gor;
    let f = m & *bos;
    if f != 0 {
        let c = f.trailing_zeros() as usize;
        *bos &= !(1u128 << c);
        es[c] = i as u8;
        return true;
    }
    let mut m = m;
    while m != 0 {
        let c = m.trailing_zeros() as usize;
        *gor |= 1u128 << c;
        if artir(es[c] as usize, adj, es, gor, bos) {
            es[c] = i as u8;
            return true;
        }
        m &= !*gor;
    }
    false
}

impl Darbogaz {
    pub fn new(n: usize) -> Darbogaz {
        Darbogaz { n, es: [255; 128], adj: [0; 128] }
    }
    pub fn sifirla(&mut self) {
        self.es = [255; 128];
    }
    /// Is there a perfect matching on {r >= t} (starts from the previous matching).
    fn sina(&mut self, r: &[i32], t: i32) -> bool {
        let n = self.n;
        for i in 0..n {
            let mut a = 0u128;
            for (j, &v) in r[i * n..(i + 1) * n].iter().enumerate() {
                a |= ((v >= t) as u128) << j;
            }
            if a == 0 {
                return false;
            }
            self.adj[i] = a;
        }
        let mut es = self.es;
        let mut esli = 0u128;
        let mut bos = if n == 128 { u128::MAX } else { (1u128 << n) - 1 };
        for c in 0..n {
            let i = es[c] as usize;
            if i < n {
                if self.adj[i] >> c & 1 == 1 {
                    esli |= 1u128 << i;
                    bos &= !(1u128 << c);
                } else {
                    es[c] = 255;
                }
            }
        }
        for i in 0..n {
            if esli >> i & 1 == 0 {
                let mut gor = 0u128;
                if !artir(i, &self.adj, &mut es, &mut gor, &mut bos) {
                    return false;
                }
            }
        }
        self.es = es;
        true
    }
    pub fn bul(&mut self, r: &[i32], onceki: i32) -> i32 {
        let n = self.n;
        let mut ust = i32::MAX;
        let mut sm = [0i32; 128];
        for i in 0..n {
            let mut em = 0;
            for (j, &v) in r[i * n..(i + 1) * n].iter().enumerate() {
                em = em.max(v);
                sm[j] = sm[j].max(v);
            }
            ust = ust.min(em);
        }
        for j in 0..n {
            ust = ust.min(sm[j]);
        }
        let ust = ust.min(onceki);
        if self.sina(r, ust) {
            return ust;
        }
        // first probe slightly below (exponential steps), then binary search
        let mut hi = ust - 1;
        let mut lo = 1;
        let mut adim = (ust / 16).max(1);
        while hi > lo {
            let t = hi - adim;
            if t <= lo {
                break;
            }
            if self.sina(r, t) {
                lo = t;
                break;
            }
            hi = t - 1;
            adim *= 2;
        }
        while lo < hi {
            let t = lo + (hi - lo + 1) / 2;
            if self.sina(r, t) {
                lo = t;
            } else {
                hi = t - 1;
            }
        }
        lo
    }
}

const TABLO: usize = 1 << 17;
const GUR: usize = 1 << 14;

pub struct Yapici {
    tablo: Vec<((u64, u64), Vec<i32>)>,
    n: usize,
    atama: Atama,
    darbo: Darbogaz,
    perm: Vec<u16>,
    en_perm: Vec<u16>,
    phi: Vec<i32>,
    gur: Vec<u16>,
    pub onceki: i32,
}

impl Yapici {
    pub fn new(n: usize) -> Yapici {
        let mut rng = Rng::new(0x5eed ^ n as u64);
        Yapici {
            tablo: Vec::new(),
            n,
            atama: Atama::new(n),
            darbo: Darbogaz::new(n),
            perm: vec![0; n],
            en_perm: vec![0; n],
            phi: vec![0; n * n],
            gur: (0..GUR + n * n).map(|_| (rng.next() >> 48) as u16).collect(),
            onceki: i32::MAX,
        }
    }

    fn tablo_no(&mut self, k: &Kural) -> usize {
        let anahtar = (k.c.to_bits(), k.us.to_bits());
        if let Some(i) = self.tablo.iter().position(|x| x.0 == anahtar) {
            return i;
        }
        let v = (0..TABLO).map(|x| (k.phi(x as i32) * 1000.0).round() as i32).collect();
        self.tablo.push((anahtar, v));
        self.tablo.len() - 1
    }

    /// One step: (w, permutation) according to the rule. The permutation is in self.en_perm.
    pub fn adim(&mut self, r: &[i32], k: &Kural, rng: &mut Rng) -> i32 {
        let n = self.n;
        let mut t = self.darbo.bul(r, self.onceki);
        self.onceki = t;
        if k.eps > 0.0 && t > 1 && rng.unit() < k.eps {
            // a random entry of the residual larger than half of the bottleneck
            let mut w = t - 1 - (rng.unit() * (t / 2) as f64) as i32;
            for _ in 0..8 {
                let v = r[rng.below(n * n)];
                if v < t && v >= (t + 1) / 2 {
                    w = v;
                    break;
                }
            }
            t = w.max(1);
        }
        let no = self.tablo_no(k);
        let tablo = &self.tablo[no].1;
        let f = |x: i32| -> i32 {
            match tablo.get(x as usize) {
                Some(&v) => v,
                None => (k.phi(x) * 1000.0).round() as i32,
            }
        };
        let z = (k.z * 1000.0) as i32;
        let f0 = f(0);
        for e in 0..n * n {
            self.phi[e] = if r[e] > 0 { f(r[e]) } else { 0 };
        }
        let mut en_w = 0;
        let mut en_puan = i64::MIN;
        for o in 0..k.oran_say {
            let w = ((t as f64) * (1.0 - o as f64 * k.oran_adim)).round().max(1.0) as i32;
            if o > 0 && w >= t {
                continue;
            }
            let gur = (k.gurultu * 1000.0) as u32;
            let kay = (rng.next() as usize) & (GUR - 1);
            let gurultu = &self.gur[kay..kay + n * n];
            let mut say = 0usize;
            for i in 0..n {
                self.atama.bas[i] = say as u32;
                for j in 0..n {
                    let e = i * n + j;
                    let v = r[e];
                    if v >= w {
                        let g = if v == w { z + self.phi[e] - f0 } else { self.phi[e] - f(v - w) };
                        self.atama.kol[say] = j as u8;
                        self.atama.mal[say] = -(g + ((gurultu[e] as u32 * gur) >> 16) as i32);
                        say += 1;
                    }
                }
            }
            self.atama.bas[n] = say as u32;
            if k.es != 0.0 {
                const B: usize = 1 << 15;
                let mut anahtar = vec![0i32; B];
                let mut adet = vec![0u16; B];
                for &v in r.iter() {
                    if v > 0 {
                        let mut h = (v as u32).wrapping_mul(0x9E3779B1) as usize >> 17;
                        while anahtar[h] != 0 && anahtar[h] != v {
                            h = (h + 1) & (B - 1);
                        }
                        anahtar[h] = v;
                        adet[h] += 1;
                    }
                }
                let kat = (k.es * 1000.0) as f32;
                for i in 0..n {
                    for q in self.atama.bas[i] as usize..self.atama.bas[i + 1] as usize {
                        let j = self.atama.kol[q] as usize;
                        let y = r[i * n + j] - w;
                        if y > 0 {
                            let mut h = (y as u32).wrapping_mul(0x9E3779B1) as usize >> 17;
                            while anahtar[h] != 0 && anahtar[h] != y {
                                h = (h + 1) & (B - 1);
                            }
                            if anahtar[h] == y {
                                self.atama.mal[q] -= (kat * ((1 + adet[h]) as f32).log2()) as i32;
                            }
                        }
                    }
                }
            }
            if k.denge != 0.0 {
                let mut rn = [0i32; 128];
                let mut cn = [0i32; 128];
                for i in 0..n {
                    for j in 0..n {
                        if r[i * n + j] > 0 {
                            rn[i] += 1;
                            cn[j] += 1;
                        }
                    }
                }
                let ort = (rn[..n].iter().sum::<i32>() / n as i32).max(1);
                let en = rn[..n].iter().chain(cn[..n].iter()).copied().max().unwrap();
                let tur = k.denge_tur;
                let cizgi = |x: i32| -> i32 {
                    match tur {
                        1 => (x == en) as i32 * 4,
                        2 => (x - ort) * (x - ort).abs() / 4,
                        _ => x - ort,
                    }
                };
                let d = (k.denge * 1000.0) as i32;
                for i in 0..n {
                    for q in self.atama.bas[i] as usize..self.atama.bas[i + 1] as usize {
                        let j = self.atama.kol[q] as usize;
                        if tur == 3 {
                            // the gain of every entry is multiplied by the crowding of its line; extra reward for zeroing
                            let kal = (rn[i] + cn[j] - 2 * ort) as f32 / (2 * ort) as f32;
                            let carp = (1.0 + k.denge as f32 * kal).max(0.1);
                            self.atama.mal[q] = (self.atama.mal[q] as f32 * carp) as i32;
                            if r[i * n + j] == w {
                                self.atama.mal[q] -= 10000 * (rn[i] - ort + cn[j] - ort);
                            }
                        } else if r[i * n + j] == w {
                            self.atama.mal[q] -= d * (cizgi(rn[i]) + cizgi(cn[j]));
                        }
                    }
                }
            }
            if !self.atama.coz(&mut self.perm) {
                continue;
            }
            // the actual weight: the smallest entry on the permutation (>= w)
            let gw = (0..n).map(|i| r[i * n + self.perm[i] as usize]).min().unwrap();
            if k.oran_say == 1 {
                self.en_perm.copy_from_slice(&self.perm);
                return gw;
            }
            let puan: i64 = (0..n)
                .map(|i| {
                    let e = i * n + self.perm[i] as usize;
                    let v = r[e];
                    (if v == gw { z + self.phi[e] - f0 } else { self.phi[e] - f(v - gw) }) as i64
                })
                .sum();
            if puan > en_puan {
                en_puan = puan;
                en_w = gw;
                self.en_perm.copy_from_slice(&self.perm);
            }
        }
        en_w
    }

    pub fn son_perm(&self) -> &[u16] {
        &self.en_perm
    }

    /// Decompose R completely; give up (None) when `sinir` terms are reached.
    pub fn kur(&mut self, d: &[i32], k: &Kural, rng: &mut Rng, sinir: usize) -> Option<Cozum> {
        let n = self.n;
        self.atama.sifirla();
        self.darbo.sifirla();
        self.onceki = i32::MAX;
        let mut r = d.to_vec();
        let mut c = Cozum::bos(n);
        let mut dolu = r.iter().filter(|&&v| v > 0).count();
        while dolu > 0 {
            let mut sm = 0;
            for i in 0..n {
                sm = sm.max((0..n).filter(|&j| r[i * n + j] > 0).count());
            }
            if c.k() + sm >= sinir {
                return None;
            }
            let w = self.adim(&r, k, rng);
            assert!(w > 0, "adim bulunamadi");
            for i in 0..n {
                let e = i * n + self.en_perm[i] as usize;
                r[e] -= w;
                if r[e] == 0 {
                    dolu -= 1;
                }
            }
            c.ekle(w, &self.en_perm);
        }
        Some(c)
    }
}
