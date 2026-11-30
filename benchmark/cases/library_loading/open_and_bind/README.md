# Load shared library & bind interface

Each sample measures one shared library open and interface bind. Timing starts
before the open and ends when the interface is ready.

```mermaid
sequenceDiagram
    box Host executable
        participant T as Host timer
        participant H as Host caller and interface binding
    end
    box PluginA .so
        participant P as PluginA entry point and object
    end
    rect rgb(225, 245, 230)
    Note over T,H: Start the main measurement interval: loading and binding
    activate T
    T->>+H: Open the shared library and obtain the interface
    H->>+P: Load the shared library and access its exported interface
    P-->>-H: Exported interface
    H->>H: Complete interface binding
    H-->>-T: Interface ready
    Note over T,H: End the main measurement interval and record one load and binding duration
    deactivate T
    end
```

| Diagram participant | TraitPort source for this case |
| --- | --- |
| Host caller | [host/src/main.rs](crates/traitport/host/src/main.rs) |
| Host timer | [host/src/timing.rs](crates/traitport/host/src/timing.rs) |
| Interface and binding | [interface/src/lib.rs](crates/traitport/interface/src/lib.rs) |
| PluginA .so | [plugins/plugin_a](crates/traitport/plugins/plugin_a/src/lib.rs) |
