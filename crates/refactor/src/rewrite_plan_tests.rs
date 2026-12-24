// codechi:test zut
use crate::file_places::FilePlaces;
use crate::file_rewrite::FileRewrite;
use crate::place::Place;
use ting::PlaceKind::{Import, Use};
use crate::plan_refusal::PlanRefusal;
use crate::refusal::Refusal;
use crate::rewrite_plan::rewrite_plan;

fn file(path: &str, language: &str, content: &str, place: Place) -> FilePlaces {
    FilePlaces {
        path: path.to_string(),
        language: language.to_string(),
        content: content.as_bytes().to_vec(),
        places: vec![place],
    }
}

fn rewritten(content: &str) -> FileRewrite {
    FileRewrite { content: content.as_bytes().to_vec(), lines_changed: vec![1], unverified: vec![] }
}

type Row<'a> = (&'static str, &'a [FilePlaces], Result<Vec<FileRewrite>, PlanRefusal>);

#[test]
fn rewrite_plan_rows() {
    let call = Place { start_byte: 0, end_byte: 3, kind: Use, verified: true };
    let import = Place { start_byte: 7, end_byte: 10, kind: Import, verified: true };
    let good = [file("a.rs", "rust", "Get();\n", call), file("b.rs", "rust", "use m::Get;\n", import)];
    let refusing = [file("a.rs", "rust", "Get();\n", call), file("b.rs", "rust", "Got();\n", call)];
    let languages = [
        file("Sources/Get.swift", "swift", "Get(1);\n", call),
        file("src/get.ts", "typescript", "Get(2);\n", call),
        file("pkg/get.go", "go", "Get(3);\n", call),
    ];
    let language_refusal = [
        file("Sources/Get.swift", "swift", "Get();\n", call),
        file("src/get.ts", "typescript", "Get();\n", call),
        file("pkg/get.go", "go", "Got();\n", call),
    ];
    let inner = Place { start_byte: 1, end_byte: 4, kind: Use, verified: true };
    let rows: [Row; 6] = [
        (
            "TypeScript dollar joins",
            &[file("src/a.ts", "typescript", "$Get();\n", inner)],
            Err(PlanRefusal {
                path: "src/a.ts".to_string(),
                refusal: Refusal { place: inner, line: 1, reason: "the target text at line 1 is not `Get`".to_string() },
            }),
        ),
        (
            "Rust dollar separates",
            &[file("a.rs", "rust", "$Get();\n", inner)],
            Ok(vec![rewritten("$Fetch();\n")]),
        ),
        ("Swift TypeScript Go ordered", &languages, Ok(vec![rewritten("Fetch(1);\n"), rewritten("Fetch(2);\n"), rewritten("Fetch(3);\n")])),
        ("Go refusal names path", &language_refusal, Err(PlanRefusal { path: "pkg/get.go".to_string(), refusal: Refusal { place: call, line: 1, reason: "the target text at line 1 is not `Get`".to_string() } })),
        ("all planned in order", &good, Ok(vec![rewritten("Fetch();\n"), rewritten("use m::Fetch;\n")])),
        (
            "one refusal refuses all",
            &refusing,
            Err(PlanRefusal {
                path: "b.rs".to_string(),
                refusal: Refusal { place: call, line: 1, reason: "the target text at line 1 is not `Get`".to_string() },
            }),
        ),
    ];
    for (case, files, expected) in rows {
        assert_eq!(rewrite_plan(files, "Get", "Fetch"), expected, "{case}");
    }
}
