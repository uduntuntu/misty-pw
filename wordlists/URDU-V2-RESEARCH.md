# Urdu vocabulary PoC v2 — research record

Research and implementation: ChatGPT (Rust-fighter Han Solo), 16 December 2026.
Specification and technical review: Rust-master Yoda. Utu retains release
and acceptance authority.

## Scope and licence

Expand the v1 list without changing the generation recipe, platform randomness,
CLI, encoding, length rules or Finnish/English datasets. Do not rank Urdu words
by frequency. Include words with identifiable meanings and a documented lexical
source; historical tokens by themselves do not establish meanings. The
original v1 list is retained exactly as a subset, including its original
attribution table.

The Urdu list and both new provenance tables are distributed under **CC BY-SA
4.0**, with the original licence text and individual attribution references.
Commercial redistribution is permitted under the licence's conditions; retain
the licence, attribution, change notice, and ShareAlike for adaptations of this
data. Do not distribute the binary with the data stripped of the accompanying
licence/attribution. Source code is separately 0BSD. This is a source-specific
licensing assessment, not a guarantee about every jurisdiction or undisclosed
third-party content. No Pakistani government database or restricted access
was used.

## Sources actually used

- **English Wiktionary**, contributors. Original English entries' translation
  tables, accessed through the public MediaWiki API on 16 December 2026:
  https://en.wiktionary.org/wiki/Category:Terms_with_Urdu_translations.
  Category scan and a targeted semantic search (rural/agricultural tools,
  traditional crafts, literature, architecture, natural history, music and
  specialist terms). Source attribution points to the exact page revision.
  The topical query list consists of independently chosen English prompts,
  not a copied glossary.
- **Urdu Wiktionary**, contributors. Native headword entries with an explicit
  Urdu section and lexical definition, not the mass English-to-Urdu automated
  import. Official articles dump:
  https://dumps.wikimedia.org/urwiktionary/latest/urwiktionary-latest-pages-articles.xml.bz2
  (HTTP Last-Modified 1 December 2026 23:20:53 GMT).
