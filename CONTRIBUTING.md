# Contributing

1. Open an issue first for bugs, features or larger changes.
2. Create a branch, for example `feat/my-feature`.
3. Every pull request must reference an open issue using `Closes #123`.
4. Keep changes small and describe your testing in the pull request. Write pull request titles in English; they appear in the README under "Recent updates".
5. CI must pass: npm tests (demo), Rustfmt, Clippy, Rust tests (`native`, `cli`), and the Linux/Windows packages.
6. Releases are created only from version tags such as `v0.3.0`.
7. If CI fails on a pull request, it posts a failure report as a comment on that pull request.
