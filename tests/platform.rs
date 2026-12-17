use misty_pw::{Generator, Language, random, wordlist::Wordlist};

#[test]
#[cfg(any(target_os = "linux", windows))]
fn native_random_source_generates_valid_passphrase() {
    // Executes the compiled platform backend, rather than a mock.
    // Linux opens /dev/random; Windows uses the OS CSPRNG through getrandom.
    let mut rng = random::system().unwrap();
    let list = Wordlist::embedded(Language::Urdu).unwrap();
    let generator = Generator::new(&list, 35).unwrap();
    for _ in 0..4 {
        let phrase = generator.generate(&mut rng).unwrap();
        assert_eq!(phrase.value.chars().count(), 35);
        assert!(phrase.recipe_bits > 0.0);
    }
}
