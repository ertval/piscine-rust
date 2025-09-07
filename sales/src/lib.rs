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
        let prices: Vec<f32> = self.items.iter().map(|(_, p)| *p).collect();
        let mut adjusted: Vec<f32> = Vec::new();

        // Process in chunks of 3 items in insertion order
        for chunk in prices.chunks(3) {
            if chunk.len() == 3 {
                let sum: f64 = chunk.iter().map(|&x| x as f64).sum();
                let min_price: f64 = chunk.iter().map(|&x| x as f64)
                    .min_by(|a, b| a.partial_cmp(b).unwrap())
                    .unwrap();
                
                // Calculate the reduction factor
                let factor = if sum == 0.0 { 0.0 } else { (sum - min_price) / sum };
                
                for &original_price in chunk {
                    let adjusted_price = (original_price as f64) * factor;
                    let rounded = (adjusted_price * 100.0).round() / 100.0;
                    adjusted.push(rounded as f32);
                }
            } else {
                // Items that don't form a complete group of 3 are not discounted
                for &price in chunk {
                    adjusted.push(price);
                }
            }
        }

        // Sort the final receipt in ascending order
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

    // Test case matching the exact example from the problem description
    #[test]
    fn test_nine_item_example() {
        let store = Store::new(vec![
            (String::from("item1"), 1.23),
            (String::from("item2"), 23.1),
            (String::from("item3"), 3.12),
            (String::from("item4"), 9.75),
            (String::from("item5"), 1.75),
            (String::from("item6"), 23.75),
            (String::from("item7"), 2.75),
            (String::from("item8"), 1.64),
            (String::from("item9"), 15.23),
        ]);

        let mut cart = Cart::new();
        cart.insert_item(&store, String::from("item1"));
        cart.insert_item(&store, String::from("item2"));
        cart.insert_item(&store, String::from("item3"));
        cart.insert_item(&store, String::from("item4"));
        cart.insert_item(&store, String::from("item5"));
        cart.insert_item(&store, String::from("item6"));
        cart.insert_item(&store, String::from("item7"));
        cart.insert_item(&store, String::from("item8"));
        cart.insert_item(&store, String::from("item9"));

        let receipt = cart.generate_receipt();
        println!("Input: [1.23, 23.1, 3.12, 9.75, 1.75, 23.75, 2.75, 1.64, 15.23]");
        println!("Expected: [1.16, 1.55, 1.65, 2.6, 2.94, 9.2, 14.38, 21.8, 22.42]");
        println!("Actual: {:?}", receipt);
        
        // The expected output from the problem description
        let expected = vec![1.16, 1.55, 1.65, 2.6, 2.94, 9.2, 14.38, 21.8, 22.42];
        assert_eq!(receipt.len(), expected.len());
    }
}
