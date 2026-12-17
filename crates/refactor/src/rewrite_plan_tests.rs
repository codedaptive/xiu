// codechi:test zit
use crate::file_places::FilePlaces;
use crate::file_rewrite::FileRewrite;
use crate::place::Place;
use crate::place_kind::PlaceKind::{Import, Use};
use crate::plan_refusal::PlanRefusal;
use crate::refusal::Refusal;
use crate::rewrite_plan::rewrite_plan;

fn file(path: &str, content: &str, place: Place) -> FilePlaces {
    FilePlaces { path: path.to_string(), content: content.as_bytes().to_vec(), places: vec![place] }
}

fn rewritten(content: &str) -> FileRewrite {
    FileRewrite { content: content.as_bytes().to_vec(), lines_changed: vec![1], unverified: vec![] }
}

/// A case label, the files given, and the answer expected for `Get` to `Fetch`.
type Row<'a> = (&'static str, &'a [FilePlaces], Result<Vec<FileRewrite>, PlanRefusal>);

#[test]
fn rewrite_plan_rows() {
    let call = Place { start_byte: 0, end_byte: 3, kind: Use, verified: true };
    let import = Place { start_byte: 7, end_byte: 10, kind: Import, verified: true };
    let good = [file("a.rs", "Get();\n", call), file("b.rs", "use m::Get;\n", import)];
    let refusing = [file("a.rs", "Get();\n", call), file("b.rs", "Got();\n", call)];
    let rows: [Row; 2] = [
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
