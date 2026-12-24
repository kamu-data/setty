# setty <!-- omit in toc -->
`setty` is a composable configuration crate.

It can be used by **applications** to:
- Load and merge config from multiple sources (files, env vars etc.)
- Control stylistic choices (case, enum representation) in a single place
- Generate documentation and JSON Schema
- Edit config with CLI completions.

And by **libraries** to define **reusable** config types without needing to anticipate format and style preferences that different applications using the library may choose for their configs.

## Table of Contents <!-- omit in toc -->
- [Motivation](#motivation)
- [Proposed Solution](#proposed-solution)
  - [Known Alternatives](#known-alternatives)
- [Usage Examples](#usage-examples)
- [API](#api)
  - [Derive Macros](#derive-macros)
  - [Proc Macros](#proc-macros)
  - [Field Attributes](#field-attributes)
  - [Interaction with other attributes](#interaction-with-other-attributes)
- [Limitations and Future Ideas](#limitations-and-future-ideas)
- [Comparisons](#comparisons)
  - [`config` (aka `config-rs`) and `figment`](#config-aka-config-rs-and-figment)
  - [`confique`](#confique)
  - [`schematic`](#schematic)

## Motivation
Popular configuration crates like `config` and `figment` deal with **reading** and **merging** values from multiple sources. They leave it up to you to handle **parsing** using `serde` derives.

This is a good separation of concerns, but it leaves a lot of important details to you, like:
- Remembering to put `#[serde(deny_unknown_fields)]` so that a typo in your production config would not go unnoticed
- Keeping in mind the non-trivial interplay between `#[derive(Default)]`, `Option<T>` fileds, and `#[serde(default = "..")]`

You may also need features beyond parsing:
- Documentation generation
- JSONSchema generation *(e.g. for Helm chart values validation)*
- Auto-completion in CLI
- Deprecation mechanism
- Extended validation
- Per-field combine strategies etc.

Layering libraries and macros makes your models **very verbose**:

```rust
#[serde_with::skip_serializing_none]
#[derive(
    Debug,
    PartialEq, Eq,
    better_default::Default,
    serde::Deserialize, serde::Serialize,
    validator::Validate,
    schemars::JsonSchema,
)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct AppConfig {
    /// Need to be explicit about using default for `serde`
    #[serde(default)]
    database: DatabaseConfig,

    /// Note how defaults in `serde` and `Default::default()` are two separate things
    #[default(AppConfig::default_hostname())]
    #[serde(default = "AppConfig::default_hostname")]
    #[validate(min_length = 5)]
    hostname: String,

    #[default(AppConfig::default_username())]
    #[serde(default = "AppConfig::default_username")]
    username: Username,

    /// !! DO NOT USE !!!
    /// Deprecation is done by leaving screamy comments
    password: Option<String>
}

/// No inline default epressions in `serde` - must use functions
impl AppConfig {
    fn default_hostname() -> String {
        "localhost".into()
    }

    fn default_username() -> Username {
        "root".parse().unwrap()
    }
}
```

Even if you power through this in your application - you'll face a **composability problem** - how to surface configuration from the sub-modules you depend on in your app config.

If config types defined in a module do not use your ideal set of derive macros, or don't follow your `camelCase` preference - you'll have to write lots of adapter types and mapping logic... yet more boilerplate!

## Proposed Solution
Applications and libraries use two simple macro:
```rust
/// Docstrings will appear in Markdown and JSON Schema outputs
#[derive(
    // Derives serialization, merging logic, schema generation etc.
    setty::Config,
    // Derives `Default` that is consistent with serde and schemars
    setty::Default,
)]
struct AppConfig {
    /// Opt-in into using `Default::default`
    #[config(default)]
    database: DatabaseConfig,

    /// Or specify default values in-line (with full expressions)
    #[config(default = "localhost")]
    /// Basic validation can be delegated to `validator` crate
    #[config(validate(min_length = 5))]
    hostname: String,

    /// Use `default_str` to parse the value
    #[config(default_str = "root")]
    username: Username,

    /// Use of deptecated values can be reported as warnings or fail strict validation
    #[deprecated = "Avoid specifying password in config file"]
    password: Option<String>
}
```

Control what behavior you need via create features:
```toml
setty = { version = "*", features = [
    # These traits will be derived for all config types in your app AND dependencies
    "derive-clone",
    "derive-debug",
    "derive-partial-eq",
    "derive-eq",
    "derive-deserialize",
    "derive-serialize",
    "derive-jsonschema",
    "derive-validate",
    "derive-async-graphql",
    # Pick one: A case for struct fields (applies `#[serde(renameAll = "...")]`)
    "case-fields-lower",
    "case-fields-pascal",
    "case-fields-camel",
    "case-fields-snake",
    "case-fields-kebab",
    # Pick one: A case for enum variants (applies `#[serde(renameAll = "...")]`)
    "case-enums-lower",
    "case-enums-pascal",
    "case-enums-camel",
    "case-enums-snake",
    "case-enums-kebab",
    "case-enums-any", # Uses one of other cases on write but accepts any on read
    # Pick input format(s)
    "fmt-toml",
    "fmt-json",
    "fmt-yaml",
    # Pick generation target formats
    "gen-jsonschema",
    "gen-markdown",
    # Extra types support
    "types-bigdecimal",
    "types-bytesize",
    "types-chrono",
    "types-duration-string",
    "types-jiff",
    "types-url",
] }
```

By specifying features **only** at the top-level application crate - the desired derives will be applied to configs of **all crates in your dependency tree** allowing you to directly embed their DTOs. In other words library developers don't have to predict and align every aspect of configuration with the app layer - they can focus only on types.

Finally, load the config:
```rust
use setty::format::{Toml, Yaml};
use setty::source::{File, Env};

let cfg: AppConfig = setty::Config::new()
    // Specify sources in priority order. Latter sources replace or merge
    // with values in earlier ones (see also `combine()` attribute).
    .with_sources(config_paths.iter().map(File::<Toml>::new))
    // Env source allows to pass overrides like:
    //
    //   APP_CONFIG__database__schema_name=my_schema
    //   APP_CONFIG__database__connection_timeout=30s
    //   APP_CONFIG__encryption='{"algo": "Aes256Gcm", "nonce": "..."}'
    //
    // I switch to YAML for env vars to avoid excessive quotes in most cases
    .with_source(Env::<Yaml>::new("APP_CONFIG__", "__"))
    // Merges the values and deserializes to config type
    .extract()?;
```

### Known Alternatives
- Rolling your own declarative macros (see example in [`datafusion`](https://github.com/apache/datafusion/blob/b463a9f9e3c9603eb2db7113125fea3a1b7f5455/datafusion/common/src/config.rs#L2480))


## Usage Examples
See the [`examples`](https://github.com/kamu-data/setty/tree/master/examples) directory.

## API
### Derive Macros
- `Config` - main workhorse
- `Default` - same as `std::Default` but recognizes defaults provided via `#[config(default = $expr)]` attributes

### Proc Macros
- `derive` - a replacement for standard `#[derive(...)]` macro that will de-duplicate derivations - this is most useful for e.g. `#[setty::derive(setty::Config, Clone)]` which allows type to implement `Clone` even when top-level feature `derive-clone` is disabled, and not hit `duplicate trait impl` error when feature is enabled.

### Field Attributes
These arguments can be specified in `#[config(...)]` field attribute:
- `default` - Use `Default::default` value if field is not present
- `default = $expr` - Specifies expression used to initialize the value when it's not present in config
- `default_str = "$str"` - Shorthand for`default = "$str".parse().unwrap()`
- `combine(keep | replace | merge)` - Allows overriding how values are combined across different config files
  - Possible values:
    - `keep` - keeps first seen value
    - `replace` - fully replaces with the new value
    - `merge` - merges object keys and concatenates arrays, merge is smart and will not merge values across different enums
  - Default behavior:
    - `replace` for all known value types
    - `merge` for unknown types
      - You will need to implement `setty::combine::Combine` for it to work for custom types
      - `Config` derive macro automatically implements it for you
      - If you don't want any merging - simply override to use `combine(replace)`

### Interaction with other attributes
- `#[deprecated(since = "..", reason = "..")]` attribute (and its other forms):
  - Will be propagated
  - A `"deprecation": {"since": "..", "reason": ".."}` will be added to JSON schema
  - Deprecation callback will be called if value is present in the config during loading
- `#[serde(...)]` attribute will be propagated and can be used to override default behaviour (e.g. `#[serde(tag = "type")]`)
- `#[schemars(...)]` attribute will be propagated

## Limitations and Future Ideas
- Config editing currently does not preserve order, comments, and formatting of files
- It's not possible to use different case convention for different formats (e.g. `camelCase` for YAML and `kebab-case` for TOML) - we could support it as a runtime (pre-processing) option
- Provide less verbose default syntax like `user: String = "root"` when/if the syntax is [stabilized](https://github.com/rust-lang/rust/issues/132162)
  - Currently it's not possible to support this even with a proc macro because how `rustc` rushes to parse the struct definition before handing it over to attribute macro
- Ability to provide example values that will appear in JSON Schema and Markdown
- Track value provenance (which file or env var every value came from) to point at the exact source in errors, like `figment` does

## Comparisons
The key difference from the crates below is **composability**: in `setty` the **application** picks the derives, naming conventions, and formats via crate features, and they apply to config types in **all crates** of the dependency tree. As a result library config types can be embedded as-is, without wrappers or mapping code, and the entire config tree stays consistent and uses app's preferred conventions.

### [`config`](https://crates.io/crates/config) (aka `config-rs`) and [`figment`](https://crates.io/crates/figment)
Both load and merge values from multiple sources, but leave config types to plain `serde` derives you write yourself, with all the pitfalls described in [Motivation](#motivation).

Since they only deal with values and never see your config types, they can't generate JSON Schema or documentation for them. `setty` does both from the same type definitions and docstrings, so your schema and docs never drift from the code. This makes configs easy to use in the wider ecosystem, e.g. in a Helm chart you can ship the generated `values.schema.json` to have Helm validate user-provided values on install, and include the generated Markdown as a reference of all config options in the chart's docs.

Merge behavior there is chosen **per source** (e.g. `figment`'s `merge` vs `admerge`), while `setty` chooses it **per field** via `#[config(combine(...))]`. We think merging is a property of the data, not of the source: a list of plugins should be appended to, while a list of replica hosts should be replaced, no matter which file they came from.

`figment` also tracks which source every value came from and points at it in errors. `setty` does not have this yet (see [ideas](#limitations-and-future-ideas)).

### [`confique`](https://crates.io/crates/confique)
Also provides a `Config` derive with inline defaults, env vars, and validation, so it's closest in spirit. The differences:
- **Merging**: `confique` generates partial "layer" types and fills missing fields from lower-priority layers, so nested configs must be marked with `#[config(nested)]` and collections are always replaced. `setty` merges sources as JSON values before deserializing once into your type - any `serde` type works as a field without annotations, there are no generated shadow types to think about, and collections can be merged per field.
- **Env vars**: `confique` maps env vars to fields via explicit per-field `#[config(env = "...")]`. `setty` maps a prefix onto the config tree, so **any** field (including nested objects and lists) can be overridden in a deployment without the author anticipating it.
- **Generation**: `confique` generates commented config templates (TOML, YAML, JSON5). `setty` generates JSON Schema, which enables validation and auto-completion in editors and tools like Helm, and Markdown reference docs.

### [`schematic`](https://crates.io/crates/schematic)
The most feature-rich alternative, with a broad overlap: a `Config` derive, defaults, per-field merge strategies, validation, env vars, and JSON Schema generation.

It also offers things `setty` doesn't:
- `extends` - configs that inherit from other files or URLs
- TypeScript type generation and config templates
- Additional formats like Pkl

Choose it if you need these.

Where `setty` differs by design:
- **Builds on the ecosystem**: `schematic` uses its own attributes, validation rules, and schema generator. `setty` delegates to `serde`, `schemars`, and `validator` - their attributes keep working, there is little new to learn, and improvements in those crates benefit you directly.
- **Merging**: like `confique`, `schematic` generates partial types, and nested configs must be marked with `#[setting(nested)]`. `setty` merges sources as JSON values instead, for the same reasons described above.
- **Composability**: each `schematic` config type fixes its own derives and conventions, while in `setty` they are chosen once by the application for the whole dependency tree.
