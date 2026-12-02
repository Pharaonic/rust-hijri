## Cargo Features

| Feature | Default | Enables |
| --- | --- | --- |
| `serde` | off | `Serialize` and `Deserialize` for `HijriDate` |

### serde

With `serde`, a `HijriDate` is serialized as its `YYYY-MM-DD` string, and deserializing checks the date like `HijriDate::new` does.

```toml title="Cargo.toml"
[dependencies]
pharaonic-hijri = { version = "1", features = ["serde"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

```rust title="src/main.rs"
use pharaonic_hijri::HijriDate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Event {
    name: String,
    date: HijriDate,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let event = Event { name: "Eid al-Fitr".into(), date: HijriDate::new(1445, 10, 1)? };

    assert_eq!(serde_json::to_string(&event)?, r#"{"name":"Eid al-Fitr","date":"1445-10-01"}"#);

    let invalid = serde_json::from_str::<Event>(r#"{"name":"x","date":"1445-02-30"}"#);

    assert!(invalid.unwrap_err().to_string().contains("invalid hijri date"));

    Ok(())
}
```
