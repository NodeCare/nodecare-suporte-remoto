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
`NODECARE_FLAVOR` (`producao` | `homologacao`) and `NODECARE_PAPEL` (`clinica` | `tecnico`). The build fails without
any of them. The private key of the server never enters this repository.

## Two applications, one source (modified on 2026-12-22)

| | `clinica` | `tecnico` |
|---|---|---|
| executable / config folder / link scheme | `NodecareSuporte` / `nodecaresuporte://` | `NodecareTecnico` / `nodecaretecnico://` |
| name shown | Nodecare Suporte Remoto | NodeCare Suporte Remoto - Técnico |
| connections | only RECEIVES (`conn-type=incoming`) | only goes OUT (`conn-type=outgoing`) |
| link scheme registered | never | per user, `HKCU\Software\Classes`, at start (no installer, no administrator) |
| home screen | ID board of upstream | "Código deste computador" + Copiar (upstream hides the ID when outgoing only) |

Both keep the installer disabled and every dangerous option locked off (`src/nodecare.rs`). The clinic role is
unchanged by this commit (test `the_clinic_is_bit_for_bit_the_f1_application`). The non-Rust files that carry the
names are rewritten for the technician role by `nodecare/aplicar_papel.py` (it changes nothing for `clinica`).
