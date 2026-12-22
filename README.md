# Raspberry Pi Simulator

A local simulator for developing and testing Raspberry Pi applications that use GPIO, without requiring physical hardware. The project is intended to support different applications through configurable pin mappings and adapters rather than being tied to one program.

The simulator models application-facing GPIO signals. It does not aim to reproduce the full Raspberry Pi operating system or electrical behavior. Other interfaces may be supported separately in the future.

## Current status

This project is in early development. It currently supports:

- Representing virtual pins, their modes, and their logic levels
- Detecting rising and falling level changes
- Registering pins with unique numbers and looking them up
- A local WebSocket API for registering pins, changing their levels, and listing them
- Running ordered, timed signal changes on registered input pins through the library API

The sequence runner is not exposed through the WebSocket API yet, and there is no application adapter.

## Running the server

```sh
cargo run
```

The server listens on `127.0.0.1:3000` and accepts WebSocket connections at `ws://127.0.0.1:3000/ws`. All connections share one set of pins. Pins are kept in memory, so they are lost when the server stops.

## WebSocket API

Clients send JSON text messages. Every message has a `type` and an `id`. The server echoes the `id` back in its reply, so a client can match each reply to its request.

### Requests

Register a pin. `mode` is `input` or `output`, and `initial_level` is `low` or `high`:

```json
{"type":"register_pin","id":"1","number":17,"mode":"output","initial_level":"low"}
```

Change a pin's level:

```json
{"type":"set_pin_level","id":"2","number":17,"level":"high"}
```

List every registered pin:

```json
{"type":"list_pins","id":"3"}
```

### Replies

| Reply `type` | Sent when | Example |
| --- | --- | --- |
| `pin_registered` | A pin was registered | `{"type":"pin_registered","id":"1","number":17}` |
| `pin_level_changed` | A pin's level was set | `{"type":"pin_level_changed","id":"2","number":17,"level":"high"}` |
| `pin_list` | After `list_pins` | `{"type":"pin_list","id":"3","pins":[{"number":17,"mode":"output","level":"high"}]}` |
| `error` | The request was understood but failed, for example registering a pin number twice or setting a pin that does not exist | `{"type":"error","id":"1","message":"PinAlreadyRegistered { number: 17 }"}` |
| `invalid_message` | The message could not be parsed. It has no `id`, because none could be read | ``{"type":"invalid_message","message":"missing field `number`"}`` |

The text in `message` is meant for people to read. Its wording may change, so clients should not depend on it.

An `invalid_message` reply does not close the connection.

### Trying it

With [websocat](https://github.com/vi/websocat) installed, run `websocat ws://127.0.0.1:3000/ws`, then paste a request and press Enter. In a browser's developer console you can use:

```js
ws = new WebSocket("ws://127.0.0.1:3000/ws");
ws.onmessage = (e) => console.log(e.data);
ws.send('{"type":"list_pins","id":"1"}');
```

## License

This project is licensed under the MIT License. See [LICENSE](LICENSE) for details.
