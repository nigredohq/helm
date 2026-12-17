# T-118: Make the session-less `run` and `dispatch` wrappers of `run_in` and `dispatch_in`

After: none.

## Goal

`CommandRegistry::run` repeats the lookup and the call in `run_in`, and `Dispatcher::dispatch` repeats `dispatch_in`. Each becomes a call to its `_in` twin with a fresh `Session`, dropping the requests, so `helm-editor` has one path that runs a command. Behaviour stays the same.

PRD: none.

Khakha approved this with the simplification audit's findings (finding 9): "All the points sounds cool to me".

## Crates and public interface

Crates: `helm-editor`.

No public signature changes:

```rust
impl CommandRegistry {
    pub fn run(&self, invocation: &Invocation, editor: &mut Editor, set: &mut BufferSet) -> Result<(), CommandError>;
}
impl Dispatcher {
    pub fn dispatch(&self, state: &mut KeyState, event: &KeyEvent, contexts: &[&str], editor: &mut Editor, set: &mut BufferSet) -> Result<Resolution, CommandError>;
}
```

`run` becomes `self.run_in(invocation, editor, set, &mut Session::new()).map(drop)`. `dispatch` becomes `self.dispatch_in(.., &mut Session::new()).map(|(resolution, _)| resolution)`.

## Choices made and rejected

- **Wrap, don't remove.** The T-106 to T-108 tests and two benchmarks call `run` and `dispatch`. Rejected: deleting them, which would edit protected tests and benchmarks.
- **The same behaviour.** `run_in` records a change in the session before it runs. A fresh session's record holds only the running invocation, and no command reads a record whose first entry is itself: `leave_insert` needs a counted entry command first, and `repeat` reads `last_change`, which is empty until the run ends. So the results match the old `run`.

## Acceptance tests

The existing `helm-editor` tests and benchmarks, unchanged. No new tests: nothing new can be observed.

## Performance budget

The `keymap`, `typing` and `vim` benchmarks must stay within the 5% default. The wrapper adds one `Session::new()` (empty maps, no allocation) and one record push for change commands, as `run_in` already does.

## Out of scope

- Merging the three nested registry constructors. Protected tests and benchmarks use all three.

## Open questions for Khakha

none
