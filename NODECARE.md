# Nodecare Suporte Remoto (modified RustDesk)

This repository is a **modified version** of [RustDesk](https://github.com/rustdesk/rustdesk) 1.5.3,
maintained by NodeCare. Modified on 2026-11-24 and later. Licensed under the **GNU Affero General Public
License v3.0** (see `LICENCE`), **with no warranty**. Original copyright: Purslane Tech Pte. Ltd. and contributors.

What changed (all changes are in the git history of this repository):
- name, executable (`NodecareSuporte.exe`), icons, version resource and About screen;
- `src/nodecare.rs`: security options compiled in (`OVERWRITE_SETTINGS`), only three keys left dynamic;
- `load_custom_client()` no longer reads `custom.txt`; the server name inside the executable file name is ignored;
- build: reduced Windows x64 workflow `.github/workflows/nodecare-build.yml`.

Build inputs (no secrets): `NODECARE_HOST`, `NODECARE_KEY` (the PUBLIC key of the ID server), `NODECARE_API`,
`NODECARE_FLAVOR` (`producao` | `homologacao`). The private key of the server never enters this repository.
