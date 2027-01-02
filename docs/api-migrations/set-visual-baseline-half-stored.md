### `set_visual_baseline` says when only the picture was stored (patch release)

Issue #2100. A baseline is a picture and a json with its facts. When the picture was
replaced and the json could not be, `set_visual_baseline` returned a `handler_error` that
did not say so. It is now `mutation_outcome_uncertain`, and the message names both
files and says which one was stored. Set the baseline again before the next compare: until
then the facts are an older picture's.
