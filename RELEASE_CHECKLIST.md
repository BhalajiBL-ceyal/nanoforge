# Release Checklist

Use this checklist to prepare for each NanoForge release.

## Pre-Release Preparation (1-2 weeks before)

### Planning
- [ ] Determine version number (semantic versioning)
- [ ] Review merged PRs since last release
- [ ] Plan major features/fixes for this release
- [ ] Create GitHub milestone for next version
- [ ] Assign issues to release milestone

### Code Freeze
- [ ] Branch: `git checkout -b release/v0.X.Y`
- [ ] Merge only critical bug fixes from this point
- [ ] Announce code freeze to team

## Technical Verification (1 week before)

### Testing
- [ ] Run full test suite: `cargo test --release`
- [ ] Run clippy: `cargo clippy -- -D warnings`
- [ ] Run formatter: `cargo fmt --check`
- [ ] Security audit: `cargo audit`
- [ ] Manual testing on all platforms:
  - [ ] Linux (x86_64)
  - [ ] Windows (x86_64)
  - [ ] macOS (x86_64)
  - [ ] macOS (ARM64/M1)
- [ ] Test on real Arduino hardware
- [ ] Test all major workflows:
  - [ ] Compile & upload
  - [ ] Serial monitor
  - [ ] Data logging
  - [ ] Model training
  - [ ] Anomaly detection

### Documentation
- [ ] Update CHANGELOG.md with all changes
- [ ] Update README.md if needed:
  - [ ] Feature list
  - [ ] Screenshots
  - [ ] Version number
  - [ ] Links
- [ ] Update docs/ folder
- [ ] Generate API documentation: `cargo doc --no-deps`
- [ ] Review CODE_REVIEW_REPORT.md
- [ ] Check for broken links in documentation

### Code Changes
- [ ] Update version in Cargo.toml:
  ```toml
  [package]
  version = "0.X.Y"
  ```
- [ ] Verify Cargo.lock is up to date
- [ ] Check Cargo.toml dependencies for security
- [ ] Remove any debug code or comments
- [ ] Ensure no secrets/credentials in repo

## Release Day

### Pre-Release Builds

#### Build Artifacts
```bash
# Clean build
cargo clean

# Linux x86_64
cargo build --release
# → ./target/release/nanoforge

# Windows (on Windows machine)
cargo build --release
# → ./target/release/nanoforge.exe

# macOS x86_64
cargo build --target x86_64-apple-darwin --release

# macOS ARM64
cargo build --target aarch64-apple-darwin --release

# Create universal binary (macOS)
lipo -create \
  target/x86_64-apple-darwin/release/nanoforge \
  target/aarch64-apple-darwin/release/nanoforge \
  -output nanoforge-universal
```

- [ ] Verify binary sizes are reasonable
- [ ] Verify binaries work on test systems
- [ ] Create checksums:
  ```bash
  sha256sum nanoforge-* > SHA256SUMS
  ```

#### Code Signing (Optional but Recommended)
- [ ] Windows: Sign .exe and .msi with code certificate
- [ ] macOS: Sign binary and notarize with Apple
- [ ] Linux: No signing required (AppImage signs itself)

### Git Operations

- [ ] Commit version bump:
  ```bash
  git add Cargo.toml CHANGELOG.md
  git commit -m "chore: bump version to 0.X.Y"
  ```

- [ ] Create annotated tag:
  ```bash
  git tag -a v0.X.Y -m "Release version 0.X.Y

  Major features:
  - Feature 1
  - Feature 2

  Bug fixes:
  - Fix 1
  - Fix 2"
  ```

- [ ] Verify tag:
  ```bash
  git show v0.X.Y
  ```

- [ ] Push to repository:
  ```bash
  git push origin release/v0.X.Y
  git push origin v0.X.Y
  ```

- [ ] Create pull request on GitHub
- [ ] Merge PR after approval
- [ ] Delete release branch

### GitHub Release

- [ ] Go to GitHub Releases page
- [ ] Click "Create a new release"
- [ ] Select tag: `v0.X.Y`
- [ ] Title: `NanoForge v0.X.Y`
- [ ] Description:
  ```markdown
  # NanoForge v0.X.Y

  ## Features
  - Feature 1
  - Feature 2

  ## Bug Fixes
  - Fix 1
  - Fix 2

  ## Breaking Changes
  - (if any)

  ## Thanks to Contributors
  - @contributor1
  - @contributor2

  ## Installation
  Download the appropriate binary for your platform below.

  ### Checksums
  See SHA256SUMS.txt for verifying downloads.
  ```

