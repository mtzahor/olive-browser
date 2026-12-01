# Olive browser maintenance report — 2026-12

## Scope and dependency changes

- Latest release tag: `v1.13.1`.
- Review baseline: `main` at `4d73d22` (the checkout was clean before this pass).
- Work branch: `maintenance/2026-12`.
- The merged maintenance review was based on package version `1.13.1`. This release-prep follow-up bumps the package to `1.13.2` and adds its changelog entry; it does not create a release tag.

Since `v1.13.1`, `Cargo.toml` changes the `rfd` requirement from `0.17.2` to `0.18.0`, the `url` requirement from `2.5.8` to `2.5.9`, and adds a local `zune-jpeg 0.5.15` patch. The lockfile selects the following changed packages:

| Package | `v1.13.1` lock | Current lock | Kind / note |
| --- | ---: | ---: | --- |
| `cookie` | 0.18.2 | 0.18.3 | Direct optional dependency; lock-only update, manifest range remains `0.18.1`. |
| `encoding_rs` | 0.8.35 | 0.8.44 | Direct optional dependency; lock-only update, manifest range remains `0.8.35`. |
| `form_urlencoded` | 1.2.2 | 1.2.3 | Transitive through `url`. |
| `psl` | 2.1.252 | 2.1.258 | Direct optional dependency; lock-only update, manifest range remains `2.1.0`. |
| `pollster` | 0.4.0 | 1.0.3 | Transitive major bump required by `rfd 0.18.0`; Olive has no direct call sites. |
| `rfd` | 0.17.2 | 0.18.0 | Direct optional UI dependency; manifest and lock updated. |
| `url` | 2.5.8 | 2.5.9 | Direct optional dependency; manifest and lock updated for a RustSec fix. |
| `objc2-uniform-type-identifiers` | 0.2.2 | 0.2.2 and 0.3.2 | `rfd` adds the newer macOS dependency while another path retains 0.2.2. |
| `core_detect`, `multiversion_no_op` | — | 1.0.0 each | New transitive packages from `encoding_rs 0.8.44`. |
| `zune-jpeg` | 0.5.15 registry source | 0.5.15 local path | Vendored patch for a scalar IDCT clipped-row panic. |

`fuzz/Cargo.lock` mirrors the applicable `cookie`, `form_urlencoded`, `pollster`, `rfd`, `url`, and Objective-C dependency updates. Its root package entry was `1.13.0` at the release tag, `1.13.1` after the merged maintenance updates, and is now `1.13.2` on this release-prep branch.

