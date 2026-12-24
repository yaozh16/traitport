# Recursive calls through instances of one plugin

The host loads `PluginA` and creates the root through `PluginTraitA`. At depth 1 the
instance is a leaf. At greater depths it binds the same plugin file and creates
a child with the remaining depth and the next seed. The default depth is four
and the root seed is 17. On Linux all instances share one mapped plugin image.

Each call borrows a two-word array containing a base value and a factor. Each
parent passes the array to its child. The leaf starts with the base value.
On return, each layer applies its own two seed-derived coefficients. The host
uses the root result to construct the next input. [Layer implementation](layer.rs)

One timed operation covers the complete root call and return. The host loads
the root image, creates the chain and warms it up before timing. It drops the
root after timing. The static controls use a concrete child, function pointer
or trait object at each edge. The four-plugin case traverses four distinct
implementations. [Four-plugin chain](../four_plugins_scalar_input/README.md)

## Compare depths

From the repository root, run the following command to build all
implementations and compare their CPU time per root call over 10 rounds by default.

```sh
python3 benchmark/cases/plugin_chain_calls/one_plugin_recursive_instances/compare_depths.py \
    --depths 1 2 4 8 16 --seed 17
```

The comparison runs each depth and implementation in a fresh process, shuffles
their order on one CPU, and checks each result against an independent iterative
calculation. It writes the raw samples and medians under
`local/exp/plugin_chain_calls/one_plugin_recursive_instances/`. The standard
benchmark runner includes the default depth as one row in the full report.

For a single TraitPort sample, pass the plugin directory, iteration count, depth
and root seed. An optional final argument overrides the plugin file path for
the root and every child.

```sh
benchmark/target/release/plugin_chain_calls_one_plugin_recursive_instances_traitport_host \
    benchmark/target/release 1000000 8 17
```
