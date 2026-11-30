# Repeated calls on randomly selected objects from multiple plugins

Each timed iteration selects an object from a collection spanning four plugins
and calls that object's implementation. The TraitPort host builds the collection
with `PluginTraitAMixedMethod::call` during preparation. Each row stores a one-word
state and its method address. The previous call result selects the next row.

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
    H->>+Q: Load the shared library and bind the interface
    Q-->>-H: Interface ready
    H->>+R: Load the shared library and bind the interface
    R-->>-H: Interface ready
    H->>+S: Load the shared library and bind the interface
    S-->>-H: Interface ready
    end
    rect rgb(240, 244, 248)
    Note over T,H: Measure preparation separately, outside the main measurement interval
    H->>+P: Create objects from this plugin
    P-->>-H: Object handle
    H->>+Q: Create objects from this plugin
    Q-->>-H: Object handle
    H->>+R: Create objects from this plugin
    R-->>-H: Object handle
    H->>+S: Create objects from this plugin
    S-->>-H: Object handle
    Note over H,S: The host stores the collection of objects from all plugins
    end
    Note over T,S: Warm-up: run the same call path below, outside the main measurement interval
    rect rgb(225, 245, 230)
    Note over T,H: Start the main measurement interval in the host: read process CPU and wall clocks
    activate T
    T->>+H: Run the measured batch
    loop Each iteration
    H->>H: Select an object
    alt Object belongs to PluginA1
    H->>+P: Call the selected object method
    P-->>-H: Return
    else Object belongs to PluginA2
    H->>+Q: Call the selected object method
    Q-->>-H: Return
    else Object belongs to PluginA3
    H->>+R: Call the selected object method
    R-->>-H: Return
    else Object belongs to PluginA4
    H->>+S: Call the selected object method
    S-->>-H: Return
    end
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
