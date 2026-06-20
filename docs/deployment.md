# Deployment Guide

## Building Release Binaries

### Step 1: Prepare for Release

```bash
# Ensure all tests pass
cargo test --release

# Update version in Cargo.toml
# Semantic versioning: MAJOR.MINOR.PATCH
[package]
version = "0.3.0"

# Update CHANGELOG.md with new version and changes

# Commit and tag
git add Cargo.toml CHANGELOG.md
git commit -m "chore: bump version to 0.3.0"
git tag -a v0.3.0 -m "Release version 0.3.0"
git push origin main --tags
```

### Step 2: Build for Multiple Platforms

#### Linux (x86_64)
```bash
# Ubuntu 20.04 or later recommended
cargo build --release

# Output: target/release/nanoforge
```

#### Windows (x86_64)
```bash
# Windows 10 or later required
cargo build --release

# Output: target/release/nanoforge.exe
```

#### macOS (x86_64 + ARM64)
```bash
# x86_64
cargo build --target x86_64-apple-darwin --release

# Apple Silicon (M1/M2)
rustup target add aarch64-apple-darwin
cargo build --target aarch64-apple-darwin --release

# Universal binary
lipo -create \
  target/x86_64-apple-darwin/release/nanoforge \
  target/aarch64-apple-darwin/release/nanoforge \
  -output nanoforge-universal
```

### Step 3: Create Installers

#### Windows MSI Installer

Prerequisites:
```bash
cargo install cargo-wix
```

Create `wix/main.wxs` for installer configuration, then:

```bash
cargo wix --release
# Output: target/wix/nanoforge-0.3.0-x64.msi
```

#### macOS DMG/PKG

```bash
# Create app bundle structure
mkdir -p target/NanoForge.app/Contents/{MacOS,Resources}
cp target/release/nanoforge target/NanoForge.app/Contents/MacOS/
cp assets/icon.icns target/NanoForge.app/Contents/Resources/

# Create DMG
hdiutil create -volname NanoForge -srcfolder target -ov -format UDZO nanoforge-0.3.0.dmg
```

#### Linux AppImage

```bash
cargo install cargo-appimage

# Create AppImage
cargo appimage
# Output: target/appimage/nanoforge-x86_64.AppImage
```

### Step 4: Code Signing (Optional but Recommended)

#### Windows Code Signing
```bash
# Using SignTool (Windows SDK)
signtool sign /f certificate.pfx /p password /t http://timestamp.server \
  nanoforge-0.3.0-x64.msi
```

#### macOS Code Signing
```bash
# Sign binary
codesign --sign "Developer ID Application" nanoforge

# Notarize for distribution
xcrun altool --notarize-app --file nanoforge-0.3.0.dmg \
  --primary-bundle-id dev.nanoforge
```

## Distribution Methods

### GitHub Releases

```bash
# Push tag to trigger GitHub Actions
git push origin v0.3.0

# GitHub Actions will:
# 1. Build for all platforms
# 2. Create release artifacts
# 3. Upload to Releases page
```

### Package Managers

#### Homebrew (macOS)
```bash
# Create tap repository
# https://github.com/nanoforge/homebrew-nanoforge

# Formula in Formula/nanoforge.rb:
class Nanoforge < Formula
  desc "Edge AI development environment for Arduino"
  homepage "https://github.com/nanoforge/nanoforge"
  url "https://github.com/nanoforge/nanoforge/releases/download/v0.3.0/nanoforge-0.3.0.tar.gz"
  sha256 "hash_here"
  license "MIT"

  def install
    bin.install "nanoforge"
  end
end

# Install:
# brew tap nanoforge/nanoforge
# brew install nanoforge
```

#### Chocolatey (Windows)
```bash
# Create package
choco new nanoforge --version 0.3.0

# Update nanoforge.nuspec with download URL
# Pack:
choco pack

# Push to Chocolatey (requires account)
choco push nanoforge.0.3.0.nupkg
```

#### Linux Package Managers

