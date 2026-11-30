# Repeated plugin calls with borrowed 7-element fixed arrays

Each timed iteration selects a prepared input and calls the plugin with a
shared reference to a 7-element array.

Each host prepares eight contiguous arrays at the start of a system page. The
arrays have a 56-byte stride and occupy 448 bytes in total. This gives every
implementation the same page offset for each input.

```mermaid
sequenceDiagram
    box Host executable
        participant T as Host timer
        participant H as Host caller and interface binding
    end
    box PluginA .so
        participant P as PluginA entry point and object
    end
    rect rgb(240, 244, 248)
    Note over T,H: Measure loading separately, outside the main measurement interval
    H->>+P: Load the shared library and bind the interface
    P-->>-H: Interface ready
    end
    rect rgb(240, 244, 248)
    Note over T,H: Measure preparation separately, outside the main measurement interval
    H->>+P: Create a persistent object
    P-->>-H: Object handle
    H->>H: Prepare the input data
    end
    Note over T,P: Warm-up: run the same call path below, outside the main measurement interval
    rect rgb(225, 245, 230)
    Note over T,H: Start the main measurement interval in the host: read process CPU and wall clocks
    activate T
    T->>+H: Run the measured batch
    loop Each iteration
    H->>H: Select the input data to borrow
    H->>+P: Borrow the input and call the object method
    P-->>-H: Return
    end
    H-->>-T: Batch complete
    Note over T,H: End the main measurement interval in the host: read clocks and calculate batch durations
    deactivate T
    end
    Note over T,P: The host destroys its objects after the main measurement interval
```

| Diagram participant | TraitPort source for this case |
| --- | --- |
| Host caller | [host/src/main.rs](crates/traitport/host/src/main.rs) |
| Host timer | [host/src/timing.rs](crates/traitport/host/src/timing.rs) |
| Interface and binding | [interface/src/lib.rs](crates/traitport/interface/src/lib.rs) |
| PluginA .so | [plugins/plugin_a](crates/traitport/plugins/plugin_a/src/lib.rs) |
