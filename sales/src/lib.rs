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
        // Find the product in the store and add it to the cart
        if let Some(product) = s.products.iter().find(|(name, _)| name == &ele) {
            self.items.push(product.clone());
        }
    }

    pub fn generate_receipt(&mut self) -> Vec<f32> {
        // Extract prices from items
        let mut prices: Vec<f32> = self.items.iter().map(|(_, price)| *price).collect();
        prices.sort_by(|a, b| a.partial_cmp(b).unwrap());

        // Apply the "buy 3, get 1 free" promotion using closures
        let apply_discount = |prices: Vec<f32>| -> Vec<f32> {
            let total_items = prices.len();
            let groups_of_three = total_items / 3;
            
            if groups_of_three == 0 {
                // No discount applies if less than 3 items
                return prices;
            }

            // Calculate total of all prices
            let total_original: f32 = prices.iter().sum();
            
            // For the "buy 3, get 1 free" promotion:
            // If you buy N groups of 3 items, you get the N cheapest items overall for free
            // The total savings equals the sum of the N cheapest items
            
            let mut total_savings = 0.0;
            for i in 0..groups_of_three {
                total_savings += prices[i]; // Add the i-th cheapest item
            }
            
            // Calculate the target total after discount
            let target_total = total_original - total_savings;
            
            // Calculate the discount factor to apply uniformly to all items
            let discount_factor = target_total / total_original;
            
            // Apply the discount factor to all prices and round to 2 decimal places
            prices.iter()
                .map(|&price| (price * discount_factor * 100.0).round() / 100.0)
                .collect()
        };

        // Apply the discount using the closure
        let discounted_prices = apply_discount(prices);
        
        // Sort the result for the receipt
        let mut receipt_prices = discounted_prices;
        receipt_prices.sort_by(|a, b| a.partial_cmp(b).unwrap());
        
        // Store in receipt field
        self.receipt = receipt_prices.clone();
        
        receipt_prices
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_promotion() {
        let store = Store::new(vec![
            (String::from("product A"), 1.23),
            (String::from("product B"), 23.1),
            (String::from("product C"), 3.12)]);

        let mut cart = Cart::new();
        cart.insert_item(&store, String::from("product A"));
        cart.insert_item(&store, String::from("product B"));
        cart.insert_item(&store, String::from("product C"));

        let receipt = cart.generate_receipt();
        let expected = vec![1.17, 2.98, 22.06];
        
        assert_eq!(receipt, expected);
        assert_eq!(cart.receipt, expected);
    }

    #[test]
    fn test_nine_items_promotion() {
        let store = Store::new(vec![
            (String::from("item1"), 1.23),
            (String::from("item2"), 23.1),
            (String::from("item3"), 3.12),
            (String::from("item4"), 9.75),
            (String::from("item5"), 1.75),
            (String::from("item6"), 23.75),
            (String::from("item7"), 2.75),
            (String::from("item8"), 1.64),
            (String::from("item9"), 15.23)]);

        let mut cart = Cart::new();
        for i in 1..=9 {
            cart.insert_item(&store, format!("item{}", i));
        }

        let receipt = cart.generate_receipt();
        let expected = vec![1.16, 1.55, 1.65, 2.6, 2.94, 9.2, 14.38, 21.8, 22.42];
        
        assert_eq!(receipt, expected);
    }

    #[test]
    fn test_no_promotion_less_than_three() {
        let store = Store::new(vec![
            (String::from("item1"), 5.0),
            (String::from("item2"), 10.0)]);

        let mut cart = Cart::new();
        cart.insert_item(&store, String::from("item1"));
        cart.insert_item(&store, String::from("item2"));

        let receipt = cart.generate_receipt();
        let expected = vec![5.0, 10.0];
        
        assert_eq!(receipt, expected);
    }
}
