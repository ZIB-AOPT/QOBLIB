// Common parts: random numbers, a small JSON reader, reading instances and solutions. Own code, no external crates.
// The fields "weights" and "permutations" of the INSTANCE files are SKIPPED (never loaded into memory).
//
// Identifiers are in Turkish: soru = instance, cozum = solution, kuyruk = tail (subset), yapici = constructor, kur = build,
// adim = step, sarsinti = perturbation, darbogaz = bottleneck, atama = assignment, denge = crowded-line reward,
// gurultu = noise, kural = rule, tohum = seed, sure = time, deneme = attempt, denetle = check, sinir = limit, en_iyi = best.

#[derive(Clone)]
pub struct Rng {
    s: [u64; 4],
}
impl Rng {
    pub fn new(seed: u64) -> Rng {
        let mut x = seed.wrapping_add(0x9E3779B97F4A7C15);
        let mut s = [0u64; 4];
        for v in s.iter_mut() {
            x = x.wrapping_add(0x9E3779B97F4A7C15);
            let mut z = x;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
            *v = z ^ (z >> 31);
        }
        Rng { s }
    }
    #[inline]
    pub fn next(&mut self) -> u64 {
        let s = &mut self.s;
        let r = s[0].wrapping_add(s[3]).rotate_left(23).wrapping_add(s[0]);
        let t = s[1] << 17;
        s[2] ^= s[0];
        s[3] ^= s[1];
        s[1] ^= s[2];
        s[0] ^= s[3];
        s[2] ^= t;
        s[3] = s[3].rotate_left(45);
        r
    }
    #[inline]
    pub fn below(&mut self, n: usize) -> usize {
        (((self.next() >> 32) * n as u64) >> 32) as usize
    }
    #[inline]
    pub fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }
}

// ---------- JSON ----------
#[derive(Debug)]
pub enum J {
    Sayi(f64),
    Metin(String),
    Dizi(Vec<J>),
    Nesne(Vec<(String, J)>),
    Diger,
}
impl J {
    pub fn al(&self, k: &str) -> Option<&J> {
        match self {
            J::Nesne(v) => v.iter().find(|(a, _)| a == k).map(|(_, b)| b),
            _ => None,
        }
    }
    pub fn tam(&self) -> i64 {
        match self {
            J::Sayi(x) => *x as i64,
            _ => panic!("sayi bekleniyordu"),
        }
    }
    pub fn metin(&self) -> &str {
        match self {
            J::Metin(s) => s,
            _ => panic!("metin bekleniyordu"),
        }
    }
    pub fn dizi(&self) -> &[J] {
        match self {
            J::Dizi(v) => v,
            _ => panic!("dizi bekleniyordu"),
        }
    }
    pub fn tamlar(&self) -> Vec<i64> {
        self.dizi().iter().map(|x| x.tam()).collect()
    }
}

struct Okuyucu<'a> {
    b: &'a [u8],
    i: usize,
    atla: &'a [&'a str],
}
impl<'a> Okuyucu<'a> {
    fn bosluk(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\n' | b'\r' | b'\t') {
            self.i += 1;
        }
    }
    fn metin(&mut self) -> String {
        assert_eq!(self.b[self.i], b'"');
        self.i += 1;
        let bas = self.i;
        while self.b[self.i] != b'"' {
            if self.b[self.i] == b'\\' {
                self.i += 1;
            }
            self.i += 1;
        }
        let s = String::from_utf8_lossy(&self.b[bas..self.i]).into_owned();
        self.i += 1;
        s
    }
    // Skip a value without building it.
    fn gec(&mut self) {
        self.bosluk();
        match self.b[self.i] {
            b'"' => {
                self.metin();
            }
            b'[' | b'{' => {
                let mut derinlik = 0;
                loop {
                    match self.b[self.i] {
                        b'"' => {
                            self.metin();
                            continue;
                        }
                        b'[' | b'{' => derinlik += 1,
                        b']' | b'}' => derinlik -= 1,
                        _ => {}
                    }
                    self.i += 1;
                    if derinlik == 0 {
                        break;
                    }
                }
            }
            _ => {
                while !matches!(self.b[self.i], b',' | b']' | b'}') {
                    self.i += 1;
                }
            }
        }
    }
    fn deger(&mut self) -> J {
        self.bosluk();
        match self.b[self.i] {
            b'"' => J::Metin(self.metin()),
            b'[' => {
                self.i += 1;
                let mut v = Vec::new();
                loop {
                    self.bosluk();
                    if self.b[self.i] == b']' {
                        self.i += 1;
                        break;
                    }
                    v.push(self.deger());
                    self.bosluk();
                    if self.b[self.i] == b',' {
                        self.i += 1;
                    }
                }
                J::Dizi(v)
            }
            b'{' => {
                self.i += 1;
                let mut v = Vec::new();
                loop {
                    self.bosluk();
                    if self.b[self.i] == b'}' {
                        self.i += 1;
                        break;
                    }
                    let k = self.metin();
                    self.bosluk();
                    assert_eq!(self.b[self.i], b':');
                    self.i += 1;
                    if self.atla.contains(&k.as_str()) {
                        self.gec();
                    } else {
                        let d = self.deger();
                        v.push((k, d));
                    }
                    self.bosluk();
                    if self.b[self.i] == b',' {
                        self.i += 1;
                    }
                }
                J::Nesne(v)
            }
            _ => {
                let bas = self.i;
                while self.i < self.b.len() && !matches!(self.b[self.i], b',' | b']' | b'}' | b' ' | b'\n' | b'\r') {
                    self.i += 1;
                }
                let s = std::str::from_utf8(&self.b[bas..self.i]).unwrap();
                match s.parse::<f64>() {
                    Ok(x) => J::Sayi(x),
                    Err(_) => J::Diger,
                }
            }
        }
    }
}
pub fn json_oku(yol: &std::path::Path, atla: &[&str]) -> J {
    let b = std::fs::read(yol).unwrap_or_else(|e| panic!("{}: {e}", yol.display()));
    Okuyucu { b: &b, i: 0, atla }.deger()
}

