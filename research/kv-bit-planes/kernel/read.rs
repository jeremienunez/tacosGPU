//! Lit des lignes Q1_0 et des vecteurs d'entree, rend les produits du noyau des poids.
use std::io::Write;
use tacosgpu_core::Q1Matrix;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let rows = std::fs::read(&a[1]).unwrap();
    let inputs: Vec<f32> = std::fs::read(&a[2]).unwrap().chunks_exact(4)
        .map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect();
    let n = rows.len() / 18;
    let m = Q1Matrix::new(n, 128, &rows).expect("lignes valides");
    let mut out = std::fs::File::create(&a[3]).unwrap();
    for x in inputs.chunks_exact(128) {
        let mut y = vec![0.0_f32; n];
        m.gemv_f32_panel4(x, &mut y).expect("produit");
        for v in y { out.write_all(&v.to_le_bytes()).unwrap(); }
    }
}
