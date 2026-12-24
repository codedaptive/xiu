use crate::raw_lines::raw_lines;

pub fn same_lines(
    original: &[u8], first: usize, last: usize,
    shifted: &[u8], start: usize, end: usize,
) -> bool {
    if first == 0 || start == 0 || last < first || end < start || last - first != end - start {
        return false;
    }
    let mut expected = raw_lines(original).skip(first - 1);
    let mut actual = raw_lines(shifted).skip(start - 1);
    (first..=last).all(|_| {
        let Some(line) = expected.next() else {
            return false;
        };
        actual.next() == Some(line)
    })
}
