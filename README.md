# nestrs-class-transformer

Rust port of `@nestjs/class-transformer` 0.5.1.

Rust does not have TypeScript decorators or `reflect-metadata`, so decorator APIs are
represented as explicit metadata registration helpers. Value transformation is based
on `serde` and `serde_json`.

## DTO arrays and explicit types

Use the serde wire names when registering metadata. To decode an array,
`plainToInstanceArray::<Dto>(json, options)` and
`deserializeArray::<Dto>(text, options)` reuse the element metadata for
every row (for example, expose aliases and property types). The existing
`plainToInstance::<Dto>` entry point still handles single DTOs.

```rust
use class_transformer::{ClassTransformOptions, Expose, ExposeOptions, Type,
    TypeOptions, plainToInstanceArray};
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
struct Row { label: String, order: u16 }

let target = std::any::type_name::<Row>();
Expose(target, Some("label"), ExposeOptions {
    name: Some("displayName".into()), ..Default::default()
});
Expose(target, Some("order"), ExposeOptions::default());
Type(target, "order", Some("Number"), None, TypeOptions::default(), None);
let rows = plainToInstanceArray::<Row>(
    json!([{"displayName":"First","order":"1","notExposed":"ignored"}]),
    Some(ClassTransformOptions {
        excludeExtraneousValues: true,
        exposeUnsetFields: false,
        ..Default::default()
    }),
).unwrap();
assert_eq!(rows[0].label, "First");
assert_eq!(rows[0].order, 1);
```

Explicit `String`, `Number`, and `Boolean` metadata uses JSON-compatible
JavaScript coercion. For example, `Boolean("false")` is `true`: validate
string boolean inputs explicitly if you want different behavior. Non-finite
numeric conversions are represented as JSON `null`, since JSON has no
`NaN` or infinity. An explicit input `null` is never a missing property.
Set `exposeUnsetFields: false` to omit absent JSON keys; the legacy default
represents an exposed undefined field as `null` in JSON.

The pinned upstream fixtures cover aliases, projection, explicit coercion,
group filtering, defaults, and null handling. This change does not add
TypeScript reflection, date or buffer collaborators, or real JavaScript
`undefined` values.

```sh
cargo test --locked --all-targets
```
