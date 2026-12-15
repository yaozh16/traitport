```text
TraitPort/
├── README.md [x]                       # Project overview, usage examples and performance summary
├── LICENSE [x]                         # License terms
├── examples/
│   ├── README.md [x]                   # Independent example workspaces by TraitPort feature
│   ├── pricing/README.md [x]           # Load pricing plugins that implement the same trait
│   ├── records/README.md [x]           # Pass sample records and reports and retain state across calls
│   ├── samples/README.md [x]           # Let a plugin modify a slice borrowed from the host in place
│   ├── catalog/README.md [x]           # Let a plugin call back into the host through a text visitor
│   └── stock/README.md [x]             # Access instances by index in a plugin-owned collection
├── benchmark/
│   └── cases/
│       ├── business_operations/README.md [x] # Business requirements, measurement boundaries and available baselines
│       ├── library_loading/
│       │   ├── README.md [x] # Category purpose and variant index
│       │   └── open_and_bind/README.md [x] # Workload and timing boundaries
│       ├── interface_scaling/
│       │   └── many_methods/README.md [x] # Method counts, object populations, timing boundaries and memory measurements
│       ├── object_lifecycle/
│       │   ├── README.md [x] # Category purpose and variant index
│       │   ├── mixed_lifetime_replacement/README.md [x] # Replacement count, independent implementations and timing
│       │   └── create_call_drop_owned_fields/README.md [x] # Workload and timing boundaries
│       ├── single_object_calls/
│       │   ├── README.md [x] # Category purpose and variant index
│       │   ├── small_state/README.md [x] # Workload and timing boundaries
│       │   └── large_state/README.md [x] # Workload and timing boundaries
│       ├── random_object_calls/
│       │   ├── README.md [x] # Category purpose and variant index
│       │   ├── one_implementation/README.md [x] # Workload and timing boundaries
│       │   └── four_implementations/README.md [x] # Workload and timing boundaries
│       ├── plugin_chain_calls/
│       │   ├── README.md [x] # Category purpose and variant index
│       │   ├── four_plugins_scalar_input/README.md [x] # Workload and timing boundaries
│       │   ├── four_plugins_packed_input/README.md [x] # Workload and timing boundaries
│       │   └── one_plugin_recursive_instances/README.md [x] # Workload and timing boundaries
│       ├── host_callback_calls/
│       │   ├── README.md [x] # Framework callback APIs, controls and variant index
│       │   ├── single/README.md [x] # Workload, timing boundaries and framework callback contracts
│       │   └── branching/README.md [x] # Workload, timing boundaries and framework callback contracts
│       ├── slice_arguments/
│       │   ├── README.md [x] # Category purpose and variant index
│       │   ├── in_place_update/README.md [x] # Framework-specific writable buffers and independent implementation layout
│       │   ├── fixed_length_32/README.md [x] # Workload and timing boundaries
│       │   └── variable_length_1_to_256/README.md [x] # Workload and timing boundaries
│       ├── complex_value_calls/
│       │   ├── README.md [x] # Complex value contracts and isolated Linux plugin measurements
│       │   ├── borrowed_single_argument/README.md [x] # Single borrowed record contract, representations and timing
│       │   ├── borrowed_multiple_arguments/README.md [x] # Two borrowed field groups, equal workload and timing
│       │   └── owned_result/README.md [x] # Result formulas, ownership, container storage, consumption and release
│       └── fixed_array_arguments/
│           ├── README.md [x] # Category purpose and variant index
│           ├── length_7/README.md [x] # Workload and timing boundaries
│           ├── length_31/README.md [x] # Workload and timing boundaries
│           └── length_64/README.md [x] # Workload and timing boundaries
└── docs/
    ├── concept.md [x]                 # Terminology definitions
    ├── guides/
    │   ├── usage.md [x]                # Build, call and replace plugins, use inline or heap owned data and scoped callbacks
    │   ├── storage.md [x]              # Storage, method binding and capture size for same-module arrays
    │   └── deployment.md [x]           # Package Linux images, build standalone plugins and configure allocation policies.
    ├── safety/
    │   └── README.md [x]               # Trust, borrowing and destruction invariants
    ├── architecture/
    │   ├── README.md [x]               # Interface generation, loading and dispatch for direct and value calls
    │   ├── arch.svg [x]                # Host, plugin and generated interface relationships
    │   ├── code-layout.md [x]          # Source tree, module responsibilities and benchmark layout
    │   ├── coverage-layout.md [x]      # Migration targets, functional evidence and benchmark representativeness
    │   ├── coverage-matrix.md [x]      # Business requirements, TraitPort capabilities and benchmark priorities
    │   └── doc-layout.md [x]           # Documentation tree and file purposes
    ├── development.md [x]              # Build and test the library and example workspaces
    └── performance/
        ├── README.md [x]              # Benchmark cases, common runner options, result interpretation and comparison charts
        └── comparison/
            ├── cpu_core.svg [x]        # Process CPU time comparison
            ├── cpu_wall.svg [x]        # Wall-clock time comparison
            ├── mem_rss.svg [x]         # Peak RSS comparison
            └── storage_binary_size_total.svg [x] # Total size comparison for the host binary and plugin libraries
```

Status: `[ ]` pending, `[/]` in progress, `[x]` complete, `[-]` pending removal or relocation.
