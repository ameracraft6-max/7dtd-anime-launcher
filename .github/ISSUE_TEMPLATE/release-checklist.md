# Release Checklist

- [ ] `build-release.bat` completed without errors
- [ ] `Launcher.exe` exists in repository root
- [ ] NSIS installer generated (`app/src-tauri/target/release/bundle/nsis/*.exe`)
- [ ] MSI installer generated (`app/src-tauri/target/release/bundle/msi/*.msi`)
- [ ] Launcher smoke test passed (`Launcher.exe` starts correctly)
- [ ] Update release notes from `.github/release-template.md`
- [ ] Upload `modpack.zip` + `manifest.json` to GitHub Release (if needed)