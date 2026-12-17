# Misty-pw

Standalone passphrase generator for Linux x86-64 and Windows x64 (Windows 10 or later).

- Finnish by default; `-e/--english` or `-u/--urdu` selects another language. Language options are mutually exclusive.
- `-m/--max-length <u8>`: upper length limit, default 52. Default minimum is 35.
  Below 35, the generator tries the requested length, reducing the word count
  or length only if necessary to find a valid phrase. A word and the postfix
  must fit.
- `-c/--count [<u8>]`: one by default, 35 without a value, or 1–100 with a value.

Length means Unicode scalar values (`str::chars().count()`), including ASCII
separators and the three-character postfix. It is not UTF-8 byte length,
grapheme-cluster count or terminal column width. Urdu words have no letter
case. They are emitted in logical Unicode order, without inserting any
directional formatting characters or reversing words. The terminal or text
editor is responsible for font shaping and bidirectional rendering; visual
ordering of mixed Urdu/ASCII characters can differ from stored order. Copy
the logical text rather than retyping according to its visual positions.

The generator uses three Finnish words, four to six English words or five to
six Urdu words, subject to the length budget. All retain ASCII inter-word
separators and the original postfix (special character, then uppercase
Latin letter and digit in randomly selected order). Linux uses `/dev/random`;
the Windows build uses the native OS cryptographic RNG through `getrandom`.
The release binaries need no separately installed Rust runtime or wordlist,
and the Windows executable relies only on Windows system DLLs.

The final line reports the weakest nominal character-space estimate in the
batch and the worst-case recipe min-entropy. Character-space uses the actual
distinct letters in the selected dictionary plus the disjoint ASCII uppercase,
digit and special alphabets. It is a nominal uniform-character model, not the
actual strength of a passphrase. Recipe strength counts the ordered word tuples
that satisfy the length budget, the independently drawn inter-word separators
and the actual postfix probabilities, including the uniformly drawn feasible
word count. It assumes the attacker knows the selected dictionary, language,
length cap and algorithm, and that exact logical Unicode strings are preserved
by the password consumer. The figures do not model normalization,
transliteration, truncation or visual-confusable handling by another system.

Wordlists and separate licences: [wordlists/ATTRIBUTION.md](wordlists/ATTRIBUTION.md).
Build and run native tests with `cargo test --locked` and
`cargo build --locked --release`.
