# Behaviour systems: state machines, behaviour trees, planning

Game AI and character logic decide what an agent does next. The systems below are the ones shipped in commercial games, from simplest to most flexible. Each is a scripting problem: designers write the structure, programmers write the leaves.

## Finite state machines (FSM)

A set of states; transitions on events or conditions. Simple, fast, and easy to debug. Their problem at scale is explicit transitions: with *n* states, transitions can grow as *n²*. Isla's Halo 2 talk names this exact problem (**checked**, below).

## Hierarchical state machines (HFSM)

States contain sub-state-machines. A transition from a parent state applies to all its children. Reduces transitions but still forces every interaction to be drawn by hand.

## Behaviour trees (BT)

**Source.** Damian Isla, *Handling Complexity in the Halo 2 AI*, Game Developers Conference 2005 (**checked**: the proceedings text on Gamasutra and the GDC bibliography). Isla describes Halo 2's core as a behaviour DAG (directed acyclic graph) with on the order of 50 behaviours, where a behaviour can appear in several places in the graph. Behaviours are selected by a prioritised list of decision routines, evaluated each tick.

**Mechanics.** Nodes are composites (sequence, selector), decorators (inverter, repeat, cooldown), and leaves (actions and conditions). A tick walks from the root and returns success, failure, or running. A running action resumes next tick without restarting its parents.

```rust
// Minimal behaviour tree node set (sketch after Isla 2005 and common BT implementations).
enum Status { Success, Failure, Running }
trait Node { fn tick(&mut self, ctx: &mut Ctx) -> Status; }
struct Sequence(Vec<Box<dyn Node>>, usize);     // run children until one fails
impl Node for Sequence {
    fn tick(&mut self, ctx: &mut Ctx) -> Status {
        while self.1 < self.0.len() {
            match self.0[self.1].tick(ctx) {
                Status::Success => self.1 += 1,
                Status::Running => return Status::Running,   // resume here next tick
                Status::Failure => { self.1 = 0; return Status::Failure; }
            }
        }
        self.1 = 0; Status::Success
    }
}
```

**The Halo 3 objectives system.** Isla's later talk on the Halo 3 AI objectives, shown in an archived slide deck dated 2010 (**checked** as a slide deck; the original talk year is not confirmed here). It treats designers as the authors of a tree of prioritised tasks with capacities, and assigns squads to tasks by a cost function, which it describes as bin packing (NP-hard) solved approximately. It shows the design move that matters for us: the designer gets a tool that expresses intent, and the engine solves the assignment.

**Trade-offs.** Each tick re-evaluates from the root; large trees cost time on every agent. Sub-trees and decorators with cached results are the usual remedy (*memory*; the BT summary article cited in `sources.md`).

## Goal-oriented action planning (GOAP)

**Source.** Jeff Orkin, *Three States and a Plan: The A.I. of F.E.A.R.*, Game Developers Conference 2006 (**checked**: the slide deck on a university course site). Each action has preconditions and effects over world state; the planner searches for a sequence of actions that reaches a goal. The design is close to STRIPS planning (Fikes and Nilsson, 1971; *memory*). Orkin's slides state that the F.E.A.R. planner "most closely resembles the STRIPS planning system", and that the FSM complexity of behaviours was the motivation (**checked**).

**Mechanics (sketch).**

```rust
// STRIPS-style action: preconditions and effects over a set of facts (sketch after Orkin 2006).
struct Action { name: &'static str, pre: Facts, add: Facts, del: Facts, cost: u32 }
fn applicable(a: &Action, state: &Facts) -> bool { state.contains_all(&a.pre) }
fn apply(a: &Action, state: &Facts) -> Facts { state.minus(&a.del).union(&a.add) }
// A* over states: heuristic = number of unsatisfied goal facts.
```

**Trade-offs.** Planning is flexible (new actions combine without new transitions), but the plan is only as good as the action costs and the state model. Search time grows with the number of actions and facts, so planning runs on a schedule, not every tick.

## Hierarchical task networks (HTN)

Plans are decompositions of tasks into subtasks, guided by domain methods written by designers (Erol, Hendler, Nau, *HTN Planning: Complexity and Expressivity*, AAAI 1994; *memory*). Used in some shipping AI for tactical planning. More structured than GOAP, less search.

## Utility AI

Each option is scored by a set of considerations (curves over world values); the highest score wins. Dave Mark, *Behavioral Mathematics for Game AI* (2009; *memory*), is the practical reference. Easy to tune with data; hard to reason about when many considerations interact.

## Statecharts

Harel's statecharts (*Statecharts: A Visual Formalism for Complex Systems*, Science of Computer Programming, 1987; *memory*) add hierarchy, orthogonal regions, and history to state machines. Dragert and collaborators (McGill) implement a Halo-scale AI with layered statecharts and compare it with behaviour trees (**checked**: the paper's introduction states that FSMs, behaviour trees and GOAP are the three options, and that each has drawbacks).

## Choosing

| System | Designer authors | Cost per tick | Strength | Weakness |
|---|---|---|---|---|
| FSM | states and transitions | constant | simple | transitions grow fast |
| HFSM | nested states | depth | fewer transitions | still hand-drawn |
| Behaviour tree | prioritised tree | tree size | readable, reactive | re-evaluation cost |
| GOAP | actions and goals | planning (scheduled) | flexible combinations | plan quality depends on costs |
| HTN | task methods | planning | structured | needs domain methods |
| Utility AI | considerations and curves | per option | easy tuning | interactions hard to predict |
| Statechart | hierarchical states | depth | expressive | more to learn |

## Determinism

Every system above is deterministic if its inputs are: the tick order, the random source (seeded), and the cost tie-breaking (stable ordering). Planning searches must break ties by stable IDs, not by hash order.

## What we take

1. A behaviour tree as the first AI system: it is the most widely shipped, the easiest to debug in the editor (the tree can show the running path), and maps onto our per-tick model.
2. GOAP as an optional planner for high-level goals, run on a schedule, with stable tie-breaking.
3. Designer tools as an editor view over the same tree data (Isla's principle that the designer expresses intent).
4. Tests: a tree with a running node resumes at the same child; a planner returns the same plan for the same state every run.
