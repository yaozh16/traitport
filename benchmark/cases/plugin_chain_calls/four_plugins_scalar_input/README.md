# Repeated calls through four plugins

Each timed operation is a round trip through all four plugins.

- **Loading.** The host opens and binds the first plugin.
- **Preparation.** The first three plugins each load the next plugin during construction.

```mermaid
sequenceDiagram
    box Host executable
        participant T as Host timer
        participant H as Host caller and interface binding
    end
    box PluginA1 .so
        participant P as PluginA1 entry point and object
    end
    box PluginA2 .so
        participant Q as PluginA2 entry point and object
    end
    box PluginA3 .so
        participant R as PluginA3 entry point and object
    end
    box PluginA4 .so
        participant S as PluginA4 entry point and object
    end
    rect rgb(240, 244, 248)
    Note over T,H: Measure loading separately, outside the main measurement interval
    H->>+P: Load the shared library and bind the interface
    P-->>-H: Interface ready
    end
    rect rgb(240, 244, 248)
    Note over T,H: Measure preparation separately, outside the main measurement interval
    H->>+P: Create the first plugin object
    P->>+Q: Load and bind the next plugin, then create its object
    Q->>+R: Load and bind the next plugin, then create its object
    R->>+S: Load and bind the fourth plugin, then create its object
    S-->>-R: PluginA4 object
    R-->>-Q: PluginA3 object
    Q-->>-P: PluginA2 object
    P-->>-H: PluginA1 object
    end
    Note over T,S: Warm-up: run the same call path below, outside the main measurement interval
    rect rgb(225, 245, 230)
    Note over T,H: Start the main measurement interval in the host: read process CPU and wall clocks
    activate T
    T->>+H: Run the measured batch
    loop Each iteration
    H->>+P: Call the first plugin object method
    P->>+Q: Call the next plugin
    Q->>+R: Call the next plugin
    R->>+S: Call the fourth plugin
    S-->>-R: Return
    R-->>-Q: Return
    Q-->>-P: Return
    P-->>-H: Return to the host
    end
    H-->>-T: Batch complete
    Note over T,H: End the main measurement interval in the host: read clocks and calculate batch durations
    deactivate T
    end
    Note over T,S: The host destroys its objects after the main measurement interval
```

| Diagram participant | TraitPort source for this case |
| --- | --- |
| Host caller | [host/src/main.rs](crates/traitport/host/src/main.rs) |
| Host timer | [host/src/timing.rs](crates/traitport/host/src/timing.rs) |
| Interface and binding | [interface/src/lib.rs](crates/traitport/interface/src/lib.rs) |
| PluginA1 .so | [plugins/plugin_a1](crates/traitport/plugins/plugin_a1/src/lib.rs) |
| PluginA2 .so | [plugins/plugin_a2](crates/traitport/plugins/plugin_a2/src/lib.rs) |
| PluginA3 .so | [plugins/plugin_a3](crates/traitport/plugins/plugin_a3/src/lib.rs) |
| PluginA4 .so | [plugins/plugin_a4](crates/traitport/plugins/plugin_a4/src/lib.rs) |
