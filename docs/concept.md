<!-- What do the terms in TraitPort's documentation mean? -->

# Concepts

A host loads a plugin image, binds an interface and calls objects whose private
state is managed by the plugin. The following terms describe these components,
their call contracts and their storage.

## Components

| Term | Definition |
| --- | --- |
| Host | The application that loads plugins and uses their interfaces. |
| Plugin | An independently built component that exports implementations of TraitPort interfaces. |
| Caller | The code making a particular call. A host or another plugin can be the caller. |
| Native image | A compiled executable or shared library containing machine code and data. A loaded image is its mapped instance in a process. |
| Library handle | The `traitport::Library` value that owns a loaded shared library and provides access to its exports. |
| Implementation | The concrete Rust type and method bodies that implement an interface inside a plugin. |

## Interfaces and calls

| Term | Definition |
| --- | --- |
| Interface | The shared trait declaring the operations available to callers. |
| ABI (application binary interface) | The rules for representing data and making calls across the compiled boundary, including layouts and calling conventions. |
| Interface contract | The agreement on interface identity, version, methods, argument and result types, ownership and borrowing. |
| Descriptor | The generated representation of an interface's identity and method signatures, compared during binding. |
| Export | An entry pairing a descriptor with a pointer to the corresponding interface table or directory. |
| Export directory | The collection of interface exports returned by `traitport_root_v1` as a `Root`. `Module` provides a borrowed view of that directory. |
| Interface binding | A typed handle, such as `PluginTraitAModule`, obtained by matching an exported descriptor. It provides access to that interface's factory and operations. |
| Dispatch table | A table of function pointers used to invoke the operations of an implementation through the binary interface. |
| Adapter | A generated function that receives a binary-interface call, accesses the concrete implementation and invokes its Rust method. |
| Factory | The interface operation that constructs a new instance of the implementation. |
| Bound method | A callable that retains a selected method and access to its object or collection for subsequent calls. |
| Origin | The selected dispatch table associated with an object's private state. It identifies the adapters used to access and destroy that state. |
| Roster | The ordered set of interface bindings supplied when binding a collection method across multiple origins. |

## Objects and storage

| Term | Definition |
| --- | --- |
| Object | The caller-visible owner of one implementation instance, together with the information needed to call and destroy it. |
| Private state | The instance data interpreted and managed by the plugin's implementation. |
| Inline storage | Storage that holds private state directly inside an object or collection row. |
| Heap fallback | Placement of private state in a plugin-owned allocation when it exceeds the inline storage's size or alignment. |
| Ordinary object | The default generated object, using one machine word for inline state or a heap-fallback pointer. |
| Buffered object | A generated object with caller-selected inline capacity, expressed in machine words. |
| Heap object | A generated object holding a direct pointer to private state allocated by the plugin. |
| Collection | An owner of multiple instances accessed by index. |
| Ordinary collection | A caller-owned vector of ordinary state slots sharing one dispatch table. |
| Buffered collection | A caller-owned collection storing state buffers and their dispatch-table references in parallel vectors. |
| Tagged collection | A buffered collection that stores an origin index per row and shares dispatch-table references through an origin registry. |
| Packed collection | A plugin-owned vector of concrete implementation instances accessed through one interface binding. |
| Transient operation | An operation that constructs an instance, calls one method and destroys the instance inside the plugin before returning. |
