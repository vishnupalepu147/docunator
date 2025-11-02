[← Back to README](../README.md)

# Contributing to Docunator

- **ID:** `CONTRIB-001`
- **Status:** `Active`
- **Version:** `1.0.0`

Thank you for your interest in contributing to Docunator! This document provides guidelines and instructions for contributing to the project.

## Table of Contents

1. [Code of Conduct](#code-of-conduct)
2. [Getting Started](#getting-started)
3. [Development Workflow](#development-workflow)
4. [Coding Standards](#coding-standards)
5. [Testing](#testing)
6. [Pull Request Process](#pull-request-process)
7. [Issue Guidelines](#issue-guidelines)

## Code of Conduct

### Our Pledge

We are committed to providing a welcoming and inclusive environment for all contributors, regardless of:
- Experience level
- Gender identity and expression
- Sexual orientation
- Disability
- Personal appearance
- Body size
- Race
- Ethnicity
- Age
- Religion
- Nationality

### Expected Behavior

- Use welcoming and inclusive language
- Be respectful of differing viewpoints and experiences
- Gracefully accept constructive criticism
- Focus on what is best for the community
- Show empathy towards other community members

### Unacceptable Behavior

- Trolling, insulting/derogatory comments, and personal or political attacks
- Public or private harassment
- Publishing others' private information without explicit permission
- Other conduct which could reasonably be considered inappropriate

## Getting Started

### Prerequisites

Before you begin, ensure you have:
- Rust (stable channel) installed via rustup
- Git installed and configured
- A GitHub account
- Familiarity with Rust and basic Git workflows

### Setting Up Your Development Environment

1. **Fork the repository** on GitHub

2. **Clone your fork**:
   ```bash
   git clone https://github.com/YOUR_USERNAME/docunator.git
   cd docunator
   ```

3. **Add upstream remote**:
   ```bash
   git remote add upstream https://github.com/yourusername/docunator.git
   ```

4. **Install dependencies and build**:
   ```bash
   cargo build
   ```

5. **Run tests to verify setup**:
   ```bash
   cargo test
   ```

## Development Workflow

### Creating a Feature Branch

Always create a new branch for your work:

```bash
# Update your main branch
git checkout main
git pull upstream main

# Create a feature branch
git checkout -b feature/your-feature-name
```

Branch naming conventions:
- `feature/` - New features
- `bugfix/` - Bug fixes
- `docs/` - Documentation updates
- `refactor/` - Code refactoring
- `test/` - Test additions or modifications

### Making Changes

1. **Make your changes** following the [Coding Guidelines](./CodingGuidelines.md)

2. **Test your changes**:
   ```bash
   cargo test
   cargo clippy -- -D warnings
   cargo fmt
   ```

3. **Commit your changes**:
   ```bash
   git add .
   git commit -m "feat: add amazing feature"
   ```

### Commit Message Format

We follow the [Conventional Commits](https://www.conventionalcommits.org/) specification:

```
<type>(<scope>): <subject>

<body>

<footer>
```

**Types:**
- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation changes
- `style`: Code style changes (formatting, etc.)
- `refactor`: Code refactoring
- `test`: Adding or updating tests
- `chore`: Maintenance tasks

**Examples:**
```
feat(search): add regex support for search queries

Implemented regex-based search functionality using the regex crate.
Users can now use patterns like \w+@\w+\.\w+ to find emails.

Closes #123
```

```
fix(ui): prevent crash when closing last tab

Added check to ensure at least one tab remains open.

Fixes #456
```

## Coding Standards

All code must adhere to the [Coding Guidelines](./CodingGuidelines.md). Key points:

### Formatting
```bash
cargo fmt
```

### Linting
```bash
cargo clippy -- -D warnings -D clippy::pedantic
```

### Error Handling
- Never use `.unwrap()` or `.expect()` in production code
- Use `Result<T, E>` for fallible operations
- Use `anyhow` for application errors, `thiserror` for library errors

### Documentation
- All public APIs must have rustdoc comments
- Include examples in documentation
- Update relevant markdown docs in `Docs/`

## Testing

### Running Tests

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_name

# Run tests for specific module
cargo test scanner::tests
```

### Writing Tests

- Add unit tests in `#[cfg(test)] mod tests` at the bottom of each file
- Add integration tests in `tests/` directory
- Aim for high test coverage of new code
- Test both success and error cases

Example:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_feature_works() -> anyhow::Result<()> {
        // Arrange
        let input = "test";
        
        // Act
        let result = my_function(input)?;
        
        // Assert
        assert_eq!(result, "expected");
        Ok(())
    }
}
```

## Pull Request Process

### Before Submitting

1. **Update your branch** with latest upstream:
   ```bash
   git fetch upstream
   git rebase upstream/main
   ```

2. **Run all checks**:
   ```bash
   cargo fmt
   cargo clippy -- -D warnings
   cargo test
   ```

3. **Update documentation** if needed

4. **Push your branch**:
   ```bash
   git push origin feature/your-feature-name
   ```

### Submitting the PR

1. Go to your fork on GitHub
2. Click "New Pull Request"
3. Select your feature branch
4. Fill out the PR template:

```markdown
## Description
Brief description of changes

## Type of Change
- [ ] Bug fix
- [ ] New feature
- [ ] Breaking change
- [ ] Documentation update

## Testing
How has this been tested?

## Checklist
- [ ] Code follows style guidelines
- [ ] Self-review completed
- [ ] Comments added for complex code
- [ ] Documentation updated
- [ ] Tests added/updated
- [ ] All tests pass
- [ ] No new warnings
```

### PR Review Process

1. **Automated checks** must pass (CI, linting, tests)
2. **Code review** by at least one maintainer
3. **Address feedback** by pushing new commits
4. **Squash and merge** once approved

### After Merge

1. **Delete your branch**:
   ```bash
   git branch -d feature/your-feature-name
   git push origin --delete feature/your-feature-name
   ```

2. **Update your main branch**:
   ```bash
   git checkout main
   git pull upstream main
   ```

## Issue Guidelines

### Reporting Bugs

Use the bug report template and include:
- Clear, descriptive title
- Steps to reproduce
- Expected behavior
- Actual behavior
- Environment (OS, Rust version)
- Relevant logs or screenshots

### Requesting Features

Use the feature request template and include:
- Clear description of the feature
- Use case and motivation
- Proposed implementation (if any)
- Alternatives considered

### Asking Questions

- Check existing issues and discussions first
- Use GitHub Discussions for general questions
- Use Issues for specific problems or bugs

## Recognition

Contributors will be:
- Listed in the project's contributors page
- Mentioned in release notes for significant contributions
- Given credit in commit messages and PR descriptions

## Getting Help

- **Documentation**: Check [Docs/](../Docs/)
- **Discussions**: [GitHub Discussions](https://github.com/yourusername/docunator/discussions)
- **Issues**: [GitHub Issues](https://github.com/yourusername/docunator/issues)
- **Email**: your.email@example.com

## License

By contributing, you agree that your contributions will be licensed under the MIT License.

---

Thank you for contributing to Docunator! 🎉

[← Back to README](../README.md)
