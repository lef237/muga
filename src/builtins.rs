//! The names that exist without a declaration: the standard modules, the
//! built-in functions, and the methods of the built-in types
//! (`redesign/SPEC.md`, section 14).

use crate::ir::Method;
use crate::types::{Cap, Type};

/// Modules that are available without `import` (D-36).
pub const STANDARD_MODULES: [&str; 1] = ["json"];

/// The functions outside modules (D-32).
pub const FUNCTIONS: [&str; 3] = ["error", "assert", "assert_eq"];

/// Types that the specification names and this version does not implement
/// yet.
pub const TYPES_NOT_SUPPORTED_YET: [&str; 1] = ["Float"];

pub struct MethodSig {
    pub method: Method,
    pub params: Vec<Type>,
    pub ret: Type,
}

const METHOD_NAMES: [&str; 26] = [
    "list", "println", "read", "walk", "size", "write", "rename", "only", "run", "lines", "words",
    "chars", "split", "trim", "contains", "replace", "to_int", "len", "get", "push", "sort_by",
    "set", "or", "or_err", "context", "message",
];

/// The method `name` of a value of type `recv`.
pub fn method(recv: &Type, name: &str) -> Option<MethodSig> {
    let sig = |method, params, ret| {
        Some(MethodSig {
            method,
            params,
            ret,
        })
    };
    let strings = || Type::list(Type::String);
    match (recv, name) {
        (Type::Cap(Cap::Args), "list") => sig(Method::ArgsList, vec![], strings()),
        (Type::Cap(Cap::Stdout), "println") => {
            sig(Method::StdoutPrintln, vec![Type::String], Type::Unit)
        }
        (Type::Cap(Cap::Stderr), "println") => {
            sig(Method::StderrPrintln, vec![Type::String], Type::Unit)
        }
        (Type::Cap(Cap::Stdin), "read") => {
            sig(Method::StdinRead, vec![], Type::result(Type::String))
        }
        // A variable that is not set is `None`, and a variable that the run
        // does not grant is a failure (D-50).
        (Type::Cap(Cap::Env), "get") => sig(
            Method::EnvGet,
            vec![Type::String],
            Type::result(Type::option(Type::String)),
        ),
        (Type::Cap(Cap::ReadFiles), "read") => sig(
            Method::FilesRead,
            vec![Type::String],
            Type::result(Type::String),
        ),
        (Type::Cap(Cap::ReadFiles), "walk") => sig(
            Method::FilesWalk,
            vec![Type::String],
            Type::result(strings()),
        ),
        (Type::Cap(Cap::ReadFiles), "size") => sig(
            Method::FilesSize,
            vec![Type::String],
            Type::result(Type::Int),
        ),
        // Narrowing gives a capability of the same type, and nothing else
        // gives one (section 10.1).
        (Type::Cap(Cap::ReadFiles), "only") => {
            sig(Method::ReadFilesOnly, vec![Type::String], recv.clone())
        }
        (Type::Cap(Cap::WriteFiles), "write") => sig(
            Method::FilesWrite,
            vec![Type::String, Type::String],
            Type::result(Type::Unit),
        ),
        (Type::Cap(Cap::WriteFiles), "rename") => sig(
            Method::FilesRename,
            vec![Type::String, Type::String],
            Type::result(Type::Unit),
        ),
        (Type::Cap(Cap::WriteFiles), "only") => {
            sig(Method::WriteFilesOnly, vec![Type::String], recv.clone())
        }
        (Type::Cap(Cap::Command), "run") => sig(
            Method::CommandRun,
            vec![Type::String, strings()],
            Type::result(Type::String),
        ),
        (Type::String, "lines") => sig(Method::StringLines, vec![], strings()),
        (Type::String, "words") => sig(Method::StringWords, vec![], strings()),
        (Type::String, "chars") => sig(Method::StringChars, vec![], strings()),
        (Type::String, "split") => sig(Method::StringSplit, vec![Type::String], strings()),
        (Type::String, "trim") => sig(Method::StringTrim, vec![], Type::String),
        (Type::String, "contains") => sig(Method::StringContains, vec![Type::String], Type::Bool),
        (Type::String, "replace") => sig(
            Method::StringReplace,
            vec![Type::String, Type::String],
            Type::String,
        ),
        (Type::String, "to_int") => sig(Method::StringToInt, vec![], Type::option(Type::Int)),
        (Type::List(_), "len") => sig(Method::ListLen, vec![], Type::Int),
        (Type::List(element), "get") => sig(
            Method::ListGet,
            vec![Type::Int],
            Type::Option(element.clone()),
        ),
        (Type::List(element), "push") => {
            sig(Method::ListPush, vec![(**element).clone()], recv.clone())
        }
        (Type::List(element), "sort_by") => {
            let before = Type::Fn(
                vec![(**element).clone(), (**element).clone()],
                Box::new(Type::Bool),
            );
            sig(Method::ListSortBy, vec![before], recv.clone())
        }
        (Type::Map(key, value), "get") => sig(
            Method::MapGet,
            vec![(**key).clone()],
            Type::Option(value.clone()),
        ),
        (Type::Map(key, value), "set") => sig(
            Method::MapSet,
            vec![(**key).clone(), (**value).clone()],
            recv.clone(),
        ),
        (Type::Option(value), "or") => {
            sig(Method::OptionOr, vec![(**value).clone()], (**value).clone())
        }
        (Type::Option(value), "or_err") => sig(
            Method::OptionOrErr,
            vec![Type::String],
            Type::Result(value.clone()),
        ),
        (Type::Result(_), "context") => {
            sig(Method::ResultContext, vec![Type::String], recv.clone())
        }
        (Type::Error, "message") => sig(Method::ErrorMessage, vec![], Type::String),
        _ => None,
    }
}

