use misty_pw::{
    Generator, Language, SEPARATORS, SPECIAL,
    random::Random,
    wordlist::{UR_HASH, Wordlist},
};
use sha3::{Digest, Sha3_512};
use std::collections::{BTreeMap, BTreeSet};
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_misty-pw");
const WORDS: &str = include_str!("../wordlists/ur.txt");

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha3_512::digest(bytes))
}

fn check(args: &[&str], count: usize, min: usize, max: usize, report: bool) {
    let output = Command::new(BIN).args(args).output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = std::str::from_utf8(&output.stdout).unwrap();
    assert!(stdout.ends_with('\n'));
    let lines: Vec<_> = stdout.lines().collect();
    assert_eq!(lines.len(), count);
    let dictionary: BTreeSet<_> = WORDS.lines().collect();
    let alphabet = WORDS
        .chars()
        .filter(|&c| c != '\n')
        .collect::<BTreeSet<_>>();
    let separators = "0123456789!#%&/-.,;:_*";
    let special = "!#%&/-.,;:_*";
    let mut shortest = usize::MAX;
    for phrase in &lines {
        let chars: Vec<_> = phrase.chars().collect();
        let length = chars.len();
        assert!((min..=max).contains(&length));
        assert!(phrase.len() > length);
        shortest = shortest.min(length);
        let suffix = &chars[length - 3..];
        assert!(special.contains(suffix[0]));
        assert!(
            suffix[1].is_ascii_uppercase() && suffix[2].is_ascii_digit()
                || suffix[1].is_ascii_digit() && suffix[2].is_ascii_uppercase()
        );
        let stem: String = chars[..length - 3].iter().collect();
        // This independently checks membership and excludes all hidden
        // formatting, combining and directional controls.
        assert!(
            stem.chars()
                .all(|c| alphabet.contains(&c) || separators.contains(c))
        );
        let words: Vec<_> = stem.split(|c| separators.contains(c)).collect();
        if min >= 35 {
            assert!((5..=6).contains(&words.len()));
        }
        assert!(words.iter().all(|w| dictionary.contains(w)));
    }
    if !report {
        assert!(output.stderr.is_empty());
        return;
    }
    let stderr = std::str::from_utf8(&output.stderr).unwrap();
    assert!(stderr.ends_with('\n'));
    let mut summaries = stderr.lines();
    let summary = summaries.next().unwrap();
    assert!(summaries.next().is_none());
    let nominal_bits = (shortest as f64
        * ((alphabet.len() + 26 + 10 + special.len()) as f64).log2())
    .floor() as u32;
    let prefix = format!(
        "Strength (minimum per passphrase): character-space {nominal_bits} bits; recipe-aware "
    );
    let recipe = summary
        .strip_prefix(&prefix)
        .unwrap()
        .strip_suffix(" bits")
        .unwrap()
        .parse::<u32>()
        .unwrap();
    assert!(recipe > 0 && recipe <= nominal_bits);
}

#[test]
fn urdu_cli_options_and_utf8_stdout() {
    check(&["-u"], 1, 35, 52, false);
    check(&["--urdu", "-c"], 35, 35, 52, true);
    check(
        &["--urdu", "--count=100", "--max-length=35"],
        100,
        35,
        35,
        true,
    );
}

#[test]
fn urdu_verbose_and_explicit_single_count_reporting() {
    check(&["-u", "-v"], 1, 35, 52, true);
    check(&["--urdu", "--verbose"], 1, 35, 52, true);
    check(&["-u", "-c", "1"], 1, 35, 52, true);
    check(&["--urdu", "--count=1"], 1, 35, 52, true);
    check(&["-u", "-c", "5", "-v"], 5, 35, 52, true);
    check(&["--urdu", "--verbose", "--count"], 35, 35, 52, true);
    check(&["-u", "-c", "-v"], 35, 35, 52, true);
}

#[test]
fn unicode_scalar_length_boundaries() {
    for cap in [4, 5, 8, 12, 34, 35] {
        check(
            &["-u", "-m", &cap.to_string(), "-c", "4"],
            4,
            cap,
            cap,
            true,
        );
    }
    check(&["-u", "-m", "255", "-c", "4"], 4, 35, 255, true);
}

