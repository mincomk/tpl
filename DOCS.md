# TPL Language Documentation

TPL is a small functional programming language. This document outlines its syntax and core constructs.

## Basic Syntax

### Literals
*   **Integers:** Standard integer notation (e.g., `42`, `0`, `123`).
*   **Strings:** Double-quoted strings (e.g., `"hello world"`).

### Comments
*   (Not explicitly observed in the parser, likely not supported or handled by pre-processing if at all).

## Built-in Operators
The language syntax does not include built-in arithmetic or logical operators (like `+`, `-`, `*`, `==`). These operations are handled via function application, typically using external functions provided by the runtime environment.

Example (assuming `add` is provided):
```
add 1 2
```

## Expressions

### Function Application
Functions are applied using space-separated arguments (curried style).

```
func arg1 arg2
```

This is equivalent to `(func arg1) arg2`.

### Dollar Operator (`$`)
The `$` operator can be used for right-associative application, similar to Haskell.

```
f $ g x
```

Is equivalent to:

```
f (g x)
```

### Lambdas (Anonymous Functions)
Lambdas are defined using the `\` character (backslash), followed by parameters, `->`, and the body.

```
\x -> x + 1
```

Multiple parameters are supported (and are curried):

```
\x y -> x
```

### Let Bindings
Local variables can be bound using `let ... in` expressions. Multiple bindings are separated by commas.

```
let x = 10,
    y = 20
in x
```

### Tuples
Tuples are created using parentheses and commas.

```
(1, "hello")
```

Single-element tuples are just parenthesized expressions, unless the parser logic for `(x,)` exists (it does not appear to explicitly support trailing commas for singletons to distinguish them from parens, but `(a, b)` works).

## Pattern Matching

Pattern matching is supported in `let` bindings and lambda parameters.

### Variable Binding
```
let x = 1 in ...
```

### Tuple Destructuring
```
let (x, y) = pair in ...
```

Lambdas can also destructure:
```
\ (x, y) -> x
```

## Keywords
The following keywords are reserved:
*   `let`
*   `in`