/// The names of the methods of a type.
pub fn methods_of(recv: &Type) -> Vec<&'static str> {
    METHOD_NAMES
        .into_iter()
        .filter(|name| method(recv, name).is_some())
        .collect()
}

/// Whether some built-in type has a method with this name.
pub fn is_method_name(name: &str) -> bool {
    METHOD_NAMES.contains(&name)
}

/// The Muga method that a name from another language most likely stands
/// for, when `recv` has that method.
pub fn similar_method(recv: &Type, name: &str) -> Option<&'static str> {
    let similar = match name {
        "length" | "size" | "count" => "len",
        "append" | "add" | "push_back" => "push",
        "put" | "insert" => "set",
        "sort" | "sorted" | "sort_with" | "sorted_by" => "sort_by",
        "unwrap_or" | "or_else" | "get_or" | "get_or_else" | "unwrap_or_default" => "or",
        "ok_or" | "ok_or_else" | "expect" | "unwrap" => "or_err",
        "with_context" | "map_err" | "wrap" | "wrap_err" => "context",
        "print" | "print_line" | "write" | "writeln" | "write_line" => "println",
        "split_lines" | "splitlines" => "lines",
        "split_whitespace" => "words",
        "characters" => "chars",
        "strip" => "trim",
        "includes" | "has" | "include" => "contains",
        "replace_all" | "gsub" => "replace",
        "parse_int" | "to_i" | "to_integer" | "parse" => "to_int",
        "at" | "nth" | "var" | "getenv" | "get_env" | "get_var" | "lookup" | "fetch" => "get",
        "msg" | "to_string" | "to_text" | "text" | "description" | "what" => "message",
        "read_file" | "read_to_string" | "read_text" | "read_all" | "open" => "read",
        "list" | "list_dir" | "read_dir" | "ls" | "glob" | "files" => "walk",
        "write_file" | "write_text" | "write_all" | "save" => "write",
        "file_size" | "stat" | "metadata" => "size",
        "mv" | "move" | "move_to" | "rename_to" => "rename",
        "restrict" | "narrow" | "limit" | "sub" | "scoped" | "within" => "only",
        "exec" | "execute" | "spawn" | "output" | "call" | "start" => "run",
        _ => return None,
    };
    method(recv, similar).map(|_| similar)
}

