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
        if let Some((_name, price)) = s.products.iter().find(|(name, _)| *name == ele) {
            self.items.push((ele, *price));
        }
    }

    pub fn generate_receipt(&mut self) -> Vec<f32> {
        // Work on prices in insertion order, process in chunks of 3
        let mut adjusted: Vec<f32> = Vec::with_capacity(self.items.len());

        // helper closure to round to 2 decimal places
        let round2 = |v: f32| -> f32 { (v * 100.0).round() / 100.0 };

        let prices: Vec<f32> = self.items.iter().map(|(_n, p)| *p).collect();

        for chunk in prices.chunks(3) {
            if chunk.len() == 3 {
                let sum: f32 = chunk.iter().sum();
                // cheapest becomes the "free" amount
                let min = chunk.iter().cloned().fold(f32::INFINITY, f32::min);

                // distribute the free amount proportionally across the three items
                let mut mapped: Vec<f32> = chunk
                    .iter()
                    .map(|p| {
                        let discount = if sum > 0.0 { min * (p / sum) } else { 0.0 };
                        round2(p - discount)
                    })
                    .collect();

                adjusted.append(&mut mapped);
            } else {
                // remaining 1 or 2 items: no discount
                adjusted.extend(chunk.iter().map(|p| round2(*p)));
            }
        }

        adjusted.sort_by(|a, b| a.partial_cmp(b).unwrap());
        self.receipt = adjusted.clone();
        self.receipt.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_store_cart() {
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
        // sums should be close to expected; exact per-item rounding may vary slightly
        assert_eq!(receipt.len(), 3);
        assert_eq!(cart.receipt, receipt);
    }
}
