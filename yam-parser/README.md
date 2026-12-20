# Yam Parser

Yam parser is a [saphyr-rs](https://github.com/saphyr-rs/saphyr) inspired pure Rust
parser.

## Why Yam Parser?

- It's fast.
- It's `no-std`, although it requires `alloc` crate.
- Contains no C bindings.
- It's got ~~electrolytes~~ SIMD! Partially.
- While not zero-dependencies, there is only one. Fearless SIMD (and its transitive deps).

## Why not Yam Parser?

- LGPL licenses does not sit well with you.
- No C API or ABI (contributions welcome but don't expect much).

## How fast is this parser?

It depends. Overall using `BufBytesSource` will probably result in a penalty but
for fully `InMemSource` ingested the results will depend on type of input.

On my `AMD Ryzen 9 7940HS` with 32GB of DDR5 the result per benchmarks looks like this:

| Benchmark                  | Throughtput (reported by criterion)          |
|----------------------------|----------------------------------------------|
| big-text/parse-only        | [1.1870 GiB/s **1.2003 GiB/s** 1.2130 GiB/s] |
| big-text-quoted/parse-only | [189.91 MiB/s **192.79 MiB/s** 195.67 MiB/s] |
| big-nested/parse-only      | [257.08 MiB/s **259.57 MiB/s** 261.97 MiB/s] |
| small-object/parse-only    | [44.606 MiB/s **44.969 MiB/s** 45.319 MiB/s] |

Which is to say, if there are a lot of text, the speed-ups will generally be considerable (quotes aren't yet SIMD-ifed
like block literals). However, lots of small nested objects
will cause the parser issues.

### Minor YAML rant

In theory, you can try to predict where a sequence or mapping begins using SIMD, but YAML complexity
all but guarantees it's nigh impossible - since there are two types of quoted string (single and double quoted), plus
comments, plus one unquoted string and two more block strings.

To demonstrate the ambiguity: `'  "  #  '"` will have different semantic depending on whether `'`, `"` or `#` is the
first unescaped character. And stuff like indentation and being inside block literal will render it impossible to
determine if a character is a semantically important token (e.g. `[` in `["a", "b"]`) or just a part of block quote:

```yaml
>
  ["a", "b"]
```

# How to use the parser

To use the parser you essentially have to implement an `EventReceiver` or (`SpanEventReceiver`) trait for your
given event sink. The `SpanEvenReceiver` trait preserves the symbol spans.

## `EventReceiver` example

Simple struct that receives `EventReceiver` events and prints them out.

```rust
extern crate yam_core;

use yam_core::parsing::{Event, EventReceiver, Parser};

struct EventSink<'input> {
    events: Vec<Event<'input>>
}

impl<'input> EventReceiver<'input> for EventSink<'input> {
    fn on_event(&mut self, ev: Event<'input>) {
        self.events.push(ev);
    }
}

fn main() {
    let yaml_str = "{a: b, c: d}";
    let mut sink = EventSink { events: Vec::with_capacity(10) };
    let mut parser = Parser::new_from_str(yaml_str);

    if parser.load(&mut sink, true).is_err() { return; };

    for x in sink.events {
        println!("{:?}", x);
    }
}
```

### Line by line play

Line `struct EventSink<'input>` is a struct that stores events it encountered. We went with borrowed events, although we
could have
extracted the events.

Once we have an events sink we need to implement an `EventReceiver` trait. We could also have used `SpanEventReceiver`
but we didn't
need span information.

Much like in previous examples we take a Yaml string `{a: b, c: d}` and process it in `Parser::new_from_str(yaml_str)`.

To get our events into the `EventSink` we have to call it via `parser.load(&mut sink, true)`. It returns a `Result` so
for brevity’s sake,
if
it's `Err` we just return. In a more robust application we could try to recover or do something else.

Finally in:

```rust
for x in sink.events {
println!("{:?}", x);
}
```

We write events to console.

