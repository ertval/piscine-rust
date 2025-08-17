use is_anagram::is_anagram;

fn main() {
    let s1 = "listen";
    let s2 = "silent";

    if is_anagram(s1, s2) {
        println!("{} and {} are anagrams!", s1, s2);
    } else {
        println!("{} and {} are not anagrams.", s1, s2);
    }

    let s3 = "Listen";
    let s4 = "silent";

    if is_anagram(s3, s4) {
        println!("{} and {} are anagrams!", s3, s4);
    } else {
        println!("{} and {} are not anagrams.", s3, s4);
    }
}