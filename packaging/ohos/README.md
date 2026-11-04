# DesignCraft for OpenHarmony

The native Rust editor is packaged as a Stage-mode `EntryAbility` for
`aarch64-unknown-linux-ohos`, with bundle ID `ai.storyteller.designcraft` and library
`libdesigncraft_ohos.so`. The host and packaging follow PhotoCraft and PdfCraft.

## Architecture

- `apps/designcraft/src/lib.rs` enables only the OHOS host in `src/ohos/` and reuses
  the existing logger and optional control server. Desktop entry points are unchanged.
- `apps/designcraft-ohos` contains only the Ability registration macro. Its
  `unsafe_code = "deny"` accommodates the macro's N-API glue; application and workspace
  code retain `unsafe_code = "forbid"`.
- OHOS-only UI service hooks dispatch `craft_dialogs::Request` to the asynchronous
  Ability file/window plugins. Existing document-bound continuations handle answers,
  cancellation and replacement confirmations. Saving an opened file first requests
  its containing folder so atomic replacement can create a sibling temporary file.
- `file-grants.json` stores URI policies and reactivates them before recovery opens.
  The Ability preference directory also contains `ui.json`, `prefs.json`, `ui.ron`,
  rotating `logs/designcraft.log` files, and isolated `Recovery/run-*` folders.
- `/system/fonts` is registered with `craft-font-catalog`; the host loads bounded font
  data into DesignCraft's document database on a worker. The UI directly includes the
  installed HarmonyOS Sans SC/TC faces as fallbacks. No platform fonts are bundled.
- The patched egui/winit host handles pasteboard writes and keyboard paste through
  `ClipboardClient`. Menu paste asynchronously requests `READ_PASTEBOARD` and runs
  the original paste command only if its document is still active.
- Launch/open `Want` URIs feed DesignCraft's existing deferred document-open queue.
  Viewports are embedded; wgpu uses GLES unless `WGPU_BACKEND` overrides it.

## Build

Install the Rust `aarch64-unknown-linux-ohos` target and DevEco Studio. The Stage
build also needs the `native_ability/` and `plugins/` directories from the sibling
`../openharmony-ability` checkout, as in PhotoCraft and PdfCraft. Override that path
with `OPENHARMONY_ABILITY_DIR`, or the DevEco installation with `DEVECO_HOME`.

```sh
OHOS_NDK_HOME=/Applications/DevEco-Studio.app/Contents/sdk/default/openharmony \
  ./packaging/ohos/build-rust.sh --features ohos-control
./packaging/ohos/build-hap.sh --features ohos-control
```

`build-rust.sh` uses the pinned lockfile and SDK LLVM linker. The pinned
`craft-keymap` has an exhaustive OS match that predates egui's OHOS variant, so
`stage-rust.py` copies the Rust workspace to `target/designcraft-ohos-build` and
applies the two-line `keymap-ohos.patch` to a private copy of that dependency.
Its manifest is normalized from locked Cargo metadata; the staged lockfile changes
only that package's source to the private path, keeping all versions and other
revisions/checksums. The original sources, lockfile and Cargo cache stay intact.
Use this script for OHOS builds until the shared dependency incorporates the fix.

`build-hap.sh` copies
the Stage project and Ability plugins into `target/designcraft-hap`, applies
`files-save.patch` there, copies the Rust library and existing DesignCraft icon,
and runs OHPM/Hvigor. Source plugin checkouts remain unchanged. The unsigned HAP is:

```text
target/designcraft-hap/entry/build/default/outputs/default/entry-default-unsigned.hap
```

The optional `ohos-control` feature starts the existing loopback JSON-lines server
on port 7878 and writes `{"port":7878}` to `<pref_path>/control.json`. Leave the feature
out for ordinary builds. Building and inspecting these artifacts requires no device;
runtime file-picker, pasteboard, IME and lifecycle validation remains separate work.

## Validation (2026-11-04)

The requested format, layering and desktop workspace Clippy checks pass. The NDK
ARM64 release build and unsigned HAP build both pass with `ohos-control`. WASM
checks (16 crates), asset attribution, and 20 focused layering/dialog/updater tests
also pass. Archive inspection confirms the bundle ID, launcher action, ARM64
libraries, control metadata and the packaged Rust library's checksum against
Hvigor's stripped output. No device was accessed.

An additional OHOS Clippy check passes with a command-line allowance for the
existing `missing_const_for_thread_local` lint in `crates/compose/src/overlay.rs`.
No core typography source or desktop lint configuration was changed.

## Separately branded hosts

The frontend exposes `Branding { name, icon_png, attribution }` through `Services::branding`.
A downstream host can supply its own distribution name and PNG without copying or editing
frontend sources. The title, welcome screen, header/About mark and attribution use that
identity; the upstream community promotions are omitted for a branded host. Contributor
and model credits remain available. `None` preserves the upstream desktop and web identity.
The PNG is cached separately for each host-provided byte slice.

Forks must also set `default-features = false` on the frontend dependency to exclude the
`upstream-branding` feature and its ArtCraft trademark artwork from their binaries.
The default feature remains enabled for upstream desktop, web and OHOS applications.
