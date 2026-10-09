# C32.4 conversion / leap / boundary gate

A table-driven operator is qualified to fail closed. Because no historical full-year table is loaded, it returns `BLOCKED_BY_TABLE` rather than computing a surrogate result.

Leap/intercalation and year-boundary handling remain blocked until the underlying annual table is verified.
