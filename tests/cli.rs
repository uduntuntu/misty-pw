use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_misty-pw");
const SPECIAL: &[u8] = b"!#%&/-.,;:_*";
const SEP: &[u8] = b"0123456789!#%&/-.,;:_*";

fn check(args: &[&str], english: bool, count: usize, min: usize, max: usize, report: bool) {
    let result = Command::new(BIN).args(args).output().unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let stdout = std::str::from_utf8(&result.stdout).unwrap();
    assert!(stdout.ends_with('\n'));
    let lines: Vec<_> = stdout.lines().collect();
    assert_eq!(lines.len(), count);
    let list = if english {
        include_str!("../wordlists/en.txt")
    } else {
        include_str!("../wordlists/fi.txt")
    };
    let dictionary: Vec<_> = list.lines().collect();
    let mut shortest = usize::MAX;
    for phrase in &lines {
        assert!(phrase.is_ascii());
        assert!((min..=max).contains(&phrase.len()));
        shortest = shortest.min(phrase.len());
        let suffix = &phrase.as_bytes()[phrase.len() - 3..];
        assert!(SPECIAL.contains(&suffix[0]));
        assert!(
            suffix[1].is_ascii_uppercase() && suffix[2].is_ascii_digit()
                || suffix[1].is_ascii_digit() && suffix[2].is_ascii_uppercase()
        );
        let stem = &phrase[..phrase.len() - 3];
        assert!(
            stem.bytes()
                .all(|b| b.is_ascii_lowercase() || SEP.contains(&b))
        );
        let words: Vec<_> = stem.split(|c: char| !c.is_ascii_lowercase()).collect();
        if min >= 35 {
            assert!(if english {
                (4..=6).contains(&words.len())
            } else {
                words.len() == 3
            });
        }
        assert!(words.iter().all(|w| dictionary.binary_search(w).is_ok()));
    }
    if !report {
        assert!(result.stderr.is_empty());
        return;
    }
    let stderr = std::str::from_utf8(&result.stderr).unwrap();
    assert!(stderr.ends_with('\n'));
    let mut summaries = stderr.lines();
    let summary = summaries.next().unwrap();
    assert!(summaries.next().is_none());
    let expected_character_bits = (shortest as f64 * 74f64.log2()).floor() as u32;
    let prefix = format!(
        "Strength (minimum per passphrase): character-space {expected_character_bits} bits; recipe-aware "
    );
    let bits = summary
        .strip_prefix(&prefix)
        .unwrap()
        .strip_suffix(" bits")
        .unwrap()
        .parse::<u32>()
        .unwrap();
    assert!(bits > 0 && bits <= expected_character_bits);
}

#[test]
fn default_finnish_and_english() {
    check(&[], false, 1, 35, 52, false);
    check(&["-e"], true, 1, 35, 52, false);
}

#[test]
fn all_count_forms_and_maximum() {
    check(&["-c"], false, 35, 35, 52, true);
    check(&["--english", "--count"], true, 35, 35, 52, true);
    check(&["-c", "100"], false, 100, 35, 52, true);
    check(&["--count=2", "--english"], true, 2, 35, 52, true);
}

#[test]
fn verbose_and_explicit_single_count_reporting() {
    for (language, english) in [([].as_slice(), false), (&["-e"], true)] {
        for (options, count) in [
            (["-v"].as_slice(), 1),
            (&["--verbose"], 1),
            (&["-c", "1"], 1),
            (&["--count=1"], 1),
            (&["-c", "5", "-v"], 5),
            (&["--verbose", "--count"], 35),
            (&["-c", "-v"], 35),
        ] {
            let args: Vec<_> = language.iter().chain(options).copied().collect();
            check(&args, english, count, 35, 52, true);
        }
    }
}

#[test]
fn length_caps_and_both_cli_spellings() {
    check(&["-m", "35", "-c", "3"], false, 3, 35, 35, true);
    check(
        &["--max-length=35", "--english", "--count=3"],
        true,
        3,
        35,
        35,
        true,
    );
    check(&["-e", "-m", "12", "-c", "3"], true, 3, 12, 12, true);
    check(&["-m", "8", "-c", "3"], false, 3, 8, 8, true);
    check(&["-e", "-m", "4"], true, 1, 4, 4, false);
    check(&["-e", "-m", "4", "-v"], true, 1, 4, 4, true);
    check(&["-m", "255", "-c", "2"], false, 2, 35, 255, true);
    check(&["-e", "-m", "255", "-c", "2"], true, 2, 35, 255, true);
}

#[test]
fn malformed_options_fail_with_stderr_only() {
    for args in [
        vec!["-m"],
        vec!["-m", "0"],
        vec!["-m", "3"],
        vec!["-m", "256"],
        vec!["-m", "-1"],
        vec!["-c", "0"],
        vec!["-c", "101"],
        vec!["-c", "256"],
        vec!["-c", "abc"],
        vec!["--count="],
        vec!["--unknown"],
        vec!["-e", "-e"],
        vec!["-vv"],
        vec!["--verbose=true"],
        vec!["-v", "--verbose"],
        vec!["-v", "-c", "0"],
        vec!["-v", "-m", "3"],
    ] {
        let result = Command::new(BIN).args(&args).output().unwrap();
        assert!(!result.status.success(), "{args:?}");
        assert!(result.stdout.is_empty(), "{args:?}");
        assert!(!result.stderr.is_empty(), "{args:?}");
        assert!(
            !String::from_utf8_lossy(&result.stderr).contains("Strength (minimum per passphrase)"),
            "{args:?}"
        );
    }
}

#[test]
fn failed_stdout_delivery_does_not_report_strength() {
    // Close the reader before starting the process, so flushing stdout
    // fails regardless of scheduling. Works with native OS pipes.
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let result = Command::new(BIN)
        .args(["-v"])
        .stdout(std::process::Stdio::from(writer))
        .output()
        .unwrap();
    assert!(!result.status.success());
    let diagnostic = std::str::from_utf8(&result.stderr).unwrap();
    assert!(diagnostic.starts_with("misty-pw: "));
    assert!(!diagnostic.contains("Strength (minimum per passphrase)"));
}
