use expected_variable::*;

fn main() {
    println!("Testing BenedictCumberbatch vs BeneficialCucumbersnatch");
    let result = expected_variable("BenedictCumberbatch", "BeneficialCucumbersnatch");
    println!("Result: {:?}", result);
    
    // Let's also test the lengths
    let s1 = "BenedictCumberbatch";
    let s2 = "BeneficialCucumbersnatch";
    println!("Length of '{}': {}", s1, s1.len());
    println!("Length of '{}': {}", s2, s2.len());
}