- **Urdu Wikisource**, contributors. Historical text concordance only:
  https://dumps.wikimedia.org/urwikisource/latest/urwikisource-latest-pages-articles.xml.bz2
  (HTTP Last-Modified 1 December 2026 23:45:52 GMT).
  Historical literary works selected: Mir Amman Dehlavi's
  [Bagh-o-Bahar](https://ur.wikisource.org/wiki/باغ_و_بہار)
  (early nineteenth century, four dervishes' tales);
  Muhammad Husain Azad's [Ab-e-Hayat](https://ur.wikisource.org/wiki/آب_حیات)
  (late nineteenth century, literary history); Rajab Ali Beg Surur's
  [Fasana-e-Ajaib](https://ur.wikisource.org/wiki/فسانۂ_عجائب)
  (nineteenth-century fantastical tale); and Mirza Ghalib's
  [Diwan-e-Ghalib](https://ur.wikisource.org/wiki/دیوان_غالب)
  (nineteenth-century ghazals). Original authors died by 1910; the original
  texts are historical public-domain material in the U.S. and ordinary
  life-plus-70 jurisdictions. Modern editorial introductions are excluded;
  no passages of the transcribed works are supplied. Treat Wikimedia
  contributions conservatively as CC BY-SA 4.0. Exact pages and revisions
  selected are in research/LITERARY-PAGES.tsv.
  Bibliographic cross-checks: Encyclopaedia Iranica's
  [Muhammad Husain Azad](https://www.iranicaonline.org/articles/azad-mohammad-hosayn-scholar-and-writer-in-urdu-and-persian-born-about-1834-in-delhi/)
  and Rekhta's [Fasana-e-Ajaib catalogue](https://www.rekhta.org/ebooks/detail/fasana-e-ajaib-rajab-ali-beg-suroor-ebooks-17).
  These catalogues were not mined for words.
- For Wikimedia attribution and reuse terms see
  https://foundation.wikimedia.org/wiki/Policy:Terms_of_Use (section 7),
  https://en.wiktionary.org/wiki/Wiktionary:Copyrights,
  https://creativecommons.org/licenses/by-sa/4.0/legalcode.en.
  Site API rights metadata is included with the research evidence.

## Screened but not used

- J. T. Platts, *A Dictionary of Urdu, Classical Hindi, and English* (1884):
  the modern Digital South Asia Library digital edition is CC BY-NC-ND
  2.0, so no extraction from that edition:
  https://dsal.uchicago.edu/dictionaries/platts/.
  Separately scanned historical volume, CC0 metadata:
  https://archive.org/details/eeky_a-dictionary-of-urdu-classical-hindi-and-english-by-john-t-platts-urdu-hind
- S. W. Fallon, *A New Hindustani-English Dictionary* (1878), including folk
  literature; CC0-labelled scan:
  https://archive.org/details/luxt_a-new-hindustani-english-dictionary-with-illustrations-hindustani-literature-and
- John Shakespear, *A Dictionary, Hindustani and English* (1817):
  https://archive.org/details/dictionaryhindus00shak_0.
- Syed Ahmad Dehlavi, *Farhang-e-Asifiya*, volume 3, historical dictionary,
  CC0-labelled scan:
  https://archive.org/details/YBVG_farhang-e-asafiya-vol.-3-urdu-khan-sahib-maulvi-syed-ahmad-dehlavi

The first three archive OCR text files contained no Arabic-script lines; the
Farhang OCR contained many Arabic-script lines but also apparent substantial
recognition and segmentation errors. None supplied accepted vocabulary or
definitions. Rights metadata for a scan does not automatically clear every
separate transcription or modern edition.

- Universal Knowledge Core Urdu lexicon: identified noncommercial share-alike
  terms; excluded. CLE Urdu resources: commercial rights must be established
  separately from research/data or software terms; excluded. No Urduhack,
  Kaikki-derived data, or other third-party dictionary dump used.
- Wikidata lexeme data is CC0; an Urdu lexeme-with-sense query returned no
  rows in this research run. Not a claim that no Urdu Wikidata lexemes exist.
- Urdu Wiktionary's bulk translation import, associated with Shahab.bot and
  automated import edit summaries, was screened out because the upstream
  translation dataset could not be established. The filter also excludes
  specified obvious named third-party data sources. It cannot independently
  audit the entire revision history of a collaboratively edited project.
- Sacred texts were considered but no religious corpus or modern translation
  was necessary for this run. Historical literature supplied the concordance.

## Extraction

Research code in the archive's research/ directory uses Python's standard
library only; it is optional offline research tooling, not part of the Rust
application, build or validation suite.

1. Collect English translation category mainspace pages via action=query,
   generator=categorymembers, gcmtitle=Category:Terms with Urdu translations,
   gcmtype=page, gcmnamespace=0, gcmlimit=50, prop=revisions,
   rvprop=ids|content, rvslots=main, format=json, formatversion=2,
   maxlag=5, following continuations. Targeted requests use 40 manually
   chosen English titles per batch. A descriptive User-Agent, sequential
   retries, maxlag and modest pacing were used. Preserve raw response bytes
   locally as gzip batches; the manifest fingerprints the **decompressed**
   original JSON, and the two official dump files as downloaded.
2. Parse only the English section, permitted lexical parts of speech and
   explicit translation table with nonempty sense gloss; accept exact Urdu
   language code `ur` in `t` or `t+` templates. Exclude uncertain flags,
   unchecked/see-also tables, display/script/identity overrides, proper-noun
   sections, multiword entries, alternative scripts, and duplicates.
3. For native Urdu entries, require an explicit Urdu section and a lexical
   part-of-speech/meaning heading followed by a substantive numbered
   definition. Exclude known automated import markers and obvious form-only
   definitions. No copied definitions, example sentences, pictures or
   pronunciation audio are distributed. The original source title, part of
   speech, page ID, revision ID and revision link identify the evidence.
4. Concordance: remove comments, references, templates, category/file
   links and markup; use link display text. Tokenise runs of Unicode letters, marks, numbers, connector punctuation
   and format controls; other punctuation separates tokens. Reject the entire
   token if it contains any letter, digit, mark or control outside the exact
   permitted alphabet. Accept only valid words. Use the four historical works' selected narrative, literary
   history and ghazal pages, omitting explicit modern/editorial front matter.
   Report each exact word's occurrence count per selected page revision;
   a historical token may occur in another sense or be a proper name.
   No candidate enters the list exclusively through concordance.
5. The existing allowed code points are retained with the conservative
   exclusion of U+0649 (Arabic alef maqsura, not observed in the v1 list;
   the reviewed additional title using it was a spelling/encoding anomaly).
   Require a single 1–255 Unicode scalar token in NFC. Original native
   titles remain verbatim. Translation values may remove optional short
   vowels, tanwin, shadda and sukun U+064B–0652 **only** when the resulting
   exact unmarked spelling also occurs in the historical concordance or
   native Urdu definitions. Do not remove other marks, hamza, joiners, or
   change a base letter. Record original spelling in source_spelling.
   Skip the two reviewed misleading translation table entries for
   آیات under English "import".
6. Accept a new token only if it has native definition evidence, a linked
   sense-specific translation (`t+`), distinct lexical page evidence,
   or an exact historical text attestation in addition to the translation.
   A linked template indicates a link, not independent expert verification;
   the catalogue is a PoC, not an authoritative dictionary. Native
   definitions may include neologisms. Translation and corpus attestations
   are not necessarily independent contributors or the same sense.
   Deduplicate against v1 and sort by Unicode code point; one UTF-8 token
   per LF-terminated line. Frequency and arbitrary list size play no role.

## Reproduction and data integrity

Use the original v1 ur.txt (SHA3-512:
`773d84c8687bde5b263526914dbc09f5287d2c4c8dda6fde3ed3564db21e5d16a9c16f7235cd74bb28d811fa702eeb86533249541979a252e06a70b94c01a32b`).
On the research machine, obtain the two dumps into a downloads directory,
and use the optional API collectors to populate downloads/en-translations/.
Then run `python3 research/extract.py downloads v1-ur.txt output`.
The site contents and latest dump URLs can change. For the precise run,
research/RESEARCH-SNAPSHOTS.tsv provides the individual captured response
fingerprints and continuation values; the exact revisions in the two
provenance TSV files are independently referenceable. Raw snapshots are not
bundled, so the complete raw crawl cannot be recreated from the ZIP alone.

The Rust tests verify all original entries are retained (including their
reconstructed original list's digest), that every new word has appropriate
source rows, source spelling, exact revision URL and disjointness from v1,
and that each literary attestation refers to a new word. The runtime verifies
the entire embedded list against a fixed SHA3-512 constant.

## Results of this run

- Original headwords: 6,124; additional headwords: 789;
  combined: 6,913.
- New headwords backed by native Urdu definitions: 46;
  backed by English Wiktionary translation tables: 749
  (overlap included in both counts).
- New headwords with exact historical token attestation: 713
  across 85 selected literary pages.
- Distinct English entry pages with revisions inspected: 8,399,
  across 180 category and topical API responses.
- Lexical candidate words not already in v1, before the final evidence
  gate: 1,403.
- Observed word-letter alphabet: 47; longest word:
  13 scalar values.

Combined list SHA3-512:

`bc0a66a7979bf6a9d0e5b09c6bd106e046a1fc8192a4e0c885128e2ec0d17f5d08c5c9d04bd0c060c1d26701edecdb6f4dc482fd37f49325b5a23fca5eb93c2d`

Examples from the new list: مجیرا (cymbal), فٹن (phaeton),
بجوگ (ill fortune, a rare historical word), تنکا (straw),
نہر (canal), طلسم (talisman), بز (goat). Their individual revision
references are in URDU-V2-SOURCES.tsv. These examples are illustrative,
not claims of expert validation for the entire catalogue.
