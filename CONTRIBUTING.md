# Contributing to KrabPdf

Start with a [good first issue](https://github.com/barrionuevo-agustin/krabpdf/labels/good%20first%20issue). If you’d like to work on one, leave a comment so others can see it’s being picked up.

For incorrect PDF output or a render failure, use the [rendering bug form](https://github.com/barrionuevo-agustin/krabpdf/issues/new?template=render-bug.yml). Include the smallest HTML document that reproduces the result, the exact version and command or request, and what you expected to see.

## Renderer and integrations

Fork and clone the repository. Run the tests from the repository root with the Rust toolchain used in CI. On Windows, use the MSVC Rust toolchain and the C++ build tools.

```sh
rustup toolchain install 1.101.0 --profile minimal
cargo +1.101.0 test --locked --workspace
```

The release workflow also runs the [render regression corpus](tests/render/README.md) with the Windows x64 CLI. The corpus covers both languages of the Specimen Book and synthetic Print Center documents.

## Website and guides

The Astro site builds the English and Spanish guides from `docs/guides/en/` and `docs/guides/`. Update both guides when changing shared instructions. Keep commands for a published tag aligned with that tag and label options that are only available from a development build.

Use Node.js 24 and run these commands from the repository root.

```sh
npm --prefix site ci
npm --prefix site run build
npm --prefix site run check
npm --prefix site run check-links
```

For a local preview, run `npm --prefix site run dev` and open `http://localhost:4321/krabpdf/`.

## Pull requests

Open the pull request against `master`. Describe the change, link the issue if one exists, and list the checks you ran. For a rendering fix, include a minimal sample or point to the existing test that exercises it.

## Releases

Update the version in the workspace packages, the lockfile, the NuGet project and smoke test, and the installation examples. Save the GitHub release notes in `docs/releases/<tag>.md`. Push the release commit to `master` and push a matching version tag such as `v0.1.0-beta.1`.

The verification workflow builds the Windows and Linux binaries, packs NuGet with the Windows, glibc, and musl native libraries, and tests the installed package on .NET 8 and .NET 10 for all three runtimes. A version tag publishes the archives and the package on GitHub Releases and sends the package to NuGet.org.

The NuGet.org trusted publishing policy uses the `barrionuevo-agustin/krabpdf` repository, `verify.yml` workflow, and `nuget-publish` environment. The workflow requests a short-lived publishing credential when it runs.