**APT (Debian/Ubuntu)**
```bash
# Create .deb package using cargo-deb
cargo install cargo-deb
cargo deb --release
```

**RPM (Fedora/RHEL)**
```bash
# Create .rpm package using cargo-rpm
cargo install cargo-rpm
cargo rpm build --release
```

### Docker Distribution

Create `Dockerfile`:

```dockerfile
FROM rust:1.70 as builder

WORKDIR /build
COPY . .

RUN apt-get update && apt-get install -y arduino-cli
RUN cargo build --release

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y arduino-cli
COPY --from=builder /build/target/release/nanoforge /usr/local/bin/

ENTRYPOINT ["nanoforge"]
```

Build and push:

```bash
docker build -t nanoforge:0.3.0 .
docker tag nanoforge:0.3.0 nanoforge:latest
docker push nanoforge:0.3.0
```

## Deployment Environments

### Development Environment

```bash
# Development mode with debug output
RUST_LOG=debug cargo run

# Auto-reload on changes
cargo watch -x run
```

### Staging Environment

```bash
# Build release with debug symbols
cargo build --release --profile staging

# Test against test hardware
# Test all features
```

### Production Environment

```bash
# Production release
cargo build --release --profile release

# Verify:
# - All tests pass
# - No security warnings
# - Performance benchmarks met
# - Cross-platform compatibility verified
```

## Deployment Checklist

### Pre-Release
- [ ] All tests passing (cargo test)
- [ ] Code formatted (cargo fmt)
- [ ] No clippy warnings (cargo clippy -- -D warnings)
- [ ] Security audit passing (cargo audit)
- [ ] CHANGELOG.md updated
- [ ] Version bumped in Cargo.toml
- [ ] Documentation updated
- [ ] README reflects new features

### Build Process
- [ ] Linux build successful
- [ ] Windows build successful
- [ ] macOS build successful (both x86_64 and ARM64)
- [ ] All artifacts signed (if applicable)
- [ ] File sizes reasonable
- [ ] Binary permissions correct

### Post-Release
- [ ] GitHub Release created with binaries
- [ ] GitHub Release tagged correctly
- [ ] Release notes published
- [ ] Package managers updated
- [ ] Documentation updated
- [ ] Announcement posted
- [ ] Issues/PRs triaged

## Rollback Procedure

If deployment has critical issues:

```bash
# Create rollback tag
git tag -a v0.2.0-rollback -m "Rollback from v0.3.0"
git push origin v0.2.0-rollback

# Update GitHub Release to mark as pre-release
# Delete faulty binaries
# Re-release previous version
```

## Monitoring Post-Deployment

### Telemetry (Optional)

```bash
# Check for common issues in GitHub Issues
# Monitor crash reports (if enabled)
# Track feature usage feedback
```

### Performance Metrics

```bash
# Monitor build times
# Track memory usage reports
# Monitor user feedback
```

## Update Instructions for Users

### Manual Update

```bash
# Download latest binary from Releases
# Replace old binary with new one
# Restart application
```

### Automatic Updates (Future)

Recommended approach for v0.4.0+:

1. Implement update checker in app
2. Download latest release in background
3. Notify user of available update
4. Allow user to trigger update
5. Restart app with new version

Implementation reference:
- Check GitHub Releases API: `GET /repos/nanoforge/nanoforge/releases/latest`
- Compare versions
- Download binary with progress indicator
- Verify signature
- Replace binary
- Restart application

## Troubleshooting Deployment

### Build Fails on CI

1. Check CI logs for error
2. Reproduce locally: `cargo build --release`
3. Fix dependency or compilation issue
4. Push fix and rebuild

### Binary Not Working on User System

1. Check system requirements
2. Verify binary architecture matches
3. Ensure all dependencies available
4. Provide troubleshooting guide

### Performance Issues in Production

1. Profile with `perf` or equivalent
2. Identify bottleneck
3. Optimize code path
4. Release patch version

See [troubleshooting.md](troubleshooting.md) for more help.
