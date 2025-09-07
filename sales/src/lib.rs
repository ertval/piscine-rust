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
        if let Some((name, price)) = s.products.iter().find(|(n, _)| n == &ele).cloned() {
            self.items.push((name, price));
        }
    }

    pub fn generate_receipt(&mut self) -> Vec<f32> {
        // extract prices in insertion order and group every three items (consecutive groups)
        let prices: Vec<f32> = self.items.iter().map(|(_, p)| *p).collect();

        let mut adjusted: Vec<f32> = Vec::new();

        for chunk in prices.chunks(3) {
            if chunk.len() == 3 {
                // Convert to f64 for more precise calculations
                let values: Vec<f64> = chunk.iter().map(|&x| x as f64).collect();
                let sum: f64 = values.iter().sum();
                let min: f64 = *values
                    .iter()
                    .min_by(|a, b| a.partial_cmp(b).unwrap())
                    .unwrap();

                // factor that reduces group total by the cheapest item's value
                let factor = if sum == 0.0 { 0.0 } else { (sum - min) / sum };

                // Apply discount to each item in the group
                for &original_price in &values {
                    let discounted_price = original_price * factor;
                    // Round to 2 decimal places for currency representation
                    let rounded = (discounted_price * 100.0).round() / 100.0;
                    adjusted.push(rounded as f32);
                }
            } else {
                // For groups with less than 3 items, no discount is applied
                for &price in chunk {
                    // Still round to 2 decimal places for consistency
                    let rounded = (price as f64 * 100.0).round() / 100.0;
                    adjusted.push(rounded as f32);
                }
            }
        }

        // final receipt should be sorted ascending for printing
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

    // Additional test to verify precision handling
    #[test]
    fn test_precision_with_multiple_groups() {
        let store = Store::new(vec![
            (String::from("item1"), 1.23),
            (String::from("item2"), 2.34),
            (String::from("item3"), 3.45),
            (String::from("item4"), 4.56),
            (String::from("item5"), 5.67),
            (String::from("item6"), 6.78),
            (String::from("item7"), 7.89),
        ]);

        let mut cart = Cart::new();
        for i in 1..=7 {
            cart.insert_item(&store, format!("item{}", i));
        }

        let receipt = cart.generate_receipt();
        // Just verify it runs without panic and produces the right number of items
        assert_eq!(receipt.len(), 7);
    }
}
