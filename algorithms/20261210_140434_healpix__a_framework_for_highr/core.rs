pub struct Healpix {
    pub nside: u32,

}

impl Healpix {
    /// Create a new Healpix instance. `nside` must be a power of two.
    pub fn new(nside: u32) -> Self {
        assert!(nside.is_power_of_two(), "nside must be a power of two");
        Self { nside }
    }

    /// Total number of pixels for this `nside`.
    #[inline]
    pub fn npix(&self) -> u64 {
        let ns = self.nside as u64;
        12 * ns * ns
    }

    /// Convert a nested pixel index to `(face, x, y)`.
    /// `face` ∈ [0,11], `x` and `y` ∈ [0, nside‑1].
    #[inline]
    pub fn face_xy_from_pix(&self, pix: u64) -> (u32, u32, u32) {
        let ns = self.nside as u64;
        let face = (pix / (ns * ns)) as u32;
        let idx = pix % (ns * ns);
        let (x, y) = deinterleave(idx);
        (face, x as u32, y as u32)
    }

    /// Convert `(face, x, y)` back to a nested pixel index.
    #[inline]
    pub fn pix_from_face_xy(&self, face: u32, x: u32, y: u32) -> u64 {
        let ns = self.nside as u64;
        let idx = interleave(x as u64, y as u64);
        (face as u64) * ns * ns + idx
    }

    /// Return the (up to) eight neighboring pixel indices that stay inside the same face.
    /// Cross‑face neighbours are omitted for simplicity.
    pub fn neighbors(&self, pix: u64) -> Vec<u64> {
        let (face, x, y) = self.face_xy_from_pix(pix);
        let n = self.nside as i32;
        let mut out = Vec::with_capacity(8);
        for dy in -1..=1 {
            for dx in -1..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let nx = x as i32 + dx;
                let ny = y as i32 + dy;
                if nx >= 0 && nx < n && ny >= 0 && ny < n {
                    out.push(self.pix_from_face_xy(face, nx as u32, ny as u32));
                }
            }
        }
        out
    }
}

/// Interleave the bits of `x` and `y` (Morton order).
/// Returns a value where even bits are from `x` and odd bits from `y`.
pub fn interleave(x: u64, y: u64) -> u64 {
    let mut result = 0u64;
    for i in 0..32 {
        let xb = (x >> i) & 1;
        let yb = (y >> i) & 1;
        result |= xb << (2 * i);
        result |= yb << (2 * i + 1);
    }
    result
}

/// De‑interleave a Morton code into its `(x, y)` components.
pub fn deinterleave(z: u64) -> (u64, u64) {
    let mut x = 0u64;
    let mut y = 0u64;
    for i in 0..32 {
        x |= ((z >> (2 * i)) & 1) << i;
        y |= ((z >> (2 * i + 1)) & 1) << i;
    }
    (x, y)
}