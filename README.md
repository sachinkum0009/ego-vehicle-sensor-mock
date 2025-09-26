# ego-vehicle-sensor-mock

There are two binaries produced:

* `ego-vehicle-sensor-publisher`
* `ego-vehicle-sensor-subscriber`

## Building

To build them:

```shell
cargo build --bin ego-vehicle-sensor-publisher
cargo build --bin ego-vehicle-sensor-subscriber
```

## Running

Subscriber:

```shell
cargo run --bin ego-vehicle-sensor-subscriber -- ./sensor-uprotocol-configs.json5
```

Publisher:

```shell
cargo run --bin ego-vehicle-sensor-publisher -- ./sensor-uprotocol-configs.json5
```

## Expectation

If you run both `ego-vehicle-sensor-publisher` and `ego-vehicle-sensor-subscriber` you will see logs printed in both. The publsher will show when it's published sensor messages over uProtocol-over-Zenoh. The subscriber will show when it's received sensor messages over uProtocol-over-Zenoh.

## Typical use

Can be used to troubleshoot the `EgoVehicle` communication with CARLA Server and forwarding over uProtocol-over-Zenoh.
