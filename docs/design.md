# Build Rust bot SDK

Status: draft / 0.1.0

Typed event models, bounded asynchronous transport, no ambient credentials, scope and audience isolation. Initial event models followed by authenticated client.

## Acceptance criteria

- Component follows the versioned protocol and fails closed on unsupported versions.
- Unit and integration tests cover invalid inputs and authorization failures.
- Cross-instance behavior is verified with independent authorities before claiming compatibility.
- No secrets in Git; document known limitations and deployment requirements.
