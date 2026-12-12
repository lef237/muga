//! The tree-walking evaluator (D-23).
//!
//! Everything that leaves a function or a loop early travels as a value:
//! `return` and `?` as `Flow::Return`, `break` and `continue` as
//! `Flow::Break` and `Flow::Continue`, and a stop as `Flow::Stop`. Nothing
//! unwinds, so every scope on the way out is left in the ordinary way
//! (`redesign/SPEC.md`, section 13).

use std::cmp::Ordering;
use std::rc::Rc;

use crate::fake;
use crate::host::{Host, OutputError, Scope};
use crate::ir::{self, BinaryOp, ExprKind as K, Method, UnaryOp};
use crate::json;
use crate::source::Span;
use crate::types::Cap;
use crate::value::{
    Capability, Closure, ErrorKind, ErrorValue, Json, Key, MapValue, Reach, RecordValue, Value,
    owned,
};

/// How deeply evaluation may nest, counting each expression and each loop
/// that is running inside another. A function that calls itself without an
/// end reaches this limit and stops the program, instead of overflowing the
/// stack of the evaluator. `main.rs` sizes that stack for this many levels.
pub const MAX_DEPTH: usize = 50_000;

/// The part of its stack that the evaluator keeps free. A level of nesting
/// that would reach into it stops the program in the same way as
/// `MAX_DEPTH`. The limit that a program normally meets is `MAX_DEPTH`,
/// which is the same on every machine. This one only matters where a level
/// takes more stack than the stack was sized for. The reserve also covers
/// what a level calls without counting: one operation of the standard
/// library, and the report of the stop.
const STACK_RESERVE_FRACTION: usize = 4;

/// Where the stack is now, as an address. The stack of every supported
/// machine grows towards lower addresses, so the difference between two
/// marks is the stack used between them.
#[inline(never)]
fn stack_mark() -> usize {
    let mark = 0_u8;
    std::hint::black_box(std::ptr::from_ref(&mark)).addr()
}

/// How a run ended.
pub enum Outcome {
    /// `main` returned `Ok`.
    Finished,
    /// `main` returned an `Err`.
    Failed(Rc<ErrorValue>),
    Stopped(Stop),
}

/// Why a program stopped before `main` returned.
pub enum Stop {
    Bug(Bug),
    /// The reader of standard output or standard error closed the pipe
    /// (D-37).
    OutputClosed,
    /// Standard output or standard error could not be written for another
    /// reason. This says which, and why.
    OutputFailed(String),
}

/// A stop on a bug (section 9.2).
pub struct Bug {
    pub message: String,
    pub span: Span,
    /// The functions that were running, the innermost first.
    pub stack: Vec<StackEntry>,
}

pub struct StackEntry {
    pub function: String,
    /// Where the function was: the place of the stop for the innermost
    /// function, and the place of the call for the others.
    pub span: Span,
}

/// How a test ended (section 11).
pub enum TestOutcome {
    /// The body reached its end.
    Passed,
    /// The body passed a failure on with the `?` at this place.
    Failed(Rc<ErrorValue>, Span),
    /// An assertion did not hold.
    Refuted(Refuted),
    /// The test stopped on a bug.
    Stopped(Bug),
}

/// An assertion that did not hold.
pub struct Refuted {
    /// Where the assertion is written.
    pub span: Span,
    /// For `assert_eq`: the actual value and the expected one, each as a
    /// program writes it.
    pub values: Option<(String, String)>,
}

/// Runs `main`. `stack_bytes` is the size of the stack of this thread.
pub fn run(program: &ir::Program, host: &mut Host<'_>, stack_bytes: usize) -> Outcome {
    let mut machine = Machine::new(program, host, stack_bytes, false);
    let nowhere = Span::new(0, 0);
    let Some(main) = &program.main else {
        return Outcome::Stopped(Stop::Bug(
            machine.defect(nowhere, "the program has no `main`"),
        ));
    };
    let args = main
        .params
        .iter()
        .map(|param| {
            Value::Cap(Rc::new(Capability {
                cap: param.cap,
                reach: Reach::Run(Vec::new()),
            }))
        })
        .collect();
    match machine.call_function(main.function, args, nowhere) {
        Ok(Value::Ok(_)) => Outcome::Finished,
        Ok(Value::Err(error)) => Outcome::Failed(error),
        Ok(_) | Err(Flow::Return(_) | Flow::Break | Flow::Continue | Flow::Refuted(_)) => {
            Outcome::Stopped(Stop::Bug(
                machine.defect(nowhere, "`main` did not return a `Result`"),
            ))
        }
        Err(Flow::Stop(stop)) => Outcome::Stopped(*stop),
    }
}

/// Runs one test, with fakes of its own. The test gets no capability of
/// the run: every capability value that it holds is a fake, and a fake
/// never leads to the host.
pub fn run_test(
    program: &ir::Program,
    test: &ir::Test,
    host: &mut Host<'_>,
    stack_bytes: usize,
) -> TestOutcome {
    let mut machine = Machine::new(program, host, stack_bytes, true);
    match machine.call_function(test.function, Vec::new(), test.span) {
        Ok(Value::Ok(_)) => TestOutcome::Passed,
        Ok(Value::Err(error)) => TestOutcome::Failed(error, machine.left_at.unwrap_or(test.span)),
        Err(Flow::Refuted(refuted)) => TestOutcome::Refuted(*refuted),
        Err(Flow::Stop(stop)) => TestOutcome::Stopped(match *stop {
            Stop::Bug(bug) => bug,
            // A test prints to a fake, so no output of the process fails.
            Stop::OutputClosed | Stop::OutputFailed(_) => {
                machine.defect(test.span, "a test wrote to the output of the process")
            }
        }),
        Ok(_) | Err(Flow::Return(_) | Flow::Break | Flow::Continue) => {
            TestOutcome::Stopped(machine.defect(test.span, "a test did not give a `Result`"))
        }
    }
}

/// What ends the evaluation of an expression early.
enum Flow {
    /// `return`, and `?` on a failure: the value that the function returns.
    Return(Value),
    /// `break`: the innermost loop ends.
    Break,
    /// `continue`: the innermost loop goes on with its next round.
    Continue,
    Stop(Box<Stop>),
    /// An assertion did not hold: the test ends.
    Refuted(Box<Refuted>),
}

type Eval<T> = Result<T, Flow>;

/// The locals of one call, by slot.
type Frame = Vec<Value>;

#[derive(Clone, Copy)]
enum Callee {
    Function(usize),
    Lambda,
}

/// A call that is running.
struct Call {
    callee: Callee,
    /// Where the call is written.
    site: Span,
}

struct Machine<'p, 'h, 'o> {
    program: &'p ir::Program,
    host: &'h mut Host<'o>,
    depth: usize,
    /// The lowest address that a level of nesting may start at.
    stack_floor: usize,
    calls: Vec<Call>,
    /// Whether a test is running. Only then are fakes made and used, and
    /// assertions run. The type checker allows them only in a `test` block,
    /// and this is checked again here, so that a defect of the checker
    /// cannot give a run a capability that the command line did not grant.
    testing: bool,
    /// The fakes of the test that is running. It stays empty in a run.
    world: fake::World,
    /// Where the `?` of the test itself passed a failure on.
    left_at: Option<Span>,
}

