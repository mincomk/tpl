# Text Processing Language

## Types
- `Char`
- `String` = `List Char`
- `Boolean`
- `List a` i.e. `[a]`
- `Fn a b` i.e. `a -> b`

## Functions
Type is inferred, but can be annotated with `: Type` syntax.
```
isHeader = startsWith "#"
```

## Operators
- `++` for string/list concatenation (infixr 5)
- `==` `&&` `||` for equality and boolean operations (infix follow Haskell)
- `|>` for function application (e.g. `x |> f` is `f x`) (infixl 0)
- `.` for function composition (e.g. `f . g` is `\x -> f (g x)`) (infixr 9)
- `->` for function types (e.g. `Int -> String`) (infixr 0)

Parentheses can be used to group expressions and control precedence.

