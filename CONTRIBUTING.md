# Contributing to Anemo

Bug reports, fixes and improvements are welcome.

## Reporting a bug

Open an [issue](https://github.com/caelum-im/anemo/issues) that says which
version it is, on which platform, what you did, what happened and what you
expected. Look through the [known limitations](README.md#known-limitations)
first. Leave passwords, tokens, keys and private messages out of logs and
screenshots.

Report vulnerabilities in private instead, as [SECURITY.md](SECURITY.md) says.

## Making a change

For anything large, open an issue first, so that we can agree on it before you
put work into it.

The README says how to [build Anemo](README.md#building), how the
[project is laid out](README.md#project-layout) and how to
[run the checks and tests](README.md#development). Besides those:

- Keep what is about Matrix in `caelum-matrix`. The other crates do without it,
  and ask `caelum_core::app()` for the app's name and identifiers.
- Add or update tests for what you change where you can, and the README where
  it describes it.
- If your change affects what Anemo supports of Matrix, update the
  [compatibility list](docs/MATRIX-COMPATIBILITY.md) in the same pull request.
- After changing dependencies, `Cargo.lock` included, run `scripts/licenses.py`
  to update the licenses Anemo shows.
- Change vendored crates as described under
  [Vendored crates](README.md#vendored-crates).

Before you open a pull request, run at least:

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

`git config core.hooksPath scripts/hooks` makes Git run the first two before
each push.

Keep a pull request to one subject, and say in it what you tested and on which
platforms. Commit messages follow
[Conventional Commits](https://www.conventionalcommits.org/), such as
`fix(matrix): keep the order of messages after reconnecting`. Each commit also has
to be [signed off](#signing-off-your-commits).

Do not name an AI as the author, committer or co-author of a commit. If a tool
committed under its own name, set `user.name` and `user.email` to yours and run
`git commit --amend --reset-author`, and remove any `Co-authored-by` lines that
credit an AI. `git log --format=full` shows all three.

## License of contributions

Anemo is licensed under the
[GNU Affero General Public License v3.0 or later](LICENSE), with the
[App Store Distribution Exception](LICENSE-EXCEPTION.md) as an additional
permission. The exception covers only material whose copyright holders have
granted it, so every contribution has to come with it.

By submitting a contribution, you agree to license it under the AGPL, version 3
or later, and grant the additional permission in `LICENSE-EXCEPTION.md` for it.
You also confirm that you have the right to do so, because you wrote it or
because its copyright holders allow it. You keep the copyright to your work.
Signing off your commits, as described below, puts this on record.

Say so in the pull request if it contains code or other material by someone
else, with its source and license. Changes to vendored third-party code, such
as the crates in `patches/`, are also licensed under that code's own license.

### Signing off your commits

Every commit in a pull request needs a line at the end of its message in which
you certify the [Developer Certificate of Origin](DCO) for it. Read it first: it
is short, and says that you wrote the change or may otherwise submit it under
the project's license. For Anemo, that license is the AGPL, version 3 or
later, together with the additional permission in `LICENSE-EXCEPTION.md`, also
where a file has no header that says so.

`git commit -s` adds the line, from your `user.name` and `user.email`:

```
Signed-off-by: Your Name <you@example.org>
```

- Use a name you are known by. It need not be your legal name.
- The address has to be the one you commit with. Both stay public in the
  history for good; GitHub's `noreply` address will do if you want to keep
  yours private.
- If you pass on someone else's commit, keep their name as its author and their
  sign-off, and add your own.
- Signing a commit with an SSH or GPG key does not replace this.

If you forgot, `git commit --amend --signoff --no-edit` adds it to your last
commit, and `git rebase --signoff origin/main` to all those of your branch.
`scripts/check-signoff.py` checks them, as CI does.

### File headers

Start new Rust, Java, Python and shell files with this header, in the comment style
of the language:

```rust
// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.
```