impl<'p, 'h, 'o> Machine<'p, 'h, 'o> {
    fn new(
        program: &'p ir::Program,
        host: &'h mut Host<'o>,
        stack_bytes: usize,
        testing: bool,
    ) -> Machine<'p, 'h, 'o> {
        let usable = stack_bytes - stack_bytes / STACK_RESERVE_FRACTION;
        Machine {
            program,
            host,
            depth: 0,
            stack_floor: stack_mark().saturating_sub(usable),
            calls: Vec::new(),
            testing,
            world: fake::World::default(),
            left_at: None,
        }
    }
}

impl Machine<'_, '_, '_> {
    // ----- stops -----

    /// A stop on a bug in the program.
    fn bug(&self, span: Span, message: impl Into<String>) -> Flow {
        Flow::Stop(Box::new(Stop::Bug(self.stop_at(span, message.into()))))
    }

    /// A stop on a defect in muga itself: the typed IR promised something
    /// that does not hold. The program stops instead of going on with a
    /// wrong value.
    fn broken(&self, span: Span, what: &str) -> Flow {
        Flow::Stop(Box::new(Stop::Bug(self.defect(span, what))))
    }

    fn defect(&self, span: Span, what: &str) -> Bug {
        self.stop_at(
            span,
            format!("muga failed while it ran this program ({what}); please report this"),
        )
    }

    fn stop_at(&self, span: Span, message: String) -> Bug {
        let mut stack = Vec::with_capacity(self.calls.len());
        let mut at = span;
        for call in self.calls.iter().rev() {
            let function = match call.callee {
                Callee::Function(index) => match self.program.functions.get(index) {
                    Some(function) => function.name.clone(),
                    None => "an unknown function".to_string(),
                },
                Callee::Lambda => "an anonymous function".to_string(),
            };
            stack.push(StackEntry { function, span: at });
            at = call.site;
        }
        Bug {
            message,
            span,
            stack,
        }
    }

    // ----- values of a known type -----

    fn int(&self, value: Value, span: Span) -> Eval<i64> {
        match value {
            Value::Int(number) => Ok(number),
            _ => Err(self.broken(span, "a value is not an `Int`")),
        }
    }

    fn boolean(&self, value: Value, span: Span) -> Eval<bool> {
        match value {
            Value::Bool(truth) => Ok(truth),
            _ => Err(self.broken(span, "a value is not a `Bool`")),
        }
    }

    fn text(&self, value: Value, span: Span) -> Eval<Rc<String>> {
        match value {
            Value::Str(text) => Ok(text),
            _ => Err(self.broken(span, "a value is not a `String`")),
        }
    }

    fn items(&self, value: Value, span: Span) -> Eval<Rc<Vec<Value>>> {
        match value {
            Value::List(items) => Ok(items),
            _ => Err(self.broken(span, "a value is not a `List`")),
        }
    }

    fn map(&self, value: Value, span: Span) -> Eval<Rc<MapValue>> {
        match value {
            Value::Map(map) => Ok(map),
            _ => Err(self.broken(span, "a value is not a `Map`")),
        }
    }

    fn key(&self, value: &Value, span: Span) -> Eval<Key> {
        Key::of(value).ok_or_else(|| self.broken(span, "a value is not a key of a map"))
    }

    fn one(&self, args: Vec<Value>, span: Span) -> Eval<Value> {
        match <[Value; 1]>::try_from(args) {
            Ok([only]) => Ok(only),
            Err(_) => Err(self.broken(span, "a call does not have one argument")),
        }
    }

    fn two(&self, args: Vec<Value>, span: Span) -> Eval<(Value, Value)> {
        match <[Value; 2]>::try_from(args) {
            Ok([first, second]) => Ok((first, second)),
            Err(_) => Err(self.broken(span, "a call does not have two arguments")),
        }
    }

    // ----- locals -----

    fn load(&self, frame: &Frame, slot: usize, span: Span) -> Eval<Value> {
        match frame.get(slot) {
            Some(value) => Ok(value.clone()),
            None => Err(self.broken(span, "a variable has no slot")),
        }
    }

    fn store(&self, frame: &mut Frame, slot: usize, value: Value, span: Span) -> Eval<()> {
        match frame.get_mut(slot) {
            Some(place) => {
                *place = value;
                Ok(())
            }
            None => Err(self.broken(span, "a variable has no slot")),
        }
    }

    // ----- statements -----

    fn block(&mut self, frame: &mut Frame, block: &ir::Block) -> Eval<Value> {
        for stmt in &block.stmts {
            self.stmt(frame, stmt)?;
        }
        match &block.tail {
            Some(tail) => self.expr(frame, tail),
            None => Ok(Value::Unit),
        }
    }

    fn stmt(&mut self, frame: &mut Frame, stmt: &ir::Stmt) -> Eval<()> {
        match stmt {
            ir::Stmt::Set { slot, value } => {
                let new = self.expr(frame, value)?;
                self.store(frame, *slot, new, value.span)
            }
            ir::Stmt::For { slot, iter, body } => {
                let span = match iter {
                    ir::Iter::Range(start, _) => start.span,
                    ir::Iter::Values(values) => values.span,
                };
                self.deeper(span)?;
                let result = self.for_loop(frame, *slot, iter, body);
                self.depth -= 1;
                result
            }
            ir::Stmt::While { cond, body } => {
                self.deeper(cond.span)?;
                let result = self.while_loop(frame, cond, body);
                self.depth -= 1;
                result
            }
            ir::Stmt::Expr(expr) => self.expr(frame, expr).map(|_| ()),
        }
    }

    fn for_loop(
        &mut self,
        frame: &mut Frame,
        slot: usize,
        iter: &ir::Iter,
        body: &ir::Block,
    ) -> Eval<()> {
        match iter {
            ir::Iter::Range(start, end) => {
                let first = self.expr(frame, start)?;
                let first = self.int(first, start.span)?;
                let limit = self.expr(frame, end)?;
                let limit = self.int(limit, end.span)?;
                for number in first..limit {
                    self.store(frame, slot, Value::Int(number), start.span)?;
                    if self.round(frame, body)? == Round::Last {
                        break;
                    }
                }
                Ok(())
            }
            ir::Iter::Values(values) => {
                let span = values.span;
                // The loop holds the collection, so an update inside the
                // body leaves what the loop walks through unchanged.
                match self.expr(frame, values)? {
                    Value::List(items) => {
                        for item in items.iter() {
                            self.store(frame, slot, item.clone(), span)?;
                            if self.round(frame, body)? == Round::Last {
                                break;
                            }
                        }
                        Ok(())
                    }
                    Value::Map(map) => {
                        for position in 0..map.len() {
                            let Some((key, value)) = map.entry(position) else {
                                break;
                            };
                            let entry = Value::Entry(Rc::new((key.value(), value.clone())));
                            self.store(frame, slot, entry, span)?;
                            if self.round(frame, body)? == Round::Last {
                                break;
                            }
                        }
                        Ok(())
                    }
                    _ => Err(self.broken(span, "a loop walks through a value of another type")),
                }
            }
        }
    }

    fn while_loop(&mut self, frame: &mut Frame, cond: &ir::Expr, body: &ir::Block) -> Eval<()> {
        while self.condition(frame, cond)? {
            if self.round(frame, body)? == Round::Last {
                break;
            }
        }
        Ok(())
    }

    /// One round of a loop. `break` and `continue` end here, so they act
    /// on the innermost loop, and only when they come from its body.
    fn round(&mut self, frame: &mut Frame, body: &ir::Block) -> Eval<Round> {
        match self.block(frame, body) {
            Ok(_) | Err(Flow::Continue) => Ok(Round::Next),
            Err(Flow::Break) => Ok(Round::Last),
            Err(flow) => Err(flow),
        }
    }

    fn condition(&mut self, frame: &mut Frame, cond: &ir::Expr) -> Eval<bool> {
        let value = self.expr(frame, cond)?;
        self.boolean(value, cond.span)
    }

    // ----- expressions -----

    /// Enters one more level of nesting. The caller leaves it again with
    /// `self.depth -= 1` once the level is done, whatever its result.
    fn deeper(&mut self, span: Span) -> Eval<()> {
        if self.depth >= MAX_DEPTH || stack_mark() < self.stack_floor {
            return Err(self.bug(
                span,
                "the calls are nested too deeply; a function probably calls itself without an end",
            ));
        }
        self.depth += 1;
        Ok(())
    }

    fn expr(&mut self, frame: &mut Frame, expr: &ir::Expr) -> Eval<Value> {
        self.deeper(expr.span)?;
        let result = self.expr_kind(frame, expr);
        self.depth -= 1;
        result
    }

    fn expr_kind(&mut self, frame: &mut Frame, expr: &ir::Expr) -> Eval<Value> {
        let span = expr.span;
        match &expr.kind {
            K::Unit => Ok(Value::Unit),
            K::Int(number) => Ok(Value::Int(*number)),
            K::Bool(truth) => Ok(Value::Bool(*truth)),
            K::Str(text) => Ok(Value::Str(Rc::clone(text))),
            K::Interp(parts) => self.interpolate(frame, parts, span),
            K::Local(slot) => self.load(frame, *slot, span),
            K::Take(slot) => {
                let value = self.load(frame, *slot, span)?;
                self.store(frame, *slot, Value::Unit, span)?;
                Ok(value)
            }
            K::List(items) => self.list(frame, items),
            K::Map(entries) => self.map_literal(frame, entries),
            K::Record {
                record,
                size,
                fields,
            } => self.record(frame, *record, *size, fields, span),
            K::Field { recv, site } => self.field(frame, recv, *site, span),
            K::Index { recv, index } => self.index(frame, recv, index, span),
            K::Unary(op, operand) => self.unary(frame, *op, operand, span),
            K::Binary(op, left, right) => self.binary(frame, *op, left, right, span),
            K::Call { function, args } => {
                let args = self.values(frame, args)?;
                self.call_function(*function, args, span)
            }
            K::Method { site, recv, args } => self.method(frame, *site, recv, args, span),
            K::NewError(message) => {
                let message = self.expr(frame, message)?;
                let message = self.text(message, span)?;
                Ok(Value::Error(Rc::new(ErrorValue::new(message.as_str()))))
            }
            K::JsonEncode(value) => {
                let value = self.expr(frame, value)?;
                match json::encode(&value, &self.program.records) {
                    Some(text) => Ok(Value::string(text)),
                    None => Err(self.broken(span, "a value has no JSON form")),
                }
            }
            K::JsonParse(text) => {
                let text = self.expr(frame, text)?;
                let text = self.text(text, span)?;
                Ok(match json::parse(&text) {
                    Ok(value) => Value::ok(value),
                    Err(message) => {
                        Value::Err(Rc::new(ErrorValue::of(ErrorKind::InvalidData, message)))
                    }
                })
            }
            K::Some(value) => self.expr(frame, value).map(Value::some),
            K::None => Ok(Value::None),
            K::Ok(value) => self.expr(frame, value).map(Value::ok),
            K::Err(error) => match self.expr(frame, error)? {
                Value::Error(error) => Ok(Value::Err(error)),
                _ => Err(self.broken(span, "`Err` holds a value that is not an `Error`")),
            },
            K::Try(inner) => match self.expr(frame, inner)? {
                Value::Ok(value) => Ok(owned(value)),
                failure @ Value::Err(_) => {
                    // The `?` of a test itself ends the test, and the
                    // report shows where.
                    if self.testing && self.calls.len() == 1 {
                        self.left_at = Some(span);
                    }
                    Err(Flow::Return(failure))
                }
                _ => Err(self.broken(span, "`?` follows a value that is not a `Result`")),
            },
            K::Assert(condition) => {
                self.world(span)?;
                if self.condition(frame, condition)? {
                    Ok(Value::Unit)
                } else {
                    Err(Flow::Refuted(Box::new(Refuted { span, values: None })))
                }
            }
            K::AssertEq(actual, expected) => {
                self.world(span)?;
                let actual = self.expr(frame, actual)?;
                let expected = self.expr(frame, expected)?;
                let same = match (&actual, &expected) {
                    (Value::Int(a), Value::Int(b)) => a == b,
                    (Value::Bool(a), Value::Bool(b)) => a == b,
                    (Value::Str(a), Value::Str(b)) => a == b,
                    _ => return Err(self.broken(span, "`assert_eq` got values of another type")),
                };
                if same {
                    Ok(Value::Unit)
                } else {
                    let values = Some((literal(&actual), literal(&expected)));
                    Err(Flow::Refuted(Box::new(Refuted { span, values })))
                }
            }
            K::Fake(function, args) => {
                // Refused before the arguments run, as an assertion is.
                self.world(span)?;
                let args = self.values(frame, args)?;
                self.make_fake(*function, args, span)
            }
            K::If {
                cond,
                then,
                otherwise,
            } => {
                if self.condition(frame, cond)? {
                    self.block(frame, then)
                } else if let Some(otherwise) = otherwise {
                    self.block(frame, otherwise)
                } else {
                    Ok(Value::Unit)
                }
            }
            K::Return(value) => {
                let value = self.expr(frame, value)?;
                Err(Flow::Return(value))
            }
            K::Break => Err(Flow::Break),
            K::Continue => Err(Flow::Continue),
            K::Variant(variant) => Ok(Value::Variant(*variant)),
            K::Match { subject, arms } => self.match_arms(frame, subject, arms, span),
            K::Lambda(lambda) => {
                let mut captured = Vec::with_capacity(lambda.captures.len());
                for capture in &lambda.captures {
                    captured.push(self.load(frame, capture.outer, span)?);
                }
                Ok(Value::Closure(Rc::new(Closure {
                    lambda: Rc::clone(lambda),
                    captured,
                })))
            }
        }
    }

    /// Runs the first arm that fits the value. The type checker has made
    /// sure that one does.
    fn match_arms(
        &mut self,
        frame: &mut Frame,
        subject: &ir::Expr,
        arms: &[ir::Arm],
        span: Span,
    ) -> Eval<Value> {
        let value = self.expr(frame, subject)?;
        let fits = |pattern: &ir::Pattern| match (pattern, &value) {
            (ir::Pattern::Any, _)
            | (ir::Pattern::Some(_), Value::Some(_))
            | (ir::Pattern::None, Value::None)
            | (ir::Pattern::Ok(_), Value::Ok(_))
            | (ir::Pattern::Err(_), Value::Err(_)) => true,
            (ir::Pattern::Variant(wanted), Value::Variant(variant)) => wanted == variant,
            _ => false,
        };
        let Some(arm) = arms.iter().find(|arm| fits(&arm.pattern)) else {
            return Err(self.broken(span, "no arm of a `match` fits the value"));
        };
        // The value moves into the name that the pattern gives it, so the
        // arm can update it without a copy (D-31).
        let slot = match arm.pattern {
            ir::Pattern::Some(slot) | ir::Pattern::Ok(slot) | ir::Pattern::Err(slot) => slot,
            ir::Pattern::Any | ir::Pattern::None | ir::Pattern::Variant(_) => None,
        };
        match (slot, value) {
            (Some(slot), Value::Some(held) | Value::Ok(held)) => {
                self.store(frame, slot, owned(held), span)?;
            }
            (Some(slot), Value::Err(error)) => {
                self.store(frame, slot, Value::Error(error), span)?;
            }
            (Some(_), _) => {
                return Err(self.broken(span, "a pattern names a value that is not there"));
            }
            (None, _) => {}
        }
        self.block(frame, &arm.body)
    }

    /// What a write to standard output or standard error ends with.
    fn written(&self, outcome: Result<(), OutputError>) -> Eval<Value> {
        match outcome {
            Ok(()) => Ok(Value::Unit),
            Err(OutputError::Closed) => Err(Flow::Stop(Box::new(Stop::OutputClosed))),
            Err(OutputError::Failed(reason)) => {
                Err(Flow::Stop(Box::new(Stop::OutputFailed(reason))))
            }
        }
    }

    fn values(&mut self, frame: &mut Frame, exprs: &[ir::Expr]) -> Eval<Vec<Value>> {
        let mut values = Vec::with_capacity(exprs.len());
        for expr in exprs {
            values.push(self.expr(frame, expr)?);
        }
        Ok(values)
    }

    fn interpolate(&mut self, frame: &mut Frame, parts: &[ir::Part], span: Span) -> Eval<Value> {
        // `s = "${s}..."` appends to the string that `s` holds (D-31).
        if let Some((ir::Part::Expr(first), rest)) = parts.split_first()
            && let K::Take(slot) = first.kind
        {
            let start = self.load(frame, slot, first.span)?;
            let mut text = self.text(start, first.span)?;
            let mut added = String::new();
            self.append(frame, rest, &mut added)?;
            // The variable gives its string up, so the append does not copy
            // it when nothing else holds it.
            self.store(frame, slot, Value::Unit, span)?;
            Rc::make_mut(&mut text).push_str(&added);
            return Ok(Value::Str(text));
        }
        let mut text = String::new();
        self.append(frame, parts, &mut text)?;
        Ok(Value::string(text))
    }

    fn append(&mut self, frame: &mut Frame, parts: &[ir::Part], text: &mut String) -> Eval<()> {
        for part in parts {
            match part {
                ir::Part::Text(piece) => text.push_str(piece),
                ir::Part::Expr(expr) => match self.expr(frame, expr)? {
                    Value::Str(piece) => text.push_str(&piece),
                    Value::Int(number) => text.push_str(&number.to_string()),
                    Value::Bool(truth) => text.push_str(if truth { "true" } else { "false" }),
                    _ => return Err(self.broken(expr.span, "a value cannot be interpolated")),
                },
            }
        }
        Ok(())
    }

    fn list(&mut self, frame: &mut Frame, items: &[ir::Expr]) -> Eval<Value> {
        self.values(frame, items).map(Value::list)
    }

    fn map_literal(&mut self, frame: &mut Frame, entries: &[(ir::Expr, ir::Expr)]) -> Eval<Value> {
        let mut map = MapValue::default();
        for (key_expr, value_expr) in entries {
            let key = self.expr(frame, key_expr)?;
            let key = self.key(&key, key_expr.span)?;
            let value = self.expr(frame, value_expr)?;
            map.set(key, value);
        }
        Ok(Value::Map(Rc::new(map)))
    }

    fn record(
        &mut self,
        frame: &mut Frame,
        record: usize,
        size: usize,
        fields: &[(usize, ir::Expr)],
        span: Span,
    ) -> Eval<Value> {
        let mut values = vec![Value::Unit; size];
        for (position, field) in fields {
            let value = self.expr(frame, field)?;
            self.store(&mut values, *position, value, span)?;
        }
        Ok(Value::Record(Rc::new(RecordValue {
            record,
            fields: values,
        })))
    }

    fn field(
        &mut self,
        frame: &mut Frame,
        recv: &ir::Expr,
        site: usize,
        span: Span,
    ) -> Eval<Value> {
        let record = self.expr(frame, recv)?;
        let position = self.program.field_sites.get(site).copied();
        match (record, position) {
            (Value::Record(record), Some(position)) => self.load(&record.fields, position, span),
            (Value::Entry(entry), Some(0)) => Ok(entry.0.clone()),
            (Value::Entry(entry), Some(1)) => Ok(entry.1.clone()),
            _ => Err(self.broken(span, "a field is read from a value that has none")),
        }
    }

    fn index(
        &mut self,
        frame: &mut Frame,
        recv: &ir::Expr,
        index: &ir::Expr,
        span: Span,
    ) -> Eval<Value> {
        let items = self.expr(frame, recv)?;
        let items = self.items(items, recv.span)?;
        let position = self.expr(frame, index)?;
        let position = self.int(position, index.span)?;
        let found = usize::try_from(position)
            .ok()
            .and_then(|position| items.get(position));
        match found {
            Some(value) => Ok(value.clone()),
            None => Err(self.bug(
                span,
                format!(
                    "the index {position} is out of range: the list has {}",
                    counted(items.len(), "element")
                ),
            )),
        }
    }

    fn unary(
        &mut self,
        frame: &mut Frame,
        op: UnaryOp,
        operand: &ir::Expr,
        span: Span,
    ) -> Eval<Value> {
        let value = self.expr(frame, operand)?;
        match op {
            UnaryOp::Not => Ok(Value::Bool(!self.boolean(value, span)?)),
            UnaryOp::Neg => match self.int(value, span)?.checked_neg() {
                Some(number) => Ok(Value::Int(number)),
                None => Err(self.bug(span, "the result of `-` does not fit in an `Int`")),
            },
        }
    }

    fn binary(
        &mut self,
        frame: &mut Frame,
        op: BinaryOp,
        left: &ir::Expr,
        right: &ir::Expr,
        span: Span,
    ) -> Eval<Value> {
        // `&&` and `||` evaluate the right side only when it decides the
        // result.
        match op {
            BinaryOp::And => {
                let both = self.condition(frame, left)? && self.condition(frame, right)?;
                return Ok(Value::Bool(both));
            }
            BinaryOp::Or => {
                let either = self.condition(frame, left)? || self.condition(frame, right)?;
                return Ok(Value::Bool(either));
            }
            _ => {}
        }
        let left = self.expr(frame, left)?;
        let right = self.expr(frame, right)?;
        match (left, right) {
            (Value::Int(a), Value::Int(b)) => self.arithmetic(op, a, b, span),
            // Strings are ordered by their Unicode scalar values, which is
            // the order of their UTF-8 bytes.
            (Value::Str(a), Value::Str(b)) => self.compare(op, a.as_str().cmp(b.as_str()), span),
            (Value::Bool(a), Value::Bool(b)) => self.compare(op, a.cmp(&b), span),
            _ => Err(self.broken(span, "an operator has operands of another type")),
        }
    }

    fn arithmetic(&self, op: BinaryOp, a: i64, b: i64, span: Span) -> Eval<Value> {
        let result = match op {
            BinaryOp::Add => a.checked_add(b),
            BinaryOp::Sub => a.checked_sub(b),
            BinaryOp::Mul => a.checked_mul(b),
            BinaryOp::Div | BinaryOp::Rem if b == 0 => {
                return Err(self.bug(span, format!("`{}` divides by zero", op.symbol())));
            }
            BinaryOp::Div => a.checked_div(b),
            // The one remainder that overflows, of the smallest `Int` by
            // -1, is 0.
            BinaryOp::Rem => Some(a.checked_rem(b).unwrap_or(0)),
            _ => return self.compare(op, a.cmp(&b), span),
        };
        match result {
            Some(number) => Ok(Value::Int(number)),
            None => Err(self.bug(
                span,
                format!("the result of `{}` does not fit in an `Int`", op.symbol()),
            )),
        }
    }

    fn compare(&self, op: BinaryOp, order: Ordering, span: Span) -> Eval<Value> {
        let truth = match op {
            BinaryOp::Eq => order == Ordering::Equal,
            BinaryOp::Ne => order != Ordering::Equal,
            BinaryOp::Lt => order == Ordering::Less,
            BinaryOp::Le => order != Ordering::Greater,
            BinaryOp::Gt => order == Ordering::Greater,
            BinaryOp::Ge => order != Ordering::Less,
            _ => return Err(self.broken(span, "an operator does not compare")),
        };
        Ok(Value::Bool(truth))
    }

    // ----- calls -----

    fn call_function(&mut self, index: usize, args: Vec<Value>, site: Span) -> Eval<Value> {
        let Some(function) = self.program.functions.get(index) else {
            return Err(self.broken(site, "a call names a function that does not exist"));
        };
        let mut frame = args;
        frame.resize(function.slots.max(frame.len()), Value::Unit);
        self.enter(Callee::Function(index), site, &mut frame, &function.body)
    }

    fn call_closure(&mut self, closure: &Closure, args: Vec<Value>, site: Span) -> Eval<Value> {
        let lambda = &closure.lambda;
        let mut frame = args;
        frame.resize(lambda.slots.max(frame.len()), Value::Unit);
        for (capture, value) in lambda.captures.iter().zip(&closure.captured) {
            self.store(&mut frame, capture.inner, value.clone(), site)?;
        }
        self.enter(Callee::Lambda, site, &mut frame, &lambda.body)
    }

    fn enter(
        &mut self,
        callee: Callee,
        site: Span,
        frame: &mut Frame,
        body: &ir::Block,
    ) -> Eval<Value> {
        self.calls.push(Call { callee, site });
        let result = self.block(frame, body);
        self.calls.pop();
        match result {
            Err(Flow::Return(value)) => Ok(value),
            // The type checker allows `break` and `continue` only inside a
            // loop of the same function, where the loop takes them.
            Err(Flow::Break | Flow::Continue) => {
                Err(self.broken(site, "`break` or `continue` left a function"))
            }
            other => other,
        }
    }

    fn method(
        &mut self,
        frame: &mut Frame,
        site: usize,
        recv: &ir::Expr,
        args: &[ir::Expr],
        span: Span,
    ) -> Eval<Value> {
        let Some(method) = self.program.method_sites.get(site).copied() else {
            return Err(self.broken(span, "a call names a method that does not exist"));
        };
        // In `x = x.f(args)` the variable gives its value up once the
        // arguments are evaluated, so the update does not copy the value
        // when nothing else holds it (D-31).
        if let K::Take(slot) = recv.kind {
            let value = self.load(frame, slot, recv.span)?;
            let args = self.values(frame, args)?;
            self.store(frame, slot, Value::Unit, recv.span)?;
            return self.apply(method, value, args, span);
        }
        let value = self.expr(frame, recv)?;
        let args = self.values(frame, args)?;
        self.apply(method, value, args, span)
    }

    /// Requires the capability that an operation of the host acts through,
    /// and gives the limits that `only` added to it. The type checker has
    /// already required it. This check is here so that a defect of the
    /// checker cannot turn another value into authority. A fake is not
    /// such a capability: it never leads to the host.
    fn capability<'v>(&self, recv: &'v Value, cap: Cap, span: Span) -> Eval<&'v [Scope]> {
        match recv {
            Value::Cap(held) if held.cap == cap => match &held.reach {
                Reach::Run(limits) => Ok(limits),
                Reach::Fake(_) => Err(self.broken(span, "a fake is used as a capability of a run")),
            },
            _ => Err(self.broken(span, "an operation is used without its capability")),
        }
    }

    /// `only(path)`: the capability with one more limit. In a run, nothing
    /// but this and the start of `main` makes a capability, and this one
    /// can do no more than the capability it comes from.
    fn narrowed(&self, recv: &Value, cap: Cap, args: Vec<Value>, span: Span) -> Eval<Value> {
        let mut limits = self.capability(recv, cap, span)?.to_vec();
        let path = self.one(args, span)?;
        let path = self.text(path, span)?;
        limits.push(self.host.scope(&path));
        let reach = Reach::Run(limits);
        Ok(Value::Cap(Rc::new(Capability { cap, reach })))
    }

    // ----- tests -----

    /// The fakes of the test that is running. Outside a test there are
    /// none, and whatever asks for them is a defect.
    fn world(&mut self, span: Span) -> Eval<&mut fake::World> {
        if !self.testing {
            return Err(self.broken(span, "a part of a test is used in a run"));
        }
        Ok(&mut self.world)
    }

    /// The entries of a `Map[String, String]`.
    fn texts(&self, args: Vec<Value>, span: Span) -> Eval<fake::Texts> {
        let map = self.one(args, span)?;
        let map = self.map(map, span)?;
        let mut texts = Vec::with_capacity(map.len());
        for position in 0..map.len() {
            let Some((Key::Str(key), value)) = map.entry(position) else {
                return Err(self.broken(span, "a key of a fake is not a `String`"));
            };
            texts.push((Rc::clone(key), self.text(value.clone(), span)?));
        }
        Ok(texts)
    }

    /// A function of the module `fake` (section 11).
    fn make_fake(&mut self, function: ir::Fake, args: Vec<Value>, span: Span) -> Eval<Value> {
        let made = |cap: Cap, handle: fake::Handle| {
            let reach = Reach::Fake(handle);
            Ok(Value::Cap(Rc::new(Capability { cap, reach })))
        };
        match function {
            ir::Fake::Args => {
                let list = self.one(args, span)?;
                self.items(list.clone(), span)?;
                made(Cap::Args, self.world(span)?.args(list))
            }
            ir::Fake::Stdin => {
                let text = self.one(args, span)?;
                let text = self.text(text, span)?;
                made(Cap::Stdin, self.world(span)?.stdin(text))
            }
            ir::Fake::Stdout => made(Cap::Stdout, self.world(span)?.stream()),
            ir::Fake::Stderr => made(Cap::Stderr, self.world(span)?.stream()),
            ir::Fake::ReadFiles => {
                let files = self.texts(args, span)?;
                match self.world(span)?.files(files) {
                    Ok(handle) => made(Cap::ReadFiles, handle),
                    Err(message) => Err(self.bug(span, message)),
                }
            }
            // The fake writes into the tree of the `ReadFiles` that it is
            // made from, within the limits of that one.
            ir::Fake::WriteFiles => {
                self.world(span)?;
                match self.one(args, span)? {
                    Value::Cap(held) if held.cap == Cap::ReadFiles => match &held.reach {
                        Reach::Fake(handle) => made(Cap::WriteFiles, handle.clone()),
                        Reach::Run(_) => {
                            Err(self.broken(span, "a fake is made from a capability of a run"))
                        }
                    },
                    _ => Err(self.broken(span, "a fake is made from another value")),
                }
            }
            ir::Fake::Command => {
                let answers = self.texts(args, span)?;
                made(Cap::Command, self.world(span)?.command(answers))
            }
            ir::Fake::Env => {
                let variables = self.texts(args, span)?;
                made(Cap::Env, self.world(span)?.env(variables))
            }
            ir::Fake::Printed => {
                let stream = self.one(args, span)?;
                let printed = match &stream {
                    Value::Cap(held) if matches!(held.cap, Cap::Stdout | Cap::Stderr) => {
                        match &held.reach {
                            Reach::Fake(handle) => {
                                self.world(span)?.printed(handle).map(Value::string)
                            }
                            Reach::Run(_) => None,
                        }
                    }
                    _ => None,
                };
                printed.ok_or_else(|| {
                    self.broken(span, "`fake.printed` got a value that is not a fake")
                })
            }
        }
    }

    /// An operation on a fake capability. It works on the fakes of the
    /// test, and it never calls the host.
    fn apply_to_fake(
        &mut self,
        method: Method,
        cap: Cap,
        handle: &fake::Handle,
        args: Vec<Value>,
        span: Span,
    ) -> Eval<Value> {
        let done = match (method, cap) {
            (Method::ArgsList, Cap::Args) => self.world(span)?.list(handle),
            (Method::StdoutPrintln, Cap::Stdout) | (Method::StderrPrintln, Cap::Stderr) => {
                let text = self.one(args, span)?;
                let text = self.text(text, span)?;
                self.world(span)?
                    .println(handle, &text)
                    .map(|()| Value::Unit)
            }
            (Method::StdinRead, Cap::Stdin) => self
                .world(span)?
                .input(handle)
                .map(|text| Value::ok(Value::Str(text))),
            (Method::EnvGet, Cap::Env) => {
                let name = self.one(args, span)?;
                let name = self.text(name, span)?;
                self.world(span)?.get(handle, &name).map(|value| {
                    result(value.map(|value| match value {
                        Some(text) => Value::some(Value::Str(text)),
                        None => Value::None,
                    }))
                })
            }
            (Method::FilesRead, Cap::ReadFiles) => {
                let path = self.one(args, span)?;
                let path = self.text(path, span)?;
                self.world(span)?
                    .read(handle, &path)
                    .map(|text| result(text.map(Value::Str)))
            }
            (Method::FilesWalk, Cap::ReadFiles) => {
                let dir = self.one(args, span)?;
                let dir = self.text(dir, span)?;
                self.world(span)?.walk(handle, &dir).map(|found| {
                    result(
                        found.map(|found| {
                            Value::list(found.into_iter().map(Value::string).collect())
                        }),
                    )
                })
            }
            (Method::FilesSize, Cap::ReadFiles) => {
                let path = self.one(args, span)?;
                let path = self.text(path, span)?;
                self.world(span)?
                    .size(handle, &path)
                    .map(|size| result(size.map(Value::Int)))
            }
            (Method::ReadFilesOnly, Cap::ReadFiles) | (Method::WriteFilesOnly, Cap::WriteFiles) => {
                self.world(span)?;
                let path = self.one(args, span)?;
                let path = self.text(path, span)?;
                let reach = Reach::Fake(handle.only(&path));
                Some(Value::Cap(Rc::new(Capability { cap, reach })))
            }
            (Method::FilesWrite, Cap::WriteFiles) => {
                let (path, text) = self.two(args, span)?;
                let path = self.text(path, span)?;
                let text = self.text(text, span)?;
                self.world(span)?
                    .write(handle, &path, text)
                    .map(|written| result(written.map(|()| Value::Unit)))
            }
            (Method::FilesRename, Cap::WriteFiles) => {
                let (from, to) = self.two(args, span)?;
                let from = self.text(from, span)?;
                let to = self.text(to, span)?;
                self.world(span)?
                    .rename(handle, &from, &to)
                    .map(|renamed| result(renamed.map(|()| Value::Unit)))
            }
            (Method::CommandRun, Cap::Command) => {
                let (program, strings) = self.command_line(args, span)?;
                self.world(span)?
                    .run(handle, &program, &strings)
                    .map(|output| result(output.map(Value::Str)))
            }
            _ => None,
        };
        done.ok_or_else(|| self.broken(span, "an operation is used on a fake of another kind"))
    }

    /// The arguments of `commands.run`: the program, and its arguments.
    fn command_line(&self, args: Vec<Value>, span: Span) -> Eval<(Rc<String>, Vec<String>)> {
        let (program, program_args) = self.two(args, span)?;
        let program = self.text(program, span)?;
        let mut strings = Vec::new();
        for arg in self.items(program_args, span)?.iter() {
            strings.push(owned(self.text(arg.clone(), span)?));
        }
        Ok((program, strings))
    }

    fn apply(&mut self, method: Method, recv: Value, args: Vec<Value>, span: Span) -> Eval<Value> {
        // A fake takes every operation of its type, and none of them
        // reaches the code below, which calls the host.
        if let Value::Cap(held) = &recv
            && let Reach::Fake(handle) = &held.reach
        {
            return self.apply_to_fake(method, held.cap, handle, args, span);
        }
        match method {
            Method::ArgsList => {
                self.capability(&recv, Cap::Args, span)?;
                let args = self.host.args.iter().map(Value::string).collect();
                Ok(Value::list(args))
            }
            Method::StdoutPrintln => {
                self.capability(&recv, Cap::Stdout, span)?;
                let text = self.one(args, span)?;
                let text = self.text(text, span)?;
                let outcome = self.host.println(&text);
                self.written(outcome)
            }
            Method::StderrPrintln => {
                self.capability(&recv, Cap::Stderr, span)?;
                let text = self.one(args, span)?;
                let text = self.text(text, span)?;
                let outcome = self.host.eprintln(&text);
                self.written(outcome)
            }
            Method::StdinRead => {
                self.capability(&recv, Cap::Stdin, span)?;
                Ok(result(self.host.read_input().map(Value::Str)))
            }
            Method::EnvGet => {
                self.capability(&recv, Cap::Env, span)?;
                let name = self.one(args, span)?;
                let name = self.text(name, span)?;
                let value = self.host.env(&name);
                Ok(result(value.map(|value| match value {
                    Some(text) => Value::some(Value::string(text)),
                    None => Value::None,
                })))
            }
            Method::FilesRead => {
                let files = self.capability(&recv, Cap::ReadFiles, span)?;
                let path = self.one(args, span)?;
                let path = self.text(path, span)?;
                let text = self.host.read(files, &path);
                Ok(result(text.map(Value::string)))
            }
            Method::FilesWalk => {
                let files = self.capability(&recv, Cap::ReadFiles, span)?;
                let dir = self.one(args, span)?;
                let dir = self.text(dir, span)?;
                let found = self.host.walk(files, &dir);
                Ok(result(found.map(|found| {
                    Value::list(found.into_iter().map(Value::string).collect())
                })))
            }
            Method::FilesSize => {
                let files = self.capability(&recv, Cap::ReadFiles, span)?;
                let path = self.one(args, span)?;
                let path = self.text(path, span)?;
                let size = self.host.size(files, &path).and_then(|bytes| {
                    i64::try_from(bytes).map_err(|_| {
                        ErrorValue::new(format!(
                            "cannot read the size of `{path}`: it does not fit in an `Int`"
                        ))
                    })
                });
                Ok(result(size.map(Value::Int)))
            }
            Method::ReadFilesOnly => self.narrowed(&recv, Cap::ReadFiles, args, span),
            Method::FilesWrite => {
                let files = self.capability(&recv, Cap::WriteFiles, span)?;
                let (path, text) = self.two(args, span)?;
                let path = self.text(path, span)?;
                let text = self.text(text, span)?;
                let written = self.host.write(files, &path, &text);
                Ok(result(written.map(|()| Value::Unit)))
            }
            Method::FilesRename => {
                let files = self.capability(&recv, Cap::WriteFiles, span)?;
                let (from, to) = self.two(args, span)?;
                let from = self.text(from, span)?;
                let to = self.text(to, span)?;
                let renamed = self.host.rename(files, &from, &to);
                Ok(result(renamed.map(|()| Value::Unit)))
            }
            Method::WriteFilesOnly => self.narrowed(&recv, Cap::WriteFiles, args, span),
            Method::CommandRun => {
                self.capability(&recv, Cap::Command, span)?;
                let (program, strings) = self.command_line(args, span)?;
                Ok(result(self.host.run(&program, &strings).map(Value::string)))
            }
            Method::StringLines => {
                let text = self.text(recv, span)?;
                Ok(Value::list(text.lines().map(Value::string).collect()))
            }
            Method::StringWords => {
                let text = self.text(recv, span)?;
                Ok(Value::list(
                    text.split_whitespace().map(Value::string).collect(),
                ))
            }
            Method::StringChars => {
                let text = self.text(recv, span)?;
                Ok(Value::list(text.chars().map(Value::string).collect()))
            }
            Method::StringSplit => {
                let text = self.text(recv, span)?;
                let separator = self.one(args, span)?;
                let separator = self.text(separator, span)?;
                if separator.is_empty() {
                    return Err(self.bug(
                        span,
                        "`split` got an empty separator; `chars()` gives the characters of a string",
                    ));
                }
                Ok(Value::list(
                    text.split(separator.as_str()).map(Value::string).collect(),
                ))
            }
            Method::StringTrim => {
                let text = self.text(recv, span)?;
                let trimmed = text.trim();
                if trimmed.len() == text.len() {
                    Ok(Value::Str(text))
                } else {
                    Ok(Value::string(trimmed))
                }
            }
            Method::StringContains => {
                let text = self.text(recv, span)?;
                let part = self.one(args, span)?;
                let part = self.text(part, span)?;
                Ok(Value::Bool(text.contains(part.as_str())))
            }
            Method::StringReplace => {
                let text = self.text(recv, span)?;
                let (from, to) = self.two(args, span)?;
                let from = self.text(from, span)?;
                let to = self.text(to, span)?;
                if from.is_empty() {
                    return Err(self.bug(span, "`replace` got an empty string to look for"));
                }
                Ok(Value::string(text.replace(from.as_str(), &to)))
            }
            Method::StringToInt => {
                let text = self.text(recv, span)?;
                // An optional `-` and then digits. The parser of the host
                // language also takes a `+`, which is not a part of a
                // number in Muga.
                let number = if text.starts_with('+') {
                    None
                } else {
                    text.parse::<i64>().ok()
                };
                Ok(number.map_or(Value::None, |number| Value::some(Value::Int(number))))
            }
            Method::ListLen => {
                let items = self.items(recv, span)?;
                match i64::try_from(items.len()) {
                    Ok(length) => Ok(Value::Int(length)),
                    Err(_) => Err(self.broken(span, "a list is longer than an `Int` can count")),
                }
            }
            Method::ListGet => {
                let items = self.items(recv, span)?;
                let position = self.one(args, span)?;
                let position = self.int(position, span)?;
                let found = usize::try_from(position)
                    .ok()
                    .and_then(|position| items.get(position));
                Ok(found.map_or(Value::None, |value| Value::some(value.clone())))
            }
            Method::ListPush => {
                let mut items = self.items(recv, span)?;
                let item = self.one(args, span)?;
                Rc::make_mut(&mut items).push(item);
                Ok(Value::List(items))
            }
            Method::ListSortBy => {
                let items = self.items(recv, span)?;
                let before = self.one(args, span)?;
                let sorted = self.sort(owned(items), &before, span)?;
                Ok(Value::list(sorted))
            }
            Method::MapGet => {
                let map = self.map(recv, span)?;
                let key = self.one(args, span)?;
                let key = self.key(&key, span)?;
                Ok(map
                    .get(&key)
                    .map_or(Value::None, |value| Value::some(value.clone())))
            }
            Method::MapSet => {
                let mut map = self.map(recv, span)?;
                let (key, value) = self.two(args, span)?;
                let key = self.key(&key, span)?;
                Rc::make_mut(&mut map).set(key, value);
                Ok(Value::Map(map))
            }
            Method::OptionOr => {
                let default = self.one(args, span)?;
                match recv {
                    Value::Some(value) => Ok(owned(value)),
                    Value::None => Ok(default),
                    _ => Err(self.broken(span, "a value is not an `Option`")),
                }
            }
            Method::OptionOrErr => {
                let message = self.one(args, span)?;
                let message = self.text(message, span)?;
                match recv {
                    Value::Some(value) => Ok(Value::Ok(value)),
                    Value::None => Ok(Value::Err(Rc::new(ErrorValue::new(message.as_str())))),
                    _ => Err(self.broken(span, "a value is not an `Option`")),
                }
            }
            Method::ResultContext => {
                let message = self.one(args, span)?;
                let message = self.text(message, span)?;
                match recv {
                    Value::Err(mut error) => {
                        Rc::make_mut(&mut error).context.push(owned(message));
                        Ok(Value::Err(error))
                    }
                    success @ Value::Ok(_) => Ok(success),
                    _ => Err(self.broken(span, "a value is not a `Result`")),
                }
            }
            Method::ErrorMessage => match recv {
                Value::Error(error) => Ok(Value::string(error.full_message())),
                _ => Err(self.broken(span, "a value is not an `Error`")),
            },
            Method::JsonAsObject
            | Method::JsonAsList
            | Method::JsonAsString
            | Method::JsonAsInt
            | Method::JsonAsBool => {
                let Value::Json(value) = recv else {
                    return Err(self.broken(span, "a value is not a `Json`"));
                };
                // The kind that the operation asks for, or `None`.
                let part = match (method, value) {
                    (Method::JsonAsObject, Json::Object(entries)) => Some(Value::Map(entries)),
                    (Method::JsonAsList, Json::List(items)) => Some(Value::List(items)),
                    (Method::JsonAsString, Json::Str(text)) => Some(Value::Str(text)),
                    (Method::JsonAsInt, Json::Int(number)) => Some(Value::Int(number)),
                    (Method::JsonAsBool, Json::Bool(truth)) => Some(Value::Bool(truth)),
                    _ => None,
                };
                Ok(part.map_or(Value::None, Value::some))
            }
        }
    }

    /// A stable merge sort. It calls into the program to compare, so it
    /// passes a stop on, and an order that contradicts itself still ends
    /// with every value in the list.
    fn sort(&mut self, items: Vec<Value>, before: &Value, span: Span) -> Eval<Vec<Value>> {
        let Value::Closure(before) = before else {
            return Err(self.broken(span, "`sort_by` did not get a function"));
        };
        let count = items.len();
        let mut sorted = items;
        let mut merged = Vec::with_capacity(count);
        let mut width = 1;
        while width < count {
            merged.clear();
            for run in sorted.chunks(width.saturating_mul(2)) {
                let (left, right) = run.split_at(width.min(run.len()));
                let mut left = left.iter().peekable();
                let mut right = right.iter().peekable();
                while let (Some(&a), Some(&b)) = (left.peek(), right.peek()) {
                    // The right value goes first only when it must, so
                    // values that compare as equal keep their order.
                    let args = vec![b.clone(), a.clone()];
                    let right_first = self.call_closure(before, args, span)?;
                    if self.boolean(right_first, span)? {
                        merged.push(b.clone());
                        right.next();
                    } else {
                        merged.push(a.clone());
                        left.next();
                    }
                }
                merged.extend(left.cloned());
                merged.extend(right.cloned());
            }
            std::mem::swap(&mut sorted, &mut merged);
            width = width.saturating_mul(2);
        }
        Ok(sorted)
    }
}

