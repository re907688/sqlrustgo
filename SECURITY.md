# Security Policy

## Supported Versions

| Version | Supported          |
| ------- | ------------------ |
| 1.0.x   | :white_check_mark: |
| < 1.0   | :x:                |

## Reporting a Vulnerability

If you discover a security vulnerability, please report it to the project maintainers.

## Security Scanning

This project uses the following tools for security scanning:

- `cargo audit`: Scans dependencies for known vulnerabilities
- `cargo clippy`: Lints code for potential security issues
- Dependabot: Automated dependency updates

## Security Best Practices

- All dependencies are pinned to specific versions
- CI pipeline runs security checks on every PR
- Release gate script includes audit checks
