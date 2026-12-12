//! Types, and the unification that infers them (`redesign/SPEC.md`, sections
//! 3 and 4).

/// A capability type (section 10).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cap {
    Args,
    Stdout,
    Stderr,
    Stdin,
    ReadFiles,
    WriteFiles,
    Command,
    Env,
}

impl Cap {
    pub const ALL: [Cap; 8] = [
        Cap::Args,
        Cap::Stdout,
        Cap::Stderr,
        Cap::Stdin,
        Cap::ReadFiles,
        Cap::WriteFiles,
        Cap::Command,
        Cap::Env,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Cap::Args => "Args",
            Cap::Stdout => "Stdout",
            Cap::Stderr => "Stderr",
            Cap::Stdin => "Stdin",
            Cap::ReadFiles => "ReadFiles",
            Cap::WriteFiles => "WriteFiles",
            Cap::Command => "Command",
            Cap::Env => "Env",
        }
    }

    /// The flag of `muga run` that grants the capability, with a
    /// placeholder for its value. `None` for a capability that every
    /// program has (section 10.3).
    pub fn flag(self) -> Option<&'static str> {
        match self {
            Cap::Args | Cap::Stdout | Cap::Stderr | Cap::Stdin => None,
            Cap::ReadFiles => Some("--read <path>"),
            Cap::WriteFiles => Some("--write <path>"),
            Cap::Command => Some("--exec <program>"),
            Cap::Env => Some("--env <NAME>"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Int,
    Bool,
    String,
    Unit,
    Error,
    /// What `json.parse` gives (D-56).
    Json,
    List(Box<Type>),
    Map(Box<Type>, Box<Type>),
    Option(Box<Type>),
    Result(Box<Type>),
    /// What `for entry in map` yields: a key and a value.
    Entry(Box<Type>, Box<Type>),
    /// A record, by its index in the program.
    Record(usize),
    /// An enum that the program declares, by its index in the program.
    Enum(usize),
    Fn(Vec<Type>, Box<Type>),
    Cap(Cap),
    /// A type that inference has not determined yet.
    Var(usize),
    /// The type of `return`, which fits any type.
    Never,
    /// The type of an expression that already has a diagnostic. It fits any
    /// type, so one mistake is reported once.
    Unknown,
}

impl Type {
    pub fn list(element: Type) -> Type {
        Type::List(Box::new(element))
    }

    pub fn map(key: Type, value: Type) -> Type {
        Type::Map(Box::new(key), Box::new(value))
    }

    pub fn option(value: Type) -> Type {
        Type::Option(Box::new(value))
    }

    pub fn result(value: Type) -> Type {
        Type::Result(Box::new(value))
    }
}

/// The bindings of type variables.
#[derive(Clone, Default)]
pub struct Unifier {
    bindings: Vec<Option<Type>>,
}

impl Unifier {
    pub fn fresh(&mut self) -> Type {
        self.bindings.push(None);
        Type::Var(self.bindings.len() - 1)
    }

    /// How many variables exist.
    pub fn count(&self) -> usize {
        self.bindings.len()
    }

    /// Follows variable bindings at the top of a type. The arguments of the
    /// result may still hold bound variables.
    pub fn resolve(&self, ty: &Type) -> Type {
        let mut current = ty;
        while let Type::Var(var) = current {
            match self.bindings.get(*var) {
                Some(Some(bound)) => current = bound,
                _ => break,
            }
        }
        current.clone()
    }

    /// Replaces every bound variable in a type.
    pub fn zonk(&self, ty: &Type) -> Type {
        let zonk = |inner: &Type| Box::new(self.zonk(inner));
        match self.resolve(ty) {
            Type::List(element) => Type::List(zonk(&element)),
            Type::Map(key, value) => Type::Map(zonk(&key), zonk(&value)),
            Type::Option(value) => Type::Option(zonk(&value)),
            Type::Result(value) => Type::Result(zonk(&value)),
            Type::Entry(key, value) => Type::Entry(zonk(&key), zonk(&value)),
            Type::Fn(params, ret) => Type::Fn(
                params.iter().map(|param| self.zonk(param)).collect(),
                zonk(&ret),
            ),
            other => other,
        }
    }

    /// Gives up on the type of an expression that already has a diagnostic.
    /// When nothing has determined the type, it becomes `Unknown`, so the
    /// same mistake is not reported again as a type that is never
    /// determined.
    pub fn give_up(&mut self, ty: &Type) {
        if let Type::Var(var) = self.resolve(ty)
            && let Some(binding) = self.bindings.get_mut(var)
        {
            *binding = Some(Type::Unknown);
        }
    }

    /// Makes two types equal by binding variables. Returns `false` when they
    /// cannot be equal. Some variables may already be bound by then, which
    /// is fine: the caller reports a diagnostic and the program does not
    /// run.
    pub fn unify(&mut self, a: &Type, b: &Type) -> bool {
        let a = self.resolve(a);
        let b = self.resolve(b);
        match (&a, &b) {
            // A mistake was reported where the unknown type comes from. A
            // variable that meets it is settled, so that it is not reported
            // again as a type that nothing determines.
            (Type::Unknown, other) | (other, Type::Unknown) => {
                if let Type::Var(var) = other {
                    self.bindings[*var] = Some(Type::Unknown);
                }
                true
            }
            // `Never` is the type of an expression that gives no value. The
            // checker handles it before it compares types, so it is never
            // bound to a variable and never part of another type.
            (Type::Never, other) | (other, Type::Never) => *other == Type::Never,
            (Type::Var(x), Type::Var(y)) if x == y => true,
            (Type::Var(var), other) | (other, Type::Var(var)) => {
                if self.occurs(*var, other) {
                    return false;
                }
                self.bindings[*var] = Some(other.clone());
                true
            }
            (Type::List(x), Type::List(y))
            | (Type::Option(x), Type::Option(y))
            | (Type::Result(x), Type::Result(y)) => self.unify(x, y),
            (Type::Map(k1, v1), Type::Map(k2, v2)) | (Type::Entry(k1, v1), Type::Entry(k2, v2)) => {
                self.unify(k1, k2) && self.unify(v1, v2)
            }
            (Type::Fn(p1, r1), Type::Fn(p2, r2)) => {
                p1.len() == p2.len()
                    && p1.iter().zip(p2).all(|(x, y)| self.unify(x, y))
                    && self.unify(r1, r2)
            }
            _ => a == b,
        }
    }

    fn occurs(&self, var: usize, ty: &Type) -> bool {
        match self.resolve(ty) {
            Type::Var(other) => other == var,
            Type::List(a) | Type::Option(a) | Type::Result(a) => self.occurs(var, &a),
            Type::Map(a, b) | Type::Entry(a, b) => self.occurs(var, &a) || self.occurs(var, &b),
            Type::Fn(params, ret) => {
                params.iter().any(|param| self.occurs(var, param)) || self.occurs(var, &ret)
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_variable_takes_the_type_it_is_unified_with() {
        let mut unifier = Unifier::default();
        let element = unifier.fresh();
        let list = Type::list(element.clone());
        assert!(unifier.unify(&list, &Type::list(Type::String)));
        assert_eq!(unifier.zonk(&element), Type::String);
        assert_eq!(unifier.zonk(&list), Type::list(Type::String));
    }

    #[test]
    fn different_types_do_not_unify() {
        let mut unifier = Unifier::default();
        assert!(!unifier.unify(&Type::Int, &Type::String));
        assert!(!unifier.unify(&Type::list(Type::Int), &Type::option(Type::Int)));
    }

    #[test]
    fn a_type_cannot_contain_itself() {
        let mut unifier = Unifier::default();
        let element = unifier.fresh();
        assert!(!unifier.unify(&element, &Type::list(element.clone())));
    }

    #[test]
    fn giving_up_on_a_variable_makes_it_unknown() {
        let mut unifier = Unifier::default();
        let var = unifier.fresh();
        unifier.give_up(&var);
        assert_eq!(unifier.zonk(&var), Type::Unknown);
        unifier.give_up(&Type::Int);
    }

    #[test]
    fn unknown_fits_any_type_and_settles_a_variable() {
        let mut unifier = Unifier::default();
        let var = unifier.fresh();
        assert!(unifier.unify(&var, &Type::Unknown));
        assert!(unifier.unify(&Type::Unknown, &Type::Int));
        assert_eq!(unifier.zonk(&var), Type::Unknown);
        assert!(unifier.unify(&var, &Type::String));
    }

    #[test]
    fn never_is_not_bound_to_a_variable_and_fits_no_other_type() {
        let mut unifier = Unifier::default();
        let var = unifier.fresh();
        assert!(!unifier.unify(&var, &Type::Never));
        assert_eq!(unifier.zonk(&var), var);
        assert!(!unifier.unify(&Type::Never, &Type::Int));
        assert!(!unifier.unify(&Type::option(Type::Never), &Type::option(Type::Int)));
    }
}
