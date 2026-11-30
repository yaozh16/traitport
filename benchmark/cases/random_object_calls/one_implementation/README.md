# Repeated calls on randomly selected objects from one plugin

Each timed iteration selects one object from a collection and calls its method.
All objects come from one plugin. The host creates the collection before timing.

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
    H->>+P: Create the object collection
    P-->>-H: Object handle
    end
    Note over T,P: Warm-up: run the same call path below, outside the main measurement interval
    rect rgb(225, 245, 230)
    Note over T,H: Start the main measurement interval in the host: read process CPU and wall clocks
    activate T
    T->>+H: Run the measured batch
    loop Each iteration
    H->>H: Select an object
    H->>+P: Call the object method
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
