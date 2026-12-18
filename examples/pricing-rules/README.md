# Pricing rules

[`main.lisp`](main.lisp) passes `20`, `30` and `-8` to the variadic pricing
function. The subtotal is `42`. [`apply-discount`](rules.lisp) subtracts
`total * rate`, so a rate of `1` gives `(quoted 0)` and `main` returns `0`.

Calling `(price 1)` with no prices takes the `invalid` branch instead.
