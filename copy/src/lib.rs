use std::f64;

pub fn nbr_function(c: i32) -> (i32, f64, f64) {
    let exp_c = (c as f64).exp();
    let ln_abs = (c as f64).abs().ln();
    (c, exp_c, ln_abs)
}

pub fn str_function(a: String) -> (String, String) {
    // split by whitespace, parse each token to f64, compute exp and join back
    let parts: Vec<&str> = a.split_whitespace().collect();
    let mut out = String::new();
    for (i, p) in parts.iter().enumerate() {
        if let Ok(n) = p.parse::<f64>() {
            if i != 0 {
                out.push(' ');
            }
            out.push_str(&n.exp().to_string());
        }
    }
    (a, out)
}

pub fn vec_function(b: Vec<i32>) -> (Vec<i32>, Vec<f64>) {
    let mut res = Vec::with_capacity(b.len());
    for v in &b {
        res.push(((*v) as f64).abs().ln());
    }
    (b, res)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basics() {
        let a = "1 2 4 5 6".to_owned();
        let b = vec![1, 2, 4, 5];
        let c = 0;

        assert_eq!(nbr_function(c).0, 0);
        let (vb, vr) = vec_function(b.clone());
        assert_eq!(vb, vec![1, 2, 4, 5]);
        assert_eq!(vr.len(), 4);
        let (sa, so) = str_function(a.clone());
        assert_eq!(sa, a);
        assert!(so.len() > 0);
    }
}