- [ ] Attach binaries:
  - [ ] nanoforge-linux-x86_64
  - [ ] nanoforge-windows-x64.exe
  - [ ] nanoforge-windows-x64.msi
  - [ ] nanoforge-macos-x86_64
  - [ ] nanoforge-macos-arm64
  - [ ] nanoforge-macos-universal
  - [ ] SHA256SUMS.txt

- [ ] Publish release

### Package Manager Releases

#### Homebrew (macOS)
```bash
# Update formula in homebrew-nanoforge tap
# File: Formula/nanoforge.rb

cd path/to/homebrew-nanoforge
# Update: url, sha256, version
git add Formula/nanoforge.rb
git commit -m "nanoforge: bump to v0.X.Y"
git push
```
- [ ] Test: `brew tap nanoforge/nanoforge && brew install nanoforge`

#### Winget (Windows)
```bash
# Create or update manifest
```
- [ ] Submit PR to winget-pkgs repository

#### Linux (APT/RPM)
```bash
# Create .deb package
cargo install cargo-deb
cargo deb --release

# Create .rpm package
cargo install cargo-rpm
cargo rpm build --release
```
- [ ] Upload to appropriate repositories

### Verification

- [ ] Download binary from GitHub Release
- [ ] Verify checksum: `sha256sum -c SHA256SUMS.txt`
- [ ] Test binary works on clean system
- [ ] Test installation from package managers
- [ ] Verify no crashes or errors
- [ ] Test basic workflows (compile, upload, etc.)

## Post-Release

### Documentation
- [ ] Update website with new version (if applicable)
- [ ] Update download page
- [ ] Publish release notes on blog
- [ ] Post announcement on social media:
  - [ ] Twitter
  - [ ] GitHub Discussions
  - [ ] Reddit (if applicable)
  - [ ] Discord (if applicable)

### Announcement
- [ ] Email newsletter (if applicable)
- [ ] Tag contributors in thank you message
- [ ] Mark GitHub milestone as complete
- [ ] Close related issues
- [ ] Create next version milestone

### Monitoring
- [ ] Watch GitHub Issues for bug reports
- [ ] Monitor error reports (if telemetry enabled)
- [ ] Be ready for hotfix if critical issues found
- [ ] Respond to user feedback

### Maintenance
- [ ] Update branch: `main` ← `release/v0.X.Y`
- [ ] Delete release branch
- [ ] Start `develop` branch from new `main`
- [ ] Update version in `main` to next pre-release:
  ```toml
  version = "0.X.Y-dev"
  ```

## Hotfix Procedure

If critical bug found after release:

1. Create hotfix branch:
   ```bash
   git checkout -b hotfix/v0.X.Y-fix1 v0.X.Y
   ```

2. Fix bug and test thoroughly

3. Bump patch version:
   ```toml
   version = "0.X.Y+1"
   ```

4. Update CHANGELOG.md

5. Tag and release:
   ```bash
   git tag -a v0.X.Y+1 -m "Hotfix"
   git push origin hotfix/v0.X.Y-fix1 --tags
   ```

6. Create hotfix release on GitHub

7. Merge back to main

## Version History Template

```markdown
## [v0.X.Y] - YYYY-MM-DD

### Added
- New feature 1
- New feature 2

### Changed
- Modified feature 1
- Updated dependency X to v1.2.3

### Fixed
- Bug fix 1
- Bug fix 2

### Deprecated
- Old API (use NewAPI instead)

### Removed
- Removed feature (deprecated in v0.X.Y-1)

### Security
- Fixed security issue #123

### Known Issues
- Known issue 1 (workaround: ...)
```

## Tools & Resources

### Required Tools
- Git
- Rust toolchain
- cargo-deb (Linux)
- cargo-rpm (RPM)
- Signing tools (for code signing)

### Useful Commands
```bash
# Check what changed since last tag
git log v0.X.Y..HEAD --oneline

# Generate changelog automatically
git log v0.X-1.Y..HEAD --pretty=format:"- %s"

# Create release notes
github-changelog-generator --token YOUR_TOKEN
```

## Release Frequency

- **Patch releases** (0.X.Y): As needed for bug fixes (usually within 1-2 weeks)
- **Minor releases** (0.X.0): Quarterly (features, improvements)
- **Major releases** (X.0.0): Annually or as significant milestones

## Sign-Off

- [ ] Release Lead: _________________ Date: _______
- [ ] QA Verification: ______________ Date: _______
- [ ] Project Owner: ________________ Date: _______

---

**Last Updated**: 2025-06-20  
**Next Review**: After v0.3.0 release
