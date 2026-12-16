```text
TraitPort/
├── Cargo.toml [x]                 # Library crates and native integration tests
├── rust-toolchain.toml [x]        # Rustup toolchain for repository and benchmark builds
├── .cargo/config.toml [x]         # Share Cargo content fingerprints across workspaces
├── crates/
│   ├── traitport/ [x]                # Bindings, erased ownership and native image loading
│   │   ├── src/
│   │   │   ├── lib.rs [x]         # Public exports, plugin export macro and provider-selected heap alignment
│   │   │   ├── abi.rs [x]         # Bootstrap directory, descriptor matching and documented borrowed wire views
│   │   │   ├── visitor.rs [x]     # Synchronous visitors for borrowed text and stoppable byte streams
│   │   │   ├── callback.rs [x]    # Scoped scalar callbacks and their capture ownership contracts
│   │   │   ├── loader.rs [x]      # Native image ownership and bootstrap lookup
│   │   │   ├── data/ [x]          # Stable owning strings and vectors, with an explicit allocation domain
│   │   │   │   ├── mod.rs [x]     # Ordinary data container exports
│   │   │   │   ├── allocation.rs [x] # System allocation domain, alignment and native identity
│   │   │   │   ├── vector.rs [x]  # Owning stable vectors, reserved iterator writes, internal storage moves and codec fallback
│   │   │   │   ├── string.rs [x]  # UTF-8 strings with inline short text and stable heap storage
│   │   │   │   └── string/ [x]    # Three-word string storage
│   │   │   │       ├── storage.rs [x] # Tagged inline bytes, heap ownership, growth returning the append address and native descriptor
│   │   │   │       └── constants.rs [x] # Inline capacity and heap-length flag
│   │   │   ├── value/automatic/ [x] # Native transport negotiation, compact replies, shared bindings and provider state ownership
│   │   │   │   └── binding.rs [x] # Compact object handles and separate native entry and fallback tables
│   │   │   ├── value/buffer.rs [x] # Encoded reply ownership through Box::into_raw, an out-of-line reply writer and provider state destruction
│   │   │   ├── value/ [x]        # Value and numeric slice encodings, sized reply buffers and plugin-owned byte and string payloads, fixed-width and word-sized requests, UTF-8 and record views, direct single views, method entries, scalar returns and borrowed reply views
│   │   │   ├── storage.rs [x]     # One-word state, plugin-owned heap fallback and optional destruction entry
│   │   │   ├── storage/pool.rs [x] # Provider heap blocks with external or in-slot vacancy lists
│   │   │   ├── storage/cache.rs [x] # Provider reuse of vacant ordinary overflow and heap object allocations
│   │   │   ├── storage/linux.rs [x] # libc allocator and no_std plugin runtime
│   │   │   ├── buffer.rs [x]      # Caller-selected state capacity and placement
│   │   │   ├── buffer/pool.rs [x] # Mixed object rows with pooled overflow
│   │   │   ├── buffer/blocks.rs [x] # Stable aligned allocations shared by pools and arenas
│   │   │   ├── buffer/arena.rs [x] # Host-owned storage regions passed to scoped provider factories
│   │   │   ├── buffer/strided.rs [x] # Stable provider-sized slots with direct or indexed origin tables
│   │   │   ├── collection.rs [x]  # Common collection ownership operations
│   │   │   ├── collection/method.rs [x] # State and origin columns for mixed objects and per-row method binding
│   │   │   ├── index.rs [x]       # Sealed compact origin index types
│   │   │   ├── origins.rs [x]     # Plugin rosters and origin matching
│   │   │   └── origins/ [x]       # Tagged rows and indexed method projection
│   │   ├── tests/scoped_callbacks* [x] # Callback state, moves, ownership and rejected lifetime or thread escapes
│   │   ├── tests/automatic_values* [x] # Native calls, codec fallback and shared binding lifetimes across independent objects
│   │   └── tests/data_containers* [x] # Stable container ownership, inline string transitions and destruction
│   ├── traitport-macros/ [x]        # Interface-specific descriptors, adapters and bindings
│   │   └── src/
│   │       ├── lib.rs [x]         # Interface and derive macro APIs with declaration and extension usage
│   │       ├── model.rs [x]       # Direct-call trait grammar and canonical descriptor rules
│   │       ├── value/mod.rs [x] # Value interface definitions, compatible exports and object factories
│   │       ├── value/automatic.rs [x] # Versioned native adapters and method negotiation
│   │       ├── value/automatic/ [x] # Native call signatures and shared host dispatch
│   │       │   ├── wire.rs [x] # Negotiated argument and reply representations
│   │       │   └── dispatch.rs [x] # Shared dispatch for borrowed inputs and matching signatures, with separate codec fallbacks
│   │       ├── value/derive/owned.rs [x] # Stable record layout and ownership derivation
│   │       ├── generate.rs [x]    # Ordinary objects, bound slice calls, shared-table collections, borrowed mixed-origin bindings and owning bindings that record origins for destruction
│   │       ├── generate/operations.rs [x] # Application-defined operations on the original provider state
│   │       ├── generate/batch.rs [x] # Ordered scalar method batches on one provider object
│   │       ├── generate/fold.rs [x] # Ordered folds of an event slice into a scalar accumulator
│   │       ├── generate/u64_state.rs [x] # Read-only receiver bindings and method entries paired with provider-encoded state
│   │       ├── generate/scoped.rs [x] # Factories and objects borrowing a callback or host storage region
│   │       ├── buffered.rs [x]    # Buffered, tagged and cyclic binding generation
│   │       ├── heap.rs [x]        # Heap bindings, paired state and method entries for arrays and aligned loads on AArch64 Linux
│   │       ├── packed.rs [x]      # Plugin-owned collection generation
│   │       └── transient.rs [x]   # Create/call/drop operation generation
│   └── traitport-pages/ [x]         # Linux allocator for aligned large mappings
├── examples/*/Cargo.toml [x]      # Independent example workspaces with local API, host and plugins
├── examples/pricing/ [x]          # Shared interface, two plugins and a loading host
├── examples/records/ [x]          # Shared record types, two stateful plugins and a host that calls each instance twice
├── examples/samples/ [x]          # Plugin that calibrates a host-owned slice in place
├── examples/catalog/ [x]          # Plugin that calls a host closure with borrowed labels
├── examples/stock/ [x]            # Plugin-owned packed collection with indexed host calls
├── tests/ [x]                     # End-to-end tests across a native shared library boundary
│   ├── host/ [x]                  # Load the test plugin and verify bindings, arrays and independent images
│   │   └── tests/values.rs [x]    # Native ownership survives image release and a different host global allocator
│   └── plugin/ [x]                # Independently compiled native plugin fixture
│       └── src/values.rs [x]      # Independent declarations of stable owning data
├── tools/
│   ├── readme_animation.py [x] # Render the README plugin loading, calls and independent update animation
│   ├── launcher.c [x]            # Process entry for a paired application shared image
│   └── dispatch/tests/ [x]      # Verify downstream heap calls, scoped callbacks and native compiler output
└── benchmark/ [x]               # Plugin benchmark cases, comparison implementations and measurement scripts
    ├── Cargo.toml [x]            # Build the benchmark crates together, using crates.io releases of Fidius, Stabby and abi_stable
    ├── cases/ [x]                # Workloads grouped by category and variant
    │   ├── business_operations/ [x] # Isolated operations from application startup, event processing and streams
    │   ├── library_loading/ [x] # Open a plugin library and bind its interface.
    │   │   └── open_and_bind/ [x] # Time one library open and interface bind
    │   ├── interface_scaling/ [x] # Interface method counts and live object populations
    │   │   └── many_methods/ [x] # Independent TraitPort, Stabby and static trait objects, creation timing, random calls and RSS
    │   ├── object_lifecycle/ [x] # Construct objects, call their methods and destroy their owned state.
    │   │   ├── mixed_lifetime_replacement/ [x] # Replace N objects with independent business, workload and timing modules in each implementation
    │   │   └── create_call_drop_owned_fields/ [x] # Create and release String and Vec fields on every operation
    │   ├── single_object_calls/ [x] # Call one persistent object with small or large private state.
    │   │   ├── small_state/ [x] # Repeated calls on a one-word state
    │   │   └── large_state/ [x] # Repeated calls on a state owning 64 u64 values
    │   ├── random_object_calls/ [x] # Select objects from a collection supplied by one or four implementations.
    │   │   ├── one_implementation/ [x] # Random access to 65,536 objects from one plugin
    │   │   └── four_implementations/ [x] # Random access to 65,536 objects from four plugins
    │   ├── plugin_chain_calls/ [x] # Follow nested calls through distinct plugins or recursive instances of one plugin.
    │   │   ├── four_plugins_scalar_input/ [x] # Four plugins process a scalar argument and returned results
    │   │   ├── four_plugins_packed_input/ [x] # Shared inputs.rs and stages/ define the four calculations
    │   │   └── one_plugin_recursive_instances/ [x] # layer.rs defines the calculation and compare_depths.py measures selected depths
    │   ├── host_callback_calls/ [x] # Call a target plugin through a callback into the host.
    │   │   ├── single/ [x] # One callback and target call through each framework callback API
    │   │   └── branching/ [x] # Shared callback sequence and routing through each framework callback API
    │   ├── slice_arguments/ [x] # Pass borrowed slices with a fixed or varying runtime length.
    │   │   ├── in_place_update/ [x] # Update and consume host buffers with independent implementation-local modules
    │   │   ├── fixed_length_32/ [x] # Borrow a slice of 32 elements
    │   │   └── variable_length_1_to_256/ [x] # Borrow a prefix slice of 1 to 256 elements
    │   ├── complex_value_calls/ [x] # Borrowed records and owned reports with optional standalone Linux TraitPort plugins
    │   │   ├── borrowed_single_argument/ [x] # Inspect one borrowed record containing header and payload fields
    │   │   ├── borrowed_multiple_arguments/ [x] # Inspect the same fields through separate borrowed header and payload arguments
    │   │   └── owned_result/ [x] # Build, consume and release owned results with separate title/tag seeds and implementation-local modules
    │   └── fixed_array_arguments/ [x] # Pass borrowed arrays whose lengths are part of the interface type.
    │       ├── length_7/ [x] # inputs.rs provides page-aligned arrays shared by all hosts
    │       ├── length_31/ [x] # Borrow a 31-element array
    │       └── length_64/ [x] # Borrow a 64-element array
    │           ├── case.toml [x] # Workload parameters, iteration policy and report metadata, present in every case
    │           └── crates/ [x] # Each case owns the same ten implementation directories
    │               └── <implementation>/ [x] # Static controls, C ABI baseline or plugin framework
    │                   ├── host/ [x] # Executable with the measured loop and timing support
    │                   ├── interface/ [x] # Shared contract where the implementation needs one
    │                   └── plugins/<role>/ [x] # Independently built plugin libraries or Wasm modules
    └── run/ [x]                 # Python benchmark runner with results in local/bench/
        ├── main.py [x]          # Runner resolves case-owned parameters, builds, samples and reports
        ├── constants.py [x]     # Run defaults, implementation labels and output columns
        ├── catalog.py [x]       # Case owns parameter and measurement metadata; Implementation locates artifacts
        ├── build.py [x]         # Build compiles selected packages with the repository's Cargo settings and reports progress
        ├── sampling.py [x]      # Sampling shuffles the order each round, runs hosts one at a time and saves each sample
        ├── report.py [x]        # Report computes medians and paired bootstrap statistics and writes reports and local/bench/log.md
        └── readme.py [x]        # Render a completed benchmark run as comparison tables with merged workload cells
```

Status: `[ ]` pending, `[x]` in progress, `[x]` complete, `[-]` pending removal.
