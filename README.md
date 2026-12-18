# adb-pairqr

Pair an Android device for Wireless Debugging by scanning a QR code in the
terminal, as Android Studio's "Pair devices using Wi-Fi" dialog does.

```
$ adb-pairqr

  (QR code)

 INFO Scan the QR code from Developer options > Wireless debugging > Pair device with QR code
 INFO Paired with 192.0.2.10:41235
```

On the device (Android 11 or later), open Developer options > Wireless
debugging > Pair device with QR code, and scan. Once paired, connect with
`adb connect` as usual, if the ADB server doesn't connect by itself.

## How it works

1. Generates a random service name and password, and shows them as a QR code.
2. Asks the ADB server every 5 seconds for the mDNS services it has
   discovered, until the device advertises a pairing service under that name.
3. Asks the ADB server to pair with it, using the password.

## Why another one

- **It talks to the ADB server directly**, over its own protocol through
  [`adb_client`](https://crates.io/crates/adb_client): no `adb pair` or
  `adb mdns services` subprocesses, and no parsing of their output, which is
  meant for people rather than programs. The only subprocess is
  `adb start-server`, when no ADB server is running yet.
- **It relies on the ADB server's own mDNS discovery** rather than browsing
  the network itself. Wherever `adb mdns services` sees your device, so does
  adb-pairqr, with no multicast access of its own needed. This should help
  where a tool doing its own mDNS can't see the network, such as WSL.
- **Same QR code as Android Studio**: same format, lengths and alphabets for
  the service name and password, drawn from a cryptographically secure
  generator. Only the service name's prefix differs, `adb-pairqr-` instead of
  `studio-`, so that an Android Studio running at the same time doesn't take
  the pairing for its own.
- **A QR code that scans on any terminal theme**: drawn with Unicode half
  blocks, explicitly black on white, as QR codes are meant to be, rather than
  in the theme's colours.
- **A single native binary**, no runtime or packages to install besides adb
  itself.

## Installing

```
cargo install --locked adb-pairqr
```

## Usage

```
adb-pairqr [-v | -vv | -vvv] [-H IPV4] [-P PORT]
```

- `-v` logs adb-pairqr's debug messages, `-vv` those of its dependencies too,
  `-vvv` everything.
- `-H` and `-P` set the ADB server's IPv4 address and port, by default
  127.0.0.1 and 5037. The server is started if it isn't running only when
  neither is given.

The QR code goes to stdout, everything else to stderr. When stdout isn't a
terminal, the QR code is written without colours, block characters as dark
modules as on paper, so it may look inverted in a dark-themed viewer.

It waits for the device as long as it takes: stop it with Ctrl-C. It exits
with status 0 once paired, 1 on any error.

## Requirements

- An ADB server with mDNS discovery available (`adb mdns check`). If none is
  running, and neither `-H` nor `-P` is given, `adb` must be in `PATH` to
  start one.
- A device with Android 11 or later, on the same network.

## Limitations

- IPv4 only: the ADB server only reports IPv4 addresses for the services it
  discovers.
- It doesn't connect to the device after pairing.

## License

Copyright (C) 2026 Simone Cimarelli

adb-pairqr is free software: you can redistribute it and/or modify it under the
terms of the GNU General Public License as published by the Free Software
Foundation, either version 3 of the License, or (at your option) any later
version. It comes with no warranty. See [LICENSE](LICENSE) for the full text.
