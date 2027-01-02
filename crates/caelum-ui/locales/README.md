# The languages of the interface

Each file here has the texts of one language, in the format of
[Project Fluent](https://projectfluent.org/fluent/guide/). `en.ftl` is the
original, with notes on what the texts are for. What another file leaves out
shows in English.

The whole interface takes its texts from here. What comes from elsewhere is in
English for now: the connection's state, most messages about errors, the words
that stand for a file or a poll in the list of conversations, notifications, and
the tray menu.

The translations were written by a language model, and nobody who speaks these
languages has read them yet. Corrections are welcome: they need no knowledge of
Rust.

To change a text, edit the file. In `{ $name }`, only move the whole of it. A
text that depends on a number has a form for each of the
[plural categories](https://www.unicode.org/cldr/charts/latest/supplemental/language_plural_rules.html)
of the language:

```ftl
replies = { $count ->
    [one] { $count } reply
   *[other] { $count } replies
}
```

To add a language, copy `en.ftl` to `<tag>.ftl`, translate it, and add a line
for it to `src/i18n.rs`, with its flag. The language of a country, such as
`es-419.ftl` or `en-GB.ftl`, needs only the texts that differ there. `cargo
test -p caelum-ui i18n` finds texts that cannot be read, that English does not
have, or whose variables are others.

In the code, `t("key")` gives a text, and `tr!("key", name = value)` one with
variables.
