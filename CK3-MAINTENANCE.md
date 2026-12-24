# CK3 Tiger maintenance

This branch maintains the CK3 rules used by `ck3-mod-repo`. It is based on `ruonanzh/tiger` at `242f4bbcf8ee2bef72a2e83f9fb8e9eed2496df3`. The shared Rust crates and the other game packages follow the upstream workspace layout. See [README.md](README.md) for Tiger usage and [LICENSE](LICENSE) for the license.

## Build and validate

On Windows, run in a Visual Studio developer shell from the Tiger checkout. The Florin build used Rust 1.96.1 with the `x86_64-pc-windows-msvc` target.

```powershell
$env:RUSTFLAGS = "-C target-feature=+crt-static"
cargo build --locked --release --target x86_64-pc-windows-msvc -p ck3-tiger --bin ck3-tiger
$env:TIGER_CK3_BIN = (Resolve-Path .\target\x86_64-pc-windows-msvc\release\ck3-tiger.exe).Path
dumpbin /dependents $env:TIGER_CK3_BIN
Set-Location D:/ck3-mod-repo
node scripts/test-tiger-florin.mjs
node scripts/test-regression.mjs
node scripts/test-mod-check.mjs
node scripts/validate-mod.mjs reference/example_mod
Remove-Item Env:\TIGER_CK3_BIN
Remove-Item Env:\RUSTFLAGS
```

The mod repository supplies the game exports, vanilla mirror and integration tests. When releasing a new bundle, copy the tested binary there and record its source commit, build toolchain and SHA-256 in `tools/tiger/README.md`. A source patch in that directory can accompany the binary when the exact source commit has no published URL.

## Compare GUI data functions

From the Tiger checkout, point the converter at the export from CK3. The converter reads this checkout's CK3 tables by default. Set `TIGER_TABLES` to compare against a different checkout.

```powershell
$env:CK3_DATA_TYPES = 'D:/ck3-mod-repo/docs/data_types'
node scripts/convert-data-types.mjs
```

Add `--write` to generate review files for new types and bindings in `scripts/`. The converter reports changed signatures for manual review and preserves existing argument types. For a terminal function with an unregistered return, the converter uses the return type of a matching promote when their arity agrees.
