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

In theory, we try to predict where a sequence or mapping begins, but YAML complexity
all but guarantees it's nigh impossible - since there are two types of quoted string (single and double quoted), plus
comments,
plus one unquoted string and two more block strings.

To demonstrate the ambiguity: `'  "  #  '"` will have different semantic depending on whether `'`, `"` or `#` is the
first unescaped character. And stuff like indentation and being inside block literal will render it impossible to
determine
if a character is a semantically important token (e.g. `[` in `["a", "b"]`) or just a part of block quote:

```yaml
>
  ["a", "b"]
```

