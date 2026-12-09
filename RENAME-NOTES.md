# Rename notes: JohnView

Applied by johnview-rename.py. Source tree renamed from OccluView to JohnView.

- Bundle identifier and UTI prefix: `ai.johnview`
- Update manifest: disabled (`updates.invalid`), so this build cannot pull upstream releases
- Files rewritten: 457
- Paths renamed: 41

## Still to do by hand

- Build it once (`install/macos/build-app.sh`) and check every user-facing string you care about.
- Replace the app icon in `install/assets/` if you want your own mark.
- If you ever publish releases, pass `--enable-updates --repo owner/name` and ship your own minisign key;
  the upstream public key in `crates/occluview-update/src/lib.rs` verifies their manifests, not yours.
- LICENSE, NOTICE and THIRD-PARTY-NOTICES are untouched: Apache-2.0 requires keeping them.

## References that still name the upstream project

- `.github/CODEOWNERS` contains `occlutrace`
- `NOTICE` contains `occlutrace`
- `THIRD-PARTY-NOTICES-NATIVE.md` contains `occluview`
- `THIRD-PARTY-NOTICES.md` contains `OccluView`
- `fuzz/seeds/dispatch/one_triangle.obj` contains `occluview`
