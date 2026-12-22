pub(super) fn shift_members(members: &mut [ting::Orphan], member: &ting::Orphan, first: u32) {
    for next in members.iter_mut().filter(|next| next.file == member.file && next.id != member.id) {
        if next.start_line > member.end_line {
            let count = member.end_line - first + 1;
            next.start_line -= count;
            next.end_line = next.end_line.saturating_sub(count);
        } else if next.end_line >= first {
            next.start_line = 0;
        }
    }
}
