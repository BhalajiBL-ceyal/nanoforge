# Contributing to NanoForge

Thank you for considering contributing to NanoForge! We welcome contributions from the community to help improve the project.

## Getting Started

### Prerequisites

- Rust 1.70+ (install via [rustup](https://rustup.rs/))
- Arduino CLI (see [installation guide](https://arduino.github.io/arduino-cli/installation/))
- cargo (included with Rust)

### Local Development Setup

```bash
# Clone the repository
git clone https://github.com/yourusername/nanoforge.git
cd nanoforge

# Build the project
cargo build --release

# Run tests (if applicable)
cargo test

# Run the application
cargo run
```

## Types of Contributions

### Reporting Bugs

Before creating a bug report, please check the issue list to ensure it hasn't been reported. When creating a bug report, include:

- Clear, descriptive title
- Detailed description of the exact steps to reproduce
- Specific examples to demonstrate the steps
- Description of the observed behavior and why it's problematic
- Expected behavior
- Screenshots or screen recordings (if applicable)
- Your environment (OS, Rust version, Arduino CLI version)

### Suggesting Enhancements

Enhancement suggestions are tracked as GitHub issues. When suggesting an enhancement:

- Use a clear, descriptive title
- Provide a step-by-step description of the suggested enhancement
- Provide specific examples to demonstrate the enhancement
- Describe the current behavior and explain the proposed behavior
- Explain why this enhancement would be useful

### Pull Requests

- Follow the Rust style guide
- Document new code with comments
- Include unit tests for new functionality
- Update relevant documentation
- End all files with a newline

## Development Workflow

1. **Fork** the repository
2. **Create** a branch for your feature (`git checkout -b feature/amazing-feature`)
3. **Commit** your changes (`git commit -m 'Add amazing feature'`)
4. **Push** to the branch (`git push origin feature/amazing-feature`)
5. **Open** a Pull Request

## Code Style

We follow Rust conventions:

- Run `cargo fmt` to format code
- Run `cargo clippy` to check for common mistakes
- Use meaningful variable names
- Add comments for complex logic
- Write clear commit messages

## Testing

- Write tests for new functionality
- Run `cargo test` before submitting a PR
- Ensure all tests pass on CI

## Documentation

- Update README.md if adding user-facing features
- Add comments to complex code sections
- Update relevant documentation in `/docs` folder

## Review Process

1. Maintainers will review your PR
2. Changes may be requested
3. Once approved, your PR will be merged
4. Your contribution will be credited in the release notes

## Questions?

Feel free to open an issue for questions or contact the maintainers.

Thank you for contributing! 🎉
