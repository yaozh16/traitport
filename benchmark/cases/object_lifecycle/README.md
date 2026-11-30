# Object lifecycle

Construct objects, call their methods and destroy their owned state.

| Variant | Timed workload |
| --- | --- |
| [create_call_drop_owned_fields](create_call_drop_owned_fields/README.md) | Repeated object creation, method call & destruction (owned String & Vec fields) |
| [mixed_lifetime_replacement](mixed_lifetime_replacement/README.md) | Retire and replace N objects while long-lived objects remain active, N defaults to 32 |
