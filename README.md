# fs-object-amount

The amount: an exact decimal number of bounded size (at most 18 digits, at most 12 after the point), never a binary float, written back as it was read. Money will reuse it. The crate brings `Amount`, `AmountKind`, `AmountProblem`. An object is made only through the contract: `Object::<AmountKind>::make(id, "250")`.

The kind declares: marking `Open`, sight owner, AI ceiling `Read`. A change of any of them is a change of the kind (the golden row in `tests/declaration.rs`).

Not here: a unit (`fs-object-unit`), an amount in a unit (`fs-object-quantity`), a currency.

AI participation: written with Claude Sonnet 5.5.
