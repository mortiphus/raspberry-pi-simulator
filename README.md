# Raspberry Pi Simulator

A local simulator for testing Raspberry Pi applications that interact with GPIO without requiring a physical Pi. The goal is to provide a configurable interface for driving virtual pin levels and signal sequences, with a local API that applications can connect to during development.

## Initial focus

The first integration target is the `banner_eye` bird-counting application and its dashboard workflow. The simulator is intended to grow into a reusable tool for other Raspberry Pi programs through configurable pin mappings and application-side adapters.

This project will simulate application-facing signals; it is not intended to reproduce the full Raspberry Pi operating system or electrical behavior. Interfaces beyond GPIO may require separate support.

## Status

Project scaffold only. Design and implementation have not started.
