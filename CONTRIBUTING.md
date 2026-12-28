# Contributing to KrabPdf

Start with a [good first issue](https://github.com/barrionuevo-agustin/krabpdf/labels/good%20first%20issue). If you’d like to work on one, leave a comment so others can see it’s being picked up.

To report a rendering bug, use the [rendering bug form](https://github.com/barrionuevo-agustin/krabpdf/issues/new?template=render-bug.yml). Include the smallest HTML document that reproduces the problem and describe what you expected the PDF to show.

Fork and clone the repository. From the repository root, run the workspace tests with the Rust toolchain used in CI.

```sh
rustup toolchain install 1.101.0 --profile minimal
cargo +1.101.0 test --locked --workspace
```

Open a pull request against `master`. Link the issue if there is one, describe the change, and list the checks you ran.
