# Contributing to Recur

Thank you for helping. English and Thai are both fine, in issues and in pull requests.

## Questions, bugs and ideas

- **Questions:** ask in [Discussions](https://github.com/Mifuyuu/Recur/discussions).
- **Bugs:** open an [issue](https://github.com/Mifuyuu/Recur/issues/new/choose) with the smallest `.tsx` and `.css` that show the problem.
- **Security problems:** report them in private, as [SECURITY.md](SECURITY.md) says.
- **Larger changes:** open an issue first, so that you do not write something that does not fit. Recur stays small on purpose.

## Set up

You need [Rust](https://rustup.rs) 1.97 or later and Git. [Node.js](https://nodejs.org) 24 is only needed for the website and the check of the editor types.

```sh
git clone https://github.com/Mifuyuu/Recur.git
cd Recur
cargo run -p recur-cli -- dev examples/counter
```

The README says [what is in each folder](../README.md#repository-layout).

## Check your change

```sh
cargo test                                          # everything that does not need a window
cargo test -p recur-tests --features live --tests   # the same apps, run the way recur dev runs them
sh tests/types.sh                                   # the types for editors fit every app (needs Node.js)
```

For every pull request, GitHub runs the tests on Windows, Linux and macOS, and the check of the types on Linux.

- `recur build` turns an app into Rust, and `recur dev` runs it directly. A change to the language usually has to work in both, and the tests run every app both ways.
- Add a test that fails without your change. The apps for tests are in `tests/apps/`, and the tests that use them in `tests/tests/`.
- What the compiler says to people is in English, and tells them how to fix the mistake.
- If people will notice the change, update the page about it in `docs/`. If you can, update the Thai one in `docs/th/` too, or say that you did not.

To see the website while you edit it:

```sh
cd docs
npm ci
npm run dev
```

## License

Recur is under the [MIT license](../LICENSE-MIT) or the [Apache License 2.0](../LICENSE-APACHE). Unless you say otherwise, what you contribute is under both of them too, without further terms.

Everyone here follows the [code of conduct](CODE_OF_CONDUCT.md).
