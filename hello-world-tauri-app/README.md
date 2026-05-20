# Tauri Binary Runner

A cross-platform desktop application that automatically detects the operating system and executes the appropriate precompiled C++ binary.

## Features

- ✅ Cross-platform support (Windows & Linux)
- ✅ Automatic OS detection
- ✅ Secure binary execution
- ✅ Modern UI with Tauri
- ✅ 100% test coverage
- ✅ CI/CD with GitHub Actions

## Installation

### Linux (Ubuntu/Debian)
```bash
sudo dpkg -i tauri-binary-runner_1.0.0_amd64.deb
```

### Windows
Run the `.msi` installer from the releases page.

## Development

### Prerequisites
- Node.js 20+
- Rust 1.70+
- Build tools (see documentation)

### Setup
```bash
npm install
```

### Development mode
```bash
npm run tauri dev
```

### Build
```bash
npm run tauri build
```

### Run tests
```bash
npm test
npm run coverage
```

### Linting
```bash
npm run lint:rust
npm run lint:js
npm run format:rust
npm run format:js
```

## Project Structure

```
tauri-binary-runner/
├── .github/workflows/    # CI/CD pipelines
├── cpp/                  # C++ source code
├── src/                  # Frontend (HTML/CSS/JS)
├── src-tauri/           # Rust backend
│   ├── src/             # Rust source
│   └── binaries/        # Precompiled binaries
├── tests/               # Integration tests
└── docs/                # Documentation
```

## Testing

This project maintains 100% code coverage:
- Unit tests for all Rust functions
- Integration tests for binary execution
- Linting with zero warnings

## License

MIT License - see LICENSE file for details

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes with tests
4. Ensure 100% coverage and linting passes
5. Submit a pull request
