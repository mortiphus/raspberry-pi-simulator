# Raspberry Pi Simulator

A local simulator for developing and testing Raspberry Pi applications that use GPIO, without requiring physical hardware. The project is intended to support different applications through configurable pin mappings and adapters rather than being tied to one program.

The simulator models application-facing GPIO signals. It does not aim to reproduce the full Raspberry Pi operating system or electrical behavior. Other interfaces may be supported separately in the future.

## Current status

This project is in early development. It currently supports:

- Representing virtual pins, their modes, and their logic levels
- Detecting rising and falling level changes
- Registering pins with unique numbers and looking them up
- A local WebSocket API for registering pins, changing their levels, and listing them
- Running ordered, timed signal changes on registered input pins, once or repeating until stopped
- An interactive terminal app that exposes all of the above

There is no application adapter yet.

## Running the terminal app

```sh
cargo run
```

This opens a full-screen dashboard with a drawing of the Raspberry Pi board, an event log and a command line. Use a window of at least 80 by 24 characters. Tab completes command names, the up and down arrows recall earlier commands, Esc clears the line and Ctrl-C quits.

The numbers on the board are GPIO numbers. Click one to control that pin:

- **High** and **Low** set its level.
- **Start switching** keeps switching it between high and low. Pick how long it stays at each level from the dropdowns, or click the time and type your own, in seconds.
- **Update** applies new times to a pin that is already switching, and **Stop** ends it.

Each pin can switch at its own pace. **Stop all** stops every pin and any repeating sequence. Switching is shown on the board but not in the event log. Hold Shift (Option in some Mac terminals) to select text.

If input or output is piped, the app uses a plain `>` prompt instead.

Commands:

| Command | What it does |
| --- | --- |
| `register <pin> <input\|output> [low\|high]` | Add a pin. It starts low unless you say otherwise. |
| `set <pin> <low\|high>` | Change a pin's level and print the edge, if any. |
| `list` | Show all pins. |
| `run <pin>=<level>[:<ms>] ...` | Play a sequence on input pins once. Each step waits `<ms>` milliseconds before the next. |
| `repeat <pin>=<level>[:<ms>] ...` | Loop a sequence in the background. |
| `blink <pin> <high ms> <low ms>` | Keep switching a pin between high and low. Times go from 50 ms to 24 hours. |
| `blink <pin> off` | Stop switching a pin. |
| `stop` | Stop a repeating sequence and every switching pin. |
| `settings` | Show the settings. |
| `settings folder <path>` | Write each pin's level to `<path>/pin<N>.txt`. |
| `settings folder off` | Stop writing pin files. |
| `help`, `quit` | Show help, or leave. |

## Pin files

Set a folder and the simulator keeps one text file per pin in it. Pin 17 is `pin17.txt`, holding `1` for high or `0` for low. The file is rewritten within about 20 ms of any change, whether you click, type `set`, or a sequence or switching pin causes it. A program under test can read these files as if they were the Pi's pins.

The folder is saved in `pi-simulator-settings.json` in the directory you start the simulator from, and is used again next time. If a file cannot be written, the simulator says why and stops writing until you set the folder again.

Example session:

```
> register 17 input
registered pin 17
> run 17=high:500 17=low
pin 17: rising edge
pin 17: falling edge
sequence finished
```

Pins are kept in memory, so they are lost when you quit.

## Running the WebSocket server

The WebSocket server is still in the library (`raspberry_pi_simulator::server::run`) but `cargo run` no longer starts it. It listens on `127.0.0.1:3000` and accepts WebSocket connections at `ws://127.0.0.1:3000/ws`. All connections share one set of pins. Pins are kept in memory, so they are lost when the server stops.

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
