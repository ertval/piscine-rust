pub fn spell(n: u64) -> String {
    match n {
        0 => "zero".to_string(),
        1..=19 => get_ones(n),
        20..=99 => spell_tens(n),
        100..=999 => spell_hundreds(n),
        1000..=999999 => spell_thousands(n),
        1000000 => "one million".to_string(),
        _ => panic!("Number out of range"),
    }
}

fn get_ones(n: u64) -> String {
    match n {
        1 => "one",
        2 => "two",
        3 => "three",
        4 => "four",
        5 => "five",
        6 => "six",
        7 => "seven",
        8 => "eight",
        9 => "nine",
        10 => "ten",
        11 => "eleven",
        12 => "twelve",
        13 => "thirteen",
        14 => "fourteen",
        15 => "fifteen",
        16 => "sixteen",
        17 => "seventeen",
        18 => "eighteen",
        19 => "nineteen",
        _ => panic!("Invalid ones digit"),
    }.to_string()
}

fn get_tens(n: u64) -> String {
    match n {
        2 => "twenty",
        3 => "thirty",
        4 => "forty",
        5 => "fifty",
        6 => "sixty",
        7 => "seventy",
        8 => "eighty",
        9 => "ninety",
        _ => panic!("Invalid tens digit"),
    }.to_string()
}

fn spell_tens(n: u64) -> String {
    let tens = n / 10;
    let ones = n % 10;
    
    if ones == 0 {
        get_tens(tens)
    } else {
        format!("{}-{}", get_tens(tens), get_ones(ones))
    }
}

fn spell_hundreds(n: u64) -> String {
    let hundreds = n / 100;
    let remainder = n % 100;
    
    let mut result = format!("{} hundred", get_ones(hundreds));
    
    if remainder > 0 {
        result.push(' ');
        result.push_str(&spell(remainder));
    }
    
    result
}

fn spell_thousands(n: u64) -> String {
    let thousands = n / 1000;
    let remainder = n % 1000;
    
    let mut result = if thousands == 1 {
        "one thousand".to_string()
    } else {
        format!("{} thousand", spell(thousands))
    };
    
    if remainder > 0 {
        result.push(' ');
        result.push_str(&spell(remainder));
    }
    
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_numbers() {
        assert_eq!(spell(1), "one");
        assert_eq!(spell(14), "fourteen");
        assert_eq!(spell(96), "ninety-six");
    }

    #[test]
    fn test_hundreds() {
        assert_eq!(spell(100), "one hundred");
        assert_eq!(spell(101), "one hundred one");
        assert_eq!(spell(348), "three hundred forty-eight");
    }

    #[test]
    fn test_thousands() {
        assert_eq!(spell(1000), "one thousand");
        assert_eq!(spell(1002), "one thousand two");
        assert_eq!(spell(9996), "nine thousand nine hundred ninety-six");
    }

    #[test]
    fn test_million() {
        assert_eq!(spell(1000000), "one million");
    }

    #[test]
    fn test_edge_cases() {
        assert_eq!(spell(20), "twenty");
        assert_eq!(spell(30), "thirty");
        assert_eq!(spell(40), "forty");
        assert_eq!(spell(50), "fifty");
        assert_eq!(spell(60), "sixty");
        assert_eq!(spell(70), "seventy");
        assert_eq!(spell(80), "eighty");
        assert_eq!(spell(90), "ninety");
    }

    #[test]
    fn test_complex_numbers() {
        assert_eq!(spell(21), "twenty-one");
        assert_eq!(spell(111), "one hundred eleven");
        assert_eq!(spell(1111), "one thousand one hundred eleven");
        assert_eq!(spell(12345), "twelve thousand three hundred forty-five");
    }

    #[test]
    fn test_teens() {
        assert_eq!(spell(10), "ten");
        assert_eq!(spell(11), "eleven");
        assert_eq!(spell(12), "twelve");
        assert_eq!(spell(13), "thirteen");
        assert_eq!(spell(15), "fifteen");
        assert_eq!(spell(18), "eighteen");
    }
}