#[test]
fn conflicting_language_options_fail_before_output() {
    for args in [
        vec!["-e", "-u"],
        vec!["-u", "--english"],
        vec!["--urdu", "-u"],
        vec!["--english", "-e"],
        vec!["--urdu=true"],
        vec!["-u", "-m", "3"],
    ] {
        let output = Command::new(BIN).args(&args).output().unwrap();
        assert!(!output.status.success(), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
        assert!(!output.stderr.is_empty(), "{args:?}");
    }
}

#[test]
fn urdu_wordlist_integrity_and_alphabet_validation() {
    let mut changed = WORDS.as_bytes().to_vec();
    changed[0] ^= 1;
    assert!(Wordlist::verify(&changed, UR_HASH, Language::Urdu).is_err());
    // Known hash but invalid structure, mixed script, digits, or invisible
    // controls must still be rejected.
    for bad in [
        "اب\nاب\n",
        "ب\nاب\n",
        "اب\r\n",
        "اب",
        "\n",
        "اب1\n",
        "اب۱\n",
        "ab\n",
        "اب-ب\n",
        "ا ب\n",
        "ا\u{200d}ب\n",
        "ا\u{202e}ب\n",
        "ا\u{064e}ب\n",
        "ا\u{0670}ب\n",
        "\u{fe8d}ب\n",
        "ا\u{0640}ب\n",
    ] {
        assert!(
            Wordlist::verify(bad.as_bytes(), &hash(bad.as_bytes()), Language::Urdu).is_err(),
            "{bad:?}"
        );
    }
    assert!(Wordlist::verify(&[0xff, b'\n'], &hash(&[0xff, b'\n']), Language::Urdu).is_err());
    assert!(Wordlist::verify(WORDS.as_bytes(), UR_HASH, Language::Finnish).is_err());
}

#[test]
fn unicode_recipe_toy_matches_exact_tuple_count_and_character_space() {
    let bytes = "اب\nب\nبات\n".as_bytes();
    let words = Wordlist::verify(bytes, &hash(bytes), Language::Urdu).unwrap();
    let generator = Generator::new(&words, 9).unwrap();
    // In nine scalars only three words fit the preferred-count fallback.
    // 3 suffix + 2 separators leaves 4 letters, yielding exactly the three
    // permutations of the one 2-letter and two 1-letter words.
    let recipe_bits = ((3 * SEPARATORS.len().pow(2) * SPECIAL.len() * 36 * 10) as f64).log2();
    assert!((generator.recipe_bits() - recipe_bits).abs() < 1e-10);
    let mut observed = BTreeSet::new();
    for first in 300..303u128 {
        for second in 300..302u128 {
            let draws = [300, 300, 300, 300, first, 300, second, 300, 300];
            let bytes: Vec<_> = draws.into_iter().flat_map(u128::to_le_bytes).collect();
            let phrase = generator.generate(&mut Random(bytes.as_slice())).unwrap();
            assert_eq!(phrase.value.chars().count(), 9);
            assert_eq!(phrase.value.len(), 13);
            let stem: String = phrase.value.chars().take(6).collect();
            observed.insert(
                stem.split(|c: char| c.is_ascii())
                    .collect::<Vec<_>>()
                    .join(" "),
            );
            let expected = 9.0 * 51f64.log2(); // 3 stem letters + 26 upper + 10 digit + 12 special
            assert!((phrase.character_bits - expected).abs() < 1e-10);
        }
    }
    assert_eq!(
        observed,
        ["اب ب ب", "ب اب ب", "ب ب اب"]
            .into_iter()
            .map(String::from)
            .collect()
    );
}

#[test]
fn actual_urdu_recipe_matches_independent_length_convolution() {
    // Independently enumerate the distribution of word-tuple lengths.
    // Count each ordered tuple with replacement, and then apply the exact
    // default budget including suffix and all separators.
    let mut lengths = BTreeMap::new();
    for word in WORDS.lines() {
        *lengths.entry(word.chars().count()).or_insert(0u128) += 1;
    }
    let mut counts = BTreeMap::from([(0usize, 1u128)]);
    let mut min_bits = f64::INFINITY;
    for n in 1..=6 {
        let mut next = BTreeMap::new();
        for (total, count) in counts {
            for (&len, &multiplicity) in &lengths {
                *next.entry(total + len).or_insert(0u128) += count * multiplicity;
            }
        }
        counts = next;
        if n >= 5 {
            let tuples: u128 = counts
                .iter()
                .filter(|&(&length, _)| (35..=52).contains(&(length + n + 2)))
                .map(|(_, v)| v)
                .sum();
            min_bits = min_bits.min((tuples as f64).log2() + (n - 1) as f64 * 22f64.log2());
        }
    }
    let expected = min_bits + 2f64.log2() + (12f64 * 36.0 * 10.0).log2();
    let list = Wordlist::embedded(Language::Urdu).unwrap();
    let generator = Generator::new(&list, 52).unwrap();
    assert!((generator.recipe_bits() - expected).abs() < 1e-10);
}

#[test]
fn every_headword_has_source_attribution() {
    let mut rows = include_str!("../wordlists/URDU-SOURCES.tsv").lines();
    assert_eq!(
        rows.next().unwrap(),
        "headword\tpage_id\tlexical_categories\tentry_and_contributor_history_source"
    );
    let mut titles = Vec::new();
    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        assert_eq!(fields.len(), 4);
        assert!(fields[1].parse::<u64>().unwrap() > 0);
        assert!(!fields[2].is_empty());
        assert_eq!(
            fields[3],
            format!("https://en.wiktionary.org/?curid={}", fields[1])
        );
        titles.push(fields[0]);
    }
    assert_eq!(titles.len(), 6_124);
    assert!(titles.windows(2).all(|pair| pair[0] < pair[1]));
    let old_bytes = titles.join("\n") + "\n";
    assert_eq!(
        hash(old_bytes.as_bytes()),
        "773d84c8687bde5b263526914dbc09f5287d2c4c8dda6fde3ed3564db21e5d16a9c16f7235cd74bb28d811fa702eeb86533249541979a252e06a70b94c01a32b"
    );
    let original: BTreeSet<_> = titles.into_iter().collect();
    let mut additional = BTreeSet::new();
    let mut evidence = BTreeSet::new();
    let mut native = BTreeSet::new();
    let mut linked = BTreeSet::new();
    let mut lexical_pages = BTreeMap::<_, BTreeSet<_>>::new();
    let mut unvocalised = BTreeSet::new();
    let mut rows = include_str!("../wordlists/URDU-V2-SOURCES.tsv").lines();
    assert_eq!(
        rows.next().unwrap(),
        "headword\tsource\tpageid\trevision\ttitle\tsection\tevidence\ttable\tsource_spelling\turl"
    );
    for row in rows {
        assert!(evidence.insert(row), "duplicate evidence: {row}");
        let fields: Vec<_> = row.split('\t').collect();
        assert_eq!(fields.len(), 10);
        assert!(fields[2].parse::<u64>().unwrap() > 0);
        assert!(fields[3].parse::<u64>().unwrap() > 0);
        assert!(!fields[4].is_empty() && !fields[5].is_empty());
        let site = match fields[1] {
            "ur-wiktionary" => {
                assert_eq!(fields[0], fields[4]);
                assert_eq!(fields[6], "definition");
                assert_eq!(fields[7], "0");
                "ur.wiktionary.org"
            }
            "en-wiktionary" => {
                assert!(matches!(fields[6], "t" | "t+"));
                assert!(fields[7].parse::<u64>().unwrap() > 0);
                "en.wiktionary.org"
            }
            other => panic!("unexpected source: {other}"),
        };
        assert_eq!(
            fields[9],
            format!("https://{site}/w/index.php?oldid={}", fields[3])
        );
        assert_eq!(
            fields[8]
                .chars()
                .filter(|c| !matches!(c, '\u{064b}'..='\u{0652}'))
                .collect::<String>(),
            fields[0]
        );
        if fields[1] == "ur-wiktionary" {
            assert_eq!(fields[8], fields[0]);
            native.insert(fields[0]);
        } else if fields[0] != fields[8] {
            unvocalised.insert(fields[0]);
        }
        if fields[6] == "t+" {
            linked.insert(fields[0]);
        }
        lexical_pages
            .entry(fields[0])
            .or_default()
            .insert((fields[1], fields[2]));
        assert!(!original.contains(fields[0]));
        additional.insert(fields[0]);
    }
    assert!(!additional.is_empty());
    assert_eq!(
        original.union(&additional).copied().collect::<Vec<_>>(),
        WORDS.lines().collect::<Vec<_>>()
    );
    let mut literary = include_str!("../wordlists/URDU-LITERARY.tsv").lines();
    assert_eq!(
        literary.next().unwrap(),
        "headword\twork\tpageid\trevision\ttitle\toccurrences\turl"
    );
    let mut attestations = BTreeSet::new();
    let mut literary_words = BTreeSet::new();
    for row in literary {
        assert!(attestations.insert(row));
        let fields: Vec<_> = row.split('\t').collect();
        assert_eq!(fields.len(), 7);
        assert!(additional.contains(fields[0]));
        literary_words.insert(fields[0]);
        assert!(!fields[1].is_empty() && !fields[4].is_empty());
        assert!(fields[2].parse::<u64>().unwrap() > 0);
        assert!(fields[3].parse::<u64>().unwrap() > 0);
        assert!(fields[5].parse::<u64>().unwrap() > 0);
        assert_eq!(
            fields[6],
            format!("https://ur.wikisource.org/w/index.php?oldid={}", fields[3])
        );
    }
    assert!(!attestations.is_empty());
    assert!(additional.iter().all(|word| native.contains(word)
        || linked.contains(word)
        || literary_words.contains(word)
        || lexical_pages[word].len() >= 2));
    assert!(
        unvocalised
            .iter()
            .all(|word| native.contains(word) || literary_words.contains(word))
    );
}
