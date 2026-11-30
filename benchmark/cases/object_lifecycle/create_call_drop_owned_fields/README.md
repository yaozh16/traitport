# Repeated plugin object creation, method call & destruction

Each timed iteration creates one plugin object, calls its method and destroys
it. The TraitPort provider uses `cached_overflow(256)` to retain up to one vacant
outer allocation per thread. The measured work includes constructing and dropping
the owned string, entries and offset vector on each iteration. The host keeps the
plugin loaded for the process lifetime.
[Allocation cache lifetime](../../../../docs/guides/storage.md#reuse-an-allocation-on-the-same-thread)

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
    Note over T,P: Object creation stays inside the measured loop below
    end
    Note over T,P: Warm-up: run the same call path below, outside the main measurement interval
    rect rgb(225, 245, 230)
    Note over T,H: Start the main measurement interval in the host: read process CPU and wall clocks
    activate T
    T->>+H: Run the measured batch
    loop Each iteration
    H->>+P: Create an object
    P-->>-H: Object handle
    H->>+P: Call the object method
    P-->>-H: Return
    H->>+P: Destroy the object
    P-->>-H: Deallocation complete
    end
    H-->>-T: Batch complete
    Note over T,H: End the main measurement interval in the host: read clocks and calculate batch durations
    deactivate T
    end
```

| Diagram participant | TraitPort source for this case |
| --- | --- |
| Host caller | [host/src/main.rs](crates/traitport/host/src/main.rs) |
| Host timer | [host/src/timing.rs](crates/traitport/host/src/timing.rs) |
| Interface and binding | [interface/src/lib.rs](crates/traitport/interface/src/lib.rs) |
| PluginA .so | [plugins/plugin_a](crates/traitport/plugins/plugin_a/src/lib.rs) |
