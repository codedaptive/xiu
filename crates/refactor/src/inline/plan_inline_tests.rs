// codechi:test zit
use super::{
    plan_inline, CallPlace, DefinitionLines, InlineFile, InlineParam, InlineRefusal, InlineRefusalKind,
    InlineRefusalReason, InlineRequest, InlineRewrite, InlineVerdict,
};
type Answer = Result<Vec<InlineRewrite>, InlineRefusal>;
fn call(start_byte: usize) -> CallPlace {
    CallPlace { start_byte, end_byte: start_byte + 3, verified: true, side_effects: false }
}
fn request(name: &str, body: &str, params: &[&str], input: &str) -> InlineRequest {
    let at = input.find(name).unwrap();
    let params = params.iter().map(|&p| InlineParam {
        name: (!p.starts_with('(')).then(|| p.split(':').next().unwrap().to_owned()),
        text: p.into(),
    }).collect();
    InlineRequest {
        name: name.into(), language: "rust".into(), definition_path: "a.rs".into(), delete: None,
        definition_source: format!("fn {name}() {{ {body} }}"),
        verdict: InlineVerdict::Inlinable { body: body.into(), params },
        files: vec![InlineFile { path: "a.rs".into(), content: input.as_bytes().to_vec(), calls: vec![call(at)] }],
    }
}
fn rewritten(content: &str, lines: &[usize]) -> InlineRewrite {
    InlineRewrite {
        path: "a.rs".into(), content: content.as_bytes().to_vec(), lines_changed: lines.to_vec(),
        unverified: vec![], deleted_lines: None,
    }
}
fn ok(content: &str, lines: &[usize]) -> Answer {
    Ok(vec![rewritten(content, lines)])
}
fn refused(line: Option<usize>, reason: &str) -> Answer {
    Err(InlineRefusal { kind: InlineRefusalKind::Refused, path: Some("a.rs".into()), line, reason: reason.into() })
}
fn python_request(name: &str, body: &str, source: &str, input: &str) -> InlineRequest {
    let mut python = request(name, body, &["x"], input);
    python.language = "python".into();
    python.definition_source = source.into();
    python.definition_path = "b.py".into();
    python.files[0].path = "b.py".into();
    python.files[0].calls[0].end_byte = python.files[0].calls[0].start_byte + name.len();
    python
}
fn python_refused(line: Option<usize>, reason: &str) -> Answer {
    Err(InlineRefusal { kind: InlineRefusalKind::Refused, path: Some("b.py".into()), line, reason: reason.into() })
}
#[test]
fn plan_inline_rows() {
    let add = |input| request("add", "a + b", &["a: i32", "b: i32"], input);
    let log = |input| request("log", "println!(\"{}\", v);", &["v"], input);
    let base = add("let x = add(1, y);");
    let mut python = request("dbl", "return a * 2", &["a"], "x = dbl(a=y)\n");
    python.language = "python".into();
    python.definition_source = "def dbl(a): return a * 2".into();
    python.files[0].path = "b.py".into();
    python.definition_path = "b.py".into();
    let mut effects = add("\nadd(x(), 2);");
    effects.files[0].calls[0].side_effects = true;
    let verdict = InlineVerdict::Refused { reason: InlineRefusalReason::SideEffectArg };
    let mut ordered = InlineRequest { verdict: verdict.clone(), ..effects.clone() };
    ordered.files.insert(0, InlineFile {
        path: "b.rs".into(), content: b"add(1,2);\nadd(x(),2);\nadd(y(),3);".to_vec(),
        calls: vec![CallPlace { side_effects: true, ..call(22) }, call(0),
            CallPlace { side_effects: true, verified: false, ..call(10) }],
    });
    let mut mismatch = base.clone();
    mismatch.files[0].calls[0] = call(0);
    let outside = request("inc", "a + STEP", &["a"], "x = inc(y);");
    let mut unknown = add("add(1,2);\nadd(3,4);\nadd(5,6);");
    let first = CallPlace { verified: false, ..call(0) };
    let last = CallPlace { verified: false, ..call(20) };
    unknown.files[0].calls = vec![last, call(10), first];
    let delete = Some(DefinitionLines { start_line: 2, end_line: 4 });
    let src = "let x = add(1,2);\nfn add(a: i32, b: i32) -> i32 {\n a + b\n}\nlet y = add(3,4);\n";
    let mut remove = add(src);
    remove.delete = delete;
    remove.files[0].calls = vec![call(src.rfind("add").unwrap()), call(8)];
    let mut elsewhere = remove.clone();
    elsewhere.files.push(InlineFile {
        path: "b.rs".into(), content: b"x();\nadd(1,2);\n".to_vec(), calls: vec![CallPlace { verified: false, ..call(5) }],
    });
    let mut inside = add("fn add(a: i32, b: i32) -> i32 {\n add(a,b)\n}\n");
    inside.files[0].calls = vec![call(33)];
    inside.delete = Some(DefinitionLines { start_line: 1, end_line: 3 });
    let mut qualified = request("pos", "std::line!()", &[], "pos();");
    qualified.files[0].path = "b.rs".into();
    let mut scope = InlineRequest { language: "python".into(), definition_path: "b.py".into(),
        definition_source: "def ctx(): return locals()".into(),
        ..request("ctx", "return locals()", &[], "x = ctx()\n") };
    scope.files[0].path = "b.py".into();
    let rows = [
        ("prelude parameter", request("app", "drop(a)", &["a"], "fn g(drop: fn(i32)) { app(1); }"),
            refused(Some(1), "the body of `app` reads `drop`, which the calling code may bind at a.rs line 1")),
        ("prelude let", request("app", "drop(a)", &["a"], "fn g() { let drop = h; app(1); }"),
            refused(Some(1), "the body of `app` reads `drop`, which the calling code may bind at a.rs line 1")),
        ("prelude extern alias", request("app", "drop(a)", &["a"], "fn g() { extern crate serde as drop; app(1); }"),
            refused(Some(1), "the body of `app` reads `drop`, which the calling code may bind at a.rs line 1")),
        ("no prelude binding", request("app", "drop(a)", &["a"], "fn g(h: fn(i32)) { app(1); }"),
            ok("fn g(h: fn(i32)) { drop(1); }", &[1])),
        ("shadowed in definition file", request("inc", "a + STEP", &["a"], "fn g() { let STEP = 2; inc(1); }"),
            refused(Some(1), "the body of `inc` reads `STEP`, which the calling code may bind at a.rs line 1")),
        ("same file locals", scope, Err(InlineRefusal {
            kind: InlineRefusalKind::Refused, path: Some("b.py".into()), line: None,
            reason: "the body of `ctx` uses `locals`, whose value depends on where it is written".into(),
        })),
        ("qualified line", qualified,
            refused(None, "the body of `pos` uses `line!`, whose value depends on where it is written")),
        ("same file line", request("pos", "line!()", &[], "\npos();"),
            refused(None, "the body of `pos` uses `line!`, whose value depends on where it is written")),
        ("spaced file", request("pos", "core::file !()", &[], "pos();"),
            refused(None, "the body of `pos` uses `file!`, whose value depends on where it is written")),
        ("format", request("fmt", "format!(\"{}\", a)", &["a"], "fmt(x);"), ok("format!(\"{}\", x);", &[1])),
        ("literal", request("pos", "\"line!()\"", &[], "pos();"), ok("\"line!()\";", &[1])),
        ("comparison", request("pos", "line != 0", &["line"], "pos(x);"), ok("x != 0;", &[1])),
        ("Rust addition", base.clone(), ok("let x = (1 + y);", &[1])),
        ("empty source, expression", InlineRequest { definition_source: String::new(), ..base.clone() },
            ok("let x = (1 + y);", &[1])),
        ("empty source, statement", InlineRequest { definition_source: String::new(), ..log("let y = log(x);") },
            refused(Some(1), "the body of `log` is a statement and the call at a.rs line 1 uses its value")),
        ("empty source, Python statement", python_request("f", "x + 1", "", "y = f(z)\n"),
            python_refused(Some(1), "the body of `f` is a statement and the call at b.py line 1 uses its value")),
        ("atomic", request("get", "a", &["a"], "x = get(y);"), ok("x = y;", &[1])),
        ("Python keyword", python, Ok(vec![InlineRewrite {
            path: "b.py".into(), ..rewritten("x = (y * 2)\n", &[1])
        }])),
        ("precedence", request("add", "a * b", &["a", "b"], "x = add(p - q, 2);"), ok("x = ((p - q) * 2);", &[1])),
        ("statement", log("log(x);"), ok("println!(\"{}\", x);", &[1])),
        ("statement as value", log("let y = log(x);"),
            refused(Some(1), "the body of `log` is a statement and the call at a.rs line 1 uses its value")),
        ("explicit return", request("dbl", "return a * 2;", &["a"], "x = dbl(y);"), ok("x = (y * 2);", &[1])),
        ("stripped return", python_request("bump", "x + 1", "def bump(x): return x + 1", "y = bump(z)\n"),
            Ok(vec![InlineRewrite { path: "b.py".into(), ..rewritten("y = (z + 1)\n", &[1]) }])),
        ("bare line", python_request("f", "x + 1", "def f(x): x + 1", "y = f(z)\n"),
            python_refused(Some(1), "the body of `f` is a statement and the call at b.py line 1 uses its value")),
        ("docstring", python_request("f", "x + 1", "def f(x):\n    '''doc'''\n    return x + 1", "y = f(z)\n"),
            python_refused(None, "the body of `f` is not one expression: more than one statement")),
        ("decorator", python_request("f", "x + 1", "@dec\ndef f(x): return x + 1", "y = f(z)\n"),
            python_refused(None, "the body of `f` is not one expression: a definition whose body cannot be read")),
        ("return in string", python_request("f", "\"return\"", "def f(x): \"return\"", "y = f(z)\n"),
            python_refused(Some(1), "the body of `f` is a statement and the call at b.py line 1 uses its value")),
        ("no body", InlineRequest { definition_source: "fn add();".into(), ..base.clone() },
            refused(None, "the body of `add` is not one expression: a definition whose body cannot be read")),
        ("attribute", InlineRequest { definition_source: "#[inline]\nfn add(a: i32, b: i32) -> i32 { a + b }".into(), ..base.clone() },
            refused(None, "the body of `add` is not one expression: a definition whose body cannot be read")),
        ("doc line", InlineRequest { definition_source: "/// adds\nfn add(a: i32, b: i32) -> i32 { a + b }".into(), ..base.clone() },
            ok("let x = (1 + y);", &[1])),
        ("unpaired block", InlineRequest { definition_source: "fn add() { { a + b }".into(), ..base.clone() },
            refused(None, "the body of `add` is not one expression: a definition whose body cannot be read")),
        ("return in comment", InlineRequest { definition_source: "fn add() { // return\n a + b; }".into(), ..base.clone() },
            refused(Some(1), "the body of `add` is a statement and the call at a.rs line 1 uses its value")),
        ("verdict before source", InlineRequest {
            verdict: InlineVerdict::Refused { reason: InlineRefusalReason::Captures },
            definition_source: "fn add();".into(), ..base.clone()
        }, refused(None, "Ting refuses to inline `add`: captures")),
        ("language", InlineRequest { language: "go".into(), ..base.clone() }, Err(InlineRefusal {
            kind: InlineRefusalKind::UnsupportedLanguage, path: None, line: None,
            reason: "not supported for go yet".into(),
        })),
        ("empty body", request("add", "", &[], "add();"),
            refused(None, "the body of `add` is not one expression: an empty body")),
        ("format capture", request("log", "println!(\"{x}\");", &[], "log();"),
            refused(None, "the body of `log` cannot be read safely: a format string")),
        ("verdict", InlineRequest {
            verdict: InlineVerdict::Refused { reason: InlineRefusalReason::Captures }, ..base.clone()
        }, refused(None, "Ting refuses to inline `add`: captures")),
        ("flagged verdict", InlineRequest { verdict: verdict.clone(), ..effects.clone() },
            refused(Some(2), "the call at a.rs line 2 has side effects in its arguments")),
        ("first flagged call in file order", ordered, Err(InlineRefusal {
            kind: InlineRefusalKind::Refused, path: Some("b.rs".into()), line: Some(2),
            reason: "the call at b.rs line 2 has side effects in its arguments".into(),
        })),
        ("verdict without flagged call", InlineRequest { verdict, ..base },
            refused(None, "Ting refuses to inline `add`: side-effect-arg")),
        ("effects", effects, refused(Some(2), "the call at a.rs line 2 has side effects in its arguments")),
        ("name", mismatch, refused(Some(1), "the call at a.rs line 1 is not `add`")),
        ("method", add("p.add(1,2);"), refused(Some(1), "the call at a.rs line 1 is a method call, which is not supported yet")),
        ("arity", add("add(1);"), refused(Some(1), "the call at a.rs line 1 cannot be inlined: 1 arguments for 2 parameters")),
        ("pattern", request("sum", "a+b", &["(a,b)"], "sum(pair);"),
            refused(Some(1), "the call at a.rs line 1 cannot be inlined: parameter `(a,b)` has no single name")),
        ("multiline", add("let x = add(\n 1,\n y,\n);\n"), ok("let x = (1 + y);\n", &[1,2,3,4])),
        ("comment", add("add(1, /*x*/ y);"), refused(Some(1), "the call at a.rs line 1 cannot be read safely: a comment")),
        ("nested", add("add(1, add(2,3));"),
            refused(Some(1), "the call at a.rs line 1 cannot be read safely: another call of `add`")),
        ("unverified delete in another file", elsewhere, Err(InlineRefusal {
            kind: InlineRefusalKind::Refused, path: Some("b.rs".into()), line: Some(2),
            reason: "the call at b.rs line 2 is unverified, so `add` cannot be deleted".into(),
        })),
        ("different scope", InlineRequest { definition_path: "b.rs".into(), ..outside.clone() },
            refused(Some(1), "the body of `inc` names `STEP`, which may not be in scope at a.rs line 1")),
        ("bare line across files", InlineRequest {
            definition_path: "b.rs".into(), ..request("inc", "x + line", &["x"], "inc(y);")
        }, refused(Some(1), "the body of `inc` names `line`, which may not be in scope at a.rs line 1")),
        ("spaced macro and inequality", InlineRequest {
            definition_path: "b.rs".into(), ..request("cmp", "vec ![x != 0]", &["x"], "cmp(y);")
        }, ok("vec ![y != 0];", &[1])),
        ("same scope", outside, ok("x = (y + STEP);", &[1])),
        ("unverified kept", unknown, Ok(vec![InlineRewrite {
            unverified: vec![first, last], ..rewritten("add(1,2);\n3 + 4;\nadd(5,6);", &[2])
        }])),
        ("CRLF", request("dbl", "a *\n 2", &["a"], "x = dbl(y);\r\n"), ok("x = (y *\r\n 2);\r\n", &[1])),
        ("LF", request("dbl", "a *\r\n 2", &["a"], "x = dbl(y);\n"), ok("x = (y *\n 2);\n", &[1])),
        ("delete between calls", remove, Ok(vec![InlineRewrite {
            deleted_lines: delete, ..rewritten("let x = (1 + 2);\nlet y = (3 + 4);\n", &[1,5])
        }])),
        ("inside definition", inside, refused(Some(2), "the call at a.rs line 2 is inside the definition of `add`")),
        ("default request", InlineRequest { language: "rust".into(), ..Default::default() }, Err(InlineRefusal {
            kind: InlineRefusalKind::Refused, path: Some(String::new()), line: None,
            reason: "Ting refuses to inline ``: ".into(),
        })),
    ];
    for (label, input, expected) in rows {
        assert_eq!(plan_inline(&input), expected, "{label}");
    }
}
