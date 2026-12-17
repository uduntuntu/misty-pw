# Wordlist attribution

## Finnish — Nykysuomen sanalista

Nykysuomen sanalista. Kotimaisten kielten keskus (Institute for the Languages of Finland).
Updated 30 April 2024; accessed 15 December 2026.
Source: https://kaino.kotus.fi/lataa/nykysuomensanalista2024.txt
Catalogue and attribution instructions:
https://kotus.fi/sanakirjat/kielitoimiston-sanakirja/nykysuomen-sana-aineistot/nykysuomen-sanalista/

Licence: [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
The HTTP Last-Modified header for the downloaded file was 15 May 2024;
the update date above is the date stated by Kotus.

Modifications: extract the first TSV column (headwords), omit the header
and all entries not consisting solely of ASCII lowercase letters a–z,
sort lexicographically, deduplicate homonyms, and write one headword per
LF-terminated line. No transliteration or spelling changes.
104,743 source rows; 76,948 accepted rows; 76,520 unique headwords.

## English — Princeton WordNet 3.1

WordNet 3.1. Copyright 2011 by Princeton University. All rights reserved.
Source: https://wordnetcode.princeton.edu/wn3.1.dict.tar.gz
Accessed 15 December 2026.
See the upstream 3.1 licence in LICENSE-WordNet.txt and the project
licence page at https://wordnet.princeton.edu/license-and-commercial-use.

Modifications: extract the lemma column from index.noun, index.verb,
index.adj and index.adv (excluding the licence headers), retain only
single headwords of ASCII lowercase letters a–z, sort and deduplicate
across parts of speech, then write one headword per LF-terminated line.
No transliteration or spelling changes. 155,467 source index entries;
85,191 accepted entries; 77,568 unique headwords.

## Urdu — English Wiktionary (original PoC v1)

Source: English Wiktionary contributors, accessed 16 December 2026.
The list is a filtered collection of entry titles (dictionary headwords)
obtained directly from the public MediaWiki API at
https://en.wiktionary.org/w/api.php. No CLE, Urduhack, Kaikki-derived
third-party data, or other dictionary corpus was copied.

Source categories, each with a link to the original entries and their histories:

- https://en.wiktionary.org/wiki/Category:Urdu_nouns
- https://en.wiktionary.org/wiki/Category:Urdu_adjectives
- https://en.wiktionary.org/wiki/Category:Urdu_verbs
- https://en.wiktionary.org/wiki/Category:Urdu_adverbs
- https://en.wiktionary.org/wiki/Category:Urdu_pronouns
- https://en.wiktionary.org/wiki/Category:Urdu_conjunctions
- https://en.wiktionary.org/wiki/Category:Urdu_interjections
- https://en.wiktionary.org/wiki/Category:Urdu_determiners
- https://en.wiktionary.org/wiki/Category:Urdu_numerals
- https://en.wiktionary.org/wiki/Category:Urdu_particles
- https://en.wiktionary.org/wiki/Category:Urdu_postpositions
- https://en.wiktionary.org/wiki/Category:Urdu_prepositions

The Wikimedia Terms of Use describe licensing and attribution by entry URL:
https://foundation.wikimedia.org/wiki/Policy:Terms_of_Use (section 7).
English Wiktionary distributes original entry text under CC BY-SA 4.0
and GFDL; this adaptation uses the CC BY-SA 4.0 route, not GFDL.
See https://en.wiktionary.org/wiki/Wiktionary:Copyrights and
https://creativecommons.org/licenses/by-sa/4.0/legalcode.en.

**Licence for ur.txt and URDU-SOURCES.tsv: CC BY-SA 4.0.**
The original v1 extraction and digest below are historical; see v2 below.
See LICENSE-CC-BY-SA-4.0.txt. Commercial redistribution is permitted
subject to attribution, ShareAlike, and the other licence conditions,
including applicable database rights. This licence applies to the
Urdu dataset and its adaptations; the Rust code, Finnish and English
datasets are separate works with their respective licences. Distribute
this attribution and licence with copies of the Urdu dataset, including
the embedded copy in the binary. Individual entry contributor history
is accessible from each original page URL in URDU-SOURCES.tsv.

Extraction on 16 December 2026: query action=query, list=categorymembers,
cmtitle=Category:Urdu <part-of-speech>, cmtype=page, cmnamespace=0,
cmlimit=500, format=json, formatversion=2, maxlag=5, following every
continuation until exhausted. Sequential requests used a descriptive
User-Agent identifying the project. Only title, pageid and lexical
category were retained. No definitions, third-party excerpts, images,
audio or examples were collected into the wordlist.

Filter titles to 1–255 Unicode scalar values already in NFC, limited to
U+0621–063A, U+0641–064A, U+0679, U+067E, U+0686, U+0688, U+0691,
U+0698, U+06A9, U+06AF, U+06BA, U+06BE, U+06C1–06C3, U+06CC,
U+06D2 and U+06D3. Exclude all other characters, including combining
marks, spaces, digits, tatweel, format controls, joiners and presentation
forms. Preserve titles verbatim rather than transliterate or alter
spelling. Sort by Unicode code point order, deduplicate titles across
categories and emit UTF-8 with one headword per LF-terminated line.

7,886 category memberships; 6,757 accepted memberships; 6,124 unique
headwords; 47 observed distinct word letters; longest headword 13
Unicode scalar values. The list includes ordinary and unusual
headwords without using frequency as a filter. Individual meanings
were not manually reviewed. URDU-SOURCES.tsv supplies the corresponding
original page ID, lexical categories and page URL for every headword.

All three lists are embedded byte for byte and verified at process
startup. Their fixed SHA3-512 fingerprints are in WORDLISTS.sha3-512
and src/wordlist.rs.

SHA3-512 of the original v1 Urdu list:
773d84c8687bde5b263526914dbc09f5287d2c4c8dda6fde3ed3564db21e5d16a9c16f7235cd74bb28d811fa702eeb86533249541979a252e06a70b94c01a32b

## Urdu — PoC v2 (16 December 2026)

The original 6,124 headwords and their attribution are retained unchanged
as a subset. This expansion adds 789 headwords (6,913 total);
713 new headwords are attested as exact tokens in selected
historical Urdu literary texts. Sources: English Wiktionary translation
entries, native Urdu Wiktionary defined headwords, and Urdu Wikisource
historical texts as a corroborating concordance. All are credited by
exact source revision; no definitions or text passages are redistributed.
See [URDU-V2-RESEARCH.md](URDU-V2-RESEARCH.md) for licences, source selection,
exclusions, extraction, limitations, and research evidence.

**Licence for the combined ur.txt, URDU-SOURCES.tsv,
URDU-V2-SOURCES.tsv and URDU-LITERARY.tsv: CC BY-SA 4.0.**
Retain this attribution and licence, including for embedded binary copies.
URDU-V2-SOURCES.tsv lists lexical evidence for each new headword;
URDU-LITERARY.tsv gives exact historical-token attestations when present.
Neither table is embedded in the binary.

The combined list has 47 observed word letters
and a longest headword of 13 scalar values.
SHA3-512 of the combined Urdu list (also in the runtime constant
and WORDLISTS.sha3-512):

bc0a66a7979bf6a9d0e5b09c6bd106e046a1fc8192a4e0c885128e2ec0d17f5d08c5c9d04bd0c060c1d26701edecdb6f4dc482fd37f49325b5a23fca5eb93c2d