/// What a loop does after one round.
#[derive(PartialEq, Eq)]
enum Round {
    Next,
    Last,
}

/// The `Result` value for what the host returned.
fn result(outcome: Result<Value, ErrorValue>) -> Value {
    match outcome {
        Ok(value) => Value::ok(value),
        Err(error) => Value::Err(Rc::new(error)),
    }
}

/// A value as a program writes it, for the report of a failed `assert_eq`.
///
/// A character that moves the cursor of a terminal has no escape in Muga.
/// It is shown by its number, as in `\u{1b}`, so that a value cannot draw
/// over the lines of the report.
fn literal(value: &Value) -> String {
    match value {
        Value::Int(number) => number.to_string(),
        Value::Bool(truth) => truth.to_string(),
        Value::Str(text) => {
            let mut literal = String::with_capacity(text.len() + 2);
            literal.push('"');
            let mut chars = text.chars().peekable();
            while let Some(ch) = chars.next() {
                match ch {
                    '"' => literal.push_str("\\\""),
                    '\\' => literal.push_str("\\\\"),
                    '\n' => literal.push_str("\\n"),
                    '\t' => literal.push_str("\\t"),
                    '$' if chars.peek() == Some(&'{') => literal.push_str("\\$"),
                    other if other.is_control() => {
                        literal.push_str(&format!("\\u{{{:x}}}", u32::from(other)));
                    }
                    other => literal.push(other),
                }
            }
            literal.push('"');
            literal
        }
        // `assert_eq` takes no other type.
        _ => "a value of another type".to_string(),
    }
}