Merged Dependabot PRs since the tag are [#38 (`url`)](https://github.com/mtzahor/olive-browser/pull/38), [#39 (`psl` and `encoding_rs`)](https://github.com/mtzahor/olive-browser/pull/39), and [#40 (`rfd`)](https://github.com/mtzahor/olive-browser/pull/40). The `cookie 0.18.3` lock update followed separately. GitHub search found no open PRs and no pending Dependabot or major-version PRs as of 2026-12-01.

## Important dependency review

### Network, TLS, URL, and character decoding

- `reqwest 0.12.28` and `rustls 0.23.46` are unchanged since the tag. Olive continues to disable Reqwest defaults and enables blocking HTTP, Rustls with native roots, gzip, and deflate. No TLS API, default, or deprecation change needs a code migration.
- `url 2.5.8 → 2.5.9`: 2.5.9 fixes [RUSTSEC-2026-0592](https://rustsec.org/advisories/RUSTSEC-2026-0592.html). In versions through 2.5.8, `Url::origin()` recursively parsed nested `blob:` URLs without a depth limit; a crafted URL could overflow the stack and abort the process. The fix returns an opaque origin for unsupported inner schemes and avoids recursion. Olive accepts untrusted URLs but has no `Url::origin()` call site, so no local workaround or API migration was needed.
- `encoding_rs 0.8.35 → 0.8.44`: 0.8.36–0.8.39 reserve version numbers. 0.8.40 raises its MSRV to 1.88, fixes streaming decoder output-boundary handling and makes String-writing decoder paths panic-safe, and rewrites ASCII acceleration to reduce `unsafe`. 0.8.41 adjusts the optional `multiversion` dependency range; 0.8.42 limits that dependency to relevant `std` x86/x86_64 builds. 0.8.43 fixes two SIMD-enabled memory-safety bugs, decoder boundary cases, a 32-bit size panic, and adds a defensive guard. 0.8.44 fixes another SIMD-enabled Latin-1 conversion soundness bug. [Upstream release notes](https://github.com/hsivonen/encoding_rs/blob/v0.8.44/README.md#release-notes). Olive does not enable `simd-accel`; it uses `decode_without_bom_handling`, so the streaming and optional SIMD fixes do not require source changes.

### HTML and CSS parsing

- `html5ever 0.40.1` and `cssparser 0.38.0` are unchanged. No release-note range applies to these dependencies in this pass, and no deprecation or replacement API surfaced.

### Cookies and public-suffix boundaries

- `cookie 0.18.2 → 0.18.3`: the release changes private-cookie nonce generation from a thread RNG to the operating system RNG. This is a security hardening for `PrivateJar`; Olive does not enable the cookie crate's `private` feature, so its current cookie parsing and storage path does not use that API. [Cookie 0.18.3 changelog](https://github.com/rwf2/cookie-rs/blob/0.18.3/CHANGELOG.md). No deprecation affects Olive.
- `psl 2.1.252 → 2.1.258`: these releases update the public suffix rules used by Olive to reject public-suffix `Domain` attributes and calculate same-site boundaries. Per-release data changes: 2.1.253 adds 5 rules; 2.1.254 adds 5; 2.1.255 adds 26 and removes `imagine.diy` and `imagine-proxy.work`; 2.1.256 adds 6; 2.1.257 adds 7; 2.1.258 adds `nippy.site`. Examples include the Modelence and Amba hosted subdomains, `co.fo`, `wz.io`, `reliantlabs.dev`, `apps.devs.ai`, and `gcorecdn.com`. [Upstream rule history](https://github.com/addr-rs/psl/compare/v2.1.252...v2.1.258).
- This data changes cookie acceptance and same-site behavior. Tests now cover every added rule, including a concrete host for the `*.2na.am` wildcard, and verify that the two removed rules once again share a cookie site and accept a parent-domain cookie.

### UI and rendering

- `eframe`, `egui`, and `epaint 0.37.0` are unchanged.
- `rfd 0.17.2 → 0.18.0`: the release adds a hidden-file visibility option, improves Linux Zenity directory and path handling, adds a GTK4 backend, fixes GTK3 message-format handling and memory leaks, removes `innerHTML` use in the WASM dialog, and raises its MSRV to 1.92. [Upstream changelog](https://github.com/PolyMeilex/rfd/blob/0.18.0/CHANGELOG.md). Olive requires Rust 1.95, and the release notes report no breaking Olive API migration. Olive uses `FileDialog::set_directory`; the Zenity fix can change which directory opens when the portal is unavailable. Its default RFD features select the XDG portal and Wayland, so the GTK3 and WASM fixes are not active on the normal desktop path.
- No new RFD API replaces an Olive-owned workaround. Olive does not set hidden-file visibility or enable the GTK4 feature.

### Other transitive changes

- The `rfd` update pulls `pollster 0.4.0 → 1.0.3` and adds `objc2-uniform-type-identifiers 0.3.2` alongside 0.2.2. Olive calls neither API directly; the code that uses them is inside `rfd`.

## Changes made in this pass

### Security

- Added regression coverage for the public-suffix additions and removals already present in the lockfile. This pins cookie-domain rejection and same-site isolation to the reviewed rules without changing the restriction policy.
- Kept the merged `url 2.5.9`, `cookie 0.18.3`, `psl 2.1.258`, and `encoding_rs 0.8.44` updates; their security-relevant effects are described above.
- The existing local `zune-jpeg` patch since the release tag fixes a panic in scalar 1×1 IDCT when the final MCU row is clipped to the image height. This pass does not alter that decoder fix.

### Deprecations

- Removed the ignored crate-level `#![macro_use]` attribute from the vendored JPEG crate. The all-features compiler had warned it is invalid on a crate and may become a hard error. No `macro_rules!` usage depended on it.
- No Rust deprecation or Clippy warnings remain in the requested checks or the all-features Clippy pass.

### Simplifications

- RFD now honors the existing `set_directory` call with the Linux Zenity fallback, so there is no Olive workaround to remove. No other dependency API clearly replaces locally maintained code.

### Major bumps

- No pending major-version Dependabot PR was found. The already-merged `rfd 0.17.2 → 0.18.0` update raises the dependency MSRV to 1.92, below Olive's 1.95 minimum, and all-features clippy compiles it successfully.
- The lockfile's transitive `pollster 0.4.0 → 1.0.3` is a major-number bump, but it is internal to `rfd`; Olive has no direct call sites or migration work.

## Deliberately left unchanged

- The core parser, renderer, UI framework (`eframe`/`egui`), networking client, and TLS versions are unchanged. `rfd` and `url` are the UI-dialog and URL-parser updates reviewed above; no unrelated version churn was introduced.
- The three `zbus` accessibility crates reported as unmaintained have no fixed upgrade in the audit database. They remain transitive through the existing GUI accessibility stack; removing that stack would change accessibility behavior without addressing a known vulnerability.
- The cookie crate's private-cookie API remains disabled because Olive uses its own site-scoped cookie jar and does not use encrypted private jars.
- The GTK4 backend and RFD hidden-file control remain unused because adopting them would add UI behavior outside this maintenance pass.
- The merged maintenance PR did not bump the package or create a release. This follow-up sets version `1.13.2` and adds the changelog entry; no tag or release is created.

## Validation and manual follow-up

Passed:

- `cargo build`
- `cargo clippy --all-targets -- -W deprecated`
- `cargo clippy --all-targets --features net -- -W deprecated`
- `cargo clippy --all-targets --all-features -- -W deprecated`
- `cargo test`
- `cargo test --features net` (run with permission for the localhost sockets used by the integration tests)
- `cargo fmt --all -- --check` and `git diff --check`
- `cargo audit` using a fresh advisory database in `/private/tmp` (1,593 advisories; 515 locked dependencies). No vulnerability or yanked-crate advisory was reported. Three informational unmaintained warnings remain: `zbus_names 4.3.5` (RUSTSEC-2026-0371), `zvariant 5.15.1` (RUSTSEC-2026-0370), and `zvariant_derive 5.15.1` (RUSTSEC-2026-0372); no fixed upgrades are available.

The all-features lint/build path was compiled, but a native UI smoke test was not run. Manual follow-up before release:

Release-prep validation on this branch also passed `cargo build --offline --locked`, default and all-features Clippy with `-W deprecated`, `cargo test --offline --locked`, and locked metadata validation for `fuzz/Cargo.toml`. The all-features Clippy run used the lockfile-pinned `psl 2.1.264` crate.

1. On Linux without an XDG desktop portal, verify the open-file dialog starts in the requested directory through the Zenity fallback. Also verify the dialog behavior on the XDG portal path.
2. Review cookie and same-site behavior on representative newly added suffixes in a real browser session. The automated tests exercise all updated rules, but not every site integration.
3. Exercise the vendored JPEG decoder with edge-height images on supported platform backends; existing test coverage does not exhaust each SIMD decoder path.

## Prepared patch changelog entry

### 1.13.2

- Update public-suffix data and add regression coverage for cookie-domain and same-site boundaries.
- Update URL, cookie, and character-decoding dependencies, including the fix for stack overflow from nested `blob:` origins.
- Fix JPEG decoding of clipped final MCU rows.
- Remove an obsolete attribute from the vendored JPEG decoder.

This entry is also added to `CHANGELOG.md` on the release-prep branch. No tag was created and no release was published.
