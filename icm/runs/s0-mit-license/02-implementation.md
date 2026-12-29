# MIT metadata and notice distribution

[LICENSE](../../../LICENSE) uses the MIT text. The owner's name and
the project start year follow the repository history. [The inventory](../../../docs/LICENSING.md)
separates TacosGPU work from model assets and third-party material.
[Notices](../../../THIRD_PARTY_NOTICES) preserve the two upstream
copyright lines with their common MIT text and the Unicode notice.

The five Cargo members inherit the workspace SPDX value. Per-crate
links reference the two root files so Cargo can include their contents
in archives. The web build package stays private. Its package metadata
and lockfile root declare MIT without changing dependency records.

Both browser build scripts copy the two texts. The offline builder
embeds escaped plain text outside script and style blocks, so neither
a license server nor a new CSP permission is needed. The standalone
test reads the actual source and generated copies. The [metadata test](../../../scripts/tests/test_license.py)
failed before adoption, then passed for each member and the web package.
The [README](../../../README.md) now distinguishes the CLI from
the available experimental browser builds. No inference path changed.
