# Repeated plugin-to-plugin calls through a single host callback

Each timed operation covers a round trip through two plugins. The host calls
the caller plugin, which invokes the host callback. The callback calls the
target plugin, and the result returns along the same path. The host loads
both plugins and registers the callback before timing.

```mermaid
sequenceDiagram
    box Host executable
        participant T as Host timer
        participant H as Host caller and interface binding
        participant C as Host callback
    end
    box Callback caller plugin .so
        participant P as Callback caller plugin entry point and object
    end
    box Callback target plugin .so
        participant Q as Callback target plugin entry point and object
    end
    rect rgb(240, 244, 248)
    Note over T,H: Measure loading separately, outside the main measurement interval
    H->>+P: Load the shared library and bind the interface
    P-->>-H: Interface ready
    H->>+Q: Load the shared library and bind the interface
    Q-->>-H: Interface ready
    end
    rect rgb(240, 244, 248)
    Note over T,H: Measure preparation separately, outside the main measurement interval
    H->>+Q: Create the callback target object
    Q-->>-H: Callback target object handle
    H->>C: Prepare the host closure
    H->>+P: Create the callback caller object with the host callback
    P-->>-H: Callback caller object handle
    end
    Note over T,Q: Warm-up: run the same call path below, outside the main measurement interval
    rect rgb(225, 245, 230)
    Note over T,H: Start the main measurement interval in the host: read process CPU and wall clocks
    activate T
    T->>+H: Run the measured batch
    loop Each iteration
    H->>+P: Call the callback caller object method
    P->>+C: Call the host callback
    C->>+Q: Call the callback target object method
    Q-->>-C: Return
    C-->>-P: Callback returns
    P-->>-H: Return to the host
    end
    H-->>-T: Batch complete
    Note over T,H: End the main measurement interval in the host: read clocks and calculate batch durations
    deactivate T
    end
    Note over T,Q: The host destroys its objects after the main measurement interval
```

| Diagram participant | TraitPort source for this case |
| --- | --- |
| Host caller | [host/src/main.rs](crates/traitport/host/src/main.rs) |
| Host timer | [host/src/timing.rs](crates/traitport/host/src/timing.rs) |
| Interface and binding | [interface/src/lib.rs](crates/traitport/interface/src/lib.rs) |
| Host callback | [host/src/main.rs](crates/traitport/host/src/main.rs) |
| Callback caller plugin .so | [plugins/callback_caller](crates/traitport/plugins/callback_caller/src/lib.rs) |
| Callback target plugin .so | [plugins/callback_target](crates/traitport/plugins/callback_target/src/lib.rs) |

TraitPort declares separate `Caller<'event>` and `Target` interfaces. The host
registers its routing closure with `U64Callbacks::scope` and `borrow`. The caller
plugin stores a `U64Callback<'event>` and invokes it with `call`. The registration
borrows the closure and target object until the caller object is destroyed.
The host keeps both libraries alive through object destruction.

The [category overview](../README.md) lists the callback abstraction used by
each framework and the C ABI and static controls. All implementations perform
the same arithmetic and plugin calls. Loading, registration and destruction
occur outside the measured loop.