/// `1 element`, `3 elements`.
fn counted(count: usize, noun: &str) -> String {
    if count == 1 {
        format!("1 {noun}")
    } else {
        format!("{count} {noun}s")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::{Grants, Io, Setup};
    use std::path::PathBuf;

    fn expr(kind: K) -> ir::Expr {
        ir::Expr {
            kind,
            span: Span::new(0, 0),
        }
    }

    /// A program whose `main` takes `Stdout`, and whose body calls an
    /// operation of the host on `recv`. The type checker accepts no such
    /// program. This is the form that a defect of the checker would give.
    fn calls_the_host_on(recv: K, method: Method) -> ir::Program {
        let call = K::Method {
            site: 0,
            recv: Box::new(expr(recv)),
            args: vec![expr(K::Str(Rc::new("secret.txt".to_string())))],
        };
        main_with(call, vec![method])
    }

    /// A program whose `main` takes `Stdout`, evaluates `first`, and
    /// returns `Ok(unit)`.
    fn main_with(first: K, method_sites: Vec<Method>) -> ir::Program {
        let call = first;
        let body = ir::Block {
            stmts: vec![ir::Stmt::Expr(expr(call))],
            tail: Some(Box::new(expr(K::Ok(Box::new(expr(K::Unit)))))),
        };
        ir::Program {
            functions: vec![ir::Function {
                name: "main".to_string(),
                slots: 1,
                body,
            }],
            records: Vec::new(),
            field_sites: Vec::new(),
            method_sites,
            main: Some(ir::Main {
                function: 0,
                params: vec![ir::MainParam {
                    name: "out".to_string(),
                    cap: Cap::Stdout,
                }],
            }),
            tests: Vec::new(),
        }
    }

    fn stop_message(program: &ir::Program) -> String {
        let setup = Setup {
            args: Vec::new(),
            grants: Grants {
                read: vec!["/".to_string()],
                ..Grants::default()
            },
            cwd: PathBuf::from("/"),
        };
        let mut out = Vec::new();
        let mut host = Host::new(setup, Io::with_out(&mut out, false));
        match run(program, &mut host, 2 * 1024 * 1024) {
            Outcome::Stopped(Stop::Bug(bug)) => bug.message,
            _ => "the program did not stop".to_string(),
        }
    }

    /// An operation of the host acts only through the capability that the
    /// runtime gave `main`, whatever the type checker let through.
    #[test]
    fn an_operation_of_the_host_needs_its_capability_at_run_time() {
        // A value that is no capability.
        let made_up = calls_the_host_on(K::Unit, Method::FilesRead);
        assert!(
            stop_message(&made_up).contains("an operation is used without its capability"),
            "{}",
            stop_message(&made_up)
        );
        // Another capability: `main` holds `Stdout` in slot 0.
        let another = calls_the_host_on(K::Local(0), Method::FilesRead);
        assert!(
            stop_message(&another).contains("an operation is used without its capability"),
            "{}",
            stop_message(&another)
        );
        // The same holds for every operation of the host, and for `only`,
        // which would otherwise make a capability out of another value.
        for method in [
            Method::FilesWalk,
            Method::FilesSize,
            Method::ReadFilesOnly,
            Method::FilesWrite,
            Method::FilesRename,
            Method::WriteFilesOnly,
            Method::CommandRun,
            Method::StderrPrintln,
            Method::StdinRead,
            Method::EnvGet,
        ] {
            for recv in [K::Unit, K::Local(0)] {
                let program = calls_the_host_on(recv, method);
                assert!(
                    stop_message(&program).contains("an operation is used without its capability"),
                    "{method:?}: {}",
                    stop_message(&program)
                );
            }
        }
    }

    /// A run makes no fake and runs no assertion, whatever the type checker
    /// let through: a fake would be a capability that the command line did
    /// not grant.
    #[test]
    fn a_part_of_a_test_does_not_work_in_a_run() {
        let text = |text: &str| expr(K::Str(Rc::new(text.to_string())));
        let files = || K::Fake(ir::Fake::ReadFiles, vec![expr(K::Map(Vec::new()))]);
        let parts = [
            files(),
            K::Fake(ir::Fake::WriteFiles, vec![expr(files())]),
            K::Fake(ir::Fake::Args, vec![expr(K::List(Vec::new()))]),
            K::Fake(ir::Fake::Stdin, vec![text("input")]),
            K::Fake(ir::Fake::Stdout, Vec::new()),
            K::Fake(ir::Fake::Stderr, Vec::new()),
            K::Fake(ir::Fake::Command, vec![expr(K::Map(Vec::new()))]),
            K::Fake(ir::Fake::Env, vec![expr(K::Map(Vec::new()))]),
            // `main` holds the `Stdout` of the run in slot 0.
            K::Fake(ir::Fake::Printed, vec![expr(K::Local(0))]),
            K::Assert(Box::new(expr(K::Bool(true)))),
            K::AssertEq(Box::new(expr(K::Int(1))), Box::new(expr(K::Int(1)))),
        ];
        // Each is refused before its arguments run: the `Stdout` of the
        // run is never looked at as the argument of `fake.printed`.
        for part in parts {
            let program = main_with(part, Vec::new());
            let message = stop_message(&program);
            assert!(
                message.contains("a part of a test is used in a run"),
                "{message}"
            );
        }
    }
}