// ---------- instances and solutions ----------
#[derive(Clone)]
pub struct Soru {
    pub id: String,
    pub n: usize,
    pub scale: i64,
    pub d: Vec<i32>,
    pub dosya: std::path::PathBuf,
}

/// Only id, n, scale and the matrix are read from the instance file.
pub fn sorular_oku(yol: &std::path::Path) -> Vec<Soru> {
    let j = json_oku(yol, &["weights", "permutations"]);
    let mut v = Vec::new();
    if let J::Nesne(alanlar) = &j {
        for (_, s) in alanlar {
            if s.al("id").is_none() {
                continue;
            }
            v.push(Soru {
                id: s.al("id").unwrap().metin().to_string(),
                n: s.al("n").unwrap().tam() as usize,
                scale: s.al("scale").unwrap().tam(),
                d: s.al("scaled_doubly_stochastic_matrix").unwrap().tamlar().iter().map(|&x| x as i32).collect(),
                dosya: yol.to_path_buf(),
            });
        }
    }
    v
}

/// Decomposition: p[t*n + row] = column (0-based).
#[derive(Clone)]
pub struct Cozum {
    pub n: usize,
    pub w: Vec<i32>,
    pub p: Vec<u16>,
}
impl Cozum {
    pub fn k(&self) -> usize {
        self.w.len()
    }
    pub fn perm(&self, t: usize) -> &[u16] {
        &self.p[t * self.n..(t + 1) * self.n]
    }
    pub fn ekle(&mut self, w: i32, p: &[u16]) {
        self.w.push(w);
        self.p.extend_from_slice(p);
    }
    pub fn bos(n: usize) -> Cozum {
        Cozum { n, w: Vec::new(), p: Vec::new() }
    }
    /// Merge equal permutations (the number of terms never grows).
    pub fn birlestir(&mut self) {
        let n = self.n;
        let mut gor: std::collections::HashMap<Vec<u16>, usize> = std::collections::HashMap::new();
        let mut c = Cozum::bos(n);
        for t in 0..self.k() {
            if self.w[t] == 0 {
                continue;
            }
            let q = self.perm(t).to_vec();
            match gor.get(&q) {
                Some(&i) => c.w[i] += self.w[t],
                None => {
                    gor.insert(q.clone(), c.k());
                    c.ekle(self.w[t], &q);
                }
            }
        }
        *self = c;
    }
    pub fn denetle(&self, s: &Soru) -> Result<(), String> {
        let n = s.n;
        if self.n != n || self.p.len() != n * self.k() {
            return Err("boy".into());
        }
        if self.w.iter().any(|&w| w <= 0) {
            return Err("agirlik".into());
        }
        if self.w.iter().map(|&w| w as i64).sum::<i64>() != s.scale {
            return Err("toplam".into());
        }
        let mut a = vec![0i64; n * n];
        for t in 0..self.k() {
            let mut g = vec![false; n];
            for (r, &c) in self.perm(t).iter().enumerate() {
                if c as usize >= n || g[c as usize] {
                    return Err("permutasyon".into());
                }
                g[c as usize] = true;
                a[r * n + c as usize] += self.w[t] as i64;
            }
        }
        if (0..n * n).any(|e| a[e] != s.d[e] as i64) {
            return Err("matris".into());
        }
        Ok(())
    }
    /// QOBLIB solution format.
    pub fn json(&self, s: &Soru) -> String {
        let birles = |v: &mut dyn Iterator<Item = i64>| v.map(|x| x.to_string()).collect::<Vec<_>>().join(",");
        format!(
            "{{\"001\":{{\"id\":\"{}\",\"k\":{},\"n\":{},\"optimal\":false,\"permutations\":[{}],\"scale\":{},\"scaled_doubly_stochastic_matrix\":[{}],\"weights\":[{}]}}}}\n",
            s.id,
            self.k(),
            s.n,
            birles(&mut self.p.iter().map(|&c| c as i64 + 1)),
            s.scale,
            birles(&mut s.d.iter().map(|&x| x as i64)),
            birles(&mut self.w.iter().map(|&x| x as i64)),
        )
    }
}

/// Read a solution file (a starting solution). NEVER used on an instance file.
pub fn cozum_oku(yol: &std::path::Path) -> Cozum {
    let j = json_oku(yol, &["scaled_doubly_stochastic_matrix"]);
    let v = if j.al("weights").is_some() {
        &j
    } else {
        match &j {
            J::Nesne(a) => &a[0].1,
            _ => panic!("cozum bicimi"),
        }
    };
    let n = v.al("n").unwrap().tam() as usize;
    Cozum {
        n,
        w: v.al("weights").unwrap().tamlar().iter().map(|&x| x as i32).collect(),
        p: v.al("permutations").unwrap().tamlar().iter().map(|&x| (x - 1) as u16).collect(),
    }
}
