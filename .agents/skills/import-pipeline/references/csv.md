# CSV in and out

One module in `crates/platform` holds these functions. Import and export both use it. The functions of §2, §3,
and §5 were compiled and tested on 2026-12-30 (`csv` 1, `encoding_rs` 0.8).

## 1. Files that Aksara writes

UTF-8 with a BOM, separator `;`, CRLF, quotes per RFC 4180. Excel splits columns by the list separator of the
computer. It is `;` where the comma is the decimal sign, as in Indonesia. A file with `,` opens there in one column.
A computer with English settings needs Data → From Text/CSV; the upload page says so.

The template is the header row only. Its name is `template-<module>.csv`.

## 2. Decode

```rust
/// UTF-8 with or without a BOM; else Windows-1252, the encoding of an older Excel "CSV".
pub fn decode(bytes: &[u8]) -> Cow<'_, str> {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    match std::str::from_utf8(bytes) {
        Ok(text) => Cow::Borrowed(text),
        Err(_) => encoding_rs::WINDOWS_1252.decode(bytes).0,
    }
}
```

Windows-1252 accepts every byte, so check the file first: a NUL byte, or the first bytes of a zip or an image,
is 422 `unsupported_file`. An `.xlsx` file is a zip: say "Simpan sebagai CSV dulu."

## 3. Separator and header

```rust
/// The separator that splits the header into more columns.
pub fn delimiter(text: &str) -> u8 {
    let head = text.lines().next().unwrap_or_default();
    if head.matches(';').count() > head.matches(',').count() { b';' } else { b',' }
}
```

- Skip a first line `sep=;` or `sep=,`; some tools write it.
- Compare headers after trim and lower case. The order is free. A missing required column is `wrong_header`. An
  unknown column is a warning and is ignored.
- Skip rows whose cells are all empty. They count for no limit.

## 4. Cells

| Type | Rule |
|---|---|
| Text | trim; collapse no inner space; maximum length from the column list |
| Code (participant number, NISN, phone) | always text, never a number |
| Date | `YYYY-MM-DD` or `DD/MM/YYYY`; nothing else. The help text shows one example |
| Number | digits, with `,` as the decimal sign; a thousands sign is a wrong row, because `1.500` has two readings |
| Enum | the Indonesian label of the screen, without regard to case |

**Lost zeros.** Excel turns `0012345` into `12345`. When a code column has a fixed length and the cell is a shorter
number, the preview shows a warning with the row and the value that it would have with the zeros. It never adds
the zeros itself. A cell such as `1,23E+09` lost its digits: a wrong row.

The upload page tells the user how to keep the zeros: format the column as text before typing.

## 5. Formula signs (S18)

```rust
const SIGNS: [char; 6] = ['=', '+', '-', '@', '\t', '\r'];

fn risky(text: &str) -> bool {
    text.trim_start_matches('\'').starts_with(SIGNS)
}

/// Export: a text cell that a spreadsheet could run as a formula gets one more `'`.
pub fn escape_cell(text: &str) -> Cow<'_, str> {
    if risky(text) { Cow::Owned(format!("'{text}")) } else { Cow::Borrowed(text) }
}

/// Import: takes exactly that one `'` off again.
pub fn unescape_cell(text: &str) -> &str {
    match text.strip_prefix('\'') {
        Some(rest) if risky(rest) => rest,
        _ => text,
    }
}
```

So every value survives an export and an import, also `'=A1` and a phone number `+62812`. Escape every text cell,
also a header and a reason. A number column that the server writes stays raw, or `-5` becomes text.
Unescape after the parse and before the trim.

## 6. Tests

- [ ] One content in four files: `,` and `;`, with and without a BOM. Same rows.
- [ ] `José` in UTF-8 and in Windows-1252.
- [ ] `=A1`, `'=A1`, `''=A1`, `-5`, `+62812`, `@x`, a tab, a CR, `'halo`, and an empty cell: export then import gives the
      same value, and no exported cell starts with a sign.
- [ ] A quote, a separator, and a line break inside a cell. An empty last line.
- [ ] A lost zero is a warning. `1,23E+09` is a wrong row.
- [ ] A missing, a renamed, a moved, and an extra column.
- [ ] A zip and an image with the name `.csv` are refused.
