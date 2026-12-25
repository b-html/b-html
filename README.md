# b-html

An easy HTML syntax sugar.

> [!NOTE]
> b-html is being rewritten in Rust.
> The previous CoffeeScript implementation (v0.9.0) is available in the history of this repository.

## Example

index.bhtml:

```text
<!doctype html
<html
  <head
    </meta
      @charset UTF-8
    <title
      b-html example
  <body
    <!--comment example
    <p
      Hello, b-html!
      <a
        @href https://github.com/bouzuya
        >@bouzuya
```

index.html (formatted for readability):

```html
<!DOCTYPE html>
<html>
  <head>
    <meta charset="UTF-8" />
    <title>b-html example</title>
  </head>
  <body>
    <!--comment example-->
    <p>Hello, b-html!<a href="https://github.com/bouzuya">@bouzuya</a></p>
  </body>
</html>
```

## Syntax

Each line is `indent` + `prefix` + `content`.
The indent is 2 spaces per level (the off-side rule).

| Prefix | Type | Parent | Child | Example |
|---|---|---|---|---|
| `<` | element | MAY | MAY | `<p` -> `<p></p>` |
| `</` | empty element | MAY | MUST NOT | `</img` -> `<img />` |
| `<!--` | comment | MAY | MUST NOT | `<!--xyz` -> `<!--xyz-->` |
| `<!doctype` | doctype | MAY | MUST NOT | `<!doctype html` -> `<!DOCTYPE html>` |
| `@` | attribute | MUST | MUST NOT | `@class foo` -> `class="foo"` |
| `>` | text | MAY | MUST NOT | `>text` -> `text`, `><text` -> `<text`, `>@text` -> `@text` |
| `\|` | new line text | MAY | MUST NOT | `\|text` -> `<NL>text` |
| (others) | text | MAY | MUST NOT | `text` -> `text` |

Text is not escaped. You can write raw HTML with `>` (e.g. `><br />`).

### Doctypes

| Source | Output |
|---|---|
| `<!doctype html`, `<!doctype html 5` | HTML 5 |
| `<!doctype html 4.01 strict`, `<!doctype html strict` | HTML 4.01 Strict |
| `<!doctype html 4.01 transitional`, `<!doctype html transitional` | HTML 4.01 Transitional |
| `<!doctype html 4.01 frameset`, `<!doctype html frameset` | HTML 4.01 Frameset |
| `<!doctype xhtml 1.0 strict`, `<!doctype xhtml strict` | XHTML 1.0 Strict |
| `<!doctype xhtml 1.0 transitional`, `<!doctype xhtml transitional` | XHTML 1.0 Transitional |
| `<!doctype xhtml 1.0 frameset`, `<!doctype xhtml frameset` | XHTML 1.0 Frameset |
| `<!doctype xhtml 1.1` | XHTML 1.1 |
| `<!doctype xhtml basic 1.0` | XHTML Basic 1.0 |
| `<!doctype xhtml basic 1.1`, `<!doctype xhtml basic` | XHTML Basic 1.1 |
| `<!doctype xhtml mobile 1.0` | XHTML Mobile 1.0 |
| `<!doctype xhtml mobile 1.1` | XHTML Mobile 1.1 |
| `<!doctype xhtml mobile 1.2`, `<!doctype xhtml mobile` | XHTML Mobile 1.2 |
| `<!doctype html PUBLIC ...`, `<!doctype html SYSTEM ...` | `<!DOCTYPE html PUBLIC ...>` (as is) |

## CLI

### Installation

Download a binary from [GitHub Releases](https://github.com/b-html/b-html/releases).

```console
$ # e.g. x86_64 Linux
$ curl -fsSL https://github.com/b-html/b-html/releases/latest/download/b-html-x86_64-unknown-linux-gnu.tar.gz | tar xz
$ ./b-html --version
```

Available targets:

- `x86_64-unknown-linux-gnu`
- `aarch64-unknown-linux-gnu`
- `x86_64-apple-darwin`
- `aarch64-apple-darwin`

Or build it from source:

```console
$ cargo install --git https://github.com/b-html/b-html
```

### Usage

```console
$ # index.bhtml -> index.html
$ b-html index.bhtml

$ # src/**/*.bhtml -> public/**/*.html
$ b-html -o public/ src/
```

Without `-o`, the HTML files are written next to the b-html files.

## Library

```rust
let html = b_html::convert("<p\n  @class foo\n  Hello")?;
assert_eq!(html, r#"<p class="foo">Hello</p>"#);
```

## Compatibility with v0.9.0

The output and the errors are compatible with the `html` format of b-html v0.9.0, except for:

- The `format` option (including the `demo` format) is not supported.
- The `h2b` mode of the CLI (HTML to b-html) is not supported yet.
- Line terminators other than `\n` (such as `\r`) are treated as ordinary characters.
  (v0.9.0 fails to parse a line containing them.)

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT License ([LICENSE-MIT](LICENSE-MIT))

at your option.
