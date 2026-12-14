# Raspberry Pi Simulator

A local simulator for developing and testing Raspberry Pi applications that use GPIO, without requiring physical hardware. The project is intended to support different applications through configurable pin mappings and adapters rather than being tied to one program.

The simulator models application-facing GPIO signals. It does not aim to reproduce the full Raspberry Pi operating system or electrical behavior. Other interfaces may be supported separately in the future.

## Current status

This project is in early development. The current in-memory GPIO model supports:

- Representing virtual pins, their modes, and their logic levels
- Detecting rising and falling level changes
- Registering pins with unique numbers and looking them up

There is no local API, signal-sequence runner, or application adapter yet.

## Development

Run the test suite with:

```sh
cargo test
```

Run the current program with:

```sh
cargo run
```

## License

This project is licensed under the MIT License. See [LICENSE](LICENSE) for details.
