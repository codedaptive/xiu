// codechi:test zut
use super::bound_at::bound_at;
use super::python_forms::python_forms;

fn offset(text: &str, needle: &str, nth: usize) -> usize {
    text.match_indices(needle).nth(nth).unwrap().0
}

#[test]
fn python_forms_rows() {
    for (label, text, name, needle, nth, expected) in [
        ("lambda binder", "lambda x, y=x: x + y", "x", "x,", 0, true),
        ("lambda default", "lambda x, y=x: x + y", "x", "x:", 0, false),
        ("lambda body x", "lambda x, y=x: x + y", "x", "x + y", 0, true),
        ("lambda body y", "lambda x, y=x: x + y", "y", "y", 1, true),
        ("lambda argument body", "f(lambda a: a, a)", "a", "a, a)", 0, true),
        ("lambda next argument", "f(lambda a: a, a)", "a", "a)", 0, false),
        ("lambda varargs", "lambda *args, **kw: args + kw", "args", "args + kw", 0, true),
        ("lambda kwargs", "lambda *args, **kw: args + kw", "kw", "kw", 1, true),
        ("nested lambda outer", "lambda a: lambda b: a + b", "a", "a + b", 0, true),
        ("nested lambda inner", "lambda a: lambda b: a + b", "b", "b", 3, true),
        ("list element", "[i * k for i in xs if i]", "i", "i *", 0, true),
        ("list condition", "[i * k for i in xs if i]", "i", "i]", 0, true),
        ("list free name", "[i * k for i in xs if i]", "k", "k", 0, false),
        ("comprehension binder", "[i for i in i]", "i", "i in", 0, true),
        ("first iterable", "[i for i in i]", "i", "i]", 0, false),
        ("set element", "{i for i in xs}", "i", "i for", 0, true),
        ("dict key", "{k: v for k, v in d}", "k", "k:", 0, true),
        ("dict value", "{k: v for k, v in d}", "v", "v for", 0, true),
        ("generator argument", "sum(i for i in xs)", "i", "i for", 0, true),
        ("parenthesised generator", "(i for i in xs)", "i", "i for", 0, true),
        ("later iterable", "[j for i in xs for j in i]", "i", "i]", 0, true),
        ("later target element", "[j for i in xs for j in i]", "j", "j for", 0, true),
        ("walrus binder", "(y := a) + y", "y", "y", 0, true),
        ("walrus whole scope", "(y := a) + y", "y", "a", 0, true),
        ("walrus after", "(y := a) + y", "y", "y", 1, true),
        ("lambda walrus body", "(lambda a: (t := a) + t)(1) + t", "t", "t)(1)", 0, true),
        ("lambda walrus after", "(lambda a: (t := a) + t)(1) + t", "t", "t", 2, false),
        ("plain expression", "a + b", "a", "a", 0, false),
    ] {
        let forms = python_forms(text).unwrap_or_else(|error| panic!("{label}: {error}"));
        assert_eq!(bound_at(&forms, name, offset(text, needle, nth)), expected, "{label}");
    }

    assert!(python_forms("a + b").unwrap().is_empty(), "plain expression no forms");

    for (label, text, expected) in [
        ("unclosed string", "'open", Err("an unclosed string")),
    ] {
        assert_eq!(python_forms(text).map(|_| ()).as_ref().map_err(String::as_str), expected, "{label}");
    }

    for (label, text, expected) in [
        ("walrus call site", "(y := a) + y", vec!["y"]),
        ("comprehension walrus call site", "[(y := i) for i in xs]", vec!["y"]),
        ("lambda walrus local", "(lambda a: (t := a) + t)(1) + t", vec![]),
        ("lambda comprehension walrus local", "lambda xs: [(t := x) for x in xs]", vec![]),
        ("lambda default walrus call site", "lambda a=(t := 1): a", vec!["t"]),
        ("plain expression call site", "a + b", vec![]),
        ("multiple walrus names sorted", "(z := 1) + (a := 2)", vec!["a", "z"]),
    ] {
        let forms = python_forms(text).unwrap_or_else(|error| panic!("{label}: {error}"));
        let mut names: Vec<_> = forms.iter().filter(|form| form.call_site)
            .flat_map(|form| form.names.iter().map(String::as_str)).collect();
        names.sort_unstable();
        assert_eq!(names, expected, "{label}");
    }
}
