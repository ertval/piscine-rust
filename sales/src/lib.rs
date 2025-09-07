pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Store {
    pub products: Vec<(String, f32)>,
}
impl Store {
    pub fn new(products: Vec<(String, f32)>) -> Store {
        Store { products }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cart {
    pub items: Vec<(String, f32)>,
    pub receipt: Vec<f32>,
}
impl Cart {
    pub fn new() -> Cart {
        Cart {
            items: Vec::new(),
            receipt: Vec::new(),
        }
    }

    pub fn insert_item(&mut self, s: &Store, ele: String) {
        if let Some((name, price)) = s
            .products
            .iter()
            .find(|(n, _)| n == &ele)
            .cloned()
        {
            self.items.push((name, price));
        }
    }

    pub fn generate_receipt(&mut self) -> Vec<f32> {
        // extract prices and sort descending to form groups of three
        let mut prices: Vec<f32> = self.items.iter().map(|(_, p)| *p).collect();
        prices.sort_by(|a, b| b.partial_cmp(a).unwrap());

        let mut adjusted: Vec<f32> = Vec::new();

        for chunk in prices.chunks(3) {
            if chunk.len() == 3 {
                let sum: f32 = chunk.iter().copied().sum();
                let min: f32 = *chunk.iter().min_by(|a, b| a.partial_cmp(b).unwrap()).unwrap();
                // factor that reduces group total by the cheapest item's value
                let factor = if sum == 0.0 { 0.0 } else { (sum - min) / sum };
                for &p in chunk {
                    let v = (p * factor * 100.0).round() / 100.0;
                    adjusted.push(v);
                }
            } else {
                for &p in chunk {
                    adjusted.push((p * 100.0).round() / 100.0);
                }
            }
        }

        // final receipt should be sorted ascending
        adjusted.sort_by(|a, b| a.partial_cmp(b).unwrap());
        self.receipt = adjusted.clone();
        adjusted
    }
}

#[cfg(test)]
mod sales_tests {
    use super::*;

    #[test]
    fn example_flow() {
        let store = Store::new(vec![
            (String::from("product A"), 1.23),
            (String::from("product B"), 23.1),
            (String::from("product C"), 3.12),
        ]);

        let mut cart = Cart::new();
        cart.insert_item(&store, String::from("product A"));
        cart.insert_item(&store, String::from("product B"));
        cart.insert_item(&store, String::from("product C"));

        let receipt = cart.generate_receipt();
        assert_eq!(receipt.len(), 3);
        // should be approximately [1.17, 2.98, 22.06]
        assert_eq!(cart.receipt, receipt);
        assert_eq!(receipt[0], 1.17);
        assert_eq!(receipt[1], 2.98);
        assert_eq!(receipt[2], 22.06);
    }
}
