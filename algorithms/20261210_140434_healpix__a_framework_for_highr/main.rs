mod core;
use core::Healpix;

fn main() {
    // Simple sanity checks executed at runtime.
    let h = Healpix::new(2);
    assert_eq!(h.npix(), 48);
    // Verify round‑trip for a few pixels.
    for pix in 0..h.npix() {
        let (f, x, y) = h.face_xy_from_pix(pix);
        let back = h.pix_from_face_xy(f, x, y);
        assert_eq!(pix, back);
    }
    // Verify neighbour count for an interior pixel.
    let interior = h.pix_from_face_xy(0, 1, 1);
    let neigh = h.neighbors(interior);
    assert_eq!(neigh.len(), 8);
    // Edge pixel has fewer neighbours.
    let edge = h.pix_from_face_xy(0, 0, 0);
    let neigh_edge = h.neighbors(edge);
    assert!(neigh_edge.len() < 8);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_npix() {
        let h = Healpix::new(1);
        assert_eq!(h.npix(), 12);
        let h = Healpix::new(4);
        assert_eq!(h.npix(), 12 * 4 * 4);
    }

    #[test]
    fn test_roundtrip_all_pixels() {
        let h = Healpix::new(4);
        for pix in 0..h.npix() {
            let (f, x, y) = h.face_xy_from_pix(pix);
            let back = h.pix_from_face_xy(f, x, y);
            assert_eq!(pix, back);
        }
    }

    #[test]
    fn test_neighbors_interior() {
        let h = Healpix::new(8);
        // Choose a pixel well inside a face.
        let pix = h.pix_from_face_xy(5, 3, 4);
        let neigh = h.neighbors(pix);
        assert_eq!(neigh.len(), 8);
        // All neighbours must be distinct and within range.
        let mut uniq = std::collections::HashSet::new();
        for n in neigh {
            assert!(n < h.npix());
            assert!(uniq.insert(n));
        }
    }

    #[test]
    fn test_neighbors_edge() {
        let h = Healpix::new(8);
        // Corner of a face.
        let pix = h.pix_from_face_xy(2, 0, 0);
        let neigh = h.neighbors(pix);
        // At most 3 neighbours inside the same face.
        assert!(neigh.len() <= 3);
    }

    #[test]
    fn test_invalid_nside() {
        // nside must be a power of two; this should panic.
        let result = std::panic::catch_unwind(|| Healpix::new(3));
        assert!(result.is_err());
    }
}