/// What to write in place of an operation from another language that has no
/// single Muga method. `recv` is the source text of the receiver, when it
/// is short enough to repeat.
pub fn habit_fix(recv_type: &Type, name: &str, recv: Option<&str>) -> Option<String> {
    match (recv_type, name) {
        (Type::String, "len" | "length" | "size" | "count") => Some(format!(
            "write `{}.chars().len()` for the number of characters",
            recv.unwrap_or("text")
        )),
        (Type::Map(..), "entries" | "items" | "keys" | "values" | "iter" | "len") => Some(format!(
            "go over the map with `for entry in {}`, and read `entry.key` and `entry.value`",
            recv.unwrap_or("map")
        )),
        (
            Type::List(_),
            "map" | "filter" | "for_each" | "each" | "reduce" | "fold" | "join" | "find" | "any"
            | "all" | "contains",
        ) => Some(format!(
            "use `for item in {}` and build the result in a `let mut` variable",
            recv.unwrap_or("list")
        )),
        (Type::Cap(Cap::Stdin), "read_line" | "lines" | "read_lines" | "next" | "next_line") => {
            Some(format!(
                "read all of standard input with `{}.read()?`, and take its lines with `.lines()`",
                recv.unwrap_or("input")
            ))
        }
        (Type::Cap(Cap::Env), "get_or" | "get_or_default" | "or" | "unwrap_or") => Some(format!(
            "write `{}.get(name)?.or(default)`",
            recv.unwrap_or("env")
        )),
        (Type::Error, "kind" | "code" | "is") => Some(
            "an `Error` gives only its message, with `.message()`; a function whose caller must tell failures apart returns an enum of its own"
                .to_string(),
        ),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_method_belongs_to_some_type_and_is_listed_by_name() {
        let receivers = [
            Type::Cap(Cap::Args),
            Type::Cap(Cap::Stdout),
            Type::Cap(Cap::Stderr),
            Type::Cap(Cap::Stdin),
            Type::Cap(Cap::ReadFiles),
            Type::Cap(Cap::WriteFiles),
            Type::Cap(Cap::Command),
            Type::Cap(Cap::Env),
            Type::Error,
            Type::String,
            Type::list(Type::Int),
            Type::map(Type::String, Type::Int),
            Type::option(Type::Int),
            Type::result(Type::Int),
        ];
        let mut found = Vec::new();
        for recv in &receivers {
            found.extend(methods_of(recv));
        }
        found.sort_unstable();
        found.dedup();
        let mut names = METHOD_NAMES.to_vec();
        names.sort_unstable();
        assert_eq!(found, names);
    }

    #[test]
    fn a_method_takes_its_types_from_the_receiver() {
        let counts = Type::map(Type::String, Type::Int);
        let get = method(&counts, "get").expect("a map has `get`");
        assert_eq!(get.params, vec![Type::String]);
        assert_eq!(get.ret, Type::option(Type::Int));
        assert!(method(&counts, "push").is_none());
    }

    #[test]
    fn a_habit_is_matched_only_to_a_method_the_type_has() {
        let list = Type::list(Type::Int);
        assert_eq!(similar_method(&list, "length"), Some("len"));
        assert_eq!(similar_method(&Type::String, "length"), None);
        // A file capability has `size`, and a string has neither `size` nor
        // `len`: the fix for a string is written out.
        assert_eq!(
            similar_method(&Type::Cap(Cap::ReadFiles), "stat"),
            Some("size")
        );
        assert!(habit_fix(&Type::String, "length", Some("name")).is_some());
        assert!(habit_fix(&list, "length", Some("items")).is_none());
    }

    /// `only` gives the type that it is called on, and only the two file
    /// capabilities have it (section 10.1).
    #[test]
    fn only_keeps_the_type_of_the_capability() {
        for cap in [Cap::ReadFiles, Cap::WriteFiles] {
            let narrowed = method(&Type::Cap(cap), "only").expect("a file capability narrows");
            assert_eq!(narrowed.ret, Type::Cap(cap));
        }
        for cap in [
            Cap::Args,
            Cap::Stdout,
            Cap::Stderr,
            Cap::Stdin,
            Cap::Command,
            Cap::Env,
        ] {
            assert!(method(&Type::Cap(cap), "only").is_none());
        }
        // No operation gives a capability of another type: a value of a
        // capability type comes from `main` or from `only`.
        for cap in Cap::ALL {
            let recv = Type::Cap(cap);
            for name in methods_of(&recv) {
                let gives = method(&recv, name).map(|signature| signature.ret);
                assert!(
                    !matches!(&gives, Some(Type::Cap(other)) if *other != cap),
                    "{name}"
                );
            }
        }
    }
}
