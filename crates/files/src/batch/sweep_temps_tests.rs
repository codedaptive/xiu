//! sweep_temps: only the `.<name>.xiu-tmp-*` entries beside the named file go; a missing folder is fine.

mod integration {
    use super::super::sweep_temps;
    use crate::scratch_dir_tests::ScratchDir;
    use std::fs;

    #[test]
    fn sweep_temps_cases() {
        let present = [".a.txt.xiu-tmp-12-0", ".a.txt.xiu-tmp-orphan", "a.txt", ".b.txt.xiu-tmp-1", "a.txt.xiu-tmp-1"];
        let cases = [
            ("beside a.txt", "a.txt", vec![".b.txt.xiu-tmp-1", "a.txt", "a.txt.xiu-tmp-1"]),
            ("missing folder", "gone/a.txt", vec![".a.txt.xiu-tmp-12-0", ".a.txt.xiu-tmp-orphan", ".b.txt.xiu-tmp-1", "a.txt", "a.txt.xiu-tmp-1"]),
        ];
        for (name, target, expected) in cases {
            let dir = ScratchDir::new();
            for file in present {
                fs::write(dir.path().join(file), "x").unwrap();
            }
            sweep_temps(&dir.path().join(target)).unwrap();
            let mut left: Vec<_> =
                fs::read_dir(dir.path()).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
            left.sort();
            assert_eq!(left, expected, "{name}");
        }
    }
}
