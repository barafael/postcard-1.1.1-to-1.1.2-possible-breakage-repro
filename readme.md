# Postcard seems to behave differently between versions 1.1.1 and 1.1.2

This repo contains a simple ping-pong usb serial firmware for pico 1. The client pings, the pico pongs.
However, on versions >=1.1.2, the example stops working correctly.

postcard 1.1.1 is used as a workspace dependency and separately in the firmware, because the client and the firmware can't be in the same workspace.

# Required for repro

* PC with usb port
* Raspberry Pi Pico 1
* Micro USB cable

## Working behaviour

Each ping results in an immediate pong.

## Unexpected behaviour

Use postcard 1.1.2 instead by commenting in the two Cargo.toml lines in this repo which contain `# breaks`.
After 2 pings, the client exits with errors.
