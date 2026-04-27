# Layout Engine

A simple HTML/CSS layout engine implemented in Rust.

## Features

- **HTML Parser**: Parse HTML documents using html5ever
- **CSS Parser**: Parse CSS stylesheets using cssparser
- **Layout Engine**: Compute box model layout (block and inline)
- **Bounding Box**: Calculate element positions and sizes
- **Selenium Testing**: Compare layout results with real browsers

## Running the Demo

```bash
cargo run -p layout-engine
```

## Running Tests

### Unit Tests

```bash
cargo test -p layout-engine --lib
```

### Selenium Tests

Selenium tests compare our layout engine's output with a real browser (Chrome).

#### Prerequisites

1. Install ChromeDriver:
   ```bash
   # Windows (using Chocolatey)
   choco install chromedriver

   # macOS (using Homebrew)
   brew install chromedriver

   # Linux
   sudo apt install chromium-chromedriver
   ```

2. Start ChromeDriver:
   ```bash
   chromedriver --port=9515
   ```

3. Run Selenium tests:
   ```bash
   cargo test -p layout-engine --test selenium_tests
   ```

## Test Cases

The Selenium tests verify:

1. **Body Bounding Box**: Basic body element positioning
2. **Block Elements Layout**: Header, main, footer stacking
3. **Padding and Margin**: Box model calculations
4. **Nested Elements**: Parent-child relationships

## Project Structure

```
crates/layout-engine/
├── src/
│   ├── lib.rs           # Library exports
│   ├── main.rs          # Demo application
│   ├── dom.rs           # DOM tree representation
│   ├── html_parser.rs   # HTML parsing
│   ├── css_parser.rs    # CSS parsing
│   ├── layout.rs        # Layout engine
│   ├── bbox.rs          # Bounding box utilities
│   └── renderer.rs      # Output renderers
└── tests/
    └── selenium_tests.rs # Selenium integration tests
```

## Bounding Box Comparison

The `bbox` module provides:

- `BoundingBox`: Element position and size
- `ElementLayout`: Tree structure with bounding boxes
- `LayoutComparison`: Compare two layouts with tolerance

```rust
use layout_engine::bbox::{BoundingBox, ElementLayout, LayoutComparison};

let diff = bbox1.difference(&bbox2);
if diff.is_within_tolerance(10.0) {
    println!("Layouts match!");
}
```
