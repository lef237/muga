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
pub const TYPES_NOT_SUPPORTED_YET: [&str; 4] = ["Float", "Env", "Stdin", "Stderr"];

pub struct MethodSig {
    pub method: Method,
    pub params: Vec<Type>,
    pub ret: Type,
}

const METHOD_NAMES: [&str; 17] = [
    "list", "println", "read", "walk", "write", "run", "lines", "words", "chars", "len", "get",
    "push", "sort_by", "set", "or", "or_err", "context",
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
        (Type::Cap(Cap::WriteFiles), "write") => sig(
            Method::FilesWrite,
            vec![Type::String, Type::String],
            Type::result(Type::Unit),
        ),
        (Type::Cap(Cap::Command), "run") => sig(
            Method::CommandRun,
            vec![Type::String, strings()],
            Type::result(Type::String),
        ),
        (Type::String, "lines") => sig(Method::StringLines, vec![], strings()),
        (Type::String, "words") => sig(Method::StringWords, vec![], strings()),
        (Type::String, "chars") => sig(Method::StringChars, vec![], strings()),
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
        "split_whitespace" | "split" => "words",
        "characters" => "chars",
        "at" | "nth" => "get",
        "read_file" | "read_to_string" | "read_text" | "read_all" | "open" => "read",
        "list" | "list_dir" | "read_dir" | "ls" | "glob" | "files" => "walk",
        "write_file" | "write_text" | "write_all" | "save" => "write",
        "exec" | "execute" | "spawn" | "output" | "call" | "start" => "run",
        _ => return None,
    };
    method(recv, similar).map(|_| similar)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_method_belongs_to_some_type_and_is_listed_by_name() {
        let receivers = [
            Type::Cap(Cap::Args),
            Type::Cap(Cap::Stdout),
            Type::Cap(Cap::ReadFiles),
            Type::Cap(Cap::WriteFiles),
            Type::Cap(Cap::Command),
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
    }
}
