# Misty-pw

Misty-pw generates passphrases in Finnish, English and Urdu on Linux
(x86-64 and ARM64) and Windows (x64, Windows 10 or later).

## Installation

Download the archive for your operating system and processor from
[GitHub Releases](https://github.com/uduntuntu/misty-pw/releases).
Extract the archive and open a terminal in the extracted directory.
Run `./misty-pw --help` on Linux or `.\misty-pw.exe --help` in PowerShell.

## Usage

Run `misty-pw` without arguments to generate one Finnish passphrase.
The examples below assume the executable is on your PATH.

```sh
misty-pw --english --count 5
misty-pw --urdu --verbose
```

- Finnish by default; `-e/--english` or `-u/--urdu` selects another language.
  Language options are mutually exclusive.
- `-m/--max-length <u8>`: upper length limit, default 52. Default minimum is
  35. Below 35, the generator tries the requested length, reducing the word
  count or length only if necessary to find a valid phrase. A word and the
  postfix must fit.
- `-c/--count [<u8>]`: one by default, 35 without a value, or 1–100 with a
  value.
- `-v/--verbose`: report the strength summary on stderr.

Length means Unicode scalar values (`str::chars().count()`), including ASCII
separators and the three-character postfix. It is not UTF-8 byte length,
grapheme-cluster count or terminal column width. Urdu words have no letter
case. They are emitted in logical Unicode order, without inserting any
directional formatting characters or reversing words. The terminal or text
editor is responsible for font shaping and bidirectional rendering; visual
ordering of mixed Urdu/ASCII characters can differ from stored order. Copy the
logical text rather than retyping according to its visual positions.

The generator uses three Finnish words, four to six English words or five to
six Urdu words, subject to the length budget. All retain ASCII inter-word
separators and the original postfix (special character, then uppercase Latin
letter and digit in randomly selected order). Linux uses `/dev/random`; the
Windows build uses the native OS cryptographic RNG through `getrandom`. The
release binaries need no separately installed Rust runtime or wordlist, and
the Windows executable relies only on Windows system DLLs.

During generation, stdout contains only passphrases, one per line. A strength
summary is written to stderr when verbose or count is explicitly requested
(including count 1). Combining both options produces one summary. It is
emitted after successful generation and flushing stdout.

The summary reports the weakest nominal character-space estimate in the batch
and the worst-case recipe min-entropy. Character-space uses the actual
distinct letters in the selected dictionary plus the disjoint ASCII uppercase,
digit and special alphabets. It is a nominal uniform-character model, not the
actual strength of a passphrase. Recipe strength counts the ordered word
tuples that satisfy the length budget, the independently drawn inter-word
separators and the actual postfix probabilities, including the uniformly drawn
feasible word count. It assumes the attacker knows the selected dictionary,
language, length cap and algorithm, and that exact logical Unicode strings are
preserved by the password consumer. The figures do not model normalization,
transliteration, truncation or visual-confusable handling by another system.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for development setup, build
instructions, testing and contribution guidelines.

## Licensing

The original Misty-pw source code is distributed under the [MIT
License](LICENSE).

Embedded dictionaries retain their respective licences. See [Wordlist
attribution](wordlists/ATTRIBUTION.md) for provenance, modifications and
redistribution conditions.

The commissioned avatar, application icon and associated visual branding are
excluded from the MIT License. No permission is granted to use these assets
in derivative products or to imply endorsement by Utu Hopiavuori.

## Acknowledgements

My sincere thanks to Hanna Sproul, who created my avatar during a
single Twitch stream on 29 January 2021. Her artwork has represented
me and my work ever since.
