# Release Examples

## Health
`health()` → status OK, canonical promotion false, predictive claim false.

## Historical Calendar
`route("historical_vietnam_calendar")` → `DISABLED_BLOCKED_BY_TABLE`.

## Profile-specific module
`route("ziwei", profile="<named-profile>")` → release route ready when the named profile is available to the caller/operator layer. Omitting profile → `PROFILE_REQUIRED`.

## Unsupported predictive interpretation
The release must not transform computational/profile output into an empirical probability or efficacy claim.
