use super::TsOptions;
use super::ts_config::ts_config;

type Fields = (Option<&'static str>, Option<&'static str>, Option<&'static str>);
type Config = (&'static str, Result<Fields, &'static str>);

fn resolve(importer: &str, configs: &[Config]) -> Result<String, String> {
    let read_config = |path: &str| match configs.iter().find(|(name, _)| *name == path) {
        Some((_, Ok((extends, resolution, module)))) => Ok(Some((
            extends.map(String::from),
            resolution.map(String::from),
            module.map(String::from),
        ))),
        Some((_, Err(error))) => Err(error.to_string()),
        None => Ok(None),
    };
    ts_config(
        importer,
        &TsOptions {
            read_config: &read_config,
            allow_aliases: true,
            allow_reexports: true,
            allow_type_imports: true,
        },
    )
}

#[test]
fn ts_config_mode_rows() {
    let rows: [(&str, &str, &[Config], &str); 10] = [
        ("no config", "src/a.ts", &[], ""),
        (
            "lower case",
            "src/a.ts",
            &[("src/tsconfig.json", Ok((None, Some("NodeNext"), None)))],
            "nodenext",
        ),
        (
            "module fallback",
            "src/a.ts",
            &[("src/tsconfig.json", Ok((None, None, Some("Node16"))))],
            "node16",
        ),
        (
            "moduleResolution wins",
            "src/a.ts",
            &[("src/tsconfig.json", Ok((None, Some("bundler"), Some("nodenext"))))],
            "bundler",
        ),
        (
            "nearest wins",
            "src/deep/a.ts",
            &[
                ("tsconfig.json", Ok((None, Some("node10"), None))),
                ("src/deep/tsconfig.json", Ok((None, Some("node18"), None))),
            ],
            "node18",
        ),
        (
            "root config",
            "src/deep/a.ts",
            &[("tsconfig.json", Ok((None, Some("node20"), None)))],
            "node20",
        ),
        (
            "importer at root",
            "a.ts",
            &[("tsconfig.json", Ok((None, Some("classic"), None)))],
            "classic",
        ),
        (
            "nearest without a mode ends the search",
            "src/a.ts",
            &[
                ("src/tsconfig.json", Ok((None, None, None))),
                ("tsconfig.json", Ok((None, Some("node16"), None))),
            ],
            "",
        ),
        (
            "chain from each config's folder",
            "src/a.ts",
            &[
                ("src/tsconfig.json", Ok((Some("../base/mid"), None, None))),
                ("base/mid.json", Ok((Some("./root.json"), None, Some("commonjs")))),
                ("base/root.json", Ok((None, Some("node10"), None))),
            ],
            "node10",
        ),
        (
            "child overrides base",
            "src/a.ts",
            &[
                ("src/tsconfig.json", Ok((Some("./base.json"), Some("node20"), None))),
                ("src/base.json", Ok((None, Some("node10"), None))),
            ],
            "node20",
        ),
    ];
    for (name, importer, configs, mode) in rows {
        assert_eq!(resolve(importer, configs), Ok(mode.to_string()), "{name}");
    }
}

#[test]
fn ts_config_refusal_rows() {
    let rows: [(&str, &str, &[Config], &[&str]); 6] = [
        (
            "unreadable config",
            "src/deep/a.ts",
            &[("src/tsconfig.json", Err("denied"))],
            &["src/tsconfig.json"],
        ),
        (
            "package extends beside a mode",
            "src/a.ts",
            &[(
                "src/tsconfig.json",
                Ok((Some("@tsconfig/node16"), Some("node16"), None)),
            )],
            &["src/tsconfig.json", "@tsconfig/node16"],
        ),
        (
            "absent base",
            "src/a.ts",
            &[("src/tsconfig.json", Ok((Some("./gone.json"), None, None)))],
            &["src/tsconfig.json", "src/gone.json"],
        ),
        (
            "unreadable base",
            "src/a.ts",
            &[
                ("src/tsconfig.json", Ok((Some("./base.json"), None, None))),
                ("src/base.json", Err("denied")),
            ],
            &["src/base.json"],
        ),
        (
            "base above the root",
            "a.ts",
            &[("tsconfig.json", Ok((Some("../base.json"), None, None)))],
            &["tsconfig.json", "../base.json"],
        ),
        (
            "cycle",
            "a.ts",
            &[
                ("tsconfig.json", Ok((Some("./b.json"), None, None))),
                ("b.json", Ok((Some("./tsconfig.json"), None, None))),
            ],
            &["b.json", "./tsconfig.json"],
        ),
    ];
    for (name, importer, configs, named) in rows {
        let error = resolve(importer, configs).expect_err(name);
        for token in named {
            assert!(error.contains(token), "{name}: {error}");
        }
    }
}
