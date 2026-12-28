## Summary

You can now reach into anything that has a name. Dollar trade, dot price, is the price of that trade. It works for a new
thing, for a result, and for a map or a list inside of either. For a list, the position stands in brackets, and the first
one is zero. This is a small part of a standard that others know already. It replaces the old wording, the
price of dollar trade, so there is one way to say it. If a lamp
has no such property, you are told before anything runs. If a map turns out not to have it, the query gives nothing. The step
needs a value, so the scenario stops there and says so.

## Decisions

1. **The form is JSONPath's singular query, and no more.** It gives one value or none, whatever it is asked of. The rest
   of the standard gives lists of matches, and a check on those is no longer one claim.
2. **The query may give nothing, and then the step is an error.** The standard says the first, and dialekt adds the
   second: a check needs a value to answer. If `$A.spot.height doesn't equal 3` passed because there is no height, a
   misspelled word would look like a success. A null that is there is a value.
3. **A name in brackets and quotes, and a position from the end, are left out.** Nothing needs them yet. The price is that
   a key such as `due day` or `image-name` can't be reached. It is what to add first when a real specification needs it.
4. **dialekt reads the path itself.** That takes about thirty lines. The Rust packages for JSONPath have the whole
   standard, and work on a type of JSON values that dialekt doesn't use. The maintained one is `jsonpath-rust`.
5. **A property's name has no spaces.** It has the form that the standard gives a name behind a dot, which has no hyphen
   either. A second spelling, such as `due_day` for `due day`, would have to be explained.
6. **What a map or a list holds is known only in the run.** So a misspelled key is told later than any other misspelled word. A
   vocabulary could list the keys of its maps, but it already has a way to do that, which is a kind.
7. **A sentence that gives several values gives a thing of a kind, if its parts are known.** With
   `trade: price <int>, buyer <person>` and `-> <trade>`, `$trade.prise` is told before anything runs. A map is for what
   nobody can list beforehand, such as a manifest. Nothing unpacks a result into several names.

This was tried before it was written: with it, both specifications run, with the scenarios of this change.
