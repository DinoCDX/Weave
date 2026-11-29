# Visual scripting

Visual scripting edits logic as a node graph instead of text. It is the main way designers write gameplay in Unreal and Unity, and it is the hardest part of scripting to make fast and debuggable.

## Examples

- **Unreal Engine Blueprints** (*memory*): node graphs with typed pins, compiled to bytecode and executed by a virtual machine (the Kismet VM in earlier versions). Event graphs run on the game thread; the graph compiles to a flat instruction stream with inlined functions. Native C++ functions are exposed through reflection (see `bindings-and-reflection.md`).
- **Unity Visual Scripting** (*memory*, formerly Bolt): graphs bound to components, with a runtime that interprets graphs or compiles them through the C# backend, depending on the version.
- **Godot visual tools** (*memory*): the visual shader editor is the most-used; visual scripting exists as a plugin rather than a core language.

## How a graph becomes code

A graph is a typed data-flow and control-flow structure. Two compilation strategies:

1. **Interpret the graph.** Walk nodes at runtime. Simple and debuggable (you can highlight the running node), but slow per node.
2. **Compile to an intermediate representation (IR).** Each node becomes an IR instruction; the IR runs on the same VM as the text language. Faster, and the same IR can be debugged as text.

The graph is a *view* of typed structure, not a separate language. That view is what makes a graph and its text version interchangeable.

```rust
// Node graph as a typed IR (sketch).
enum Op {
    Const(Value),
    Call { func: FuncId, args: Vec<ValueId> },      // a reflected engine or script function
    Branch { cond: ValueId, then_: BlockId, else_: BlockId },
    Set { target: ObjectId, field: FieldId, value: ValueId },
}
// A graph compiles to blocks of Ops; the VM runs Ops exactly as it runs compiled text.
```

## Typing and errors

Pins have types; a type mismatch is a compile error on the graph, shown on the wire. Unreal's and Unity's graphs check pin types when a connection is made (*memory*). This is the main reason visual scripting scales: errors appear in the editor before the code runs.

## Debugging

- **Breakpoints on nodes** and watches on pin values: possible only if the runtime keeps a mapping from IR instructions to nodes (*memory*). Build the mapping into the IR from the start.
- **Execution traces**: which nodes ran this tick, with timing. Cheap to record and very useful for designers.

## Costs and risks

- Large graphs are hard to read. Sub-graphs (functions) and naming discipline matter more than the tool.
- Graph diffs are hard to review in version control; a text serialisation of the graph (not an image) is needed.
- Performance hides: a graph can be slow for a reason that is not visible in the graph.

## Our position

Visual scripting is not on the plan yet. It needs a stable typed API (`bindings-and-reflection.md`), a compiled IR (`performance-and-gc.md`), and an editor view. We would build it after the typed scripting layer exists, as a view over the same IR, not as a second language.

## What we take

1. The IR design above: one IR for text and graphs, with source mapping for debugging.
2. Typed pins and errors on connection, not at run time.
3. Text serialisation of graphs, for review and diffs.
4. A per-tick execution trace in the Output dock for designers.
